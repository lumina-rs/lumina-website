use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::markdown::RenderedMarkdown;
use crate::nav::FlatPage;

/// Validates that static HTML pages have unique `id` attributes and that every
/// internal `href="...#<fragment>"` resolves to a real target `id` on either a
/// static HTML page or a generated Builder manual page.
pub fn validate_static_html_anchors(
    site_root: &Path,
    manual_pages: &[FlatPage],
    rendered_manual: &[RenderedMarkdown],
) -> Result<usize, String> {
    let static_files = discover_site_html(site_root)?;
    let mut ids_by_url: HashMap<String, HashSet<String>> = HashMap::new();
    let mut links_by_file: Vec<(String, String, Vec<String>)> = Vec::new();
    let mut errors = Vec::new();

    for path in &static_files {
        let rel = path
            .strip_prefix(site_root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        let url_path = rel_to_url_path(&rel);
        let html = fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;

        let (ids, duplicates, hrefs) = scan_html_ids_and_hrefs(&html);
        for dup in duplicates {
            errors.push(format!("{rel}: duplicate id `{dup}`"));
        }

        // Register both `/foo/index.html` and `/foo/` (and `/` for `index.html`).
        if url_path == "/index.html" {
            ids_by_url.insert("/".to_string(), ids.clone());
        } else if let Some(dir_url) = url_path.strip_suffix("index.html") {
            ids_by_url.insert(dir_url.to_string(), ids.clone());
        }
        ids_by_url.insert(url_path.clone(), ids);

        links_by_file.push((rel, url_path, hrefs));
    }

    // Also register generated manual pages so static pages linking into
    // `/docs/builder/...#anchor` are validated against the freshly parsed docs.
    for (page, rendered) in manual_pages.iter().zip(rendered_manual.iter()) {
        let mut ids: HashSet<String> = rendered.heading_ids.iter().cloned().collect();
        ids.insert("main".to_string());
        ids.insert("docs-sidebar".to_string());
        ids_by_url.insert(page.url.clone(), ids.clone());
        if page.url.ends_with('/') {
            ids_by_url.insert(format!("{}index.html", page.url), ids);
        }
    }

    for (rel, current_url, hrefs) in &links_by_file {
        for href in hrefs {
            if href.starts_with("http://")
                || href.starts_with("https://")
                || href.starts_with("mailto:")
                || href.starts_with("javascript:")
            {
                continue;
            }
            let Some((raw_path, fragment)) = href.split_once('#') else {
                continue;
            };
            if fragment.is_empty() {
                continue;
            }

            let target_url = if raw_path.is_empty() {
                current_url.clone()
            } else {
                resolve_url_path(current_url, raw_path)
            };

            match ids_by_url.get(&target_url) {
                None => errors.push(format!(
                    "{rel}: anchor link `{href}` points to unknown page `{target_url}`"
                )),
                Some(target_ids) => {
                    if !target_ids.contains(fragment) {
                        errors.push(format!(
                            "{rel}: broken anchor `#{fragment}` in `{href}` (no matching id on `{target_url}`)"
                        ));
                    }
                }
            }
        }
    }

    if errors.is_empty() {
        Ok(static_files.len())
    } else {
        Err(format!(
            "static HTML anchor validation failed:\n  - {}",
            errors.join("\n  - ")
        ))
    }
}

fn discover_site_html(site_root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    collect_dir_html(site_root, &mut files)?;
    let docs_dir = site_root.join("docs");
    if docs_dir.is_dir() {
        collect_dir_html(&docs_dir, &mut files)?;
    }
    files.sort();
    Ok(files)
}

fn collect_dir_html(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries =
        fs::read_dir(dir).map_err(|e| format!("failed to read {}: {e}", dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("html") {
            out.push(path);
        }
    }
    Ok(())
}

fn rel_to_url_path(rel: &str) -> String {
    format!("/{}", rel.trim_start_matches('/'))
}

fn resolve_url_path(current_url: &str, raw_path: &str) -> String {
    let path_only = raw_path.split('?').next().unwrap_or(raw_path);
    let combined = if path_only.starts_with('/') {
        path_only.to_string()
    } else {
        let base_dir = match current_url.rfind('/') {
            Some(idx) => &current_url[..=idx],
            None => "/",
        };
        format!("{base_dir}{path_only}")
    };

    let trailing_slash = combined.ends_with('/');
    let mut segments: Vec<&str> = Vec::new();
    for seg in combined.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }

    if segments.is_empty() {
        "/".to_string()
    } else if trailing_slash {
        format!("/{}/", segments.join("/"))
    } else {
        format!("/{}", segments.join("/"))
    }
}

fn scan_html_ids_and_hrefs(html: &str) -> (HashSet<String>, Vec<String>, Vec<String>) {
    let mut ids = HashSet::new();
    let mut duplicates = Vec::new();
    let mut hrefs = Vec::new();

    let bytes = html.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }

        // Skip HTML comments.
        if html[i..].starts_with("<!--") {
            if let Some(end) = html[i + 4..].find("-->") {
                i = i + 4 + end + 3;
            } else {
                break;
            }
            continue;
        }

        // Find the end of this tag, respecting quoted attribute values.
        let tag_start = i + 1;
        let mut j = tag_start;
        let mut quote: Option<u8> = None;
        while j < len {
            let b = bytes[j];
            if let Some(q) = quote {
                if b == q {
                    quote = None;
                }
            } else if b == b'"' || b == b'\'' {
                quote = Some(b);
            } else if b == b'>' {
                break;
            }
            j += 1;
        }
        if j >= len {
            break;
        }

        let tag_content = &html[tag_start..j];
        let trimmed = tag_content.trim_start();
        let tag_name_end = trimmed
            .find(|c: char| c.is_ascii_whitespace() || c == '/')
            .unwrap_or(trimmed.len());
        let tag_name = trimmed[..tag_name_end].to_ascii_lowercase();

        // Skip `<script>...</script>` and `<style>...</style>` contents completely.
        if tag_name == "script" || tag_name == "style" {
            let close_pat = format!("</{tag_name}");
            let after_open = j + 1;
            if let Some(rel_close) = find_ascii_case_insensitive(&html[after_open..], &close_pat) {
                let close_start = after_open + rel_close + close_pat.len();
                if let Some(rel_gt) = html[close_start..].find('>') {
                    i = close_start + rel_gt + 1;
                    continue;
                }
            }
            break;
        }

        if !tag_name.is_empty() && !tag_name.starts_with('/') && !tag_name.starts_with('!') {
            let attrs = &trimmed[tag_name_end..];
            extract_attrs(attrs, &mut ids, &mut duplicates, &mut hrefs);
        }

        i = j + 1;
    }

    (ids, duplicates, hrefs)
}

