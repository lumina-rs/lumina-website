use std::fs;
use std::path::{Path, PathBuf};

/// Which primary navigation item is active for a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavActive {
    None,
    Home,
    Engine,
    Ui,
    Builder,
    Docs,
    DocsSection,
}

impl NavActive {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "none" => Ok(Self::None),
            "home" => Ok(Self::Home),
            "engine" => Ok(Self::Engine),
            "ui" => Ok(Self::Ui),
            "builder" => Ok(Self::Builder),
            "docs" => Ok(Self::Docs),
            "docs-section" => Ok(Self::DocsSection),
            other => Err(format!("unknown chrome:nav active value `{other}`")),
        }
    }
}

/// Which footer link is active for a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FooterActive {
    None,
    Ai,
    Notices,
    Gift,
}

impl FooterActive {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "none" => Ok(Self::None),
            "ai" => Ok(Self::Ai),
            "notices" => Ok(Self::Notices),
            "gift" => Ok(Self::Gift),
            other => Err(format!("unknown chrome:footer active value `{other}`")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChromeSlot {
    ThemeInit,
    Nav(NavActive),
    Footer(FooterActive),
}

impl ChromeSlot {
    fn tag_name(self) -> &'static str {
        match self {
            Self::ThemeInit => "theme-init",
            Self::Nav(_) => "nav",
            Self::Footer(_) => "footer",
        }
    }

    fn render(self) -> String {
        match self {
            Self::ThemeInit => render_theme_init().to_string(),
            Self::Nav(active) => render_nav(active),
            Self::Footer(active) => render_footer(active),
        }
    }
}

/// Summary of syncing shared site chrome across static HTML files.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ChromeSyncReport {
    pub pages_checked: usize,
    pub pages_updated: usize,
}

/// Synchronous anti-FOUC theme initializer placed in `<head>` before stylesheets.
/// Always stamps `data-theme="light"|"dark"` on `<html>` before first paint so CSS
/// needs only a single light-theme token block.
pub fn render_theme_init() -> &'static str {
    concat!(
        "<script>\n",
        "(function(){var t;try{t=localStorage.getItem('lumina-theme');}catch(e){}if(t!=='light'&&t!=='dark')t=matchMedia('(prefers-color-scheme: light)').matches?'light':'dark';document.documentElement.setAttribute('data-theme',t);})();\n",
        "</script>"
    )
}

/// Single source of truth for the theme-aware Lumina prism SVG mark.
pub fn render_logo_mark(size: u32, indent: &str) -> String {
    format!(
        concat!(
            "{indent}<svg class=\"logo-mark\" viewBox=\"0 0 24 24\" width=\"{size}\" height=\"{size}\" aria-hidden=\"true\">\n",
            "{indent}  <path d=\"M12 2L22 12L12 22L2 12Z\" fill=\"var(--mark-deep)\"/>\n",
            "{indent}  <path d=\"M12 2L22 12H12Z\" fill=\"var(--mark-light)\"/>\n",
            "{indent}  <path d=\"M12 2V12H2Z\" fill=\"var(--mark-mid)\"/>\n",
            "{indent}  <path d=\"M12 7.5L16.5 12L12 16.5L7.5 12Z\" fill=\"var(--mark-core)\"/>\n",
            "{indent}</svg>"
        ),
        indent = indent,
        size = size,
    )
}

