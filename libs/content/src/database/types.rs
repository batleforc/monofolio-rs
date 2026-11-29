use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::markdown::FrontmatterError;
pub use model::{
    BlogTimelineEntry, ContentDatabase, ContentDates, ContentEntry, ContentKind, SidebarItem,
    TechnologyMindmapEntry,
};

fn default_index_is_main_item() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DirMeta {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub order: Vec<String>,
    #[serde(default = "default_index_is_main_item")]
    pub index_is_main_item: bool,
}

#[derive(Debug, Error)]
pub enum ContentDatabaseError {
    #[error("failed to read file {path}: {source}")]
    ReadFile {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to read directory {path}: {source}")]
    ReadDir {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("translation {path}: {reason}")]
    Translation { path: String, reason: &'static str },
    #[error("path {path} is outside content root")]
    InvalidContentPath { path: String },
    #[error("failed to serialize content database: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error("failed to write file {path}: {source}")]
    WriteFile {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to create directory {path}: {source}")]
    CreateDir {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to copy file from {from} to {to}: {source}")]
    CopyFile {
        from: String,
        to: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to decode image {path}: {message}")]
    DecodeImage { path: String, message: String },
    #[error("failed to encode image to {path}: {message}")]
    EncodeImage { path: String, message: String },
    #[error("failed to render mermaid diagram to {path}: {message}")]
    MermaidRender { path: String, message: String },
    #[error("failed to render miniature to {path}: {message}")]
    MiniatureRender { path: String, message: String },
    #[error("failed to parse yaml file {path}: {message}")]
    ParseYaml { path: String, message: String },
    #[error("invalid front-matter in {path}: {source}")]
    Frontmatter {
        path: String,
        #[source]
        source: FrontmatterError,
    },
    #[error("duplicate handle {handle}: {first} and {second}")]
    DuplicateHandle {
        handle: String,
        first: String,
        second: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentOutputBundle {
    pub root_dir: PathBuf,
    pub db_path: PathBuf,
    pub config_path: PathBuf,
    pub home_path: PathBuf,
    pub public_dir: PathBuf,
}

#[derive(Debug, Default)]
pub(super) struct SidebarNode {
    pub title: Option<String>,
    pub handle: Option<String>,
    pub children: std::collections::BTreeMap<String, SidebarNode>,
}
