use std::collections::HashMap;

use pulldown_cmark::{
    BlockQuoteKind, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd,
};
use serde::Deserialize;

use crate::highlight::{escape_html, highlight_code};

/// TOML frontmatter delimited by `+++` or `---` (we use `+++` or key: value YAML-like;
/// supporting `+++` TOML frontmatter cleanly via the `toml` crate already in deps).
#[derive(Debug, Clone, Deserialize)]
pub struct PageFrontmatter {
    pub title: String,
    pub lead: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub meta: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct TocEntry {
    pub level: u8,
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct InternalLink {
    pub target_slug: String,
    pub anchor: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SearchSection {
    pub heading: String,
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct RenderedMarkdown {
    pub frontmatter: PageFrontmatter,
    pub html: String,
    pub toc: Vec<TocEntry>,
    pub heading_ids: Vec<String>,
    pub internal_links: Vec<InternalLink>,
    pub search_sections: Vec<SearchSection>,
}

pub fn parse_frontmatter(raw: &str) -> Result<(PageFrontmatter, &str), String> {
    let trimmed = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let rest = trimmed
        .strip_prefix("+++\n")
        .or_else(|| trimmed.strip_prefix("+++\r\n"))
        .ok_or_else(|| "Markdown file must start with `+++` TOML frontmatter".to_string())?;

    let (fm_str, body) = if let Some(idx) = rest.find("\n+++\n") {
        (&rest[..idx], &rest[idx + 5..])
    } else if let Some(idx) = rest.find("\r\n+++\r\n") {
        (&rest[..idx], &rest[idx + 7..])
    } else {
        return Err("Unclosed `+++` TOML frontmatter block".to_string());
    };

    let fm: PageFrontmatter =
        toml::from_str(fm_str).map_err(|e| format!("Invalid frontmatter TOML: {e}"))?;
    Ok((fm, body))
}

pub fn slugify(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_dash = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if matches!(ch, ' ' | '-' | '_' | '/' | '.' | ':') && !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "section".to_string()
    } else {
        out
    }
}

fn heading_level_num(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

#[derive(Debug, Clone, Copy)]
enum CalloutKind {
    Note,
    Tip,
    Info,
    Warning,
}

impl CalloutKind {
    fn from_gfm(kind: BlockQuoteKind) -> Self {
        match kind {
            BlockQuoteKind::Note => Self::Note,
            BlockQuoteKind::Tip => Self::Tip,
            BlockQuoteKind::Important => Self::Info,
            BlockQuoteKind::Warning | BlockQuoteKind::Caution => Self::Warning,
        }
    }

    fn css_class(self) -> &'static str {
        match self {
            Self::Note => "callout-note",
            Self::Tip => "callout-tip",
            Self::Info => "callout-info",
            Self::Warning => "callout-warning",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Note => "Note",
            Self::Tip => "Tip",
            Self::Info => "Info",
            Self::Warning => "Warning",
        }
    }
}

/// Rewrites `./page.md#anchor` or `page.md` links to site URLs and records them
/// for validation.
fn rewrite_link(
    dest: &str,
    current_slug: &str,
    base_url: &str,
    links: &mut Vec<InternalLink>,
) -> String {
    let base = base_url.trim_end_matches('/');
    if dest.starts_with("http://") || dest.starts_with("https://") || dest.starts_with("mailto:") {
        return dest.to_string();
    }
    if let Some(anchor) = dest.strip_prefix('#') {
        links.push(InternalLink {
            target_slug: current_slug.to_string(),
            anchor: Some(anchor.to_string()),
        });
        return dest.to_string();
    }
    let (path_part, anchor) = match dest.split_once('#') {
        Some((p, a)) => (p, Some(a.to_string())),
        None => (dest, None),
    };
    let cleaned = path_part.strip_prefix("./").unwrap_or(path_part);
    if let Some(slug) = cleaned.strip_suffix(".md") {
        links.push(InternalLink {
            target_slug: slug.to_string(),
            anchor: anchor.clone(),
        });
        let page_url = if slug == "index" {
            format!("{base}/")
        } else {
            format!("{base}/{slug}.html")
        };
        return match anchor {
            Some(a) => format!("{page_url}#{a}"),
            None => page_url,
        };
    }
    dest.to_string()
}

pub fn render_markdown(
    raw: &str,
    current_slug: &str,
    base_url: &str,
) -> Result<RenderedMarkdown, String> {
    let (frontmatter, body) = parse_frontmatter(raw)?;

    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_HEADING_ATTRIBUTES
        | Options::ENABLE_GFM;
    let events: Vec<Event<'_>> = Parser::new_ext(body, options).collect();

    let mut html = String::with_capacity(body.len() * 2);
    let mut toc = Vec::new();
    let mut heading_ids = Vec::new();
    let mut slug_counts: HashMap<String, usize> = HashMap::new();
    let mut internal_links = Vec::new();

    let mut search_sections: Vec<SearchSection> = vec![SearchSection {
        heading: frontmatter.title.clone(),
        id: String::new(),
        text: frontmatter.lead.clone(),
    }];

    let mut i = 0;
    let len = events.len();
    let mut table_alignments: Vec<pulldown_cmark::Alignment> = Vec::new();
    let mut table_col: usize = 0;
    let mut in_table_head = false;
    let mut blockquote_stack: Vec<Option<CalloutKind>> = Vec::new();

    while i < len {
        match &events[i] {
            Event::Start(Tag::Heading { level, id, .. }) => {
                let lvl = heading_level_num(*level);
                let explicit_id = id.as_ref().map(|s| s.to_string());
                i += 1;
                let mut inner_html = String::new();
                let mut plain = String::new();
                while i < len {
                    match &events[i] {
                        Event::End(TagEnd::Heading(_)) => {
                            i += 1;
                            break;
                        }
                        Event::Text(t) => {
                            plain.push_str(t);
                            inner_html.push_str(&escape_html(t));
                        }
                        Event::Code(c) => {
                            plain.push_str(c);
                            inner_html.push_str("<code>");
                            inner_html.push_str(&escape_html(c));
                            inner_html.push_str("</code>");
                        }
                        Event::SoftBreak | Event::HardBreak => {
                            plain.push(' ');
                            inner_html.push(' ');
                        }
                        Event::Start(Tag::Strong) => inner_html.push_str("<strong>"),
                        Event::End(TagEnd::Strong) => inner_html.push_str("</strong>"),
                        Event::Start(Tag::Emphasis) => inner_html.push_str("<em>"),
                        Event::End(TagEnd::Emphasis) => inner_html.push_str("</em>"),
                        _ => {}
                    }
                    i += 1;
                }
                let base_slug = explicit_id.unwrap_or_else(|| slugify(&plain));
                let count = slug_counts.entry(base_slug.clone()).or_insert(0);
                *count += 1;
                let final_id = if *count == 1 {
                    base_slug
                } else {
                    format!("{base_slug}-{count}")
                };

                heading_ids.push(final_id.clone());
                if lvl == 2 || lvl == 3 {
                    toc.push(TocEntry {
                        level: lvl,
                        id: final_id.clone(),
                        text: plain.clone(),
                    });
                    search_sections.push(SearchSection {
                        heading: plain.clone(),
                        id: final_id.clone(),
                        text: String::new(),
                    });
                }

                html.push_str(&format!("<h{lvl} id=\"{final_id}\">{inner_html}"));
                if lvl == 2 || lvl == 3 {
                    html.push_str(&format!(
                        " <a class=\"heading-anchor\" href=\"#{final_id}\" aria-label=\"Link to {}\">#</a>",
                        escape_html(&plain)
                    ));
                }
                html.push_str(&format!("</h{lvl}>\n"));
            }

            Event::Start(Tag::CodeBlock(kind)) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(info) => {
                        info.split_whitespace().next().unwrap_or("").to_string()
                    }
                    CodeBlockKind::Indented => String::new(),
                };
                i += 1;
                let mut code = String::new();
                while i < len {
                    match &events[i] {
                        Event::End(TagEnd::CodeBlock) => {
                            i += 1;
                            break;
                        }
                        Event::Text(t) => code.push_str(t),
                        _ => {}
                    }
                    i += 1;
                }
                // Trim a single trailing newline for crisp code blocks.
                let code_trimmed = code.strip_suffix('\n').unwrap_or(&code);
                let highlighted = highlight_code(&lang, code_trimmed);
                let lang_badge = if lang.is_empty() {
                    String::new()
                } else {
                    format!("<span class=\"code-lang\">{}</span>", escape_html(&lang))
                };
                html.push_str("<div class=\"code-wrap\">");
                html.push_str("<div class=\"code-toolbar\">");
                html.push_str(&lang_badge);
                html.push_str("<button type=\"button\" class=\"code-copy-btn\" onclick=\"copyCodeBlock(this)\">Copy</button>");
                html.push_str("</div>");
                html.push_str("<pre class=\"code-block\"><code>");
                html.push_str(&highlighted);
                html.push_str("</code></pre></div>\n");
            }

            Event::Start(Tag::BlockQuote(kind)) => {
                if let Some(gfm_kind) = kind {
                    let ck = CalloutKind::from_gfm(*gfm_kind);
                    blockquote_stack.push(Some(ck));
                    html.push_str(&format!(
                        "<div class=\"callout {}\"><div class=\"callout-title\">{}</div>\n",
                        ck.css_class(),
                        ck.label()
                    ));
                } else {
                    blockquote_stack.push(None);
                    html.push_str("<blockquote>\n");
                }
                i += 1;
            }

            Event::End(TagEnd::BlockQuote(_)) => {
                if let Some(Some(_)) = blockquote_stack.pop() {
                    html.push_str("</div>\n");
                } else {
                    html.push_str("</blockquote>\n");
                }
                i += 1;
            }

            Event::Start(Tag::Paragraph) => {
                // Unwrap standalone block images so `<figure>` is never nested inside `<p>`.
                if i + 1 < len && matches!(events[i + 1], Event::Start(Tag::Image { .. })) {
                    let mut j = i + 2;
                    while j < len && !matches!(events[j], Event::End(TagEnd::Image)) {
                        j += 1;
                    }
                    if j + 1 < len && matches!(events[j + 1], Event::End(TagEnd::Paragraph)) {
                        // Emit just the image event and skip the surrounding paragraph tags.
                        i += 1;
                        if let Event::Start(Tag::Image {
                            dest_url, title, ..
                        }) = &events[i]
                        {
                            let src = dest_url.to_string();
                            let caption_title = title.to_string();
                            i += 1;
                            let mut alt = String::new();
                            while i < len {
                                match &events[i] {
                                    Event::End(TagEnd::Image) => {
                                        i += 1;
                                        break;
                                    }
                                    Event::Text(t) | Event::Code(t) => alt.push_str(t),
                                    _ => {}
                                }
                                i += 1;
                            }
                            if i < len && matches!(events[i], Event::End(TagEnd::Paragraph)) {
                                i += 1;
                            }
                            html.push_str("<figure class=\"doc-figure\"><img src=\"");
                            html.push_str(&escape_html(&src));
                            html.push_str("\" alt=\"");
                            html.push_str(&escape_html(&alt));
                            html.push_str("\" loading=\"lazy\">");
                            if !caption_title.is_empty() {
                                html.push_str("<figcaption>");
                                html.push_str(&escape_html(&caption_title));
                                html.push_str("</figcaption>");
                            }
                            html.push_str("</figure>\n");
                            continue;
                        }
                    }
                }
                html.push_str("<p>");
                i += 1;
            }
            Event::End(TagEnd::Paragraph) => {
                html.push_str("</p>\n");
                i += 1;
            }

            Event::Start(Tag::List(start)) => {
                match start {
                    Some(1) => html.push_str("<ol>\n"),
                    Some(n) => html.push_str(&format!("<ol start=\"{n}\">\n")),
                    None => html.push_str("<ul>\n"),
                }
                i += 1;
            }
            Event::End(TagEnd::List(ordered)) => {
                if *ordered {
                    html.push_str("</ol>\n");
                } else {
                    html.push_str("</ul>\n");
                }
                i += 1;
            }
            Event::Start(Tag::Item) => {
                html.push_str("<li>");
                i += 1;
            }
            Event::End(TagEnd::Item) => {
                html.push_str("</li>\n");
                i += 1;
            }

            Event::Start(Tag::Emphasis) => {
                html.push_str("<em>");
                i += 1;
            }
            Event::End(TagEnd::Emphasis) => {
                html.push_str("</em>");
                i += 1;
            }
            Event::Start(Tag::Strong) => {
                html.push_str("<strong>");
                i += 1;
            }
            Event::End(TagEnd::Strong) => {
                html.push_str("</strong>");
                i += 1;
            }
            Event::Start(Tag::Strikethrough) => {
                html.push_str("<del>");
                i += 1;
            }
            Event::End(TagEnd::Strikethrough) => {
                html.push_str("</del>");
                i += 1;
            }

            Event::Start(Tag::Link {
                dest_url, title, ..
            }) => {
                let rewritten = rewrite_link(dest_url, current_slug, base_url, &mut internal_links);
                html.push_str("<a href=\"");
                html.push_str(&escape_html(&rewritten));
                html.push('"');
                if !title.is_empty() {
                    html.push_str(" title=\"");
                    html.push_str(&escape_html(title));
                    html.push('"');
                }
                html.push('>');
                i += 1;
            }
            Event::End(TagEnd::Link) => {
                html.push_str("</a>");
                i += 1;
            }

            Event::Start(Tag::Image {
                dest_url, title, ..
            }) => {
                let src = dest_url.to_string();
                let caption_title = title.to_string();
                i += 1;
                let mut alt = String::new();
                while i < len {
                    match &events[i] {
                        Event::End(TagEnd::Image) => {
                            i += 1;
                            break;
                        }
                        Event::Text(t) | Event::Code(t) => alt.push_str(t),
                        _ => {}
                    }
                    i += 1;
                }
                html.push_str("<figure class=\"doc-figure\"><img src=\"");
                html.push_str(&escape_html(&src));
                html.push_str("\" alt=\"");
                html.push_str(&escape_html(&alt));
                html.push_str("\" loading=\"lazy\">");
                if !caption_title.is_empty() {
                    html.push_str("<figcaption>");
                    html.push_str(&escape_html(&caption_title));
                    html.push_str("</figcaption>");
                }
                html.push_str("</figure>\n");
            }

            Event::Start(Tag::Table(aligns)) => {
                table_alignments = aligns.clone();
                html.push_str("<div class=\"doc-table-wrap\"><table class=\"doc-table\">\n");
                i += 1;
            }
            Event::End(TagEnd::Table) => {
                html.push_str("</tbody>\n</table></div>\n");
                table_alignments.clear();
                i += 1;
            }
            Event::Start(Tag::TableHead) => {
                in_table_head = true;
                table_col = 0;
                html.push_str("<thead>\n<tr>");
                i += 1;
            }
            Event::End(TagEnd::TableHead) => {
                in_table_head = false;
                html.push_str("</tr>\n</thead>\n<tbody>\n");
                i += 1;
            }
            Event::Start(Tag::TableRow) => {
                table_col = 0;
                html.push_str("<tr>");
                i += 1;
            }
            Event::End(TagEnd::TableRow) => {
                html.push_str("</tr>\n");
                i += 1;
            }
            Event::Start(Tag::TableCell) => {
                let tag = if in_table_head { "th" } else { "td" };
                let align_attr = match table_alignments.get(table_col) {
                    Some(pulldown_cmark::Alignment::Right) => " style=\"text-align:right\"",
                    Some(pulldown_cmark::Alignment::Center) => " style=\"text-align:center\"",
                    _ => "",
                };
                html.push_str(&format!("<{tag}{align_attr}>"));
                i += 1;
            }
            Event::End(TagEnd::TableCell) => {
                let tag = if in_table_head { "th" } else { "td" };
                html.push_str(&format!("</{tag}>"));
                table_col += 1;
                i += 1;
            }

            Event::Text(t) => {
                html.push_str(&escape_html(t));
                if let Some(sec) = search_sections.last_mut() {
                    if !sec.text.is_empty() {
                        sec.text.push(' ');
                    }
                    sec.text.push_str(t);
                }
                i += 1;
            }
            Event::Code(c) => {
                html.push_str("<code>");
                html.push_str(&escape_html(c));
                html.push_str("</code>");
                if let Some(sec) = search_sections.last_mut() {
                    if !sec.text.is_empty() {
                        sec.text.push(' ');
                    }
                    sec.text.push_str(c);
                }
                i += 1;
            }
            Event::Html(raw_html) | Event::InlineHtml(raw_html) => {
                // Pass through trusted author inline HTML (e.g. `<kbd>Cmd+P</kbd>`).
                html.push_str(raw_html);
                i += 1;
            }
            Event::SoftBreak => {
                html.push('\n');
                i += 1;
            }
            Event::HardBreak => {
                html.push_str("<br>\n");
                i += 1;
            }
            Event::Rule => {
                html.push_str("<hr>\n");
                i += 1;
            }
            Event::TaskListMarker(checked) => {
                if *checked {
                    html.push_str("<input type=\"checkbox\" checked disabled> ");
                } else {
                    html.push_str("<input type=\"checkbox\" disabled> ");
                }
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }

    // Normalize whitespace in search text snippets
    for sec in &mut search_sections {
        sec.text = sec.text.split_whitespace().collect::<Vec<_>>().join(" ");
    }

    Ok(RenderedMarkdown {
        frontmatter,
        html,
        toc,
        heading_ids,
        internal_links,
        search_sections,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_callout_headings_and_rewrites_md_links() {
        let md = r#"+++
title = "Test Page"
lead = "Short intro."
meta = ["Builder"]
+++

## First Section

See [Other](./other.md#details) and [Home](./index.md).

> [!TIP]
> Press <kbd>Cmd+P</kbd> for Live Preview.

## First Section

Duplicate heading gets a `-2` suffix.
"#;
        let rendered = render_markdown(md, "test", "/docs/builder")
            .unwrap_or_else(|e| unreachable!("test markdown should parse: {e}"));
        assert_eq!(rendered.frontmatter.title, "Test Page");
        assert_eq!(
            rendered.heading_ids,
            vec!["first-section", "first-section-2"]
        );
        assert!(
            rendered
                .html
                .contains("href=\"/docs/builder/other.html#details\"")
        );
        assert!(rendered.html.contains("href=\"/docs/builder/\""));
        assert!(rendered.html.contains("class=\"callout callout-tip\""));
        assert!(rendered.html.contains("<kbd>Cmd+P</kbd>"));
        assert_eq!(rendered.internal_links.len(), 2);
    }

    #[test]
    fn unwraps_standalone_image_from_paragraph() {
        let md = "+++\ntitle = \"Img\"\nlead = \"Intro\"\n+++\n\n![Alt](/assets/a.png \"Cap\")\n";
        let rendered = render_markdown(md, "img", "/docs/builder")
            .unwrap_or_else(|e| unreachable!("valid md: {e}"));
        assert!(rendered.html.contains("<figure class=\"doc-figure\">"));
        assert!(!rendered.html.contains("<p><figure"));
    }
}