/// Single source of truth for the primary top navigation bar and mobile menu.
pub fn render_nav(active: NavActive) -> String {
    let logo_attrs = match active {
        NavActive::Home => " class=\"logo\" aria-current=\"page\"",
        _ => " class=\"logo\"",
    };
    let engine_attrs = match active {
        NavActive::Engine => " class=\"nav-link-active\" aria-current=\"page\"",
        _ => "",
    };
    let ui_attrs = match active {
        NavActive::Ui => " class=\"nav-link-active\" aria-current=\"page\"",
        _ => "",
    };
    let builder_attrs = match active {
        NavActive::Builder => " class=\"nav-link-active\" aria-current=\"page\"",
        _ => "",
    };
    let docs_attrs = match active {
        NavActive::Docs => " class=\"nav-link-active\" aria-current=\"page\"",
        NavActive::DocsSection => " class=\"nav-link-active\"",
        _ => "",
    };
    let logo_svg = render_logo_mark(20, "      ");

    format!(
        r##"<nav aria-label="Primary">
  <div class="nav-inner">
    <a href="/"{logo_attrs}>
{logo_svg}
      Lumina
    </a>
    <div class="nav-links">
      <a href="/engine.html"{engine_attrs}>Engine</a>
      <a href="/ui.html"{ui_attrs}>UI</a>
      <a href="/builder.html"{builder_attrs}>Builder</a>
      <a href="/docs/"{docs_attrs}>Docs</a>
      <a href="https://github.com/lumina-rs/lumina" class="nav-link-github">GitHub</a>
      <button type="button" class="mobile-menu-toggle" aria-label="Toggle navigation menu" aria-expanded="false" aria-controls="mobile-menu" onclick="toggleMobileMenu(this)">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><line x1="4" y1="7" x2="20" y2="7"/><line x1="4" y1="12" x2="20" y2="12"/><line x1="4" y1="17" x2="20" y2="17"/></svg>
      </button>
      <button type="button" class="theme-toggle" aria-label="Toggle light or dark theme" onclick="toggleTheme()">
        <svg class="icon-moon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12.79A9 9 0 1111.21 3 7 7 0 0021 12.79z"/></svg>
        <svg class="icon-sun" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="5"/><line x1="12" y1="1" x2="12" y2="3"/><line x1="12" y1="21" x2="12" y2="23"/><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/><line x1="1" y1="12" x2="3" y2="12"/><line x1="21" y1="12" x2="23" y2="12"/><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"/><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"/></svg>
      </button>
    </div>
  </div>
  <div class="mobile-menu" id="mobile-menu">
    <a href="/engine.html" onclick="closeMobileMenu()">Engine</a>
    <a href="/ui.html" onclick="closeMobileMenu()">UI</a>
    <a href="/builder.html" onclick="closeMobileMenu()">Builder</a>
    <a href="/docs/" onclick="closeMobileMenu()">Docs</a>
    <a href="https://github.com/lumina-rs/lumina" onclick="closeMobileMenu()">GitHub</a>
  </div>
</nav>"##
    )
}

/// Single source of truth for the shared site footer.
pub fn render_footer(active: FooterActive) -> String {
    let ai_attrs = match active {
        FooterActive::Ai => " aria-current=\"page\"",
        _ => "",
    };
    let notices_attrs = match active {
        FooterActive::Notices => " aria-current=\"page\"",
        _ => "",
    };
    let gift_attrs = match active {
        FooterActive::Gift => " aria-current=\"page\"",
        _ => "",
    };
    let logo_svg = render_logo_mark(18, "      ");

    format!(
        r##"<footer>
  <div class="footer-inner">
    <div class="footer-brand">
{logo_svg}
      Lumina
    </div>
    <div class="footer-meta">
      <p>&copy; 2026 The Lumina Project Developers &middot; MIT / Apache-2.0 &middot; <a href="/ai.html"{ai_attrs}>AI built</a> &middot; <a href="/notices.html"{notices_attrs}>Notices</a> &middot; <a href="/gift.html"{gift_attrs}>Gift</a></p>
      <p>From state to pixel, the compiler has your&nbsp;back.</p>
    </div>
  </div>
</footer>"##
    )
}

