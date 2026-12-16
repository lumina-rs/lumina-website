use crate::chrome::{
    FooterActive, NavActive, indent_block, render_footer, render_nav, render_theme_init,
};
use crate::highlight::escape_html;
use crate::markdown::RenderedMarkdown;
use crate::nav::{FlatPage, NavManifest};

pub fn render_page_html(
    manifest: &NavManifest,
    all_pages: &[FlatPage],
    page_idx: usize,
    rendered: &RenderedMarkdown,
) -> String {
    let page = &all_pages[page_idx];
    let title = &rendered.frontmatter.title;
    let desc = rendered
        .frontmatter
        .description
        .as_deref()
        .unwrap_or(&rendered.frontmatter.lead);

    let sidebar_html = render_sidebar(manifest, all_pages, page);
    let toc_html = render_toc(&rendered.toc);
    let pager_html = render_pager(all_pages, page_idx);
    let meta_html = if rendered.frontmatter.meta.is_empty() {
        String::new()
    } else {
        let spans: String = rendered
            .frontmatter
            .meta
            .iter()
            .map(|m| format!("<span>{}</span>", escape_html(m)))
            .collect();
        format!("<div class=\"article-meta\">{spans}</div>")
    };

    let breadcrumb_html = if page.slug == "index" {
        format!(
            "<a href=\"{}\">{}</a> / {}",
            escape_html(&manifest.site.breadcrumb_root_href),
            escape_html(&manifest.site.breadcrumb_root_label),
            escape_html(&manifest.site.section_title),
        )
    } else {
        format!(
            "<a href=\"{}\">{}</a> / <a href=\"{}/\">{}</a> / {}",
            escape_html(&manifest.site.breadcrumb_root_href),
            escape_html(&manifest.site.breadcrumb_root_label),
            escape_html(manifest.site.base_url.trim_end_matches('/')),
            escape_html(&manifest.site.section_title),
            escape_html(title),
        )
    };

    let search_index_url = format!(
        "{}/search-index.json",
        manifest.site.base_url.trim_end_matches('/')
    );
    let theme_init_html = indent_block(render_theme_init(), "  ");
    let nav_html = render_nav(NavActive::Docs);
    let footer_html = render_footer(FooterActive::None);

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title_esc} — {section_esc} — Lumina</title>
  <meta name="description" content="{desc_esc}">
  <meta property="og:title" content="{title_esc} — {section_esc} — Lumina">
  <meta property="og:description" content="{desc_esc}">
  <meta property="og:type" content="website">
  <meta property="og:image" content="https://lumina-rs.org/assets/og-image.png">
  <link rel="icon" href="/favicon.svg" type="image/svg+xml">
{theme_init_html}
  <link rel="stylesheet" href="../../style.css">
  <link rel="stylesheet" href="../docs.css">
</head>
<body class="docs-body" data-search-index="{search_index_esc}">
<a href="#main" class="skip-link">Skip to content</a>

{nav_html}

<div class="docs-layout docs-layout-manual">
  <div class="docs-mobile-bar">
    <button type="button" class="docs-sidebar-toggle" aria-expanded="false" aria-controls="docs-sidebar" onclick="toggleDocsSidebar(this)">
      Manual menu
    </button>
  </div>

  <aside class="docs-sidebar" id="docs-sidebar" aria-label="{section_esc}">
    <div class="docs-search">
      <label for="docs-search-input" class="sr-only">Search documentation</label>
      <input id="docs-search-input" type="search" placeholder="Search manual…" autocomplete="off" spellcheck="false" aria-controls="docs-search-results">
      <kbd class="docs-search-kbd" aria-hidden="true">/</kbd>
      <div id="docs-search-results" class="docs-search-results" role="listbox" hidden></div>
    </div>
{sidebar_html}
  </aside>

  <main id="main" class="docs-main">
    <article class="docs-article">
      <div class="article-header">
        <div class="article-breadcrumb">{breadcrumb_html}</div>
        <h1>{title_esc}</h1>
        <p class="article-lead">{lead_esc}</p>
        {meta_html}
      </div>

{body_html}

{pager_html}
    </article>
  </main>

{toc_html}
</div>

{footer_html}

