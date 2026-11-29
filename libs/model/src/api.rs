//! Payloads of the `/api/v1` endpoints, shared by the API (server) and the front (WASM).
//! `ToSchema` comes with the `openapi` feature, which only the API enables.

use serde::{Deserialize, Serialize};

use crate::{
    BlogTimelineEntry, ContentDatabase, ContentEntry, ContentLang, ContentLink, HistoryEntry,
    HomeConfig, MarkdownContent, QuestMeta, SocialLink, StackLayer,
};

/// A lightweight project summary derived from a [`ContentEntry`].
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ProjectSummary {
    pub title: String,
    pub description: String,
    pub handle: String,
    pub tags: Vec<String>,
    pub techno: Vec<String>,
    pub minia: Option<String>,
    pub image: String,
    pub released_at: String,
    #[serde(default)]
    pub quest: Option<QuestMeta>,
}

impl From<&ContentEntry> for ProjectSummary {
    fn from(entry: &ContentEntry) -> Self {
        Self {
            title: entry.title.clone(),
            description: entry.description.clone(),
            handle: entry.handle.clone(),
            tags: entry.tags.clone(),
            techno: entry.techno.clone(),
            minia: entry.minia.clone(),
            image: entry.image.clone(),
            released_at: entry.dates.released_at.clone(),
            // The list only needs the tree fields; objectives and timeline stay on the page.
            quest: entry.quest.clone().map(|quest| QuestMeta {
                objectives: Vec::new(),
                timeline: Vec::new(),
                ..quest
            }),
        }
    }
}

/// Lightweight entry used by the global navbar search.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SearchEntry {
    pub title: String,
    pub description: String,
    pub handle: String,
    pub href: String,
    pub kind: String,
}

impl From<&ContentEntry> for SearchEntry {
    fn from(entry: &ContentEntry) -> Self {
        let kind = if entry.kind.doc {
            "doc"
        } else if entry.kind.blog {
            "blog"
        } else if entry.kind.project {
            "project"
        } else {
            "content"
        };

        Self {
            title: entry.title.clone(),
            description: entry.description.clone(),
            handle: entry.handle.clone(),
            href: format!("/{}", entry.handle.trim_start_matches('/')),
            kind: kind.to_string(),
        }
    }
}

/// Blog timeline entry used for the blog sidebar.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BlogSidebarEntry {
    pub title: String,
    pub description: String,
    pub handle: String,
    pub date: String,
    pub tags: Vec<String>,
    pub minia: Option<String>,
    pub image: String,
    pub reading_time_minutes: usize,
}

impl From<&BlogTimelineEntry> for BlogSidebarEntry {
    fn from(entry: &BlogTimelineEntry) -> Self {
        Self {
            title: entry.title.clone(),
            description: entry.description.clone(),
            handle: entry.handle.clone(),
            date: entry.date.clone(),
            tags: entry.tags.clone(),
            minia: entry.minia.clone(),
            image: entry.image.clone(),
            reading_time_minutes: entry.reading_time_minutes,
        }
    }
}

/// Whether a doc sidebar item is a plain markdown file, a pure folder, or a folder with an index.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum DocSidebarItemKind {
    /// A leaf node backed by a single markdown file.
    #[default]
    Markdown,
    /// A directory with no associated `index.md`.
    Folder,
    /// A directory that has an associated `index.md` file.
    FolderWithIndex,
}

/// A visible doc page placed on the stack map, with its relations resolved to handles.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct DocStackNode {
    pub title: String,
    pub handle: String,
    pub description: String,
    /// `None` for pages that do not declare `stack.layer`.
    pub layer: Option<StackLayer>,
    pub depends_on: Vec<String>,
    /// Inverse of `depends_on`, computed by the API.
    pub used_by: Vec<String>,
    pub updated_at: String,
}

/// Recursive doc sidebar tree node.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct DocSidebarItem {
    pub title: String,
    pub handle: String,
    /// u64, not usize: unlisted items get `u64::MAX`, which a 32-bit (WASM) usize cannot hold.
    pub order: u64,
    pub kind: DocSidebarItemKind,
    #[cfg_attr(feature = "openapi", schema(no_recursion))]
    pub children: Vec<DocSidebarItem>,
}

/// Recursive technology tree node used by the technology mindmap page.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct TechnologyMindmapNode {
    pub title: String,
    pub handle: String,
    pub href: Option<String>,
    pub description: String,
    pub tags: Vec<String>,
    pub techno: Vec<String>,
    pub image: String,
    pub maturity: Option<String>,
    #[cfg_attr(feature = "openapi", schema(no_recursion))]
    pub children: Vec<TechnologyMindmapNode>,
}

/// A social link in the home-page API response.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SocialLinkResponse {
    pub name: String,
    pub url: String,
    pub primaire: bool,
    pub img_url: String,
}

impl From<SocialLink> for SocialLinkResponse {
    fn from(s: SocialLink) -> Self {
        Self {
            name: s.name,
            url: s.url,
            primaire: s.primaire,
            img_url: s.img_url,
        }
    }
}

/// A career/education timeline entry in the home-page API response.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct HistoryEntryResponse {
    pub title: String,
    pub title_en: Option<String>,
    pub lieux: String,
    pub date: String,
    pub weight: u32,
    pub img_url: String,
    pub ico_url: String,
    pub description: String,
    pub description_en: Option<String>,
    pub url: Vec<SocialLinkResponse>,
}

