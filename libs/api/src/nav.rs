use std::collections::{BTreeMap, HashMap, HashSet};

use crate::store::ContentStore;
use actix_web::{HttpResponse, Responder, get, web::Data};
pub use model::api::{
    BlogSidebarEntry, DocSidebarItem, DocSidebarItemKind, DocStackNode, ProjectSummary,
    SearchEntry, TechnologyMindmapNode,
};
use model::{ContentDatabase, SidebarItem, TechnologyMaturity, TechnologyMindmapEntry};
use tracing::{info, instrument, warn};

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

#[derive(Debug, Default)]
struct TechnologyMindmapTreeNode {
    title: String,
    handle: String,
    href: Option<String>,
    description: String,
    tags: Vec<String>,
    techno: Vec<String>,
    image: String,
    maturity: Option<String>,
    children: BTreeMap<String, TechnologyMindmapTreeNode>,
}

impl TechnologyMindmapTreeNode {
    fn into_public_node(self) -> TechnologyMindmapNode {
        TechnologyMindmapNode {
            title: self.title,
            handle: self.handle,
            href: self.href,
            description: self.description,
            tags: self.tags,
            techno: self.techno,
            image: self.image,
            maturity: self.maturity,
            children: self
                .children
                .into_values()
                .map(TechnologyMindmapTreeNode::into_public_node)
                .collect(),
        }
    }
}

fn doc_sidebar_item_from(
    item: &SidebarItem,
    known_handles: &HashSet<String>,
) -> Option<DocSidebarItem> {
    let kind = if item.children.is_empty() {
        DocSidebarItemKind::Markdown
    } else if known_handles.contains(&item.handle) {
        DocSidebarItemKind::FolderWithIndex
    } else {
        DocSidebarItemKind::Folder
    };

    let children: Vec<DocSidebarItem> = item
        .children
        .iter()
        .filter_map(|child| doc_sidebar_item_from(child, known_handles))
        .collect();

    if known_handles.contains(&item.handle) || !children.is_empty() {
        Some(DocSidebarItem {
            title: item.title.clone(),
            handle: item.handle.clone(),
            order: item.order,
            kind,
            children,
        })
    } else {
        None
    }
}

pub fn build_doc_sidebar(database: &ContentDatabase) -> Vec<DocSidebarItem> {
    let known_handles: HashSet<String> = database
        .entries
        .iter()
        .filter(|e| e.kind.doc && e.is_visible())
        .map(|e| e.handle.clone())
        .collect();
    database
        .sidebar
        .iter()
        .filter_map(|item| doc_sidebar_item_from(item, &known_handles))
        .collect()
}

/// Every visible doc page with its stack layer and relations. `depends_on` slugs are the last
/// handle segment of another doc page; unknown slugs are dropped with a warning.
pub fn build_doc_stack(database: &ContentDatabase) -> Vec<DocStackNode> {
    let docs: Vec<_> = database
        .entries
        .iter()
        .filter(|e| e.kind.doc && e.is_visible())
        .collect();
    let handle_by_slug: HashMap<&str, &str> = docs
        .iter()
        .filter_map(|e| Some((e.handle.rsplit('/').next()?, e.handle.as_str())))
        .collect();
    let mut nodes: Vec<DocStackNode> = docs
        .iter()
        .map(|e| {
            let stack = e.stack.as_ref();
            let depends_on = stack
                .map(|s| &s.depends_on[..])
                .unwrap_or_default()
                .iter()
                .filter_map(|slug| {
                    let found = handle_by_slug.get(slug.to_lowercase().as_str());
                    if found.is_none() {
                        warn!(page = %e.handle, %slug, "unknown stack.depends_on slug");
                    }
                    found.map(|h| (*h).to_string())
                })
                .collect();
            DocStackNode {
                title: e.title.clone(),
                handle: e.handle.clone(),
                description: e.description.clone(),
                layer: stack.map(|s| s.layer),
                depends_on,
                used_by: Vec::new(),
                updated_at: e.dates.updated_at.clone(),
            }
        })
        .collect();
    let mut used_by: HashMap<String, Vec<String>> = HashMap::new();
    for node in &nodes {
        for dep in &node.depends_on {
            used_by
                .entry(dep.clone())
                .or_default()
                .push(node.handle.clone());
        }
    }
    for node in &mut nodes {
        node.used_by = used_by.remove(&node.handle).unwrap_or_default();
    }
    nodes
}

