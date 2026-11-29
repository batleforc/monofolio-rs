use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::markdown::{MarkdownDocument, MarkdownMeta, parse_markdown_document, slugify};
use model::{ContentLang, Translation};

use super::types::SidebarNode;
use super::{
    BlogTimelineEntry, ContentDatabase, ContentDatabaseError, ContentDates, ContentEntry,
    ContentKind, SidebarItem, TechnologyMindmapEntry, load_dir_meta, write_file_atomically,
};

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

pub(crate) fn handle_from_relative_path(relative_path: &Path, content_root: &Path) -> String {
    let mut segments: Vec<String> = relative_path
        .iter()
        .map(|s| s.to_string_lossy().to_string())
        .collect();

    if let Some(last) = segments.last_mut()
        && let Some(stripped) = last.strip_suffix(".md")
    {
        *last = stripped.to_string();
    }

    let is_index_file = segments.last().map(|s| s.eq_ignore_ascii_case("index")) == Some(true);
    let parent_dir = relative_path.parent().unwrap_or_else(|| Path::new(""));
    let index_is_main_item = load_dir_meta(&content_root.join(parent_dir))
        .map(|meta| meta.index_is_main_item)
        .unwrap_or(true);

    if is_index_file && index_is_main_item {
        segments.pop();
    }

    segments
        .into_iter()
        .map(|segment| slugify(&segment))
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>()
        .join("/")
}

fn infer_kind(relative_path: &Path, meta: &MarkdownMeta) -> ContentKind {
    let first_segment = relative_path
        .iter()
        .next()
        .map(|segment| segment.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    let has_explicit_spec = meta.spec.blog || meta.spec.project || meta.spec.doc;
    if has_explicit_spec {
        return ContentKind {
            blog: meta.spec.blog,
            project: meta.spec.project,
            doc: meta.spec.doc,
        };
    }

    ContentKind {
        blog: first_segment == "blogs",
        project: relative_path
            .to_string_lossy()
            .to_lowercase()
            .contains("/project/"),
        doc: first_segment == "docs",
    }
}

fn collect_markdown_files(
    root: &Path,
    files: &mut Vec<PathBuf>,
) -> Result<(), ContentDatabaseError> {
    let entries = fs::read_dir(root).map_err(|source| ContentDatabaseError::ReadDir {
        path: root.display().to_string(),
        source,
    })?;

    for entry in entries {
        let entry = entry.map_err(|source| ContentDatabaseError::ReadDir {
            path: root.display().to_string(),
            source,
        })?;
        let path = entry.path();
        if path.is_dir() {
            collect_markdown_files(&path, files)?;
            continue;
        }

        if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
            files.push(path);
        }
    }

    Ok(())
}

fn is_technology_doc_handle(handle: &str) -> bool {
    handle == "docs/techno" || handle.starts_with("docs/techno/")
}

fn git_history_dates(content_root: &Path, relative_path: &Path) -> Option<(String, String, u64)> {
    let rel = relative_path.to_string_lossy().replace('\\', "/");

    let output = Command::new("git")
        .arg("-C")
        .arg(content_root)
        .arg("log")
        .arg("--follow")
        .arg("--format=%ct|%aI")
        .arg("--")
        .arg(&rel)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8(output.stdout).ok()?;
    let mut lines = stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut parts = line.splitn(2, '|');
            let unix = parts.next().unwrap_or_default().trim();
            let iso = parts.next().unwrap_or_default().trim();
            (unix.to_string(), iso.to_string())
        })
        .filter(|(_, iso)| !iso.is_empty())
        .collect::<Vec<_>>();

    if lines.is_empty() {
        return None;
    }

    let latest = lines.remove(0);
    let oldest_iso = lines
        .last()
        .map(|(_, iso)| iso.clone())
        .unwrap_or_else(|| latest.1.clone());
    let latest_unix = latest.0.parse::<u64>().ok().unwrap_or(0);

    Some((oldest_iso, latest.1, latest_unix))
}

fn update_sidebar(sidebar_root: &mut SidebarNode, entry: &ContentEntry) {
    let segments: Vec<&str> = entry.handle.split('/').collect();
    if segments.is_empty() {
        return;
    }

    let mut node = sidebar_root;
    for segment in segments {
        node = node.children.entry(segment.to_string()).or_default();
    }

    node.title = Some(entry.title.clone());
    node.handle = Some(entry.handle.clone());
}

