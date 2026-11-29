//! Author-facing checks the build does not fail on: broken links, unknown
//! front-matter keys, tag spellings, SEO description.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;

use super::build::build_content_database_with;
use super::{ContentDatabaseError, ContentEntry, media_reference_to_relative_path};
use crate::markdown::slugify;
use model::MarkdownNode;

/// Keys of `MarkdownMeta`; a test keeps them in sync.
const KNOWN_FRONTMATTER_KEYS: &[&str] = &[
    "title",
    "description",
    "tags",
    "draft",
    "date",
    "spec",
    "links",
    "techno",
    "image",
    "mindmap",
    "stack",
    "quest",
    "release",
    "lang",
];

/// Search engines cut descriptions around this length.
const MAX_DESCRIPTION_CHARS: usize = 160;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Something readers would see broken.
    Error,
    /// Worth a look, never blocks.
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LintIssue {
    pub severity: Severity,
    pub path: String,
    pub message: String,
}

/// Check every markdown file under `content_root`. Invalid front-matter is an `Err`, as in the build.
pub fn lint_content(
    content_root: impl AsRef<Path>,
) -> Result<Vec<LintIssue>, ContentDatabaseError> {
    let content_root = content_root.as_ref();
    // Never preview drafts here: a link to a draft must show up as one.
    let database = build_content_database_with(content_root, false)?;
    let by_handle: HashMap<&str, &ContentEntry> = database
        .entries
        .iter()
        .map(|entry| (entry.handle.as_str(), entry))
        .collect();
    let techno_titles: BTreeSet<String> = database
        .entries
        .iter()
        .filter(|entry| entry.handle.starts_with("docs/techno/"))
        .map(|entry| entry.title.to_lowercase())
        .collect();

    let mut issues = Vec::new();
    let mut tag_spellings: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    for entry in &database.entries {
        let path = format!("{}/{}", content_root.display(), entry.source_path);
        let mut push = |severity, message: String| {
            issues.push(LintIssue {
                severity,
                path: path.clone(),
                message,
            });
        };

        for key in unknown_frontmatter_keys(&content_root.join(&entry.source_path))? {
            push(
                Severity::Error,
                format!("champ de front matter inconnu `{key}` (ignoré par le build)"),
            );
        }

        if entry.kind.blog {
            let length = entry.description.trim().chars().count();
            if length == 0 {
                push(Severity::Warning, "`description` vide".to_string());
            } else if length > MAX_DESCRIPTION_CHARS {
                push(
                    Severity::Warning,
                    format!(
                        "`description` de {length} caractères (> {MAX_DESCRIPTION_CHARS}, coupée par les moteurs de recherche)"
                    ),
                );
            }
        }

        // Docs use `techno` for categories (Yaml, CI/CD); only posts must point at real pages.
        for techno in entry.techno.iter().filter(|_| entry.kind.blog) {
            if !techno_titles.contains(&techno.to_lowercase()) {
                push(
                    Severity::Warning,
                    format!("techno `{techno}` sans page dans docs/Techno"),
                );
            }
        }

        for tag in &entry.tags {
            tag_spellings.entry(slugify(tag)).or_default().insert(tag);
        }

        let mut urls = Vec::new();
        collect_urls(&entry.content.nodes, &mut urls);
        if !entry.image.is_empty() {
            urls.push(entry.image.as_str());
        }
        for url in urls {
            if let Some(message) = check_url(url, entry, content_root, &by_handle) {
                push(Severity::Error, message);
            }
        }
    }

    for (slug, spellings) in tag_spellings {
        if spellings.len() > 1 {
            let list = spellings.into_iter().collect::<Vec<_>>().join("`, `");
            issues.push(LintIssue {
                severity: Severity::Warning,
                path: "tags".to_string(),
                message: format!("le tag `{slug}` est écrit de plusieurs façons : `{list}`"),
            });
        }
    }

    issues.sort();
    Ok(issues)
}

fn unknown_frontmatter_keys(file: &Path) -> Result<Vec<String>, ContentDatabaseError> {
    let raw = fs::read_to_string(file).map_err(|source| ContentDatabaseError::ReadFile {
        path: file.display().to_string(),
        source,
    })?;
    let matter = gray_matter::Matter::<gray_matter::engine::YAML>::new();
    // The build already parsed this file, so a failure here cannot hide an error.
    let keys = matter
        .parse::<BTreeMap<String, serde_json::Value>>(&raw)
        .ok()
        .and_then(|parsed| parsed.data)
        .map(|data| data.into_keys().collect::<Vec<_>>())
        .unwrap_or_default();
    Ok(keys
        .into_iter()
        .filter(|key| !KNOWN_FRONTMATTER_KEYS.contains(&key.as_str()))
        .collect())
}

