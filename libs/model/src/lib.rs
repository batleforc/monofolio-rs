//! Data shared by the content build, the API and the front (server and WASM):
//! serde types only, so the WASM build stays free of the build pipeline's dependencies.

pub mod api;
pub mod database;
pub mod home;
pub mod markdown;

pub use database::{
    BlogTimelineEntry, ContentDatabase, ContentDates, ContentEntry, ContentKind, ContentLink,
    SidebarItem, TechnologyMindmapEntry, Translation,
};
pub use home::{HistoryEntry, HomeConfig, SocialLink};
pub use markdown::{
    ContentLang, MarkdownContent, MarkdownHeading, MarkdownNode, QuestKind, QuestMeta,
    QuestObjective, QuestStatus, QuestTimelineEntry, StackLayer, StackMeta, TechnologyMaturity,
};

/// Public origin of the site, used for absolute URLs (canonical, sitemap, RSS).
pub const SITE_URL: &str = "https://maxleriche.net";

pub fn escape_xml(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());

    for ch in value.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            // Not allowed anywhere in XML 1.0, even escaped.
            '\u{FFFE}' | '\u{FFFF}' => {}
            c if c < '\u{20}' && !matches!(c, '\t' | '\n' | '\r') => {}
            _ => escaped.push(ch),
        }
    }

    escaped
}