fn segment_to_title(segment: &str) -> String {
    segment
        .split('-')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => {
                    let mut out = String::new();
                    out.push(first.to_ascii_uppercase());
                    out.push_str(chars.as_str());
                    out
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn sidebar_to_items(
    node: SidebarNode,
    parent_handle: Option<&str>,
    dir_path: Option<&Path>,
) -> Vec<SidebarItem> {
    let dir_meta = dir_path.and_then(load_dir_meta);
    let order_list: &[String] = dir_meta.as_ref().map(|m| m.order.as_slice()).unwrap_or(&[]);

    let explicit_pos: BTreeMap<&str, usize> = order_list
        .iter()
        .enumerate()
        .map(|(index, key)| (key.as_str(), index))
        .collect();

    let mut items: Vec<SidebarItem> = node
        .children
        .into_iter()
        .map(|(key, child)| {
            let handle = child.handle.clone().unwrap_or_else(|| match parent_handle {
                Some(parent) if !parent.is_empty() => format!("{parent}/{key}"),
                _ => key.clone(),
            });
            let child_dir = dir_path.and_then(|dir| {
                fs::read_dir(dir).ok().and_then(|mut entries| {
                    entries.find_map(|result| {
                        let path = result.ok()?.path();
                        if path.is_dir() && slugify(&path.file_name()?.to_string_lossy()) == key {
                            Some(path)
                        } else {
                            None
                        }
                    })
                })
            });
            // A folder's `meta.json` title wins over its index page title and the folder name.
            let title = child_dir
                .as_deref()
                .and_then(load_dir_meta)
                .and_then(|meta| meta.title)
                .or_else(|| child.title.clone())
                .unwrap_or_else(|| segment_to_title(&key));
            let children = sidebar_to_items(child, Some(&handle), child_dir.as_deref());
            let order = explicit_pos
                .get(key.as_str())
                .and_then(|&pos| u64::try_from(pos).ok())
                .unwrap_or(u64::MAX);
            SidebarItem {
                title,
                handle,
                order,
                children,
            }
        })
        .collect();

    items.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.handle.cmp(&b.handle)));
    items
}

/// Set to `1` (only `task dev` does) to publish drafts, title-prefixed, for local preview.
pub const PREVIEW_DRAFTS_ENV: &str = "CONTENT_PREVIEW_DRAFTS";

pub fn build_content_database(
    content_root: impl AsRef<Path>,
) -> Result<ContentDatabase, ContentDatabaseError> {
    let preview_drafts = std::env::var_os(PREVIEW_DRAFTS_ENV).is_some_and(|value| value == "1");
    build_content_database_with(content_root.as_ref(), preview_drafts)
}

/// `helm.fr.md` is the French version of `helm.md`: its language and the original's path.
fn translation_of(path: &Path) -> Option<(ContentLang, PathBuf)> {
    let (name, code) = path.file_stem()?.to_str()?.rsplit_once('.')?;
    let lang = match code {
        "fr" => ContentLang::Fr,
        "en" => ContentLang::En,
        _ => return None,
    };
    Some((lang, path.with_file_name(format!("{name}.md"))))
}

fn read_document(file_path: &Path) -> Result<MarkdownDocument, ContentDatabaseError> {
    let raw = fs::read_to_string(file_path).map_err(|source| ContentDatabaseError::ReadFile {
        path: file_path.display().to_string(),
        source,
    })?;
    parse_markdown_document(&raw).map_err(|source| ContentDatabaseError::Frontmatter {
        path: file_path.display().to_string(),
        source,
    })
}

