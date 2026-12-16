use serde::Deserialize;

/// Top-level documentation navigation manifest (`docs-src/nav.toml`).
#[derive(Debug, Clone, Deserialize)]
pub struct NavManifest {
    pub site: SiteMeta,
    pub groups: Vec<NavGroup>,
    #[serde(default)]
    pub external_links: Vec<ExternalLink>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SiteMeta {
    pub section_title: String,
    pub base_url: String,
    pub output_dir: String,
    pub breadcrumb_root_label: String,
    pub breadcrumb_root_href: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NavGroup {
    pub title: String,
    #[serde(default)]
    pub default_open: bool,
    pub pages: Vec<NavPage>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NavPage {
    pub slug: String,
    pub title: String,
    pub source: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExternalLink {
    pub label: String,
    pub href: String,
}

/// Flattened navigation entry used for rendering, validation, and prev/next links.
#[derive(Debug, Clone)]
pub struct FlatPage {
    pub group_idx: usize,
    pub group_title: String,
    pub slug: String,
    pub title: String,
    pub source: String,
    pub url: String,
    pub output_filename: String,
}

impl NavManifest {
    pub fn flatten(&self) -> Vec<FlatPage> {
        let base = self.site.base_url.trim_end_matches('/');
        let mut pages = Vec::new();
        for (group_idx, group) in self.groups.iter().enumerate() {
            for page in &group.pages {
                let output_filename = format!("{}.html", page.slug);
                let url = if page.slug == "index" {
                    format!("{base}/")
                } else {
                    format!("{base}/{}.html", page.slug)
                };
                pages.push(FlatPage {
                    group_idx,
                    group_title: group.title.clone(),
                    slug: page.slug.clone(),
                    title: page.title.clone(),
                    source: page.source.clone(),
                    url,
                    output_filename,
                });
            }
        }
        pages
    }
}
