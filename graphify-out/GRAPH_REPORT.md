# Graph Report - monofolio-v2  (2026-11-28)

## Corpus Check
- 255 files · ~94,654 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 23 file(s) not represented in the graph (top: .toml 13, (none) 4, .graphify-bak 1)

## Summary
- 2376 nodes · 4117 edges · 228 communities (94 shown, 134 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 240 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `72f1fadc`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- shiki.bundle.js
- miniature/mod.rs
- content/src/markdown.rs
- public.rs
- personal
- ContentDatabaseError
- nav.rs
- bt
- use_language
- home.yaml
- tasks
- ie
- prelude
- navbar.rs
- hero.rs
- public.rs
- lt
- seo.rs
- generate_miniature_for_entry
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
- dr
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
- timeline.rs
- check-workspace-deps.py
- Home Page - Developer Guide
- page.rs
- RenderMarkdownNode
- da
- workflows/deps.yaml
- database/rss.rs
- main.rs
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
- ji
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
- compileAG
- render_container
- render_emphasis
- Qr
- render_paragraph
- render_strong
- render_table
- render_text
- DocSidebarItem
- allowBuilds
- P
- CLAUDE.md
- 2.forgejo-kube-runner.md
- Xa
- rust-ui
- dev-hot-reload.sh
- 2026-11-27T19-46-28Z__apps-frontend.md
- SocialIconType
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
- MarkdownNode
- git/index.md
- vpn/index.md
- PlatformEngineering/index.md
- extension-vscode.md
- .trivyignore.yaml
- render_image
- pt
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

## God Nodes (most connected - your core abstractions)
1. `use_translations()` - 63 edges
2. `ContentDatabaseError` - 54 edges
3. `ProjectSummary` - 33 edges
4. `build_content_database()` - 32 edges
5. `ContentDatabase` - 29 edges
6. `ContentStore` - 27 edges
7. `use_language()` - 25 edges
8. `ContentEntry` - 24 edges
9. `MarkdownNode` - 23 edges
10. `Language` - 22 edges

## Surprising Connections (you probably didn't know these)
- `main()` --calls--> `start_tracing()`  [INFERRED]
  apps/frontend/src/main.rs → libs/trace/src/lib.rs
- `main()` --calls--> `shutdown_tracing()`  [INFERRED]
  apps/frontend/src/main.rs → libs/trace/src/lib.rs
- `with_db()` --references--> `ContentDatabase`  [INFERRED]
  apps/frontend/src/services/api.rs → libs/model/src/database.rs
- `PageLinks()` --references--> `ContentLink`  [INFERRED]
  apps/frontend/src/pages/content.rs → libs/model/src/database.rs
- `main()` --references--> `PublicRoot`  [INFERRED]
  apps/frontend/src/main.rs → libs/api/src/public.rs

## Import Cycles
- 1-file cycle: `apps/frontend/src/main.rs -> apps/frontend/src/main.rs`
- 1-file cycle: `apps/frontend/src/components/navbar.rs -> apps/frontend/src/components/navbar.rs`
- 1-file cycle: `libs/content/src/database/assets.rs -> libs/content/src/database/assets.rs`
- 1-file cycle: `apps/frontend/src/seo.rs -> apps/frontend/src/seo.rs`
- 2-file cycle: `libs/content/src/lib.rs -> libs/content/src/post.rs -> libs/content/src/lib.rs`
- 2-file cycle: `libs/model/src/home.rs -> libs/model/src/lib.rs -> libs/model/src/home.rs`
- 2-file cycle: `libs/content/src/database/build.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/build.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/paragraph.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/strong.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/table.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/toc.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `libs/content/src/config.rs -> libs/content/src/lib.rs -> libs/content/src/config.rs`
- 2-file cycle: `libs/content/src/database/assets.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/assets.rs`
- 2-file cycle: `libs/content/src/database/bundle.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/bundle.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/link.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/link.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/heading.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/heading.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/blockquote.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/blockquote.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/container.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/container.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/emphasis.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/emphasis.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/footnote.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/footnote.rs`

## Communities (228 total, 134 thin omitted)

### Community 0 - "shiki.bundle.js"
Cohesion: 0.02
Nodes (28): Co(), compileWhile(), compileWhileAG(), _equals(), fi(), getBinaryResult(), _getCachedCompiledWhilePatterns(), getResult() (+20 more)

### Community 1 - "miniature/mod.rs"
Cohesion: 0.07
Nodes (18): Node.js, BG, FG, INTER_FONT, main(), MUTED, parse_args(), parse_bg() (+10 more)

### Community 2 - "content/src/markdown.rs"
Cohesion: 0.05
Nodes (65): default_config_has_expected_values(), SiteConfig, append_ast_node(), ast_node_from_tag(), AstFrame, Node, collect_headings(), container_node() (+57 more)

### Community 3 - "public.rs"
Cohesion: 0.23
Nodes (11): absolute_path_returns_404(), absolute_path_with_drive_prefix_returns_404(), directory_target_returns_404(), double_encoded_parent_dir_return_404(), encoded_parent_dir_segments_return_404(), get_public_file(), parent_dir_segments_return_404(), public_root_returns_404() (+3 more)

### Community 4 - "personal"
Cohesion: 0.04
Nodes (46): certifications, date, issuer, name, education, degree, description, endDate (+38 more)

### Community 5 - "ContentDatabaseError"
Cohesion: 0.11
Nodes (29): collect_cv_refs_in_yaml(), collect_non_history_media_refs_in_home_yaml(), copy_media_file(), create_parent_dir(), process_home_yaml_media_for_bundle(), process_markdown_media_for_bundle(), process_mermaid_codeblocks_for_bundle(), process_mermaid_codeblocks_for_bundle_with() (+21 more)

### Community 6 - "nav.rs"
Cohesion: 0.14
Nodes (29): apply_technology_item(), blog_nav_matches_timeline(), build_blog_nav(), build_doc_sidebar(), build_doc_stack(), build_projects_nav(), build_search_index(), build_technology_mindmap() (+21 more)

### Community 7 - "bt"
Cohesion: 0.10
Nodes (33): as(), bt(), debugName(), dt(), Et(), fm(), Gc(), Io() (+25 more)

### Community 8 - "use_language"
Cohesion: 0.11
Nodes (15): About(), Timeline(), use_language(), BlogReferencePage(), DocsReferencePage(), LATEST_COUNT, PATH_REPRODUCE, PATH_WORK (+7 more)

### Community 9 - "home.yaml"
Cohesion: 0.06
Nodes (33): contactAvailability, contactAvailabilityEn, contactEmail, contactLocation, coverTitle, coverTitleEn, currentWork, cvUrl (+25 more)

### Community 10 - "tasks"
Cohesion: 0.05
Nodes (40): cmds, desc, cmds, desc, flatten, taskfile, cmds, cmds (+32 more)

### Community 11 - "ie"
Cohesion: 0.07
Nodes (28): ai(), Assertion(), be(), Bo(), CharacterSet(), D(), di(), en() (+20 more)

### Community 12 - "prelude"
Cohesion: 0.13
Nodes (9): DinoGame(), SiteFooter(), ErrorScreen(), LoadingScreen(), use_translations(), ContactPage(), increment_not_found_counter(), NotFoundPage() (+1 more)

### Community 13 - "navbar.rs"
Cohesion: 0.24
Nodes (8): filter_search_results(), nav_active_state(), NAV_ITEMS, nav_matches(), NavBar(), NavItem, static_search_entries(), SearchEntry

### Community 14 - "hero.rs"
Cohesion: 0.17
Nodes (15): Hero(), social_icon_type(), SocialIconButton(), SocialIconType, Bluesky, Builtin, Gitea, Icomoon (+7 more)

### Community 15 - "public.rs"
Cohesion: 0.10
Nodes (11): get_content_database_status(), get_content_database_status_returns_json(), sample_database(), ApiDoc, health(), get_home(), get_home_returns_json(), home_response_from_config() (+3 more)

### Community 16 - "lt"
Cohesion: 0.18
Nodes (17): lt(), b(), d(), k(), l(), m(), p(), r() (+9 more)

### Community 17 - "seo.rs"
Cohesion: 0.10
Nodes (6): build_person_json_ld(), canonical_url(), canonical_url_handles_root_and_paths(), person_json_ld_contains_required_fields(), PersonJsonLd(), StaticPageSeo()

### Community 18 - "generate_miniature_for_entry"
Cohesion: 0.27
Nodes (8): doc_section_label(), generate_miniature_for_entry(), is_svg_path(), MiniatureImageKind, IcomoonSymbol, Relative, portfolio_logo_path(), resolve_entry_image_path()

### Community 19 - "spec"
Cohesion: 0.08
Nodes (26): actions, default, autodiscovery, actionid, crawlers, scmid, dockerfile, kind (+18 more)

### Community 20 - "spec"
Cohesion: 0.08
Nodes (26): actions, forgejo, autodiscovery, actionid, crawlers, groupby, scmid, cargo (+18 more)

### Community 21 - "public.rs"
Cohesion: 0.12
Nodes (7): Context, get_resource(), init_metrics(), init_traces(), shutdown_tracing(), start_tracing(), TracingOutput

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
Nodes (57): ArticleItem(), Branch, branch(), build_journal(), builds_tree_and_derives_statuses(), children_of(), explicit_status(), filter_status() (+49 more)

### Community 26 - "technologies.rs"
Cohesion: 0.12
Nodes (29): branch_has_only_technology_children(), branch_technology_count(), count_visible_technologies(), decode_query_component(), encode_query_component(), filter_technology_tree(), node_matches_query(), read_search_query_from_url() (+21 more)

### Community 27 - "build.rs"
Cohesion: 0.18
Nodes (23): build_content_database(), handle_from_relative_path(), prepare_content_output_bundle(), builds_database_sidebar_and_timeline(), builds_technology_mindmap_entries_from_docs(), creates_output_bundle_with_required_files(), draft_blog_posts_excluded_from_timeline(), duplicate_handles_fail_the_build() (+15 more)

### Community 28 - "content-watch.rs"
Cohesion: 0.16
Nodes (12): event_paths(), exit_with(), is_generated_path(), is_shiki_input(), keep_relevant_paths(), main(), parse_args(), run_command() (+4 more)

### Community 29 - "dr"
Cohesion: 0.24
Nodes (8): dr(), c(), e(), o(), r(), Ir(), ki(), xi()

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
Cohesion: 0.14
Nodes (18): $a(), d(), Ca(), _collectInjections(), createOnigString(), fa(), getExternalGrammar(), getInjections() (+10 more)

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
Cohesion: 0.17
Nodes (10): get_rss_returns_xml_content_type(), Content, ContentLoadError, Parse, Read, empty_database(), reload_swaps_content_and_keeps_old_on_error(), sample_home() (+2 more)

### Community 38 - "monofolio"
Cohesion: 0.12
Nodes (15): context, dockerfile, CONTENT_DB_PATH, LEPTOS_SITE_ADDR, MEDIA_PATH, TRACKING_SCRIPT_SRC, TRACKING_SITE_ID, build (+7 more)

### Community 39 - "loadLanguage"
Cohesion: 0.14
Nodes (14): addGrammar(), _doLoadSingleGrammar(), getGrammar(), _grammarForScopeName(), hasCurrentInjections(), loadGrammar(), _loadGrammar(), loadGrammarWithConfiguration() (+6 more)

### Community 40 - "render_heading"
Cohesion: 0.20
Nodes (12): render_heading(), extract_text(), heading_anchor_id(), MarkdownHashScroll(), MarkdownRenderer(), MarkdownWithToc(), render_children(), slugify() (+4 more)

### Community 41 - "steps"
Cohesion: 0.07
Nodes (33): name, permissions, runs-on, steps, name, permissions, runs-on, steps (+25 more)

### Community 42 - "timeline.rs"
Cohesion: 0.21
Nodes (5): UiIcon(), entry_description(), entry_title(), timeline_icon_type(), HistoryEntryResponse

### Community 43 - "check-workspace-deps.py"
Cohesion: 0.29
Nodes (5): collect_workspace_dependency_uses(), dep_keys_with_workspace_true(), main(), read_toml(), resolve_member_manifests()

### Community 44 - "Home Page - Developer Guide"
Cohesion: 0.14
Nodes (13): Adding / Updating Translations, Architecture, Development Hot Reload, Editing `contents/home.yaml`, Goals, `history[]` entry fields, Home Page - Developer Guide, i18n Language Toggle (+5 more)

### Community 45 - "page.rs"
Cohesion: 0.22
Nodes (8): find_page(), get_page(), get_page_returns_200_when_found(), get_page_returns_404_when_missing(), page_response_from_entry(), sample_database(), ContentDatabaseStatusResponse, ContentDatabase

### Community 46 - "RenderMarkdownNode"
Cohesion: 0.17
Nodes (7): render_hard_break(), render_soft_break(), render_link(), render_list(), render_list_item(), RenderMarkdownNode(), render_rule()

### Community 47 - "da"
Cohesion: 0.22
Nodes (10): createFromParsedTheme(), createFromRawTheme(), da(), _doInsertHere(), fc(), insert(), Jc(), ta() (+2 more)

### Community 48 - "workflows/deps.yaml"
Cohesion: 0.08
Nodes (30): if, runs-on, steps, env, GITHUB_TOKEN, jobs, cve-diff, outdated (+22 more)

### Community 49 - "database/rss.rs"
Cohesion: 0.20
Nodes (15): main(), parse_args(), write_file_atomically(), blog_link_from_handle(), bundle_at(), days_from_civil(), escape_xml_strips_invalid_control_chars(), escapes_xml_sensitive_characters_in_rss_fields() (+7 more)

### Community 50 - "main.rs"
Cohesion: 0.16
Nodes (8): build_content_security_policy(), build_sitemap_xml(), get_sitemap(), main(), reload_content_on_change(), sitemap_contains_static_and_content_urls(), api_v1_scope(), Data

### Community 51 - "Language"
Cohesion: 0.16
Nodes (14): format_display_date(), load_lang_from_storage(), persist_language(), provide_i18n(), save_lang_to_storage(), toggle_language(), EN, FR (+6 more)

### Community 52 - "ContentDatabaseError"
Cohesion: 0.11
Nodes (23): extract_icomoon_symbol(), GlobalContext, parse_bg_color(), parse_text_color(), preload_icomoon_symbol(), preload_image_resource(), render_miniature_core(), svg_white_filter() (+15 more)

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
Cohesion: 0.16
Nodes (17): breadcrumb(), breadcrumb_links_folders_that_are_pages(), ContentHandlePage(), DocLink, find_doc_href_for_techno(), find_doc_neighbors(), HeaderImageSource, Icomoon (+9 more)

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
Cohesion: 0.12
Nodes (12): collect_markdown_files(), git_history_dates(), infer_kind(), is_technology_doc_handle(), now_unix(), reject_duplicate_handles(), segment_to_title(), sidebar_to_items() (+4 more)

### Community 65 - "ji"
Cohesion: 0.33
Nodes (6): ap(), ec(), ji(), Nt(), Qi(), tc()

### Community 66 - "Goal"
Cohesion: 0.25
Nodes (7): Deploy flow, Deployment flow, Github Events to listen, Goal, Tasks, Test, Test flow

### Community 67 - "build.yaml"
Cohesion: 0.25
Nodes (7): concurrency, cancel-in-progress, group, env, REGISTRY, jobs, name

### Community 68 - "constructor"
Cohesion: 0.11
Nodes (22): aa(), addLanguage(), Ao(), ba(), bn(), c(), o(), r() (+14 more)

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

### Community 86 - "compileAG"
Cohesion: 0.50
Nodes (5): collectPatterns(), compile(), compileAG(), _getCachedCompiledPatterns(), _resolveAnchors()

### Community 89 - "Qr"
Cohesion: 0.73
Nodes (6): Qr(), c(), e(), i(), o(), t()

### Community 94 - "DocSidebarItem"
Cohesion: 0.16
Nodes (11): chevron(), collect_active_path_folders(), DocsLayout(), render_doc_tree(), tree_roots(), flatten_doc_index(), DocSidebarItem, DocSidebarItemKind (+3 more)

### Community 95 - "allowBuilds"
Cohesion: 0.40
Nodes (4): allowBuilds, esbuild, @parcel/watcher, minimumReleaseAge

### Community 96 - "P"
Cohesion: 0.06
Nodes (47): AbsenceFunction(), Ae(), a(), i(), Backreference(), _c(), CharacterClass(), CharacterClassRange() (+39 more)

### Community 103 - "SocialIconType"
Cohesion: 0.29
Nodes (9): social_icon_type(), SocialIconType, Bluesky, Builtin, Gitea, Icomoon, Media, Minia (+1 more)

### Community 172 - "tasks"
Cohesion: 0.11
Nodes (18): cmds, desc, cmds, desc, cmds, desc, task, cmds (+10 more)

### Community 176 - "Security Policy"
Cohesion: 0.25
Nodes (7): Disclosure, Reporting a vulnerability, Safe harbour, Scope, Security Policy, Supported versions, What happens next

### Community 179 - "MarkdownNode"
Cohesion: 0.48
Nodes (5): append_code_text(), clean_language(), extract_code_title(), highlight_code_blocks(), render_code_block()

### Community 186 - "pt"
Cohesion: 0.29
Nodes (7): Bc(), Character(), de(), Hc(), pc(), pt(), up()

## Knowledge Gaps
- **52 isolated node(s):** `ui`, `Bluesky`, `Gitea`, `Icomoon`, `Missing` (+47 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1064 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **134 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `use_translations()` connect `prelude` to `stack_map.rs`, `use_language`, `render_heading`, `timeline.rs`, `navbar.rs`, `hero.rs`, `seo.rs`, `MarkdownNode`, `Language`, `projects.rs`, `technologies.rs`, `content.rs`, `DocSidebarItem`?**
  _High betweenness centrality (0.014) - this node is a cross-community bridge._
- **Are the 36 inferred relationships involving `use_translations()` (e.g. with `About()` and `DinoGame()`) actually correct?**
  _`use_translations()` has 36 INFERRED edges - model-reasoned connections that need verification._
- **What connects `ui`, `Bluesky`, `Gitea` to the rest of the system?**
  _52 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `shiki.bundle.js` be split into smaller, more focused modules?**
  _Cohesion score 0.016265248670628715 - nodes in this community are weakly interconnected._
- **Why does `ContentDatabaseError` connect `ContentDatabaseError` to `build.rs`, `miniature/mod.rs`, `content/src/markdown.rs`, `ContentDatabaseError`, `database/rss.rs`, `generate_miniature_for_entry`, `build.rs`?**
  _High betweenness centrality (0.008) - this node is a cross-community bridge._
- **Are the 17 inferred relationships involving `build_content_database()` (e.g. with `parse_markdown_document()` and `build_content_database_and_bundle()`) actually correct?**
  _`build_content_database()` has 17 INFERRED edges - model-reasoned connections that need verification._
- **Should `miniature/mod.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0700354609929078 - nodes in this community are weakly interconnected._