pub(crate) fn build_content_database_with(
    content_root: &Path,
    preview_drafts: bool,
) -> Result<ContentDatabase, ContentDatabaseError> {
    let mut markdown_files = Vec::new();
    collect_markdown_files(content_root, &mut markdown_files)?;
    markdown_files.sort();

    let (translation_files, markdown_files): (Vec<_>, Vec<_>) = markdown_files
        .into_iter()
        .partition(|path| translation_of(path).is_some());

    let mut entries = Vec::new();
    let mut technology_map = Vec::new();
    for file_path in markdown_files {
        let doc = read_document(&file_path)?;

        let relative_path = file_path.strip_prefix(content_root).map_err(|_| {
            ContentDatabaseError::InvalidContentPath {
                path: file_path.display().to_string(),
            }
        })?;
        let source_path = relative_path.to_string_lossy().replace('\\', "/");

        let metadata =
            fs::metadata(&file_path).map_err(|source| ContentDatabaseError::ReadFile {
                path: file_path.display().to_string(),
                source,
            })?;
        let file_updated_at_unix = metadata
            .modified()
            .ok()
            .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs())
            .unwrap_or(0);

        let git_dates = git_history_dates(content_root, relative_path);
        let created_at = if !doc.meta.date.trim().is_empty() {
            doc.meta.date.clone()
        } else {
            git_dates
                .as_ref()
                .map(|(oldest, _, _)| oldest.clone())
                .unwrap_or_default()
        };
        let updated_at = git_dates
            .as_ref()
            .map(|(_, latest, _)| latest.clone())
            .unwrap_or_default();
        let updated_at_unix = git_dates
            .as_ref()
            .map(|(_, _, latest_unix)| *latest_unix)
            .filter(|unix| *unix > 0)
            .unwrap_or(file_updated_at_unix);

        let kind = infer_kind(relative_path, &doc.meta);
        let mindmap_meta = doc.meta.mindmap.clone();
        let dates = ContentDates {
            created_at: created_at.clone(),
            updated_at,
            updated_at_unix,
            released_at: if doc.meta.release {
                if !doc.meta.date.trim().is_empty() {
                    doc.meta.date.clone()
                } else {
                    created_at
                }
            } else {
                String::new()
            },
        };

        let handle = handle_from_relative_path(relative_path, content_root);
        let shown_as_draft_preview = doc.meta.draft && preview_drafts;
        let entry = ContentEntry {
            title: if shown_as_draft_preview {
                format!("[Brouillon] {}", doc.meta.title)
            } else {
                doc.meta.title.clone()
            },
            description: doc.meta.description.clone(),
            handle: handle.clone(),
            source_path,
            kind,
            dates,
            draft: doc.meta.draft && !preview_drafts,
            tags: doc.meta.tags.clone(),
            techno: doc.meta.techno.clone(),
            image: doc.meta.image.clone(),
            minia: None,
            reading_time_minutes: doc.reading_time_minutes,
            toc: doc.headings,
            content: doc.content,
            stack: doc.meta.stack.clone(),
            links: doc.meta.links.clone(),
            lang: doc.meta.lang,
            translations: Vec::new(),
            quest: doc.meta.quest.clone().map(|mut quest| {
                // Front matter may spell the parent like a path; store it as a handle.
                quest.parent = quest.parent.map(|parent| {
                    parent
                        .split('/')
                        .map(slugify)
                        .filter(|segment| !segment.is_empty())
                        .collect::<Vec<_>>()
                        .join("/")
                });
                quest
            }),
        };

        if entry.kind.doc
            && is_technology_doc_handle(&handle)
            && mindmap_meta.include
            && entry.is_visible()
            && let Some(maturity) = mindmap_meta.maturity
        {
            technology_map.push(TechnologyMindmapEntry {
                title: entry.title.clone(),
                description: entry.description.clone(),
                handle: entry.handle.clone(),
                source_path: entry.source_path.clone(),
                tags: entry.tags.clone(),
                techno: entry.techno.clone(),
                image: entry.image.clone(),
                maturity,
            });
        }

        entries.push(entry);
    }

    for file_path in translation_files {
        let Some((lang, original)) = translation_of(&file_path) else {
            continue;
        };
        let error = |reason| ContentDatabaseError::Translation {
            path: file_path.display().to_string(),
            reason,
        };
        let handle = handle_from_relative_path(
            original.strip_prefix(content_root).unwrap_or(&original),
            content_root,
        );
        let entry = entries
            .iter_mut()
            .find(|entry| entry.handle == handle)
            .ok_or_else(|| error("no original file next to it"))?;
        if entry.lang == lang {
            return Err(error(
                "same language as the original (set `lang` in the original's front matter)",
            ));
        }
        let doc = read_document(&file_path)?;
        entry.translations.push(Translation {
            lang,
            title: doc.meta.title,
            description: doc.meta.description,
            reading_time_minutes: doc.reading_time_minutes,
            content: doc.content,
        });
    }

    entries.sort_by(|left, right| left.handle.cmp(&right.handle));
    reject_duplicate_handles(&entries)?;
    technology_map.sort_by(|left, right| left.handle.cmp(&right.handle));

    let mut sidebar_root = SidebarNode::default();
    for entry in entries.iter().filter(|entry| entry.kind.doc) {
        update_sidebar(&mut sidebar_root, entry);
    }
    let sidebar = sidebar_to_items(sidebar_root, None, Some(content_root));

    let mut blog_timeline: Vec<BlogTimelineEntry> = entries
        .iter()
        .filter(|entry| entry.kind.blog && entry.is_visible())
        .map(|entry| BlogTimelineEntry {
            title: entry.title.clone(),
            description: entry.description.clone(),
            handle: entry.handle.clone(),
            date: entry.dates.created_at.clone(),
            tags: entry.tags.clone(),
            image: entry.image.clone(),
            minia: entry.minia.clone(),
            reading_time_minutes: entry.reading_time_minutes,
            draft: entry.draft,
        })
        .collect();

    blog_timeline.sort_by(|a, b| b.date.cmp(&a.date));

    Ok(ContentDatabase {
        generated_at_unix: now_unix(),
        entries,
        sidebar,
        blog_timeline,
        technology_map,
    })
}

/// Two files slugifying to the same handle would silently shadow each other.
fn reject_duplicate_handles(sorted_entries: &[ContentEntry]) -> Result<(), ContentDatabaseError> {
    for pair in sorted_entries.windows(2) {
        if let [first, second] = pair
            && first.handle == second.handle
        {
            return Err(ContentDatabaseError::DuplicateHandle {
                handle: first.handle.clone(),
                first: first.source_path.clone(),
                second: second.source_path.clone(),
            });
        }
    }
    Ok(())
}

pub fn write_content_database_json(
    database: &ContentDatabase,
    output_path: impl AsRef<Path>,
) -> Result<(), ContentDatabaseError> {
    let output_path = output_path.as_ref();
    let payload = serde_json::to_vec_pretty(database)?;
    write_file_atomically(output_path, payload)
}