fn collect_urls<'a>(nodes: &'a [MarkdownNode], urls: &mut Vec<&'a str>) {
    for node in nodes {
        if (node.kind == "link" || node.kind == "image")
            && let Some(url) = node.attrs.get("url")
        {
            urls.push(url);
        }
        collect_urls(&node.children, urls);
    }
}

fn check_url(
    url: &str,
    entry: &ContentEntry,
    content_root: &Path,
    by_handle: &HashMap<&str, &ContentEntry>,
) -> Option<String> {
    if let Some(relative) = media_reference_to_relative_path(url) {
        return (!content_root.join("media").join(&relative).is_file())
            .then(|| format!("média introuvable : contents/media/{relative}"));
    }
    if !(url.starts_with("/blogs/") || url.starts_with("/docs/")) {
        return None;
    }
    let handle = url
        .trim_start_matches('/')
        .split(['#', '?'])
        .next()
        .unwrap_or_default()
        .trim_end_matches('/');
    match by_handle.get(handle) {
        None => Some(format!("lien interne cassé : {url}")),
        Some(target) if !target.is_visible() && entry.is_visible() => Some(format!(
            "lien vers une page non publiée (brouillon ou sans date) : {url}"
        )),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MarkdownMeta;

    #[test]
    fn known_keys_match_markdown_meta() {
        let value = serde_json::to_value(MarkdownMeta::default()).expect("serialize");
        let mut fields: Vec<_> = value.as_object().expect("object").keys().cloned().collect();
        let mut known: Vec<_> = KNOWN_FRONTMATTER_KEYS
            .iter()
            .map(ToString::to_string)
            .collect();
        fields.sort();
        known.sort();
        assert_eq!(fields, known);
    }

    #[test]
    fn reports_author_mistakes() {
        let root = std::env::temp_dir().join(format!("content-lint-{}", std::process::id()));
        drop(fs::remove_dir_all(&root));
        fs::create_dir_all(root.join("blogs")).expect("dir");
        fs::create_dir_all(root.join("docs/Techno")).expect("dir");
        fs::create_dir_all(root.join("media")).expect("dir");
        fs::write(root.join("media/ok.png"), b"x").expect("write");
        fs::write(
            root.join("docs/Techno/rust.md"),
            "---\ntitle: Rust\ndate: 2026-01-01\n---\nRust.",
        )
        .expect("write");
        fs::write(
            root.join("blogs/draft.md"),
            "---\ntitle: Draft\ndate: 2026-01-01\ndraft: true\ndescription: d\n---\nWip.",
        )
        .expect("write");
        fs::write(
            root.join("blogs/post.md"),
            "---\ntitle: Post\ndate: 2026-01-01\ndescripton: typo\ntags: [ArgoCD, argocd]\ntechno: [Rust, Cobol]\n---\n\
             ![ok](media#ok.png) ![ko](media#missing.png) [doc](doc#techno/rust) \
             [gone](blog#nope) [wip](blog#draft) [web](https://example.com)",
        )
        .expect("write");

        let issues = lint_content(&root).expect("lint");
        let messages: Vec<_> = issues.iter().map(|issue| issue.message.as_str()).collect();
        drop(fs::remove_dir_all(&root));

        let has = |needle: &str| messages.iter().any(|message| message.contains(needle));
        assert!(has("`descripton`"), "{messages:?}");
        assert!(has("`description` vide"), "{messages:?}");
        assert!(has("media/missing.png"), "{messages:?}");
        assert!(has("cassé : /blogs/nope"), "{messages:?}");
        assert!(
            has("non publiée (brouillon ou sans date) : /blogs/draft"),
            "{messages:?}"
        );
        assert!(has("`Cobol`"), "{messages:?}");
        assert!(has("`ArgoCD`, `argocd`"), "{messages:?}");
        assert!(!has("Rust`"), "{messages:?}");
        assert!(!has("ok.png"), "{messages:?}");
        assert_eq!(messages.len(), 7, "{messages:?}");
    }
}
