mod anchors;
mod chrome;
mod highlight;
mod markdown;
mod nav;
mod notices;
mod search;
mod template;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::anchors::validate_static_html_anchors;
use crate::chrome::{ChromeSyncReport, sync_static_pages};
use crate::markdown::{RenderedMarkdown, render_markdown};
use crate::nav::{FlatPage, NavManifest};
use crate::notices::generate_wasm_notices;
use crate::search::{SearchIndex, build_search_entry};
use crate::template::render_page_html;

struct SiteReport {
    manual_pages: usize,
    chrome: ChromeSyncReport,
    check_only: bool,
    notices_crates: Option<usize>,
}

fn main() -> ExitCode {
    match run() {
        Ok(report) => {
            if let Some(crate_count) = report.notices_crates {
                println!(
                    "docgen: generated third-party notices for {crate_count} WASM runtime crates"
                );
            } else if report.check_only {
                println!(
                    "docgen: validated {} manual pages; verified {} static HTML pages",
                    report.manual_pages, report.chrome.pages_checked
                );
            } else {
                println!(
                    "docgen: generated {} manual pages + search index; synced {} static HTML pages ({} updated)",
                    report.manual_pages, report.chrome.pages_checked, report.chrome.pages_updated
                );
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("docgen error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<SiteReport, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut root: Option<PathBuf> = None;
    let mut check_only = false;
    let mut notices_out: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| "--root requires a directory path".to_string())?;
                root = Some(PathBuf::from(val));
                i += 2;
            }
            "--notices" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| "--notices requires an output file path".to_string())?;
                notices_out = Some(PathBuf::from(val));
                i += 2;
            }
            "--check" => {
                check_only = true;
                i += 1;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    let site_root = match root {
        Some(r) => r,
        None => default_site_root()?,
    };

    if let Some(out_path) = notices_out {
        let count = generate_wasm_notices(&site_root, &out_path)?;
        return Ok(SiteReport {
            manual_pages: 0,
            chrome: ChromeSyncReport::default(),
            check_only: false,
            notices_crates: Some(count),
        });
    }

    generate_site(&site_root, check_only)
}

fn default_site_root() -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("failed to read cwd: {e}"))?;
    if cwd.join("docs-src/nav.toml").is_file() {
        return Ok(cwd);
    }
    if let Some(parent) = cwd.parent()
        && parent.join("docs-src/nav.toml").is_file()
    {
        return Ok(parent.to_path_buf());
    }
    Err(format!(
        "could not find docs-src/nav.toml in {} or its parent",
        cwd.display()
    ))
}