/// Indent every non-empty line of `block` by `indent`.
pub fn indent_block(block: &str, indent: &str) -> String {
    if indent.is_empty() {
        return block.to_string();
    }
    block
        .split('\n')
        .map(|line| {
            if line.is_empty() {
                String::new()
            } else {
                format!("{indent}{line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Sync all `<!-- chrome:<slot> ... --> ... <!-- /chrome:<slot> -->` blocks inside `html`.
pub fn sync_html_chrome(html: &str) -> Result<(String, usize), String> {
    const OPEN_PREFIX: &str = "<!-- chrome:";
    let mut out = String::with_capacity(html.len());
    let mut cursor = 0;
    let mut slots = 0;

    while let Some(rel_start) = html[cursor..].find(OPEN_PREFIX) {
        let open_start = cursor + rel_start;
        out.push_str(&html[cursor..open_start]);

        let spec_start = open_start + OPEN_PREFIX.len();
        let rel_end = html[spec_start..]
            .find("-->")
            .ok_or_else(|| "unterminated `<!-- chrome:` marker".to_string())?;
        let open_end = spec_start + rel_end + 3;
        let open_marker = &html[open_start..open_end];
        let spec = html[spec_start..spec_start + rel_end].trim();

        let slot = parse_slot_spec(spec)?;
        let close_marker = format!("<!-- /chrome:{} -->", slot.tag_name());
        let rel_close = html[open_end..]
            .find(&close_marker)
            .ok_or_else(|| format!("missing closing marker `{close_marker}`"))?;
        let close_end = open_end + rel_close + close_marker.len();

        let indent = line_leading_indent(html, open_start);
        let rendered = indent_block(&slot.render(), indent);

        out.push_str(open_marker);
        out.push('\n');
        out.push_str(&rendered);
        out.push('\n');
        out.push_str(indent);
        out.push_str(&close_marker);

        cursor = close_end;
        slots += 1;
    }

    out.push_str(&html[cursor..]);
    Ok((out, slots))
}

fn line_leading_indent(text: &str, pos: usize) -> &str {
    let line_start = text[..pos].rfind('\n').map_or(0, |i| i + 1);
    let prefix = &text[line_start..pos];
    if prefix.bytes().all(|b| b == b' ' || b == b'\t') {
        prefix
    } else {
        ""
    }
}

fn parse_slot_spec(spec: &str) -> Result<ChromeSlot, String> {
    let (name, rest) = match spec.split_once(char::is_whitespace) {
        Some((n, r)) => (n, r.trim()),
        None => (spec, ""),
    };

    match name {
        "theme-init" => {
            if !rest.is_empty() {
                return Err(format!(
                    "chrome:theme-init takes no attributes, got `{rest}`"
                ));
            }
            Ok(ChromeSlot::ThemeInit)
        }
        "nav" => {
            let active = match parse_optional_active(rest, "nav")? {
                Some(val) => NavActive::parse(val)?,
                None => NavActive::None,
            };
            Ok(ChromeSlot::Nav(active))
        }
        "footer" => {
            let active = match parse_optional_active(rest, "footer")? {
                Some(val) => FooterActive::parse(val)?,
                None => FooterActive::None,
            };
            Ok(ChromeSlot::Footer(active))
        }
        other => Err(format!("unknown chrome slot `{other}`")),
    }
}

fn parse_optional_active<'a>(rest: &'a str, slot: &str) -> Result<Option<&'a str>, String> {
    if rest.is_empty() {
        return Ok(None);
    }
    let val = rest
        .strip_prefix("active=\"")
        .and_then(|s| s.strip_suffix('"'))
        .ok_or_else(|| {
            format!("invalid attribute `{rest}` in chrome:{slot} (expected `active=\"...\"`)")
        })?;
    Ok(Some(val))
}

/// Discover and sync shared chrome across all static HTML pages under `site_root`.
pub fn sync_static_pages(site_root: &Path, check_only: bool) -> Result<ChromeSyncReport, String> {
    let files = discover_static_html(site_root)?;
    let mut report = ChromeSyncReport::default();
    let mut stale_files = Vec::new();

    for path in files {
        let original = fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let (synced, slots) =
            sync_html_chrome(&original).map_err(|e| format!("{}: {e}", path.display()))?;

        if slots == 0 {
            continue;
        }
        report.pages_checked += 1;

        if synced != original {
            if check_only {
                let rel = path.strip_prefix(site_root).unwrap_or(&path);
                stale_files.push(rel.display().to_string());
            } else {
                fs::write(&path, synced)
                    .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
                report.pages_updated += 1;
            }
        }
    }

    if !stale_files.is_empty() {
        return Err(format!(
            "static HTML chrome is out of sync (run `./build.sh docs` to update):\n  - {}",
            stale_files.join("\n  - ")
        ));
    }

    Ok(report)
}

fn discover_static_html(site_root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    collect_dir_html(site_root, &mut files)?;

    let docs_dir = site_root.join("docs");
    if docs_dir.is_dir() {
        collect_dir_html(&docs_dir, &mut files)?;
    }

    for app_index in [
        "builder-app/index.html",
        "widgets-app/index.html",
        "trace-app/index.html",
    ] {
        let path = site_root.join(app_index);
        if path.is_file() {
            files.push(path);
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_is_idempotent_and_preserves_indent() {
        let input = concat!(
            "<head>\n",
            "  <!-- chrome:theme-init -->\n",
            "  <script>old</script>\n",
            "  <!-- /chrome:theme-init -->\n",
            "</head>\n",
            "<body>\n",
            "<!-- chrome:nav active=\"builder\" -->\n",
            "<nav>old</nav>\n",
            "<!-- /chrome:nav -->\n",
            "<main>content</main>\n",
            "<!-- chrome:footer active=\"gift\" -->\n",
            "<footer>old</footer>\n",
            "<!-- /chrome:footer -->\n",
            "</body>\n",
        );

        let (first, slots) =
            sync_html_chrome(input).unwrap_or_else(|e| unreachable!("valid chrome markers: {e}"));
        assert_eq!(slots, 3);
        assert!(first.contains("  <script>\n  (function()"));
        assert!(first.contains(
            "<a href=\"/builder.html\" class=\"nav-link-active\" aria-current=\"page\">Builder</a>"
        ));
        assert!(first.contains("<a href=\"/gift.html\" aria-current=\"page\">Gift</a>"));
        assert!(first.contains("<main>content</main>"));

        let (second, slots2) =
            sync_html_chrome(&first).unwrap_or_else(|e| unreachable!("idempotent sync: {e}"));
        assert_eq!(slots2, 3);
        assert_eq!(first, second);
    }

    #[test]
    fn renders_docs_section_without_aria_current() {
        let nav = render_nav(NavActive::DocsSection);
        assert!(nav.contains("<a href=\"/docs/\" class=\"nav-link-active\">Docs</a>"));
        assert!(!nav.contains("aria-current=\"page\""));
    }

    #[test]
    fn renders_ui_nav_active() {
        let nav = render_nav(NavActive::Ui);
        assert!(nav.contains(
            "<a href=\"/ui.html\" class=\"nav-link-active\" aria-current=\"page\">UI</a>"
        ));
    }

    #[test]
    fn renders_home_nav_with_logo_aria_current() {
        let nav = render_nav(NavActive::Home);
        assert!(nav.contains("<a href=\"/\" class=\"logo\" aria-current=\"page\">"));
        assert!(!nav.contains("nav-link-active"));
    }

    #[test]
    fn renders_notices_footer_active() {
        let footer = render_footer(FooterActive::Notices);
        assert!(footer.contains("<a href=\"/notices.html\" aria-current=\"page\">Notices</a>"));
        assert!(!footer.contains("<a href=\"/ai.html\" aria-current=\"page\">"));
        assert!(!footer.contains("<a href=\"/gift.html\" aria-current=\"page\">"));
    }

    #[test]
    fn rejects_invalid_or_unclosed_markers() {
        let unclosed = "<!-- chrome:nav --><nav></nav>";
        assert!(sync_html_chrome(unclosed).is_err());

        let bad_slot = "<!-- chrome:header --><!-- /chrome:header -->";
        assert!(sync_html_chrome(bad_slot).is_err());

        let bad_active = "<!-- chrome:nav active=\"bogus\" --><!-- /chrome:nav -->";
        assert!(sync_html_chrome(bad_active).is_err());
    }

    #[test]
    fn check_mode_flags_stale_static_html_and_write_mode_fixes_it() {
        let dir = std::env::temp_dir().join(format!("lumina-docgen-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| unreachable!("create temp dir: {e}"));

        let page = dir.join("index.html");
        fs::write(
            &page,
            "<!-- chrome:nav active=\"home\" -->\n<nav>stale</nav>\n<!-- /chrome:nav -->\n",
        )
        .unwrap_or_else(|e| unreachable!("write temp page: {e}"));

        let check_err = sync_static_pages(&dir, true)
            .err()
            .unwrap_or_else(|| unreachable!("expected stale chrome error"));
        assert!(check_err.contains("index.html"));

        let report = sync_static_pages(&dir, false)
            .unwrap_or_else(|e| unreachable!("sync should succeed: {e}"));
        assert_eq!(report.pages_checked, 1);
        assert_eq!(report.pages_updated, 1);

        let report2 = sync_static_pages(&dir, true)
            .unwrap_or_else(|e| unreachable!("check after sync should pass: {e}"));
        assert_eq!(report2.pages_checked, 1);
        assert_eq!(report2.pages_updated, 0);

        let _ = fs::remove_dir_all(&dir);
    }
}