fn find_ascii_case_insensitive(haystack: &str, needle_lower: &str) -> Option<usize> {
    let h = haystack.as_bytes();
    let n = needle_lower.as_bytes();
    if n.is_empty() || n.len() > h.len() {
        return None;
    }
    for start in 0..=(h.len() - n.len()) {
        if h[start..start + n.len()]
            .iter()
            .zip(n.iter())
            .all(|(a, b)| a.to_ascii_lowercase() == *b)
        {
            return Some(start);
        }
    }
    None
}

fn extract_attrs(
    attrs: &str,
    ids: &mut HashSet<String>,
    duplicates: &mut Vec<String>,
    hrefs: &mut Vec<String>,
) {
    let bytes = attrs.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        while i < len && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }
        if i >= len {
            break;
        }

        let name_start = i;
        while i < len && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' && bytes[i] != b'/' {
            i += 1;
        }
        let name = attrs[name_start..i].to_ascii_lowercase();

        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len || bytes[i] != b'=' {
            continue;
        }
        i += 1; // consume '='
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len {
            break;
        }

        let value = if bytes[i] == b'"' || bytes[i] == b'\'' {
            let q = bytes[i];
            i += 1;
            let val_start = i;
            while i < len && bytes[i] != q {
                i += 1;
            }
            let val = &attrs[val_start..i];
            if i < len {
                i += 1;
            }
            val
        } else {
            let val_start = i;
            while i < len && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            &attrs[val_start..i]
        };

        if name == "id" && !value.is_empty() {
            if !ids.insert(value.to_string()) {
                duplicates.push(value.to_string());
            }
        } else if name == "href" && !value.is_empty() {
            hrefs.push(value.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_same_page_cross_page_and_manual_anchors() {
        let dir = std::env::temp_dir().join(format!("lumina-anchors-ok-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("docs")).unwrap_or_else(|e| unreachable!("mkdir: {e}"));

        fs::write(
            dir.join("index.html"),
            r##"<main id="main"><section id="intro"><a href="#intro">#</a><a href="/docs/guide.html#step-1">Guide</a><a href="/docs/builder/live-connect.html#trace">LC</a></section></main>"##,
        )
        .unwrap_or_else(|e| unreachable!("write index: {e}"));
        fs::write(
            dir.join("docs/guide.html"),
            r##"<main id="main"><section id="step-1"><a href="/#intro">Home</a></section></main>"##,
        )
        .unwrap_or_else(|e| unreachable!("write guide: {e}"));

        let pages = vec![FlatPage {
            group_idx: 0,
            group_title: "Ref".into(),
            slug: "live-connect".into(),
            title: "Live Connect".into(),
            source: "builder/live-connect.md".into(),
            url: "/docs/builder/live-connect.html".into(),
            output_filename: "live-connect.html".into(),
        }];
        let rendered = vec![
            crate::markdown::render_markdown(
                "+++\ntitle = \"LC\"\nlead = \"Intro\"\n+++\n\n## Trace\n",
                "live-connect",
                "/docs/builder",
            )
            .unwrap_or_else(|e| unreachable!("md: {e}")),
        ];

        let count = validate_static_html_anchors(&dir, &pages, &rendered)
            .unwrap_or_else(|e| unreachable!("anchors should validate: {e}"));
        assert_eq!(count, 2);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_broken_anchor_and_duplicate_id() {
        let dir = std::env::temp_dir().join(format!("lumina-anchors-err-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| unreachable!("mkdir: {e}"));

        fs::write(
            dir.join("index.html"),
            r##"<main id="dup"><div id="dup"></div><a href="#missing">Broken</a><script>var s = '<a href="#ignored-in-script"></a>';</script></main>"##,
        )
        .unwrap_or_else(|e| unreachable!("write index: {e}"));

        let err = validate_static_html_anchors(&dir, &[], &[])
            .err()
            .unwrap_or_else(|| unreachable!("expected anchor validation error"));
        assert!(err.contains("duplicate id `dup`"));
        assert!(err.contains("#missing"));
        assert!(!err.contains("ignored-in-script"));

        let _ = fs::remove_dir_all(&dir);
    }
}
