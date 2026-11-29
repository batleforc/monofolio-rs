//! Markdown rendered as a JSON AST, stored in the database and rendered by the front.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Fixed maturity levels used by technology pages shown on the mindmap page.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TechnologyMaturity {
    Beginner,
    Intermediate,
    Advanced,
    Expert,
}

/// Layer of the self-hosted stack a doc page belongs to, top (languages) to bottom.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum StackLayer {
    Languages,
    Cicd,
    Gitops,
    Applications,
    Kubernetes,
    Data,
    Foundation,
}

impl StackLayer {
    pub const ALL: [StackLayer; 7] = [
        StackLayer::Languages,
        StackLayer::Cicd,
        StackLayer::Gitops,
        StackLayer::Applications,
        StackLayer::Kubernetes,
        StackLayer::Data,
        StackLayer::Foundation,
    ];
}

/// `stack:` front matter: where a doc page plugs into the stack.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StackMeta {
    pub layer: StackLayer,
    /// Slugs of other doc pages (last segment of their handle, e.g. `argocd`).
    #[serde(default)]
    pub depends_on: Vec<String>,
}

/// Language a page is written in (front matter `lang`): the `lang` attribute of its title and body.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "lowercase")]
pub enum ContentLang {
    #[default]
    Fr,
    En,
}

impl ContentLang {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fr => "fr",
            Self::En => "en",
        }
    }
}

/// Role of an entry in the projects quest journal.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum QuestKind {
    /// Main quest (e.g. Weebo SI).
    Main,
    /// Secondary quest: a "chantier" under a main quest, or an independent project.
    Side,
    /// Tool built during a quest ("outil forgé").
    Product,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum QuestStatus {
    Active,
    Done,
    Planned,
    Abandoned,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct QuestObjective {
    pub label: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct QuestTimelineEntry {
    #[serde(default)]
    pub date: String,
    pub label: String,
    #[serde(default)]
    pub text: String,
    /// Highlights the step this page is about.
    #[serde(default)]
    pub current: bool,
}

/// `quest:` front matter: where a project sits in the quest journal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct QuestMeta {
    /// `None`: an article belonging to its `parent`.
    #[serde(default)]
    pub kind: Option<QuestKind>,
    /// Handle of the parent quest, normalized at build time (e.g. `docs/project/weebogitops`).
    #[serde(default)]
    pub parent: Option<String>,
    /// `None`: derived from the children (see the projects page).
    #[serde(default)]
    pub status: Option<QuestStatus>,
    /// External URL or internal path shown instead of this entry's own page.
    #[serde(default)]
    pub redirect: Option<String>,
    /// Official documentation URL, offered next to the quest's own page.
    #[serde(default)]
    pub docs: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub objectives: Vec<QuestObjective>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub timeline: Vec<QuestTimelineEntry>,
}

/// A heading found while parsing markdown.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MarkdownHeading {
    pub level: u8,
    pub id: String,
    pub title: String,
}

/// JSON payload persisted in the content database and rendered by the front.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct MarkdownContent {
    pub format: String,
    pub nodes: Vec<MarkdownNode>,
}

/// A renderable JSON AST node for markdown content.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct MarkdownNode {
    pub kind: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attrs: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "openapi", schema(no_recursion))]
    pub children: Vec<MarkdownNode>,
}
