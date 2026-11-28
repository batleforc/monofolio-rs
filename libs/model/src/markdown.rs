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
