use std::fs;
use std::path::{Component, Path, PathBuf};

mod assets;
mod build;
mod bundle;
mod lint;
mod miniature;
mod rss;
#[cfg(test)]
mod tests;
mod types;

#[cfg(test)]
pub(crate) use assets::process_mermaid_codeblocks_for_bundle_with;
pub use assets::{
    process_home_yaml_media_for_bundle, process_markdown_media_for_bundle,
    process_mermaid_codeblocks_for_bundle,
};
#[cfg(test)]
pub(crate) use build::handle_from_relative_path;
pub use build::{PREVIEW_DRAFTS_ENV, build_content_database, write_content_database_json};
pub use bundle::{
    build_content_database_and_bundle, finalize_content_output_bundle,
    prepare_content_output_bundle,
};
pub use lint::{LintIssue, Severity, lint_content};
pub use rss::escape_xml;
pub use types::{
    BlogTimelineEntry, ContentDatabase, ContentDatabaseError, ContentDates, ContentEntry,
    ContentKind, ContentOutputBundle, DirMeta, SidebarItem, TechnologyMindmapEntry,
};

pub(super) fn copy_file_to_bundle(from: &Path, to: &Path) -> Result<(), ContentDatabaseError> {
    fs::copy(from, to).map_err(|source| ContentDatabaseError::CopyFile {
        from: from.display().to_string(),
        to: to.display().to_string(),
        source,
    })?;
    Ok(())
}

/// Write through a sibling temp file and rename, so readers never see a half-written file.
pub(super) fn write_file_atomically(
    path: &Path,
    contents: impl AsRef<[u8]>,
) -> Result<(), ContentDatabaseError> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, contents).map_err(|source| ContentDatabaseError::WriteFile {
        path: tmp.display().to_string(),
        source,
    })?;
    fs::rename(&tmp, path).map_err(|source| ContentDatabaseError::WriteFile {
        path: path.display().to_string(),
        source,
    })
}

/// `Some` only for a non-empty path made of plain names (no `..`, root or prefix).
pub(super) fn safe_relative_path(path: &str) -> Option<String> {
    let is_safe = !path.is_empty()
        && Path::new(path)
            .components()
            .all(|component| matches!(component, Component::Normal(_)));
    is_safe.then(|| path.to_string())
}

pub(super) fn media_reference_to_relative_path(url: &str) -> Option<String> {
    ["media#", "/media/", "media/", "/public/media/"]
        .iter()
        .find_map(|prefix| url.strip_prefix(prefix))
        .and_then(safe_relative_path)
}

pub(super) fn public_media_url(relative_path: &str) -> String {
    format!("/public/media/{relative_path}")
}

pub(super) fn public_mermaid_url(relative_path: &str) -> String {
    format!("/public/mermaid/{relative_path}")
}

pub(super) fn public_minia_url(relative_path: &str) -> String {
    format!("/public/minia/{relative_path}")
}

pub(super) fn load_dir_meta(dir: &Path) -> Option<DirMeta> {
    let path = dir.join("meta.json");
    let content = fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}