pub fn build_technology_mindmap(database: &ContentDatabase) -> Vec<TechnologyMindmapNode> {
    let title_by_handle: HashMap<String, String> = database
        .entries
        .iter()
        .filter(|entry| entry.kind.doc && entry.handle.starts_with("docs/techno"))
        .map(|entry| (entry.handle.clone(), entry.title.clone()))
        .collect();

    let mut root = BTreeMap::<String, TechnologyMindmapTreeNode>::new();

    for item in &database.technology_map {
        let segments: Vec<&str> = item.handle.split('/').skip(2).collect();
        if segments.is_empty() {
            continue;
        }

        let mut current = &mut root;
        let mut handle_parts = vec!["docs".to_string(), "techno".to_string()];

        for (index, segment) in segments.iter().enumerate() {
            handle_parts.push((*segment).to_string());
            let handle = handle_parts.join("/");
            let is_leaf = index.saturating_add(1) == segments.len();

            let node = current.entry(handle.clone()).or_insert_with(|| {
                let title = title_by_handle
                    .get(&handle)
                    .cloned()
                    .unwrap_or_else(|| segment_to_title(segment));
                let href = title_by_handle
                    .contains_key(&handle)
                    .then(|| format!("/{}", handle.trim_start_matches('/')));
                TechnologyMindmapTreeNode {
                    title,
                    handle,
                    href,
                    ..TechnologyMindmapTreeNode::default()
                }
            });

            if is_leaf {
                apply_technology_item(node, item);
            }

            current = &mut node.children;
        }
    }

    root.into_values()
        .map(TechnologyMindmapTreeNode::into_public_node)
        .collect()
}

fn apply_technology_item(node: &mut TechnologyMindmapTreeNode, item: &TechnologyMindmapEntry) {
    node.title = item.title.clone();
    node.handle = item.handle.clone();
    node.href = Some(format!("/{}", item.handle.trim_start_matches('/')));
    node.description = item.description.clone();
    node.tags = item.tags.clone();
    node.techno = item.techno.clone();
    node.image = item.image.clone();
    node.maturity = Some(
        match item.maturity {
            TechnologyMaturity::Beginner => "beginner",
            TechnologyMaturity::Intermediate => "intermediate",
            TechnologyMaturity::Advanced => "advanced",
            TechnologyMaturity::Expert => "expert",
        }
        .to_string(),
    );
}

// ── Endpoints ────────────────────────────────────────────────────────────────

/// Return the blog sidebar (chronological list of blog posts).
#[utoipa::path(
    tag = "nav",
    responses(
        (status = 200, description = "Blog sidebar entries.", body = Vec<BlogSidebarEntry>),
        (status = 500, description = "Internal server error.")
    )
)]
#[get("/nav/blog")]
#[instrument(name = "get_blog_nav", skip(store))]
pub async fn get_blog_nav(store: Data<ContentStore>) -> impl Responder {
    info!("Serving blog nav");
    HttpResponse::Ok().json(build_blog_nav(&store.current().db))
}

/// Blog entries as served by `/nav/blog` (also used for server-side rendering).
pub fn build_blog_nav(database: &ContentDatabase) -> Vec<BlogSidebarEntry> {
    database
        .blog_timeline
        .iter()
        .map(BlogSidebarEntry::from)
        .collect()
}

/// Return the doc sidebar (documentation tree with item type hints).
#[utoipa::path(
    tag = "nav",
    responses(
        (status = 200, description = "Doc sidebar tree.", body = Vec<DocSidebarItem>),
        (status = 500, description = "Internal server error.")
    )
)]
#[get("/nav/doc")]
#[instrument(name = "get_doc_nav", skip(store))]
pub async fn get_doc_nav(store: Data<ContentStore>) -> impl Responder {
    info!("Serving doc nav");
    HttpResponse::Ok().json(build_doc_sidebar(&store.current().db))
}