fn generate_site(site_root: &Path, check_only: bool) -> Result<SiteReport, String> {
    let docs_src = site_root.join("docs-src");
    let nav_path = docs_src.join("nav.toml");
    let nav_raw = fs::read_to_string(&nav_path)
        .map_err(|e| format!("failed to read {}: {e}", nav_path.display()))?;
    let manifest: NavManifest =
        toml::from_str(&nav_raw).map_err(|e| format!("invalid {}: {e}", nav_path.display()))?;

    let pages = manifest.flatten();
    if pages.is_empty() {
        return Err("nav.toml defines no pages".to_string());
    }

    // Check duplicate slugs
    let mut seen_slugs = HashSet::new();
    for p in &pages {
        if !seen_slugs.insert(p.slug.clone()) {
            return Err(format!("duplicate page slug in nav.toml: `{}`", p.slug));
        }
    }

    // Render all Markdown sources
    let mut rendered_pages: Vec<RenderedMarkdown> = Vec::with_capacity(pages.len());
    for p in &pages {
        let src_path = docs_src.join(&p.source);
        let raw = fs::read_to_string(&src_path)
            .map_err(|e| format!("failed to read {}: {e}", src_path.display()))?;
        let rendered = render_markdown(&raw, &p.slug, &manifest.site.base_url)
            .map_err(|e| format!("{}: {e}", src_path.display()))?;
        rendered_pages.push(rendered);
    }

    // Validate every internal .md link and #anchor target across all pages
    validate_links(&pages, &rendered_pages)?;

    // Sync (or verify in --check mode) shared site chrome across static HTML pages
    let chrome = sync_static_pages(site_root, check_only)?;

    // Validate static HTML id uniqueness and cross-page #anchor links
    validate_static_html_anchors(site_root, &pages, &rendered_pages)?;

    if check_only {
        return Ok(SiteReport {
            manual_pages: pages.len(),
            chrome,
            check_only: true,
            notices_crates: None,
        });
    }

    let out_dir = site_root.join(&manifest.site.output_dir);
    fs::create_dir_all(&out_dir)
        .map_err(|e| format!("failed to create {}: {e}", out_dir.display()))?;

    // Remove stale generated HTML files in the output directory
    let expected_files: HashSet<String> = pages
        .iter()
        .map(|p| p.output_filename.clone())
        .chain(std::iter::once("search-index.json".to_string()))
        .collect();
    if let Ok(entries) = fs::read_dir(&out_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if (name.ends_with(".html") || name == "search-index.json")
                && !expected_files.contains(&name)
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    let mut search_entries = Vec::with_capacity(pages.len());
    for (idx, (page, rendered)) in pages.iter().zip(rendered_pages.iter()).enumerate() {
        let html = render_page_html(&manifest, &pages, idx, rendered);
        let out_path = out_dir.join(&page.output_filename);
        fs::write(&out_path, html)
            .map_err(|e| format!("failed to write {}: {e}", out_path.display()))?;

        search_entries.push(build_search_entry(
            page,
            &rendered.frontmatter.lead,
            &rendered.search_sections,
        ));
    }

    let index = SearchIndex {
        pages: search_entries,
    };
    let index_json = serde_json::to_string(&index)
        .map_err(|e| format!("failed to serialize search index: {e}"))?;
    let index_path = out_dir.join("search-index.json");
    fs::write(&index_path, index_json)
        .map_err(|e| format!("failed to write {}: {e}", index_path.display()))?;

    Ok(SiteReport {
        manual_pages: pages.len(),
        chrome,
        check_only: false,
        notices_crates: None,
    })
}

fn validate_links(pages: &[FlatPage], rendered: &[RenderedMarkdown]) -> Result<(), String> {
    let mut anchors_by_slug: HashMap<&str, HashSet<&str>> = HashMap::new();
    for (p, r) in pages.iter().zip(rendered.iter()) {
        let set: HashSet<&str> = r.heading_ids.iter().map(String::as_str).collect();
        anchors_by_slug.insert(p.slug.as_str(), set);
    }

    let mut errors = Vec::new();
    for (p, r) in pages.iter().zip(rendered.iter()) {
        for link in &r.internal_links {
            match anchors_by_slug.get(link.target_slug.as_str()) {
                None => errors.push(format!(
                    "{}: broken link to missing page `{}.md`",
                    p.source, link.target_slug
                )),
                Some(anchors) => {
                    if let Some(ref anchor) = link.anchor
                        && !anchors.contains(anchor.as_str())
                    {
                        errors.push(format!(
                            "{}: broken anchor `#{anchor}` in `{}.md`",
                            p.source, link.target_slug
                        ));
                    }
                }
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "broken internal links:\n  - {}",
            errors.join("\n  - ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_broken_internal_link_and_anchor() {
        let pages = vec![FlatPage {
            group_idx: 0,
            group_title: "Start".into(),
            slug: "index".into(),
            title: "Home".into(),
            source: "builder/index.md".into(),
            url: "/docs/builder/".into(),
            output_filename: "index.html".into(),
        }];
        let md = "+++\ntitle = \"Home\"\nlead = \"Intro\"\n+++\n\n## Real Heading\n\n[Bad](./missing.md) and [Bad Anchor](#nope).\n";
        let rendered = vec![
            render_markdown(md, "index", "/docs/builder")
                .unwrap_or_else(|e| unreachable!("valid md: {e}")),
        ];
        let err = validate_links(&pages, &rendered)
            .err()
            .unwrap_or_else(|| unreachable!("expected broken links error"));
        assert!(err.contains("missing.md"));
        assert!(err.contains("#nope"));
    }
}