impl From<HistoryEntry> for HistoryEntryResponse {
    fn from(h: HistoryEntry) -> Self {
        Self {
            title: h.title,
            title_en: h.title_en,
            lieux: h.lieux,
            date: h.date,
            weight: h.weight,
            img_url: h.img_url,
            ico_url: h.ico_url,
            description: h.description,
            description_en: h.description_en,
            url: h.url.into_iter().map(SocialLinkResponse::from).collect(),
        }
    }
}

/// Full home-page data returned by the API.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct HomeResponse {
    pub name: String,
    pub presentation: String,
    pub presentation_en: Option<String>,
    pub short_description: String,
    pub short_description_en: Option<String>,
    pub cover_title: Vec<String>,
    pub cover_title_en: Option<Vec<String>>,
    pub cv_url: String,
    pub contact_email: Option<String>,
    pub contact_location: Option<String>,
    pub current_work: Option<String>,
    pub contact_availability: Option<String>,
    pub contact_availability_en: Option<String>,
    pub url: Vec<SocialLinkResponse>,
    pub useful_links: Vec<SocialLinkResponse>,
    pub history: Vec<HistoryEntryResponse>,
}

impl From<HomeConfig> for HomeResponse {
    fn from(cfg: HomeConfig) -> Self {
        Self {
            name: cfg.name,
            presentation: cfg.presentation,
            presentation_en: cfg.presentation_en,
            short_description: cfg.short_description,
            short_description_en: cfg.short_description_en,
            cover_title: cfg.cover_title,
            cover_title_en: cfg.cover_title_en,
            cv_url: cfg.cv_url,
            contact_email: cfg.contact_email,
            contact_location: cfg.contact_location,
            current_work: cfg.current_work,
            contact_availability: cfg.contact_availability,
            contact_availability_en: cfg.contact_availability_en,
            url: cfg.url.into_iter().map(SocialLinkResponse::from).collect(),
            useful_links: cfg
                .useful_links
                .into_iter()
                .map(SocialLinkResponse::from)
                .collect(),
            history: cfg
                .history
                .into_iter()
                .map(HistoryEntryResponse::from)
                .collect(),
        }
    }
}

/// Query string of `/api/v1/page/{handle}`.
#[derive(Debug, Deserialize)]
pub struct PageQuery {
    pub lang: Option<ContentLang>,
}

/// Simplified page payload looked up by content handle.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct PageResponse {
    pub title: String,
    pub description: String,
    pub handle: String,
    pub source_path: String,
    pub created_at: String,
    pub updated_at: String,
    pub blog: bool,
    pub project: bool,
    pub doc: bool,
    pub tags: Vec<String>,
    pub techno: Vec<String>,
    pub image: String,
    pub reading_time_minutes: usize,
    pub minia: Option<String>,
    pub content: MarkdownContent,
    #[serde(default)]
    pub quest: Option<QuestMeta>,
    #[serde(default)]
    pub links: Vec<ContentLink>,
    #[serde(default)]
    pub lang: ContentLang,
    /// Every language the page exists in; more than one gives each its own URL.
    #[serde(default)]
    pub languages: Vec<ContentLang>,
}

impl PageResponse {
    /// The page in `lang` when it has that version, the original otherwise.
    pub fn localized(entry: &ContentEntry, lang: ContentLang) -> Self {
        let mut page = Self::from(entry);
        if let Some(translation) = entry.translations.iter().find(|t| t.lang == lang) {
            page.lang = translation.lang;
            page.title = translation.title.clone();
            page.description = translation.description.clone();
            page.reading_time_minutes = translation.reading_time_minutes;
            page.content = translation.content.clone();
        }
        page
    }
}

impl From<&ContentEntry> for PageResponse {
    fn from(entry: &ContentEntry) -> Self {
        Self {
            title: entry.title.clone(),
            description: entry.description.clone(),
            handle: entry.handle.clone(),
            source_path: entry.source_path.clone(),
            created_at: entry.dates.created_at.clone(),
            updated_at: entry.dates.updated_at.clone(),
            blog: entry.kind.blog,
            project: entry.kind.project,
            doc: entry.kind.doc,
            tags: entry.tags.clone(),
            techno: entry.techno.clone(),
            image: entry.image.clone(),
            reading_time_minutes: entry.reading_time_minutes,
            minia: entry.minia.clone(),
            content: entry.content.clone(),
            quest: entry.quest.clone(),
            links: entry.links.clone(),
            lang: entry.lang,
            languages: std::iter::once(entry.lang)
                .chain(entry.translations.iter().map(|t| t.lang))
                .collect(),
        }
    }
}

/// Basic API error response.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ApiErrorResponse {
    pub error: String,
}

/// Summary of content database stats exposed by the API.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ContentDatabaseStatusResponse {
    pub generated_at_unix: u64,
    pub total_entries: usize,
    pub blog_entries: usize,
    pub doc_entries: usize,
    pub project_entries: usize,
}

impl From<&ContentDatabase> for ContentDatabaseStatusResponse {
    fn from(database: &ContentDatabase) -> Self {
        let blog_entries = database
            .entries
            .iter()
            .filter(|entry| entry.kind.blog)
            .count();
        let doc_entries = database
            .entries
            .iter()
            .filter(|entry| entry.kind.doc)
            .count();
        let project_entries = database
            .entries
            .iter()
            .filter(|entry| entry.kind.project)
            .count();

        Self {
            generated_at_unix: database.generated_at_unix,
            total_entries: database.entries.len(),
            blog_entries,
            doc_entries,
            project_entries,
        }
    }
}
