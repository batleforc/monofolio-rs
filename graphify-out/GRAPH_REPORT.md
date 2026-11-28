# Graph Report - monofolio-v2  (2026-11-28)

## Corpus Check
- 264 files · ~96,136 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 23 file(s) not represented in the graph (top: .toml 13, (none) 4, .graphify-bak 1)

## Summary
- 2474 nodes · 4310 edges · 231 communities (110 shown, 121 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 246 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `efaed48e`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- shiki.bundle.js
- miniature/mod.rs
- content/src/markdown.rs
- health.rs
- personal
- ContentDatabaseError
- nav.rs
- bt
- use_translations
- home.yaml
- tasks
- ie
- with
- navbar.rs
- pages/about.rs
- content_db.rs
- lt
- HomeResponse
- content/src/lib.rs
- spec
- spec
- trace/src/lib.rs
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
- docs.rs
- ContentStore
- monofolio
- loadLanguage
- MarkdownNode
- steps
- timeline.rs
- pages/about.rs
- Monofolio V2
- page.rs
- perf:report:compare
- da
- workflows/deps.yaml
- database/rss.rs
- public.rs
- main
- services/api.rs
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
- tasks
- steps
- build
- steps
- env
- monofolio-rs.md
- Idea
- Copilot instructions for this repository
- policies
- ci.yaml
- compileAG
- version:set
- Qr
- api/src/home.rs
- 01_warm_read.js
- includes
- tasks
- DocSidebarItem
- allowBuilds
- P
- CLAUDE.md
- 2.forgejo-kube-runner.md
- Xa
- rust-ui
- dev-hot-reload.sh
- SocialIconType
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
- init
- process-html.sh
- trace
- tasks
- model
- check
- im-back-baby.md
- Security Policy
- Homelab/index.md
- deps
- dev
- git/index.md
- vpn/index.md
- PlatformEngineering/index.md
- extension-vscode.md
- .trivyignore.yaml
- dev:content
- pt
- batlehub/index.md
- mise-en-place.md
- retour-usage.md
- ci-delegation-identites.md
- database/index.md
- dev-env/index.md
- infra/index.md
- introduction.md
- e2e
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
- gen:content
- gen
- gen:shiki
- perf
- security
- test

## God Nodes (most connected - your core abstractions)
1. `use_translations()` - 64 edges
2. `MarkdownNode` - 58 edges
3. `ContentDatabaseError` - 54 edges
4. `ContentDatabase` - 44 edges
5. `ProjectSummary` - 33 edges
6. `ContentEntry` - 32 edges
7. `build_content_database()` - 32 edges
8. `ContentStore` - 29 edges
9. `use_language()` - 25 edges
10. `Language` - 22 edges

## Surprising Connections (you probably didn't know these)
- `PageLinks()` --references--> `ContentLink`  [INFERRED]
  apps/frontend/src/pages/content.rs → libs/model/src/database.rs
- `main()` --references--> `PublicRoot`  [INFERRED]
  apps/frontend/src/main.rs → libs/api/src/public.rs
- `get_sitemap()` --references--> `ContentStore`  [INFERRED]
  apps/frontend/src/main.rs → libs/api/src/store.rs
- `reload_content_on_change()` --references--> `ContentStore`  [INFERRED]
  apps/frontend/src/main.rs → libs/api/src/store.rs
- `with_db()` --references--> `ContentDatabase`  [INFERRED]
  apps/frontend/src/services/api.rs → libs/model/src/database.rs

## Import Cycles
- 1-file cycle: `apps/frontend/src/components/navbar.rs -> apps/frontend/src/components/navbar.rs`
- 1-file cycle: `apps/frontend/src/seo.rs -> apps/frontend/src/seo.rs`
- 1-file cycle: `apps/frontend/src/main.rs -> apps/frontend/src/main.rs`
- 1-file cycle: `libs/content/src/database/assets.rs -> libs/content/src/database/assets.rs`
- 2-file cycle: `libs/content/src/lib.rs -> libs/content/src/markdown.rs -> libs/content/src/lib.rs`
- 2-file cycle: `libs/content/src/lib.rs -> libs/content/src/post.rs -> libs/content/src/lib.rs`
- 2-file cycle: `libs/content/src/config.rs -> libs/content/src/lib.rs -> libs/content/src/config.rs`
- 2-file cycle: `libs/content/src/database/build.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/build.rs`
- 2-file cycle: `libs/model/src/home.rs -> libs/model/src/lib.rs -> libs/model/src/home.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/paragraph.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/strong.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/table.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/toc.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/blockquote.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/blockquote.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/container.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/container.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/emphasis.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/emphasis.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/footnote.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/footnote.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/heading.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/heading.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/link.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/link.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/list.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/list.rs`

## Communities (231 total, 121 thin omitted)

### Community 0 - "shiki.bundle.js"
Cohesion: 0.02
Nodes (28): Co(), compileWhile(), compileWhileAG(), _equals(), fi(), getBinaryResult(), _getCachedCompiledWhilePatterns(), getResult() (+20 more)

### Community 1 - "miniature/mod.rs"
Cohesion: 0.06
Nodes (29): Node.js, main(), parse_args(), BG, FG, INTER_FONT, main(), MUTED (+21 more)

### Community 2 - "content/src/markdown.rs"
Cohesion: 0.10
Nodes (29): append_ast_node(), ast_node_from_tag(), AstFrame, Node, collect_headings(), container_node(), converts_media_handle_in_markdown_body(), extracts_markdown_headings_for_sidebar() (+21 more)

### Community 3 - "health.rs"
Cohesion: 0.14
Nodes (9): ApiDoc, health(), ready(), ready_is_200_with_content(), ready_is_503_on_empty_content(), v1_scope_mounts_and_documents_routes(), get_rss_returns_xml_content_type(), empty_database() (+1 more)

### Community 4 - "personal"
Cohesion: 0.04
Nodes (46): certifications, date, issuer, name, education, degree, description, endDate (+38 more)

### Community 5 - "ContentDatabaseError"
Cohesion: 0.07
Nodes (51): collect_cv_refs_in_yaml(), collect_non_history_media_refs_in_home_yaml(), copy_media_file(), create_parent_dir(), process_home_yaml_media_for_bundle(), process_markdown_media_for_bundle(), process_mermaid_codeblocks_for_bundle(), process_mermaid_codeblocks_for_bundle_with() (+43 more)

### Community 6 - "nav.rs"
Cohesion: 0.13
Nodes (33): node(), apply_technology_item(), blog_nav_matches_timeline(), build_blog_nav(), build_doc_sidebar(), build_doc_stack(), build_projects_nav(), build_search_index() (+25 more)

### Community 7 - "bt"
Cohesion: 0.10
Nodes (33): as(), bt(), debugName(), dt(), Et(), fm(), Gc(), Io() (+25 more)

### Community 8 - "use_translations"
Cohesion: 0.10
Nodes (15): About(), DinoGame(), NavBar(), Timeline(), use_language(), use_translations(), App(), BlogReferencePage() (+7 more)

### Community 9 - "home.yaml"
Cohesion: 0.06
Nodes (33): contactAvailability, contactAvailabilityEn, contactEmail, contactLocation, coverTitle, coverTitleEn, currentWork, cvUrl (+25 more)

### Community 10 - "tasks"
Cohesion: 0.29
Nodes (7): cmds, desc, cmds, desc, tasks, build, lint

### Community 11 - "ie"
Cohesion: 0.07
Nodes (28): ai(), Assertion(), be(), Bo(), CharacterSet(), D(), di(), en() (+20 more)

### Community 12 - "with"
Cohesion: 0.05
Nodes (37): concurrency, cancel-in-progress, group, name, runs-on, steps, env, GITHUB_TOKEN (+29 more)

### Community 13 - "navbar.rs"
Cohesion: 0.29
Nodes (7): filter_search_results(), nav_active_state(), NAV_ITEMS, nav_matches(), NavItem, static_search_entries(), SearchEntry

### Community 14 - "pages/about.rs"
Cohesion: 0.15
Nodes (5): SiteFooter(), ErrorScreen(), LoadingScreen(), increment_not_found_counter(), NotFoundPage()

### Community 15 - "content_db.rs"
Cohesion: 0.21
Nodes (4): get_content_database_status(), get_content_database_status_returns_json(), sample_database(), public_root_not_found()

### Community 16 - "lt"
Cohesion: 0.18
Nodes (17): lt(), b(), d(), k(), l(), m(), p(), r() (+9 more)

### Community 17 - "HomeResponse"
Cohesion: 0.18
Nodes (7): build_person_json_ld(), canonical_url(), canonical_url_handles_root_and_paths(), DEFAULT_OG_IMAGE, person_json_ld_contains_required_fields(), PersonJsonLd(), StaticPageSeo()

### Community 18 - "content/src/lib.rs"
Cohesion: 0.08
Nodes (43): sample_home(), default_config_has_expected_values(), SiteConfig, infer_kind(), MarkdownDocument, MarkdownMeta, MarkdownSpec, MindmapMeta (+35 more)

### Community 19 - "spec"
Cohesion: 0.08
Nodes (26): actions, default, autodiscovery, actionid, crawlers, scmid, dockerfile, kind (+18 more)

### Community 20 - "spec"
Cohesion: 0.08
Nodes (26): actions, forgejo, autodiscovery, actionid, crawlers, groupby, scmid, cargo (+18 more)

### Community 21 - "trace/src/lib.rs"
Cohesion: 0.12
Nodes (7): Context, get_resource(), init_metrics(), init_traces(), shutdown_tracing(), start_tracing(), TracingOutput

### Community 22 - "spec"
Cohesion: 0.08
Nodes (25): actions, default, autodiscovery, actionid, crawlers, scmid, npm, kind (+17 more)

### Community 23 - "package.json"
Cohesion: 0.08
Nodes (28): LANGS, lineNumberTransformer, dependencies, tailwindcss@^4.3.5, @tailwindcss/cli@^4.3.5, devDependencies, @axe-core/playwright@^4.14.1, esbuild@^0.28.2 (+20 more)

### Community 24 - "steps"
Cohesion: 0.09
Nodes (22): GITHUB_TOKEN, jobs, updatecli, name, on, push, schedule, workflow_dispatch (+14 more)

### Community 25 - "projects.rs"
Cohesion: 0.05
Nodes (73): ArticleItem(), Branch, branch(), build_journal(), builds_tree_and_derives_statuses(), children_of(), explicit_status(), filter_status() (+65 more)

### Community 26 - "technologies.rs"
Cohesion: 0.17
Nodes (18): branch_has_only_technology_children(), branch_technology_count(), count_visible_technologies(), decode_query_component(), encode_query_component(), filter_technology_tree(), node_matches_query(), read_search_query_from_url() (+10 more)

### Community 27 - "build.rs"
Cohesion: 0.12
Nodes (34): build_content_database(), git_history_dates(), handle_from_relative_path(), is_technology_doc_handle(), now_unix(), reject_duplicate_handles(), segment_to_title(), sidebar_to_items() (+26 more)

### Community 28 - "content-watch.rs"
Cohesion: 0.11
Nodes (17): collect_workspace_dependency_uses(), dep_keys_with_workspace_true(), main(), read_toml(), resolve_member_manifests(), event_paths(), exit_with(), is_generated_path() (+9 more)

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

### Community 36 - "docs.rs"
Cohesion: 0.14
Nodes (13): StackMap(), StackStrip(), format_display_date(), formats_per_language(), returns_input_when_not_a_date(), icomoon_symbol_url(), media_url(), resolves_media_references() (+5 more)

### Community 37 - "ContentStore"
Cohesion: 0.17
Nodes (9): get_rss(), Content, ContentLoadError, Parse, Read, ContentStore, reload_swaps_content_and_keeps_old_on_error(), test_store_with_home() (+1 more)

### Community 38 - "monofolio"
Cohesion: 0.12
Nodes (15): context, dockerfile, CONTENT_DB_PATH, LEPTOS_SITE_ADDR, MEDIA_PATH, TRACKING_SCRIPT_SRC, TRACKING_SITE_ID, build (+7 more)

### Community 39 - "loadLanguage"
Cohesion: 0.14
Nodes (14): addGrammar(), _doLoadSingleGrammar(), getGrammar(), _grammarForScopeName(), hasCurrentInjections(), loadGrammar(), _loadGrammar(), loadGrammarWithConfiguration() (+6 more)

### Community 40 - "MarkdownNode"
Cohesion: 0.06
Nodes (38): render_blockquote(), render_hard_break(), render_soft_break(), append_code_text(), clean_language(), extract_code_title(), highlight_code_blocks(), render_code_block() (+30 more)

### Community 41 - "steps"
Cohesion: 0.07
Nodes (33): name, permissions, runs-on, steps, name, permissions, runs-on, steps (+25 more)

### Community 42 - "timeline.rs"
Cohesion: 0.19
Nodes (5): UiIcon(), entry_description(), entry_title(), timeline_icon_type(), HistoryEntryResponse

### Community 43 - "pages/about.rs"
Cohesion: 0.16
Nodes (15): Hero(), social_icon_type(), SocialIconButton(), SocialIconType, Bluesky, Builtin, Gitea, Icomoon (+7 more)

### Community 44 - "Monofolio V2"
Cohesion: 0.18
Nodes (10): `contents/home.yaml`, Deploy and release, Getting started, Layout, Monofolio V2, Quality gates, Running the image, Stack (+2 more)

### Community 45 - "page.rs"
Cohesion: 0.26
Nodes (6): find_page(), get_page(), get_page_returns_200_when_found(), get_page_returns_404_when_missing(), page_response_from_entry(), sample_database()

### Community 46 - "perf:report:compare"
Cohesion: 0.08
Nodes (24): cmd, for, var, cmds, desc, requires, vars, cmds (+16 more)

### Community 47 - "da"
Cohesion: 0.22
Nodes (10): createFromParsedTheme(), createFromRawTheme(), da(), _doInsertHere(), fc(), insert(), Jc(), ta() (+2 more)

### Community 48 - "workflows/deps.yaml"
Cohesion: 0.08
Nodes (30): if, runs-on, steps, env, GITHUB_TOKEN, jobs, cve-diff, outdated (+22 more)

### Community 49 - "database/rss.rs"
Cohesion: 0.16
Nodes (19): build_sitemap_xml(), get_robots(), get_sitemap(), sitemap_contains_static_and_content_urls(), write_file_atomically(), blog_link_from_handle(), bundle_at(), days_from_civil() (+11 more)

### Community 50 - "public.rs"
Cohesion: 0.22
Nodes (12): absolute_path_returns_404(), absolute_path_with_drive_prefix_returns_404(), directory_target_returns_404(), double_encoded_parent_dir_return_404(), encoded_parent_dir_segments_return_404(), file_inside_root_is_served(), get_public_file(), parent_dir_segments_return_404() (+4 more)

### Community 51 - "main"
Cohesion: 0.29
Nodes (4): build_content_security_policy(), main(), reload_content_on_change(), api_v1_scope()

### Community 52 - "services/api.rs"
Cohesion: 0.33
Nodes (11): DocsReferencePage(), blog_nav(), doc_nav(), doc_stack(), fetch(), home(), page(), projects_nav() (+3 more)

### Community 53 - "tracing"
Cohesion: 0.20
Nodes (9): endpoint, env, mediaPath, port, tracing, additional, kind, level (+1 more)

### Community 54 - "Weebo GitOps"
Cohesion: 0.20
Nodes (9): Cloud Development Environment, Conclusion, Weebo 1.0 - Weebo 2.0 - 2018 => 2023, Weebo 3.0, Weebo 3.1, Weebo 3 - février 2021 => mai 2026, Weebo 4 - 1er Avril 2025 => Still going, Weebo 5 - 1er Avril 2026 => Still Going (+1 more)

### Community 55 - "on"
Cohesion: 0.18
Nodes (11): on, pull_request, push, schedule, workflow_dispatch, branches, paths, branches (+3 more)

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
Nodes (17): QuestPanel(), breadcrumb(), breadcrumb_links_folders_that_are_pages(), ContentHandlePage(), DocLink, find_doc_href_for_techno(), find_doc_neighbors(), HeaderImageSource (+9 more)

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

### Community 75 - "tasks"
Cohesion: 0.14
Nodes (14): task, cmds, internal, cmds, desc, cmds, desc, tasks (+6 more)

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

### Community 87 - "version:set"
Cohesion: 0.14
Nodes (13): task, vars, tasks, version:check, version:set, version, cmds, desc (+5 more)

### Community 89 - "Qr"
Cohesion: 0.73
Nodes (6): Qr(), c(), e(), i(), o(), t()

### Community 90 - "api/src/home.rs"
Cohesion: 0.29
Nodes (4): get_home(), get_home_returns_json(), home_response_from_config(), sample_config()

### Community 91 - "01_warm_read.js"
Cohesion: 0.33
Nodes (6): API, BASE_URL, PAGES, get(), options, warm_read()

### Community 92 - "includes"
Cohesion: 0.22
Nodes (8): flatten, taskfile, includes, coverage, release, flatten, taskfile, version

### Community 93 - "tasks"
Cohesion: 0.22
Nodes (8): cmds, desc, cmds, desc, tasks, e2e, e2e:install, version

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

### Community 157 - "init"
Cohesion: 0.50
Nodes (4): cmds, desc, silent, init

### Community 172 - "tasks"
Cohesion: 0.11
Nodes (18): cmds, desc, cmds, desc, cmds, desc, task, cmds (+10 more)

### Community 173 - "model"
Cohesion: 0.67
Nodes (3): api, content, model

### Community 174 - "check"
Cohesion: 0.67
Nodes (3): cmds, desc, check

### Community 176 - "Security Policy"
Cohesion: 0.25
Nodes (7): Disclosure, Reporting a vulnerability, Safe harbour, Scope, Security Policy, Supported versions, What happens next

### Community 178 - "deps"
Cohesion: 0.67
Nodes (3): flatten, taskfile, deps

### Community 179 - "dev"
Cohesion: 0.67
Nodes (3): cmds, desc, dev

### Community 185 - "dev:content"
Cohesion: 0.67
Nodes (3): cmds, desc, dev:content

### Community 186 - "pt"
Cohesion: 0.29
Nodes (7): Bc(), Character(), de(), Hc(), pc(), pt(), up()

### Community 195 - "e2e"
Cohesion: 0.67
Nodes (3): flatten, taskfile, e2e

### Community 231 - "gen:content"
Cohesion: 0.67
Nodes (3): cmds, desc, gen:content

### Community 232 - "gen"
Cohesion: 0.67
Nodes (3): deps, desc, gen

### Community 233 - "gen:shiki"
Cohesion: 0.67
Nodes (3): cmds, desc, gen:shiki

### Community 234 - "perf"
Cohesion: 0.67
Nodes (3): perf, flatten, taskfile

### Community 235 - "security"
Cohesion: 0.67
Nodes (3): security, flatten, taskfile

### Community 236 - "test"
Cohesion: 0.67
Nodes (3): test, cmds, desc

## Knowledge Gaps
- **53 isolated node(s):** `ui`, `Main`, `Product`, `Side`, `Bluesky` (+48 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1121 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **121 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MarkdownNode` connect `MarkdownNode` to `content/src/markdown.rs`, `content/src/lib.rs`, `build.rs`, `ContentDatabaseError`?**
  _High betweenness centrality (0.016) - this node is a cross-community bridge._
- **Are the 36 inferred relationships involving `use_translations()` (e.g. with `About()` and `DinoGame()`) actually correct?**
  _`use_translations()` has 36 INFERRED edges - model-reasoned connections that need verification._
- **What connects `ui`, `Main`, `Product` to the rest of the system?**
  _53 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `shiki.bundle.js` be split into smaller, more focused modules?**
  _Cohesion score 0.016265248670628715 - nodes in this community are weakly interconnected._
- **Why does `use_translations()` connect `use_translations` to `docs.rs`, `MarkdownNode`, `timeline.rs`, `pages/about.rs`, `navbar.rs`, `pages/about.rs`, `services/api.rs`, `projects.rs`, `technologies.rs`, `content.rs`, `DocSidebarItem`?**
  _High betweenness centrality (0.010) - this node is a cross-community bridge._
- **Should `miniature/mod.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05737704918032787 - nodes in this community are weakly interconnected._
- **Why does `HomeConfig` connect `content/src/lib.rs` to `miniature/mod.rs`, `pages/about.rs`, `ContentStore`?**
  _High betweenness centrality (0.009) - this node is a cross-community bridge._
