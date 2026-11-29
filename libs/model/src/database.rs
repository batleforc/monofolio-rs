//! The content database written by `content-build` (`db.json`) and read by the server.

use serde::{Deserialize, Serialize};

use crate::markdown::{
    ContentLang, MarkdownContent, MarkdownHeading, QuestMeta, StackMeta, TechnologyMaturity,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ContentKind {
    pub blog: bool,
    pub project: bool,
    pub doc: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ContentDates {
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub updated_at_unix: u64,
    #[serde(default)]
    pub released_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SidebarItem {
    pub title: String,
    pub handle: String,
    /// u64, not usize: unlisted items get `u64::MAX`, which a 32-bit (WASM) usize cannot hold.
    pub order: u64,
    pub children: Vec<SidebarItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlogTimelineEntry {
    pub title: String,
    pub description: String,
    pub handle: String,
    pub date: String,
    pub tags: Vec<String>,
    pub image: String,
    pub minia: Option<String>,
    pub reading_time_minutes: usize,
    pub draft: bool,
}

/// Named link declared in front matter (`links:`), e.g. a technology's official site.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ContentLink {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContentEntry {
    pub title: String,
    pub description: String,
    pub handle: String,
    pub source_path: String,
    pub kind: ContentKind,
    pub dates: ContentDates,
    pub draft: bool,
    pub tags: Vec<String>,
    pub techno: Vec<String>,
    pub image: String,
    pub minia: Option<String>,
    pub reading_time_minutes: usize,
    pub toc: Vec<MarkdownHeading>,
    pub content: MarkdownContent,
    #[serde(default)]
    pub stack: Option<StackMeta>,
    #[serde(default)]
    pub quest: Option<QuestMeta>,
    #[serde(default)]
    pub links: Vec<ContentLink>,
    #[serde(default)]
    pub lang: ContentLang,
    #[serde(default)]
    pub translations: Vec<Translation>,
}

/// Another language version of a page: the `<name>.<lang>.md` file next to `<name>.md`.
/// Only the text is its own; dates, tags, links and the rest come from the original.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Translation {
    pub lang: ContentLang,
    pub title: String,
    pub description: String,
    pub reading_time_minutes: usize,
    pub content: MarkdownContent,
}

impl ContentEntry {
    /// Single visibility rule for public pages, navigation, sitemap and feeds.
    pub fn is_visible(&self) -> bool {
        !self.draft && !self.dates.released_at.trim().is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContentDatabase {
    pub generated_at_unix: u64,
    pub entries: Vec<ContentEntry>,
    pub sidebar: Vec<SidebarItem>,
    pub blog_timeline: Vec<BlogTimelineEntry>,
    pub technology_map: Vec<TechnologyMindmapEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TechnologyMindmapEntry {
    pub title: String,
    pub description: String,
    pub handle: String,
    pub source_path: String,
    pub tags: Vec<String>,
    pub techno: Vec<String>,
    pub image: String,
    pub maturity: TechnologyMaturity,
}
