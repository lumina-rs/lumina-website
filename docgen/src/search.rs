use serde::Serialize;

use crate::markdown::SearchSection;
use crate::nav::FlatPage;

#[derive(Debug, Serialize)]
pub struct SearchIndex {
    pub pages: Vec<SearchPageEntry>,
}

#[derive(Debug, Serialize)]
pub struct SearchPageEntry {
    pub title: String,
    pub group: String,
    pub url: String,
    pub lead: String,
    pub sections: Vec<SearchSectionEntry>,
}

#[derive(Debug, Serialize)]
pub struct SearchSectionEntry {
    pub heading: String,
    pub id: String,
    pub text: String,
}

pub fn build_search_entry(
    page: &FlatPage,
    lead: &str,
    sections: &[SearchSection],
) -> SearchPageEntry {
    SearchPageEntry {
        title: page.title.clone(),
        group: page.group_title.clone(),
        url: page.url.clone(),
        lead: lead.to_string(),
        sections: sections
            .iter()
            .map(|s| SearchSectionEntry {
                heading: s.heading.clone(),
                id: s.id.clone(),
                text: s.text.clone(),
            })
            .collect(),
    }
}