/// Return every doc page with its stack layer and relations (the docs stack map).
#[utoipa::path(
    tag = "nav",
    responses(
        (status = 200, description = "Doc pages on the stack map.", body = Vec<DocStackNode>),
        (status = 500, description = "Internal server error.")
    )
)]
#[get("/nav/doc-stack")]
#[instrument(name = "get_doc_stack", skip(store))]
pub async fn get_doc_stack(store: Data<ContentStore>) -> impl Responder {
    info!("Serving doc stack");
    HttpResponse::Ok().json(build_doc_stack(&store.current().db))
}

/// Return the project list.
#[utoipa::path(
    tag = "nav",
    responses(
        (status = 200, description = "Project summaries.", body = Vec<ProjectSummary>),
        (status = 500, description = "Internal server error.")
    )
)]
#[get("/nav/projects")]
#[instrument(name = "get_projects_nav", skip(store))]
pub async fn get_projects_nav(store: Data<ContentStore>) -> impl Responder {
    info!("Serving projects nav");
    HttpResponse::Ok().json(build_projects_nav(&store.current().db))
}

/// Visible projects as served by `/nav/projects` (also used for server-side rendering).
pub fn build_projects_nav(database: &ContentDatabase) -> Vec<ProjectSummary> {
    database
        .entries
        .iter()
        .filter(|e| e.kind.project && e.is_visible())
        .map(ProjectSummary::from)
        .collect()
}

/// Return the technology tree used by the technology mindmap page.
#[utoipa::path(
    tag = "nav",
    responses(
        (status = 200, description = "Technology mindmap tree.", body = Vec<TechnologyMindmapNode>),
        (status = 500, description = "Internal server error.")
    )
)]
#[get("/nav/technologies")]
#[instrument(name = "get_technology_mindmap", skip(store))]
pub async fn get_technology_mindmap(store: Data<ContentStore>) -> impl Responder {
    info!("Serving technology mindmap");
    HttpResponse::Ok().json(build_technology_mindmap(&store.current().db))
}

/// Return a flat search index spanning all content-backed pages.
#[utoipa::path(
    tag = "nav",
    responses(
        (status = 200, description = "Search index entries.", body = Vec<SearchEntry>),
        (status = 500, description = "Internal server error.")
    )
)]
#[get("/search")]
#[instrument(name = "get_search_index", skip(store))]
pub async fn get_search_index(store: Data<ContentStore>) -> impl Responder {
    info!("Serving search index");
    HttpResponse::Ok().json(build_search_index(&store.current().db))
}