<script src="../../site.js"></script>
<script src="../docs-manual.js"></script>
</body>
</html>
"##,
        title_esc = escape_html(title),
        section_esc = escape_html(&manifest.site.section_title),
        desc_esc = escape_html(desc),
        lead_esc = escape_html(&rendered.frontmatter.lead),
        search_index_esc = escape_html(&search_index_url),
        body_html = rendered.html,
    )
}

fn render_sidebar(manifest: &NavManifest, all_pages: &[FlatPage], active: &FlatPage) -> String {
    let mut out = String::new();
    for (g_idx, group) in manifest.groups.iter().enumerate() {
        let contains_active = g_idx == active.group_idx;
        let open_attr = if group.default_open || contains_active {
            " open"
        } else {
            ""
        };
        out.push_str(&format!(
            "    <details class=\"sidebar-group\"{open_attr}>\n      <summary class=\"sidebar-group-title\">{}</summary>\n      <div class=\"sidebar-group-links\">\n",
            escape_html(&group.title)
        ));
        for p in all_pages.iter().filter(|fp| fp.group_idx == g_idx) {
            if p.slug == active.slug {
                out.push_str(&format!(
                    "        <a href=\"{}\" class=\"sidebar-link sidebar-active\" aria-current=\"page\" onclick=\"closeDocsSidebar()\">{}</a>\n",
                    escape_html(&p.url),
                    escape_html(&p.title)
                ));
            } else {
                out.push_str(&format!(
                    "        <a href=\"{}\" class=\"sidebar-link\" onclick=\"closeDocsSidebar()\">{}</a>\n",
                    escape_html(&p.url),
                    escape_html(&p.title)
                ));
            }
        }
        out.push_str("      </div>\n    </details>\n");
    }

    if !manifest.external_links.is_empty() {
        out.push_str("    <div class=\"sidebar-section sidebar-also\">\n      <div class=\"sidebar-heading\">Also see</div>\n");
        for ext in &manifest.external_links {
            out.push_str(&format!(
                "      <a href=\"{}\" class=\"sidebar-link\">{}</a>\n",
                escape_html(&ext.href),
                escape_html(&ext.label)
            ));
        }
        out.push_str("    </div>\n");
    }
    out
}

fn render_toc(toc: &[crate::markdown::TocEntry]) -> String {
    if toc.is_empty() {
        return String::new();
    }
    let mut out = String::from(
        "  <aside class=\"docs-toc\" aria-label=\"On this page\">\n    <div class=\"docs-toc-heading\">On this page</div>\n    <nav class=\"docs-toc-list\">\n",
    );
    for item in toc {
        let indent = if item.level >= 3 { " docs-toc-sub" } else { "" };
        out.push_str(&format!(
            "      <a href=\"#{}\" class=\"docs-toc-link{indent}\">{}</a>\n",
            escape_html(&item.id),
            escape_html(&item.text)
        ));
    }
    out.push_str("    </nav>\n  </aside>");
    out
}

fn render_pager(all_pages: &[FlatPage], idx: usize) -> String {
    let prev = idx.checked_sub(1).and_then(|i| all_pages.get(i));
    let next = all_pages.get(idx + 1);
    if prev.is_none() && next.is_none() {
        return String::new();
    }
    let mut out = String::from("<nav class=\"doc-pager\" aria-label=\"Adjacent manual pages\">\n");
    if let Some(p) = prev {
        out.push_str(&format!(
            "  <a class=\"doc-pager-link doc-pager-prev\" href=\"{}\"><span class=\"doc-pager-dir\">&larr; Previous</span><span class=\"doc-pager-title\">{}</span></a>\n",
            escape_html(&p.url),
            escape_html(&p.title)
        ));
    } else {
        out.push_str("  <span></span>\n");
    }
    if let Some(n) = next {
        out.push_str(&format!(
            "  <a class=\"doc-pager-link doc-pager-next\" href=\"{}\"><span class=\"doc-pager-dir\">Next &rarr;</span><span class=\"doc-pager-title\">{}</span></a>\n",
            escape_html(&n.url),
            escape_html(&n.title)
        ));
    }
    out.push_str("</nav>");
    out
}
