# Graph Report - monofolio-v2  (2026-11-28)

## Corpus Check
- 255 files · ~93,670 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 22 file(s) not represented in the graph (top: .toml 12, (none) 4, .graphify-bak 1)

## Summary
- 2369 nodes · 4106 edges · 229 communities (92 shown, 137 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 241 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `8fcca59d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- shiki.bundle.js
- miniature/mod.rs
- content/src/markdown.rs
- P
- personal
- ContentDatabaseError
- nav.rs
- bt
- use_translations
- home.yaml
- tasks
- ie
- prelude
- config.rs
- hero.rs
- public.rs
- lt
- link.rs
- ContentEntry
- spec
- spec
- public.rs
- spec
- package.json
- steps
- projects.rs
- technologies.rs
- build.rs
- content-watch.rs
- pathbuf
- tasks
- with
- Monofolio V2 UI Design Guide
- _tokenize
- with
- bs
- stack_map.rs
- ContentStore
- monofolio
- loadLanguage
- render_heading
- steps
- services/api.rs
- seo.rs
- Home Page - Developer Guide
- page.rs
- RenderMarkdownNode
- da
- workflows/deps.yaml
- database/rss.rs
- check-workspace-deps.py
- Language
- ContentDatabaseError
- tracing
- Weebo GitOps
- on
- permissions
- list-codeblock-langs.mjs
- _n
- content.rs
- manifest.json
- Déploiement de Forgejo
- with
- github
- build.rs
- resolve_entry_image_path
- Goal
- build.yaml
- constructor
- Product
- include
- updates
- steps
- we
- knip.json
- footnote.rs
- steps
- build
- steps
- env
- monofolio-rs.md
- Idea
- Copilot instructions for this repository
- policies
- ci.yaml
- render_blockquote
- bn
- render_container
- render_emphasis
- Qr
- render_paragraph
- render_strong
- render_table
- render_text
- DocSidebarItem
- allowBuilds
- ji
- CLAUDE.md
- 2.forgejo-kube-runner.md
- Xa
- rust-ui
- dev-hot-reload.sh
- 2026-11-27T19-46-28Z__apps-frontend.md
- SocialIconType
- SocialLinkResponse
- render_html
- .claude/CLAUDE.md
- stream-07-06-2026.md
- poc-argocd-ovh.md
- MinIO.md
- MariaDB.md
- MongoDB.md
- PostgreSQL.md
- Kafka.md
- Vault.md
- ansible.md
- Authentik.md
- Keycloak.md
- Zitadel.md
- EclipseChe.md
- Forgejo.md
- Gitea.md
- Harbor.md
- Application/index.md
- Tuwunel.md
- Vaultwarden.md
- concourse.md
- github.md
- gitlab.md
- tekton.md
- argocd.md
- fluxcd.md
- helm.md
- Kube/index.md
- k3s.md
- microk8s.md
- Coroot.md
- Terraform.md
- Virtualisation/index.md
- kubevirt.md
- proxmox.md
- Netbird.md
- c++.md
- csharp.md
- golang.md
- java.md
- php.md
- python.md
- rust.md
- javascript.md
- react.md
- svelte.md
- vuejs.md
- Language/index.md
- Progicielle/index.md
- end-of-line.sh
- whitespace-fixer.sh
- apps-frontend-src-pages-docs-rs.md
- process-html.sh
- trace
- tasks
- 2026-11-27T17-04-07Z__apps-frontend.md
- im-back-baby.md
- Security Policy
- Homelab/index.md
- render_children
- git/index.md
- vpn/index.md
- PlatformEngineering/index.md
- extension-vscode.md
- .trivyignore.yaml
- render_image
- batlehub/index.md
- mise-en-place.md
- retour-usage.md
- ci-delegation-identites.md
- database/index.md
- dev-env/index.md
- infra/index.md
- introduction.md
- render_inline_code
- monitoring/index.md
- Kura/index.md
- operator-kit/index.md
- weebo-si-hardening.md
- platform-engineering/index.md
- registry/index.md
- security/index.md
- skills-agent/index.md
- frameworks.md
- Angos.md
- cilium.md
- talos.md
- kloak.md
- kubearmor.md
- tetragon.md
- blocky.md
- Notify/index.md
- RustFS.md
- ClickHouse.md
- CloudNativePG.md
- MongoDB-Operator.md
- Valkey.md
- OpenBao.md
- Dex.md
- renovate.md
- cert-manager.md
- external-secrets.md
- kyverno.md
- longhorn.md
- traefik.md
- ClickStack.md
- HyperDX.md
- OpenTelemetry.md
- Pulumi.md
- mise.md
- docs.rs

## God Nodes (most connected - your core abstractions)
1. `use_translations()` - 62 edges
2. `ContentDatabaseError` - 54 edges
3. `ProjectSummary` - 33 edges
4. `ContentDatabase` - 33 edges
5. `build_content_database()` - 32 edges
6. `ContentEntry` - 28 edges
7. `ContentStore` - 27 edges
8. `use_language()` - 25 edges
9. `MarkdownNode` - 24 edges
10. `Language` - 23 edges

## Surprising Connections (you probably didn't know these)
- `PageLinks()` --references--> `ContentLink`  [INFERRED]
  apps/frontend/src/pages/content.rs → libs/model/src/database.rs
- `get_sitemap()` --references--> `ContentStore`  [INFERRED]
  apps/frontend/src/main.rs → libs/api/src/store.rs
- `reload_content_on_change()` --references--> `ContentStore`  [INFERRED]
  apps/frontend/src/main.rs → libs/api/src/store.rs
- `with_db()` --references--> `ContentDatabase`  [INFERRED]
  apps/frontend/src/services/api.rs → libs/model/src/database.rs
- `doc_stack_resolves_slugs_and_inverts_used_by()` --calls--> `node()`  [INFERRED]
  libs/api/src/nav.rs → apps/frontend/src/components/stack_map.rs

## Import Cycles
- 1-file cycle: `apps/frontend/src/seo.rs -> apps/frontend/src/seo.rs`
- 1-file cycle: `apps/frontend/src/components/navbar.rs -> apps/frontend/src/components/navbar.rs`
- 1-file cycle: `apps/frontend/src/main.rs -> apps/frontend/src/main.rs`
- 1-file cycle: `libs/content/src/database/assets.rs -> libs/content/src/database/assets.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/paragraph.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/strong.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/table.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/toc.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/link.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/link.rs`
- 2-file cycle: `libs/content/src/lib.rs -> libs/content/src/post.rs -> libs/content/src/lib.rs`
- 2-file cycle: `libs/content/src/config.rs -> libs/content/src/lib.rs -> libs/content/src/config.rs`
- 2-file cycle: `libs/content/src/database/build.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/build.rs`
- 2-file cycle: `libs/content/src/database/assets.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/assets.rs`
- 2-file cycle: `libs/content/src/database/bundle.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/bundle.rs`
- 2-file cycle: `libs/model/src/home.rs -> libs/model/src/lib.rs -> libs/model/src/home.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/list.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/list.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/blockquote.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/blockquote.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/container.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/container.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/emphasis.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/emphasis.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/footnote.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/footnote.rs`

## Communities (229 total, 137 thin omitted)

### Community 0 - "shiki.bundle.js"
Cohesion: 0.02
Nodes (33): Co(), collectPatterns(), compile(), compileAG(), compileWhile(), compileWhileAG(), _equals(), fi() (+25 more)

### Community 1 - "miniature/mod.rs"
Cohesion: 0.06
Nodes (28): Node.js, BG, FG, INTER_FONT, main(), MUTED, parse_args(), parse_bg() (+20 more)

### Community 2 - "content/src/markdown.rs"
Cohesion: 0.07
Nodes (43): append_code_text(), clean_language(), extract_code_title(), highlight_code_blocks(), render_code_block(), append_ast_node(), ast_node_from_tag(), AstFrame (+35 more)

### Community 3 - "P"
Cohesion: 0.05
Nodes (53): AbsenceFunction(), Ae(), a(), i(), Assertion(), Backreference(), be(), _c() (+45 more)

### Community 4 - "personal"
Cohesion: 0.04
Nodes (46): certifications, date, issuer, name, education, degree, description, endDate (+38 more)

### Community 5 - "ContentDatabaseError"
Cohesion: 0.10
Nodes (29): collect_cv_refs_in_yaml(), collect_non_history_media_refs_in_home_yaml(), copy_media_file(), process_home_yaml_media_for_bundle(), process_markdown_media_for_bundle(), process_mermaid_codeblocks_for_bundle(), process_mermaid_codeblocks_for_bundle_with(), render_mermaid_with_renderer() (+21 more)

### Community 6 - "nav.rs"
Cohesion: 0.14
Nodes (27): apply_technology_item(), blog_nav_matches_timeline(), build_blog_nav(), build_doc_sidebar(), build_doc_stack(), build_projects_nav(), build_search_index(), build_technology_mindmap() (+19 more)

### Community 7 - "bt"
Cohesion: 0.08
Nodes (37): as(), bt(), debugName(), dr(), c(), e(), o(), r() (+29 more)

### Community 8 - "use_translations"
Cohesion: 0.11
Nodes (17): About(), NavBar(), Timeline(), timeline_icon_type(), use_language(), use_translations(), AboutPage(), MoreAboutContent() (+9 more)

### Community 9 - "home.yaml"
Cohesion: 0.06
Nodes (33): contactAvailability, contactAvailabilityEn, contactEmail, contactLocation, coverTitle, coverTitleEn, currentWork, cvUrl (+25 more)

### Community 10 - "tasks"
Cohesion: 0.05
Nodes (40): cmds, desc, cmds, desc, flatten, taskfile, cmds, cmds (+32 more)

### Community 11 - "ie"
Cohesion: 0.08
Nodes (24): ai(), Bo(), D(), di(), en(), Er(), Ho(), hs() (+16 more)

### Community 12 - "prelude"
Cohesion: 0.10
Nodes (11): DinoGame(), SiteFooter(), nav_active_state(), NAV_ITEMS, nav_matches(), NavItem, ErrorScreen(), LoadingScreen() (+3 more)

### Community 14 - "hero.rs"
Cohesion: 0.14
Nodes (11): Hero(), social_icon_type(), SocialIconButton(), SocialIconType, Bluesky, Builtin, Gitea, Icomoon (+3 more)

### Community 15 - "public.rs"
Cohesion: 0.10
Nodes (11): get_content_database_status(), get_content_database_status_returns_json(), sample_database(), ApiDoc, health(), get_home(), get_home_returns_json(), home_response_from_config() (+3 more)

### Community 16 - "lt"
Cohesion: 0.18
Nodes (17): lt(), b(), d(), k(), l(), m(), p(), r() (+9 more)

### Community 18 - "ContentEntry"
Cohesion: 0.16
Nodes (23): MindmapMeta, ApiErrorResponse, ContentDatabaseStatusResponse, PageResponse, BlogTimelineEntry, ContentDatabase, ContentDates, ContentEntry (+15 more)

### Community 19 - "spec"
Cohesion: 0.08
Nodes (26): actions, default, autodiscovery, actionid, crawlers, scmid, dockerfile, kind (+18 more)

### Community 20 - "spec"
Cohesion: 0.08
Nodes (26): actions, forgejo, autodiscovery, actionid, crawlers, groupby, scmid, cargo (+18 more)

### Community 21 - "public.rs"
Cohesion: 0.05
Nodes (26): build_content_security_policy(), build_sitemap_xml(), get_sitemap(), main(), reload_content_on_change(), sitemap_contains_static_and_content_urls(), api_v1_scope(), absolute_path_returns_404() (+18 more)

### Community 22 - "spec"
Cohesion: 0.08
Nodes (25): actions, default, autodiscovery, actionid, crawlers, scmid, npm, kind (+17 more)

### Community 23 - "package.json"
Cohesion: 0.10
Nodes (24): LANGS, lineNumberTransformer, dependencies, tailwindcss@^4.3.5, @tailwindcss/cli@^4.3.5, devDependencies, esbuild@^0.28.2, knip@^6.48.0 (+16 more)

### Community 24 - "steps"
Cohesion: 0.09
Nodes (22): GITHUB_TOKEN, jobs, updatecli, name, on, push, schedule, workflow_dispatch (+14 more)

### Community 25 - "projects.rs"
Cohesion: 0.08
Nodes (54): ArticleItem(), Branch, branch(), build_journal(), builds_tree_and_derives_statuses(), children_of(), explicit_status(), filter_status() (+46 more)

### Community 26 - "technologies.rs"
Cohesion: 0.18
Nodes (18): branch_has_only_technology_children(), branch_technology_count(), count_visible_technologies(), decode_query_component(), encode_query_component(), filter_technology_tree(), node_matches_query(), read_search_query_from_url() (+10 more)

### Community 27 - "build.rs"
Cohesion: 0.20
Nodes (23): build_content_database(), handle_from_relative_path(), prepare_content_output_bundle(), builds_database_sidebar_and_timeline(), builds_technology_mindmap_entries_from_docs(), creates_output_bundle_with_required_files(), draft_blog_posts_excluded_from_timeline(), duplicate_handles_fail_the_build() (+15 more)

### Community 28 - "content-watch.rs"
Cohesion: 0.18
Nodes (11): event_paths(), is_generated_path(), is_shiki_input(), keep_relevant_paths(), main(), parse_args(), run_command(), run_rebuild() (+3 more)

### Community 30 - "tasks"
Cohesion: 0.05
Nodes (43): cmd, defer, ignore_error, task, vars, cmds, cmds, desc (+35 more)

### Community 31 - "with"
Cohesion: 0.05
Nodes (42): concurrency, cancel-in-progress, group, CODE, jobs, rust, name, on (+34 more)

### Community 32 - "Monofolio V2 UI Design Guide"
Cohesion: 0.10
Nodes (19): Accessibility, Avoid, Buttons and actions, Component rules, Core theme tokens, Example guidelines, Future proofing, Interaction and motion (+11 more)

### Community 33 - "_tokenize"
Cohesion: 0.17
Nodes (15): $a(), d(), Ca(), createOnigString(), fa(), getRule(), ko(), Oe() (+7 more)

### Community 34 - "with"
Cohesion: 0.05
Nodes (41): jobs, scan, name, on, pull_request, push, schedule, workflow_dispatch (+33 more)

### Community 35 - "bs"
Cohesion: 0.11
Nodes (29): bs(), ce(), Cs(), $e(), Ei(), ep(), Es(), fs() (+21 more)

### Community 36 - "stack_map.rs"
Cohesion: 0.11
Nodes (22): layer_label(), node(), Relation, relation(), Focused, Idle, Linked, relation_marks_both_directions() (+14 more)

### Community 37 - "ContentStore"
Cohesion: 0.19
Nodes (13): get_rss_returns_xml_content_type(), Content, ContentLoadError, Parse, Read, ContentStore, empty_database(), reload_swaps_content_and_keeps_old_on_error() (+5 more)

### Community 38 - "monofolio"
Cohesion: 0.12
Nodes (15): context, dockerfile, CONTENT_DB_PATH, LEPTOS_SITE_ADDR, MEDIA_PATH, TRACKING_SCRIPT_SRC, TRACKING_SITE_ID, build (+7 more)

### Community 39 - "loadLanguage"
Cohesion: 0.14
Nodes (14): addGrammar(), _doLoadSingleGrammar(), getGrammar(), _grammarForScopeName(), hasCurrentInjections(), loadGrammar(), _loadGrammar(), loadGrammarWithConfiguration() (+6 more)

### Community 40 - "render_heading"
Cohesion: 0.19
Nodes (11): render_heading(), extract_text(), heading_anchor_id(), MarkdownHashScroll(), MarkdownRenderer(), MarkdownWithToc(), slugify(), without_title_heading() (+3 more)

### Community 41 - "steps"
Cohesion: 0.07
Nodes (33): name, permissions, runs-on, steps, name, permissions, runs-on, steps (+25 more)

### Community 42 - "services/api.rs"
Cohesion: 0.24
Nodes (14): filter_search_results(), static_search_entries(), blog_nav(), doc_nav(), doc_stack(), fetch(), home(), page() (+6 more)

### Community 43 - "seo.rs"
Cohesion: 0.11
Nodes (9): App(), build_person_json_ld(), canonical_url(), canonical_url_handles_root_and_paths(), DEFAULT_OG_IMAGE, person_json_ld_contains_required_fields(), PersonJsonLd(), StaticPageSeo() (+1 more)

### Community 44 - "Home Page - Developer Guide"
Cohesion: 0.14
Nodes (13): Adding / Updating Translations, Architecture, Development Hot Reload, Editing `contents/home.yaml`, Goals, `history[]` entry fields, Home Page - Developer Guide, i18n Language Toggle (+5 more)

### Community 45 - "page.rs"
Cohesion: 0.26
Nodes (6): find_page(), get_page(), get_page_returns_200_when_found(), get_page_returns_404_when_missing(), page_response_from_entry(), sample_database()

### Community 46 - "RenderMarkdownNode"
Cohesion: 0.32
Nodes (4): render_hard_break(), render_soft_break(), RenderMarkdownNode(), render_rule()

### Community 47 - "da"
Cohesion: 0.22
Nodes (10): createFromParsedTheme(), createFromRawTheme(), da(), _doInsertHere(), fc(), insert(), Jc(), ta() (+2 more)

### Community 48 - "workflows/deps.yaml"
Cohesion: 0.08
Nodes (30): if, runs-on, steps, env, GITHUB_TOKEN, jobs, cve-diff, outdated (+22 more)

### Community 49 - "database/rss.rs"
Cohesion: 0.31
Nodes (12): write_file_atomically(), blog_link_from_handle(), bundle_at(), escape_xml_strips_invalid_control_chars(), escapes_xml_sensitive_characters_in_rss_fields(), rfc822_date(), rfc822_date_handles_iso_variants(), temporary_directory() (+4 more)

### Community 50 - "check-workspace-deps.py"
Cohesion: 0.29
Nodes (5): collect_workspace_dependency_uses(), dep_keys_with_workspace_true(), main(), read_toml(), resolve_member_manifests()

### Community 51 - "Language"
Cohesion: 0.17
Nodes (13): format_display_date(), load_lang_from_storage(), persist_language(), provide_i18n(), save_lang_to_storage(), toggle_language(), EN, FR (+5 more)

### Community 52 - "ContentDatabaseError"
Cohesion: 0.12
Nodes (17): create_parent_dir(), write_thumbnail(), ContentDatabaseError, CopyFile, CreateDir, DecodeImage, DuplicateHandle, EncodeImage (+9 more)

### Community 53 - "tracing"
Cohesion: 0.20
Nodes (9): endpoint, env, mediaPath, port, tracing, additional, kind, level (+1 more)

### Community 54 - "Weebo GitOps"
Cohesion: 0.20
Nodes (9): Cloud Development Environment, Conclusion, Weebo 1.0 - Weebo 2.0 - 2018 => 2023, Weebo 3.0, Weebo 3.1, Weebo 3 - février 2021 => mai 2026, Weebo 4 - 1er Avril 2025 => Still going, Weebo 5 - 1er Avril 2026 => Still Going (+1 more)

### Community 55 - "on"
Cohesion: 0.20
Nodes (10): on, pull_request, push, schedule, workflow_dispatch, branches, paths, branches (+2 more)

### Community 56 - "permissions"
Cohesion: 0.07
Nodes (29): permissions, runs-on, steps, runs-on, steps, jobs, audit, deny (+21 more)

### Community 57 - "list-codeblock-langs.mjs"
Cohesion: 0.20
Nodes (4): BASE_LANGS, collectMarkdownFiles(), LANG_MAP, SHIKI_ENTRY_PATH

### Community 58 - "_n"
Cohesion: 0.15
Nodes (12): _compilePatterns(), dn(), getCompiledRuleId(), Jo(), ma(), _n(), oo(), ot() (+4 more)

### Community 59 - "content.rs"
Cohesion: 0.17
Nodes (16): breadcrumb(), breadcrumb_links_folders_that_are_pages(), ContentHandlePage(), DocLink, find_doc_href_for_techno(), find_doc_neighbors(), HeaderImageSource, Icomoon (+8 more)

### Community 60 - "manifest.json"
Cohesion: 0.22
Nodes (8): background_color, display, icons, name, protocol_handlers, short_name, start_url, theme_color

### Community 61 - "Déploiement de Forgejo"
Cohesion: 0.22
Nodes (8): Choix de la forge Git, Conclusion, Déploiement de Forgejo, Installation de Forgejo, Liens utiles, Note, Préparation de forgejo pour GitOps, Prérequis

### Community 62 - "with"
Cohesion: 0.22
Nodes (9): with, caCertificate, fetch-depth, jwtGithubAudience, method, path, role, secrets (+1 more)

### Community 63 - "github"
Cohesion: 0.22
Nodes (8): github, email, owner, repository, test, token, user, username

### Community 64 - "build.rs"
Cohesion: 0.15
Nodes (10): collect_markdown_files(), git_history_dates(), infer_kind(), is_technology_doc_handle(), now_unix(), reject_duplicate_handles(), segment_to_title(), sidebar_to_items() (+2 more)

### Community 65 - "resolve_entry_image_path"
Cohesion: 0.36
Nodes (6): is_svg_path(), MiniatureImageKind, IcomoonSymbol, Relative, portfolio_logo_path(), resolve_entry_image_path()

### Community 66 - "Goal"
Cohesion: 0.25
Nodes (7): Deploy flow, Deployment flow, Github Events to listen, Goal, Tasks, Test, Test flow

### Community 67 - "build.yaml"
Cohesion: 0.25
Nodes (7): concurrency, cancel-in-progress, group, env, REGISTRY, jobs, name

### Community 68 - "constructor"
Cohesion: 0.08
Nodes (27): addLanguage(), Ao(), ba(), Bc(), _buildAnchorCache(), Character(), _collectInjections(), constructor() (+19 more)

### Community 69 - "Product"
Cohesion: 0.29
Nodes (6): Constraints, Platform, Positioning, Product, Product Purpose, Users

### Community 70 - "include"
Cohesion: 0.29
Nodes (7): strategy, context, dockerfile, image_name, name, include, matrix

### Community 71 - "updates"
Cohesion: 0.22
Nodes (8): default-days, interval, updates, cooldown, directory, package-ecosystem, schedule, version

### Community 72 - "steps"
Cohesion: 0.07
Nodes (27): jobs, semgrep, name, on, pull_request, push, schedule, workflow_dispatch (+19 more)

### Community 73 - "we"
Cohesion: 0.33
Nodes (6): Ct(), pi(), e(), si(), vr(), we()

### Community 75 - "footnote.rs"
Cohesion: 0.67
Nodes (3): FootnoteSection(), render_footnote_definition(), render_footnote_reference()

### Community 76 - "steps"
Cohesion: 0.08
Nodes (23): name, runs-on, steps, jobs, audit, name, on, pull_request (+15 more)

### Community 77 - "build"
Cohesion: 0.20
Nodes (10): enable-openid-connect, name, outputs, permissions, runs-on, build, image_backend, permissions (+2 more)

### Community 78 - "steps"
Cohesion: 0.33
Nodes (6): steps, id, if, name, run, uses

### Community 79 - "env"
Cohesion: 0.22
Nodes (9): ARGOCD_AUTH_TOKEN, ARGOCD_OPTS, ARGOCD_SERVER, ARGOCD_SHA256, ARGOCD_VERSION, REGISTRY_PAT, REGISTRY_URL, REGISTRY_USER (+1 more)

### Community 80 - "monofolio-rs.md"
Cohesion: 0.40
Nodes (4): Architecture, Conclusion, Content, Processing du contenu

### Community 81 - "Idea"
Cohesion: 0.40
Nodes (4): Blog / Doc / Project, Easter Egg, Home, Idea

### Community 82 - "Copilot instructions for this repository"
Cohesion: 0.40
Nodes (4): Build, test, and lint commands, Copilot instructions for this repository, High-level architecture, Key conventions

### Community 83 - "policies"
Cohesion: 0.40
Nodes (4): policies, config, name, values

### Community 84 - "ci.yaml"
Cohesion: 0.08
Nodes (23): name, runs-on, steps, concurrency, cancel-in-progress, group, env, GITHUB_TOKEN (+15 more)

### Community 86 - "bn"
Cohesion: 0.43
Nodes (7): aa(), bn(), c(), o(), r(), to(), a()

### Community 89 - "Qr"
Cohesion: 0.73
Nodes (6): Qr(), c(), e(), i(), o(), t()

### Community 94 - "DocSidebarItem"
Cohesion: 0.16
Nodes (11): chevron(), collect_active_path_folders(), DocsLayout(), render_doc_tree(), tree_roots(), flatten_doc_index(), DocSidebarItem, DocSidebarItemKind (+3 more)

### Community 95 - "allowBuilds"
Cohesion: 0.40
Nodes (4): allowBuilds, esbuild, @parcel/watcher, minimumReleaseAge

### Community 96 - "ji"
Cohesion: 0.33
Nodes (6): ap(), ec(), ji(), Nt(), Qi(), tc()

### Community 103 - "SocialIconType"
Cohesion: 0.20
Nodes (12): icomoon_symbol_url(), media_url(), resolves_media_references(), social_icon_type(), SocialIconType, Bluesky, Builtin, Gitea (+4 more)

### Community 104 - "SocialLinkResponse"
Cohesion: 0.21
Nodes (6): entry_description(), entry_title(), HistoryEntryResponse, SocialLinkResponse, HistoryEntry, SocialLink

### Community 172 - "tasks"
Cohesion: 0.11
Nodes (18): cmds, desc, cmds, desc, cmds, desc, task, cmds (+10 more)

### Community 176 - "Security Policy"
Cohesion: 0.25
Nodes (7): Disclosure, Reporting a vulnerability, Safe harbour, Scope, Security Policy, Supported versions, What happens next

### Community 178 - "render_children"
Cohesion: 0.60
Nodes (3): render_list(), render_list_item(), render_children()

### Community 232 - "docs.rs"
Cohesion: 0.25
Nodes (6): LATEST_COUNT, PATH_REPRODUCE, PATH_WORK, api, content, model

## Knowledge Gaps
- **52 isolated node(s):** `ui`, `Bluesky`, `Gitea`, `Icomoon`, `Advanced` (+47 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1064 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **137 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `use_translations()` connect `use_translations` to `content/src/markdown.rs`, `stack_map.rs`, `docs.rs`, `seo.rs`, `prelude`, `hero.rs`, `Language`, `projects.rs`, `technologies.rs`, `content.rs`, `DocSidebarItem`?**
  _High betweenness centrality (0.013) - this node is a cross-community bridge._
- **Are the 36 inferred relationships involving `use_translations()` (e.g. with `About()` and `DinoGame()`) actually correct?**
  _`use_translations()` has 36 INFERRED edges - model-reasoned connections that need verification._
- **What connects `ui`, `Bluesky`, `Gitea` to the rest of the system?**
  _52 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `shiki.bundle.js` be split into smaller, more focused modules?**
  _Cohesion score 0.016122766122766124 - nodes in this community are weakly interconnected._
- **Why does `MarkdownNode` connect `content/src/markdown.rs` to `ContentDatabaseError`, `render_heading`, `RenderMarkdownNode`, `render_children`, `ContentEntry`, `build.rs`?**
  _High betweenness centrality (0.011) - this node is a cross-community bridge._
- **Should `miniature/mod.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0647307924984876 - nodes in this community are weakly interconnected._
- **Why does `MarkdownContent` connect `ContentEntry` to `content/src/markdown.rs`, `ContentDatabaseError`, `nav.rs`, `render_heading`, `page.rs`, `public.rs`, `build.rs`?**
  _High betweenness centrality (0.010) - this node is a cross-community bridge._