/// Visible entries for the navbar search: blogs, then docs, then projects, by title.
pub fn build_search_index(database: &ContentDatabase) -> Vec<SearchEntry> {
    let mut entries: Vec<SearchEntry> = database
        .entries
        .iter()
        .filter(|entry| entry.is_visible())
        .map(SearchEntry::from)
        .collect();
    entries.sort_by(|a, b| {
        let kind_order = |kind: &str| match kind {
            "blog" => 0,
            "doc" => 1,
            "project" => 2,
            _ => 3,
        };
        kind_order(&a.kind)
            .cmp(&kind_order(&b.kind))
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{App, test as actix_test};
    use model::{
        BlogTimelineEntry, ContentDatabase, ContentDates, ContentEntry, ContentKind,
        MarkdownContent, SidebarItem, TechnologyMaturity, TechnologyMindmapEntry,
    };

    fn sample_database() -> ContentDatabase {
        ContentDatabase {
            generated_at_unix: 0,
            entries: vec![
                ContentEntry {
                    stack: None,
                    quest: None,
                    links: vec![],
                    lang: Default::default(),
                    translations: vec![],
                    title: "My Project".to_string(),
                    description: "A cool project".to_string(),
                    handle: "project/my-project".to_string(),
                    source_path: "project/my-project.md".to_string(),
                    kind: ContentKind {
                        blog: false,
                        project: true,
                        doc: false,
                    },
                    minia: None,
                    dates: ContentDates {
                        created_at: "2024-01-01T00:00:00Z".to_string(),
                        updated_at: "2024-01-02T00:00:00Z".to_string(),
                        updated_at_unix: 0,
                        released_at: "2024-01-01".to_string(),
                    },
                    draft: false,
                    tags: vec!["rust".to_string()],
                    techno: vec!["actix".to_string()],
                    image: "".to_string(),
                    reading_time_minutes: 3,
                    toc: vec![],
                    content: MarkdownContent {
                        format: "markdown_ast".to_string(),
                        nodes: vec![],
                    },
                },
                ContentEntry {
                    stack: None,
                    quest: None,
                    links: vec![],
                    lang: Default::default(),
                    translations: vec![],
                    title: "My Blog Post".to_string(),
                    description: "".to_string(),
                    handle: "blogs/first".to_string(),
                    minia: None,
                    source_path: "blogs/first.md".to_string(),
                    kind: ContentKind {
                        blog: true,
                        project: false,
                        doc: false,
                    },
                    dates: ContentDates {
                        created_at: "2024-02-01T00:00:00Z".to_string(),
                        updated_at: "2024-02-02T00:00:00Z".to_string(),
                        updated_at_unix: 0,
                        released_at: "2024-02-01".to_string(),
                    },
                    draft: false,
                    tags: vec![],
                    techno: vec![],
                    image: "".to_string(),
                    reading_time_minutes: 1,
                    toc: vec![],
                    content: MarkdownContent {
                        format: "markdown_ast".to_string(),
                        nodes: vec![],
                    },
                },
                // Doc entry that acts as the index of the "docs" folder.
                ContentEntry {
                    stack: None,
                    quest: None,
                    links: vec![],
                    lang: Default::default(),
                    translations: vec![],
                    title: "Docs Index".to_string(),
                    description: "".to_string(),
                    handle: "docs".to_string(),
                    source_path: "docs/index.md".to_string(),
                    kind: ContentKind {
                        blog: false,
                        project: false,
                        doc: true,
                    },
                    minia: None,
                    dates: ContentDates {
                        created_at: "2024-01-01T00:00:00Z".to_string(),
                        updated_at: "2024-01-02T00:00:00Z".to_string(),
                        updated_at_unix: 0,
                        released_at: "2024-01-01".to_string(),
                    },
                    draft: false,
                    tags: vec![],
                    techno: vec![],
                    image: "".to_string(),
                    reading_time_minutes: 1,
                    toc: vec![],
                    content: MarkdownContent {
                        format: "markdown_ast".to_string(),
                        nodes: vec![],
                    },
                },
                ContentEntry {
                    stack: None,
                    quest: None,
                    links: vec![],
                    lang: Default::default(),
                    translations: vec![],
                    title: "A Page".to_string(),
                    description: "".to_string(),
                    handle: "docs/a-page".to_string(),
                    source_path: "docs/a-page.md".to_string(),
                    kind: ContentKind {
                        blog: false,
                        project: false,
                        doc: true,
                    },
                    minia: None,
                    dates: ContentDates {
                        created_at: "2024-01-01T00:00:00Z".to_string(),
                        updated_at: "2024-01-02T00:00:00Z".to_string(),
                        updated_at_unix: 0,
                        released_at: "2024-01-01".to_string(),
                    },
                    draft: false,
                    tags: vec![],
                    techno: vec![],
                    image: "".to_string(),
                    reading_time_minutes: 1,
                    toc: vec![],
                    content: MarkdownContent {
                        format: "markdown_ast".to_string(),
                        nodes: vec![],
                    },
                },
                ContentEntry {
                    stack: None,
                    quest: None,
                    links: vec![],
                    lang: Default::default(),
                    translations: vec![],
                    title: "Sub Page".to_string(),
                    description: "".to_string(),
                    handle: "docs/sub-folder/sub-page".to_string(),
                    source_path: "docs/sub-folder/sub-page.md".to_string(),
                    kind: ContentKind {
                        blog: false,
                        project: false,
                        doc: true,
                    },
                    minia: None,
                    dates: ContentDates {
                        created_at: "2024-01-01T00:00:00Z".to_string(),
                        updated_at: "2024-01-02T00:00:00Z".to_string(),
                        updated_at_unix: 0,
                        released_at: "2024-01-01".to_string(),
                    },
                    draft: false,
                    tags: vec![],
                    techno: vec![],
                    image: "".to_string(),
                    reading_time_minutes: 1,
                    toc: vec![],
                    content: MarkdownContent {
                        format: "markdown_ast".to_string(),
                        nodes: vec![],
                    },
                },
            ],
            sidebar: vec![
                // FolderWithIndex: has children AND "docs" handle exists in entries.
                SidebarItem {
                    title: "Docs".to_string(),
                    handle: "docs".to_string(),
                    order: 0,
                    children: vec![
                        // Markdown leaf.
                        SidebarItem {
                            title: "A Page".to_string(),
                            handle: "docs/a-page".to_string(),
                            order: 0,
                            children: vec![],
                        },
                        // Pure folder: has children but no matching ContentEntry.
                        SidebarItem {
                            title: "Sub Folder".to_string(),
                            handle: "docs/sub-folder".to_string(),
                            order: 1,
                            children: vec![SidebarItem {
                                title: "Sub Page".to_string(),
                                handle: "docs/sub-folder/sub-page".to_string(),
                                order: 0,
                                children: vec![],
                            }],
                        },
                    ],
                },
            ],
            blog_timeline: vec![BlogTimelineEntry {
                title: "My Blog Post".to_string(),
                description: "".to_string(),
                handle: "blogs/first".to_string(),
                date: "2024-02-01T00:00:00Z".to_string(),
                minia: None,
                tags: vec![],
                image: "".to_string(),
                reading_time_minutes: 1,
                draft: false,
            }],
            technology_map: vec![
                TechnologyMindmapEntry {
                    title: "Kubernetes".to_string(),
                    description: "Container orchestration".to_string(),
                    handle: "docs/techno/infra/kube".to_string(),
                    source_path: "docs/Techno/Infra/Kube/index.md".to_string(),
                    tags: vec!["orchestration".to_string()],
                    techno: vec!["containers".to_string()],
                    image: String::new(),
                    maturity: TechnologyMaturity::Advanced,
                },
                TechnologyMindmapEntry {
                    title: "Helm".to_string(),
                    description: "Package manager".to_string(),
                    handle: "docs/techno/infra/kube/helm".to_string(),
                    source_path: "docs/Techno/Infra/Kube/helm.md".to_string(),
                    tags: vec!["kubernetes".to_string(), "charts".to_string()],
                    techno: vec!["kubernetes".to_string()],
                    image: String::new(),
                    maturity: TechnologyMaturity::Advanced,
                },
            ],
        }
    }

    // ── DocSidebarItemKind inference ──────────────────────────────────────────

    #[test]
    fn item_kinds_are_inferred_correctly() {
        let db = sample_database();
        let nav = build_doc_sidebar(&db);
        // docs: FolderWithIndex (has children + "docs" exists in entries)
        assert_eq!(nav[0].kind, DocSidebarItemKind::FolderWithIndex);
        // docs/a-page: Markdown (leaf)
        assert_eq!(nav[0].children[0].kind, DocSidebarItemKind::Markdown);
        // docs/sub-folder: Folder (has children, no matching content entry)
        assert_eq!(nav[0].children[1].kind, DocSidebarItemKind::Folder);
        // docs/sub-folder/sub-page: Markdown (leaf)
        assert_eq!(
            nav[0].children[1].children[0].kind,
            DocSidebarItemKind::Markdown
        );
    }

    // ── GET /nav/blog ─────────────────────────────────────────────────────────

    #[test]
    fn blog_nav_matches_timeline() {
        let db = sample_database();
        let entries: Vec<BlogSidebarEntry> = db
            .blog_timeline
            .iter()
            .map(BlogSidebarEntry::from)
            .collect();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].handle, "blogs/first");
    }

    #[actix_web::test]
    async fn get_blog_nav_returns_200() {
        let app = actix_test::init_service(
            App::new()
                .app_data(crate::store::test_store(sample_database()))
                .service(get_blog_nav),
        )
        .await;
        let req = actix_test::TestRequest::get().uri("/nav/blog").to_request();
        let resp = actix_test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        let body: serde_json::Value = actix_test::read_body_json(resp).await;
        assert_eq!(body.as_array().unwrap().len(), 1);
        assert_eq!(body[0]["handle"], "blogs/first");
    }

    // ── GET /nav/doc ──────────────────────────────────────────────────────────

    #[actix_web::test]
    async fn get_doc_nav_returns_200_with_kinds() {
        let app = actix_test::init_service(
            App::new()
                .app_data(crate::store::test_store(sample_database()))
                .service(get_doc_nav),
        )
        .await;
        let req = actix_test::TestRequest::get().uri("/nav/doc").to_request();
        let resp = actix_test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        let body: serde_json::Value = actix_test::read_body_json(resp).await;
        assert_eq!(body.as_array().unwrap().len(), 1);
        assert_eq!(body[0]["kind"], "folder_with_index");
        assert_eq!(body[0]["children"][0]["kind"], "markdown");
        assert_eq!(body[0]["children"][1]["kind"], "folder");
    }

    #[test]
    fn doc_stack_resolves_slugs_and_inverts_used_by() {
        let mut db = sample_database();
        for entry in &mut db.entries {
            if entry.handle == "docs/a-page" {
                entry.stack = Some(model::StackMeta {
                    layer: model::StackLayer::Applications,
                    depends_on: vec!["Sub-Page".to_string(), "unknown".to_string()],
                });
            }
        }
        let nodes = build_doc_stack(&db);
        let node = |h: &str| nodes.iter().find(|n| n.handle == h).expect(h);
        assert_eq!(
            node("docs/a-page").layer,
            Some(model::StackLayer::Applications)
        );
        assert_eq!(
            node("docs/a-page").depends_on,
            vec!["docs/sub-folder/sub-page"]
        );
        assert_eq!(
            node("docs/sub-folder/sub-page").used_by,
            vec!["docs/a-page"]
        );
        assert_eq!(node("docs").layer, None);
        assert!(nodes.iter().all(|n| !n.handle.starts_with("blogs/")));
    }

    // ── GET /nav/projects ─────────────────────────────────────────────────────

    #[test]
    fn projects_nav_only_includes_project_kind() {
        let db = sample_database();
        let projects: Vec<ProjectSummary> = db
            .entries
            .iter()
            .filter(|e| e.kind.project)
            .map(ProjectSummary::from)
            .collect();
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].handle, "project/my-project");
    }

    #[actix_web::test]
    async fn get_projects_nav_returns_200() {
        let app = actix_test::init_service(
            App::new()
                .app_data(crate::store::test_store(sample_database()))
                .service(get_projects_nav),
        )
        .await;
        let req = actix_test::TestRequest::get()
            .uri("/nav/projects")
            .to_request();
        let resp = actix_test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        let body: serde_json::Value = actix_test::read_body_json(resp).await;
        assert_eq!(body.as_array().unwrap().len(), 1);
        assert_eq!(body[0]["handle"], "project/my-project");
    }

    #[test]
    fn technology_mindmap_builds_nested_tree() {
        let db = sample_database();
        let tree = build_technology_mindmap(&db);

        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].title, "Infra");
        assert_eq!(tree[0].children[0].title, "Kubernetes");
        assert_eq!(tree[0].children[0].maturity.as_deref(), Some("advanced"));
        assert_eq!(tree[0].children[0].children[0].title, "Helm");
        assert_eq!(
            tree[0].children[0].children[0].href.as_deref(),
            Some("/docs/techno/infra/kube/helm")
        );
    }

    #[actix_web::test]
    async fn get_technology_mindmap_returns_nested_tree() {
        let app = actix_test::init_service(
            App::new()
                .app_data(crate::store::test_store(sample_database()))
                .service(get_technology_mindmap),
        )
        .await;
        let req = actix_test::TestRequest::get()
            .uri("/nav/technologies")
            .to_request();
        let resp = actix_test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        let body: serde_json::Value = actix_test::read_body_json(resp).await;
        assert_eq!(body.as_array().unwrap().len(), 1);
        assert_eq!(body[0]["title"], "Infra");
        assert_eq!(body[0]["children"][0]["title"], "Kubernetes");
        assert_eq!(body[0]["children"][0]["children"][0]["title"], "Helm");
    }

    #[actix_web::test]
    async fn get_search_index_returns_entries() {
        let app = actix_test::init_service(
            App::new()
                .app_data(crate::store::test_store(sample_database()))
                .service(get_search_index),
        )
        .await;
        let req = actix_test::TestRequest::get().uri("/search").to_request();
        let resp = actix_test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        let body: serde_json::Value = actix_test::read_body_json(resp).await;
        assert_eq!(body.as_array().unwrap().len(), 5);
        assert_eq!(body[0]["href"], "/blogs/first");
    }
}
