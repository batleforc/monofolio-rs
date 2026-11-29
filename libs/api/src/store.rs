//! The content the server answers from: what `content-build` wrote, loaded at startup
//! and swapped whole when it is reloaded (in dev, after `content-watch` rebuilds it).

use std::{
    path::{Path, PathBuf},
    sync::{Arc, RwLock},
};

use actix_web::web::Bytes;
use model::{ContentDatabase, HomeConfig};

/// One consistent snapshot of the built content.
#[derive(Debug)]
pub struct Content {
    pub db: ContentDatabase,
    pub home: HomeConfig,
    /// Pre-built RSS 2.0 feed; `Bytes` so each response shares it without copying.
    pub rss: Bytes,
}

#[derive(Debug, thiserror::Error)]
pub enum ContentLoadError {
    #[error("failed to read {path}: {source}")]
    Read {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse {path}: {message}")]
    Parse { path: String, message: String },
}

impl Content {
    /// Read `db.json`, `home.yaml` and `rss.xml` from a `content-build` output directory.
    pub fn load(dir: &Path) -> Result<Self, ContentLoadError> {
        let read = |name: &str| {
            let path = dir.join(name);
            std::fs::read(&path).map_err(|source| ContentLoadError::Read {
                path: path.display().to_string(),
                source,
            })
        };
        let parse_error = |name: &str, message: String| ContentLoadError::Parse {
            path: dir.join(name).display().to_string(),
            message,
        };
        let db = serde_json::from_slice(&read("db.json")?)
            .map_err(|e| parse_error("db.json", e.to_string()))?;
        let home = yaml_serde::from_slice(&read("home.yaml")?)
            .map_err(|e| parse_error("home.yaml", e.to_string()))?;
        let rss = read("rss.xml")?.into();
        Ok(Self { db, home, rss })
    }
}

/// Shared, reloadable handle on the current [`Content`].
#[derive(Debug)]
pub struct ContentStore {
    dir: PathBuf,
    current: RwLock<Arc<Content>>,
}

impl ContentStore {
    pub fn load(dir: impl Into<PathBuf>) -> Result<Self, ContentLoadError> {
        let dir = dir.into();
        let content = Content::load(&dir)?;
        Ok(Self {
            dir,
            current: RwLock::new(Arc::new(content)),
        })
    }

    /// Wrap already-loaded content (tests).
    #[cfg(test)]
    pub fn from_content(content: Content) -> Self {
        Self {
            dir: PathBuf::new(),
            current: RwLock::new(Arc::new(content)),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The current snapshot; a reload never changes a snapshot already handed out.
    pub fn current(&self) -> Arc<Content> {
        // A poisoned lock only means a writer panicked between two whole-Arc swaps,
        // so the value inside is still a complete snapshot.
        self.current
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Load the directory again and swap it in; on error the current content stays.
    pub fn reload(&self) -> Result<(), ContentLoadError> {
        let content = Arc::new(Content::load(&self.dir)?);
        *self
            .current
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = content;
        Ok(())
    }
}

#[cfg(test)]
pub(crate) fn empty_database() -> ContentDatabase {
    ContentDatabase {
        generated_at_unix: 1,
        entries: vec![],
        sidebar: vec![],
        blog_timeline: vec![],
        technology_map: vec![],
    }
}

/// Handler test data: one visible doc entry.
#[cfg(test)]
pub(crate) fn sample_entry() -> model::ContentEntry {
    model::ContentEntry {
        stack: None,
        quest: None,
        links: vec![],
        lang: Default::default(),
        translations: vec![],
        title: "Doc page".to_string(),
        description: "A page".to_string(),
        handle: "docs/guide/getting-started".to_string(),
        source_path: "docs/guide/getting-started.md".to_string(),
        minia: None,
        kind: model::ContentKind {
            blog: false,
            project: false,
            doc: true,
        },
        dates: model::ContentDates {
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at_unix: 0,
            released_at: "2024-01-01".to_string(),
        },
        draft: false,
        tags: vec![],
        techno: vec![],
        image: String::new(),
        reading_time_minutes: 1,
        toc: vec![],
        content: model::MarkdownContent {
            format: "markdown_ast".to_string(),
            nodes: vec![],
        },
    }
}

#[cfg(test)]
fn sample_home() -> HomeConfig {
    yaml_serde::from_str("name: Max\npresentation: p\nshortDescription: s\n").expect("home yaml")
}

/// Handler test data: `db` with a minimal home page and feed.
#[cfg(test)]
pub(crate) fn test_store(db: ContentDatabase) -> actix_web::web::Data<ContentStore> {
    actix_web::web::Data::new(ContentStore::from_content(Content {
        db,
        home: sample_home(),
        rss: Bytes::from_static(b"<?xml version=\"1.0\"?><rss version=\"2.0\"/>"),
    }))
}

/// Handler test data: `home` with an empty database.
#[cfg(test)]
pub(crate) fn test_store_with_home(home: HomeConfig) -> actix_web::web::Data<ContentStore> {
    actix_web::web::Data::new(ContentStore::from_content(Content {
        db: empty_database(),
        home,
        rss: Bytes::new(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_build(dir: &Path, title: &str) {
        std::fs::create_dir_all(dir).expect("dir");
        let db = empty_database();
        std::fs::write(dir.join("db.json"), serde_json::to_vec(&db).expect("json")).expect("db");
        std::fs::write(
            dir.join("home.yaml"),
            format!("name: {title}\npresentation: p\nshortDescription: s\n"),
        )
        .expect("home");
        std::fs::write(dir.join("rss.xml"), "<rss/>").expect("rss");
    }

    #[test]
    fn reload_swaps_content_and_keeps_old_on_error() {
        let dir = std::env::temp_dir().join(format!("monofolio-store-{}", std::process::id()));
        write_build(&dir, "first");
        let store = ContentStore::load(&dir).expect("load");
        let before = store.current();
        assert_eq!(before.home.name, "first");

        write_build(&dir, "second");
        store.reload().expect("reload");
        assert_eq!(store.current().home.name, "second");
        assert_eq!(
            before.home.name, "first",
            "handed-out snapshots never change"
        );

        std::fs::write(dir.join("db.json"), "not json").expect("corrupt");
        assert!(store.reload().is_err());
        assert_eq!(store.current().home.name, "second");

        std::fs::remove_dir_all(&dir).expect("cleanup temporary store dir");
    }
}
