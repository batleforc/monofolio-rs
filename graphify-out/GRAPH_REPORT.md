# Graph Report - monofolio-v2  (2026-11-29)

## Corpus Check
- 274 files · ~98,614 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 24 file(s) not represented in the graph (top: .toml 13, (none) 4, .graphify-bak 1)

## Summary
- 2555 nodes · 4413 edges · 237 communities (114 shown, 123 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 246 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ded2b946`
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
- content/src/lib.rs
- home.yaml
- tasks
- ie
- with
- navbar.rs
- use_translations
- main.rs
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
- stack_map.rs
- ContentStore
- monofolio
- loadLanguage
- MarkdownNode
- steps
- model/src/home.rs
- pages/about.rs
- Monofolio V2
- page.rs
- perf:report:compare
- da
- workflows/deps.yaml
- database/rss.rs
- Language
- lint.rs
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
- ContentDatabaseError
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
- check-exception-expiry.sh
- compileAG
- version:set
- authoring.rs
- Qr
- tasks
- 01_warm_read.js
- includes
- tasks
- DocSidebarItemKind
- allowBuilds
- P
- CLAUDE.md
- 2.forgejo-kube-runner.md
- Xa
- rust-ui
- dev-hot-reload.sh
- resolve_entry_image_path
- SocialIconType
- Rédaction d'un article Monofolio
- frontmatter.json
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
- tasks
- model
- check
- im-back-baby.md
- Security Policy
- Homelab/index.md
- deps
- content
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
- coverage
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
- release
- lint

## God Nodes (most connected - your core abstractions)
1. `use_translations()` - 64 edges
2. `MarkdownNode` - 58 edges
3. `ContentDatabaseError` - 58 edges
4. `ContentDatabase` - 39 edges
5. `ProjectSummary` - 33 edges
6. `ContentStore` - 27 edges
7. `ContentEntry` - 26 edges
8. `use_language()` - 25 edges
9. `build_content_database()` - 23 edges
10. `Language` - 22 edges

## Surprising Connections (you probably didn't know these)
- `with_db()` --references--> `ContentDatabase`  [INFERRED]
  apps/frontend/src/services/api.rs → libs/model/src/database.rs
- `PageLinks()` --references--> `ContentLink`  [INFERRED]
  apps/frontend/src/pages/content.rs → libs/model/src/database.rs
- `svg_white_filter()` --references--> `Filters`  [INFERRED]
  libs/content/src/database/miniature/mod.rs → apps/frontend/src/pages/projects.rs
- `build_sitemap_xml()` --calls--> `escape_xml()`  [INFERRED]
  apps/frontend/src/main.rs → libs/model/src/lib.rs
- `main()` --calls--> `shutdown_tracing()`  [INFERRED]
  apps/frontend/src/main.rs → libs/trace/src/lib.rs

## Import Cycles
- 1-file cycle: `libs/content/src/database/assets.rs -> libs/content/src/database/assets.rs`
- 1-file cycle: `apps/frontend/src/components/navbar.rs -> apps/frontend/src/components/navbar.rs`
- 1-file cycle: `apps/frontend/src/main.rs -> apps/frontend/src/main.rs`
- 1-file cycle: `apps/frontend/src/seo.rs -> apps/frontend/src/seo.rs`
- 2-file cycle: `libs/content/src/lib.rs -> libs/content/src/markdown.rs -> libs/content/src/lib.rs`
- 2-file cycle: `libs/content/src/lib.rs -> libs/content/src/post.rs -> libs/content/src/lib.rs`
- 2-file cycle: `libs/content/src/database/lint.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/lint.rs`
- 2-file cycle: `libs/content/src/database/build.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/build.rs`
- 2-file cycle: `libs/content/src/database/bundle.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/bundle.rs`
- 2-file cycle: `libs/content/src/database/assets.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/assets.rs`
- 2-file cycle: `libs/content/src/config.rs -> libs/content/src/lib.rs -> libs/content/src/config.rs`
- 2-file cycle: `libs/model/src/home.rs -> libs/model/src/lib.rs -> libs/model/src/home.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/paragraph.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/strong.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/table.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/toc.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/blockquote.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/blockquote.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/container.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/container.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/emphasis.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/emphasis.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/footnote.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/footnote.rs`

## Communities (237 total, 123 thin omitted)

### Community 0 - "shiki.bundle.js"
Cohesion: 0.02
Nodes (28): Co(), compileWhile(), compileWhileAG(), _equals(), fi(), getBinaryResult(), _getCachedCompiledWhilePatterns(), getResult() (+20 more)

### Community 1 - "miniature/mod.rs"
Cohesion: 0.08
Nodes (15): Node.js, BG, FG, INTER_FONT, main(), MUTED, parse_args(), parse_bg() (+7 more)

### Community 2 - "content/src/markdown.rs"
Cohesion: 0.09
Nodes (36): append_ast_node(), ast_node_from_tag(), AstFrame, Node, collect_headings(), container_node(), converts_media_handle_in_markdown_body(), extracts_markdown_headings_for_sidebar() (+28 more)

### Community 3 - "public.rs"
Cohesion: 0.06
Nodes (27): build_content_security_policy(), main(), get_content_database_status(), get_content_database_status_returns_json(), sample_database(), ApiDoc, health(), ready() (+19 more)

### Community 4 - "personal"
Cohesion: 0.04
Nodes (46): certifications, date, issuer, name, education, degree, description, endDate (+38 more)

### Community 5 - "ContentDatabaseError"
Cohesion: 0.11
Nodes (23): collect_cv_refs_in_yaml(), collect_non_history_media_refs_in_home_yaml(), copy_media_file(), create_parent_dir(), process_home_yaml_media_for_bundle(), process_markdown_media_for_bundle(), process_mermaid_codeblocks_for_bundle(), process_mermaid_codeblocks_for_bundle_with() (+15 more)

### Community 6 - "nav.rs"
Cohesion: 0.14
Nodes (29): apply_technology_item(), blog_nav_matches_timeline(), build_blog_nav(), build_doc_sidebar(), build_doc_stack(), build_projects_nav(), build_search_index(), build_technology_mindmap() (+21 more)

### Community 7 - "bt"
Cohesion: 0.10
Nodes (33): as(), bt(), debugName(), dt(), Et(), fm(), Gc(), Io() (+25 more)

### Community 8 - "content/src/lib.rs"
Cohesion: 0.11
Nodes (18): default_config_has_expected_values(), SiteConfig, build_content_database_with(), collect_markdown_files(), git_history_dates(), handle_from_relative_path(), infer_kind(), is_technology_doc_handle() (+10 more)

### Community 9 - "home.yaml"
Cohesion: 0.06
Nodes (33): contactAvailability, contactAvailabilityEn, contactEmail, contactLocation, coverTitle, coverTitleEn, currentWork, cvUrl (+25 more)

### Community 10 - "tasks"
Cohesion: 0.20
Nodes (10): cmds, desc, cmds, desc, tasks, build, dev, test (+2 more)

### Community 11 - "ie"
Cohesion: 0.07
Nodes (28): ai(), Assertion(), be(), Bo(), CharacterSet(), D(), di(), en() (+20 more)

### Community 12 - "with"
Cohesion: 0.05
Nodes (37): concurrency, cancel-in-progress, group, name, runs-on, steps, env, GITHUB_TOKEN (+29 more)

### Community 13 - "navbar.rs"
Cohesion: 0.24
Nodes (8): filter_search_results(), nav_active_state(), NAV_ITEMS, nav_matches(), NavBar(), NavItem, static_search_entries(), SearchEntry

### Community 14 - "use_translations"
Cohesion: 0.09
Nodes (14): DinoGame(), SiteFooter(), use_translations(), App(), BlogReferencePage(), ContactPage(), increment_not_found_counter(), NotFoundPage() (+6 more)

### Community 15 - "main.rs"
Cohesion: 0.16
Nodes (5): build_sitemap_xml(), get_robots(), get_sitemap(), reload_content_on_change(), sitemap_contains_static_and_content_urls()

### Community 16 - "lt"
Cohesion: 0.18
Nodes (17): lt(), b(), d(), k(), l(), m(), p(), r() (+9 more)

### Community 17 - "HomeResponse"
Cohesion: 0.17
Nodes (8): build_person_json_ld(), canonical_url(), canonical_url_handles_root_and_paths(), DEFAULT_OG_IMAGE, person_json_ld_contains_required_fields(), PersonJsonLd(), StaticPageSeo(), SITE_URL

### Community 18 - "content/src/lib.rs"
Cohesion: 0.13
Nodes (25): find_page(), MindmapMeta, ApiErrorResponse, BlogSidebarEntry, ContentDatabaseStatusResponse, PageResponse, BlogTimelineEntry, ContentDatabase (+17 more)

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
Cohesion: 0.09
Nodes (49): ArticleItem(), Branch, branch(), build_journal(), builds_tree_and_derives_statuses(), children_of(), explicit_status(), filter_status() (+41 more)

### Community 26 - "technologies.rs"
Cohesion: 0.17
Nodes (18): branch_has_only_technology_children(), branch_technology_count(), count_visible_technologies(), decode_query_component(), encode_query_component(), filter_technology_tree(), node_matches_query(), read_search_query_from_url() (+10 more)

### Community 27 - "build.rs"
Cohesion: 0.19
Nodes (24): build_content_database(), finalize_content_output_bundle(), prepare_content_output_bundle(), builds_database_sidebar_and_timeline(), builds_technology_mindmap_entries_from_docs(), creates_output_bundle_with_required_files(), draft_blog_posts_excluded_from_timeline(), draft_preview_publishes_drafts_with_a_title_prefix() (+16 more)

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
Cohesion: 0.06
Nodes (36): concurrency, cancel-in-progress, group, CODE, GITHUB_TOKEN, PM_SHA256, PM_VERSION, VULN_MLAB_TOKEN (+28 more)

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
Cohesion: 0.12
Nodes (21): layer_label(), node(), Relation, relation(), Focused, Idle, Linked, relation_marks_both_directions() (+13 more)

### Community 37 - "ContentStore"
Cohesion: 0.13
Nodes (15): ready_is_200_with_content(), ready_is_503_on_empty_content(), v1_scope_mounts_and_documents_routes(), get_rss_returns_xml_content_type(), Content, ContentLoadError, Parse, Read (+7 more)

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

### Community 43 - "pages/about.rs"
Cohesion: 0.12
Nodes (17): About(), Hero(), SocialIconButton(), ErrorScreen(), LoadingScreen(), Timeline(), use_language(), AboutPage() (+9 more)

### Community 44 - "Monofolio V2"
Cohesion: 0.18
Nodes (10): `contents/home.yaml`, Deploy and release, Getting started, Layout, Monofolio V2, Quality gates, Running the image, Stack (+2 more)

### Community 45 - "page.rs"
Cohesion: 0.31
Nodes (5): get_page(), get_page_returns_200_when_found(), get_page_returns_404_when_missing(), page_response_from_entry(), sample_database()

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
Cohesion: 0.25
Nodes (14): write_file_atomically(), blog_link_from_handle(), bundle_at(), days_from_civil(), escape_xml_strips_invalid_control_chars(), escapes_xml_sensitive_characters_in_rss_fields(), rfc822_date(), rfc822_date_handles_iso_variants() (+6 more)

### Community 50 - "Language"
Cohesion: 0.10
Nodes (20): UiIcon(), entry_description(), entry_title(), timeline_icon_type(), format_display_date(), formats_per_language(), returns_input_when_not_a_date(), load_lang_from_storage() (+12 more)

### Community 51 - "lint.rs"
Cohesion: 0.18
Nodes (12): main(), check_url(), collect_urls(), KNOWN_FRONTMATTER_KEYS, lint_content(), LintIssue, MAX_DESCRIPTION_CHARS, reports_author_mistakes() (+4 more)

### Community 52 - "services/api.rs"
Cohesion: 0.24
Nodes (14): DocsReferencePage(), LATEST_COUNT, PATH_REPRODUCE, PATH_WORK, blog_nav(), doc_nav(), doc_stack(), fetch() (+6 more)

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
Nodes (30): permissions, runs-on, steps, runs-on, steps, jobs, audit, deny (+22 more)

### Community 57 - "list-codeblock-langs.mjs"
Cohesion: 0.20
Nodes (4): BASE_LANGS, collectMarkdownFiles(), LANG_MAP, SHIKI_ENTRY_PATH

### Community 58 - "_n"
Cohesion: 0.15
Nodes (12): _compilePatterns(), dn(), getCompiledRuleId(), Jo(), ma(), _n(), oo(), ot() (+4 more)

### Community 59 - "content.rs"
Cohesion: 0.09
Nodes (25): chevron(), collect_active_path_folders(), DocsLayout(), render_doc_tree(), tree_roots(), StackMap(), StackStrip(), breadcrumb() (+17 more)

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

### Community 64 - "ContentDatabaseError"
Cohesion: 0.09
Nodes (33): main(), parse_args(), build_content_database_and_bundle(), build_miniature_context(), doc_section_label(), extract_icomoon_symbol(), generate_miniature_for_entry(), GlobalContext (+25 more)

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

### Community 88 - "authoring.rs"
Cohesion: 0.18
Nodes (7): new_post_markdown(), new_post_parses_as_a_blog_draft(), slug_folds_french_accents_and_apostrophes(), slug_from_title(), main(), USAGE, slugify()

### Community 89 - "Qr"
Cohesion: 0.73
Nodes (6): Qr(), c(), e(), i(), o(), t()

### Community 90 - "tasks"
Cohesion: 0.17
Nodes (11): cmds, desc, cmds, desc, cmds, desc, tasks, lint:content (+3 more)

### Community 91 - "01_warm_read.js"
Cohesion: 0.33
Nodes (6): API, BASE_URL, PAGES, get(), options, warm_read()

### Community 92 - "includes"
Cohesion: 0.22
Nodes (8): flatten, taskfile, includes, e2e, security, flatten, taskfile, version

### Community 93 - "tasks"
Cohesion: 0.22
Nodes (8): cmds, desc, cmds, desc, tasks, e2e, e2e:install, version

### Community 94 - "DocSidebarItemKind"
Cohesion: 0.50
Nodes (4): DocSidebarItemKind, Folder, FolderWithIndex, Markdown

### Community 95 - "allowBuilds"
Cohesion: 0.40
Nodes (4): allowBuilds, esbuild, @parcel/watcher, minimumReleaseAge

### Community 96 - "P"
Cohesion: 0.06
Nodes (47): AbsenceFunction(), Ae(), a(), i(), Backreference(), _c(), CharacterClass(), CharacterClassRange() (+39 more)

### Community 102 - "resolve_entry_image_path"
Cohesion: 0.36
Nodes (6): is_svg_path(), MiniatureImageKind, IcomoonSymbol, Relative, portfolio_logo_path(), resolve_entry_image_path()

### Community 103 - "SocialIconType"
Cohesion: 0.13
Nodes (19): social_icon_type(), SocialIconType, Bluesky, Builtin, Gitea, Icomoon, Minia, icomoon_symbol_url() (+11 more)

### Community 104 - "Rédaction d'un article Monofolio"
Cohesion: 0.29
Nodes (6): Déroulé, Front matter, Markdown pris en charge, Relire un brouillon, Rédaction d'un article Monofolio, Voix et style de l'auteur

### Community 105 - "frontmatter.json"
Cohesion: 0.29
Nodes (6): frontMatter.content.pageFolders, frontMatter.content.publicFolder, frontMatter.preview.host, frontMatter.taxonomy.contentTypes, frontMatter.taxonomy.dateFormat, $schema

### Community 157 - "init"
Cohesion: 0.50
Nodes (4): cmds, desc, silent, init

### Community 172 - "tasks"
Cohesion: 0.09
Nodes (21): cmds, desc, cmds, desc, cmds, desc, cmds, desc (+13 more)

### Community 173 - "model"
Cohesion: 0.50
Nodes (5): api, content, frontend, model, trace

### Community 174 - "check"
Cohesion: 0.67
Nodes (3): cmds, desc, check

### Community 176 - "Security Policy"
Cohesion: 0.25
Nodes (7): Disclosure, Reporting a vulnerability, Safe harbour, Scope, Security Policy, Supported versions, What happens next

### Community 178 - "deps"
Cohesion: 0.67
Nodes (3): flatten, taskfile, deps

### Community 179 - "content"
Cohesion: 0.67
Nodes (3): flatten, taskfile, content

### Community 185 - "dev:content"
Cohesion: 0.67
Nodes (3): cmds, desc, dev:content

### Community 186 - "pt"
Cohesion: 0.29
Nodes (7): Bc(), Character(), de(), Hc(), pc(), pt(), up()

### Community 195 - "coverage"
Cohesion: 0.67
Nodes (3): flatten, taskfile, coverage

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

### Community 235 - "release"
Cohesion: 0.67
Nodes (3): release, flatten, taskfile

### Community 236 - "lint"
Cohesion: 0.67
Nodes (3): cmds, desc, lint

## Knowledge Gaps
- **55 isolated node(s):** `Error`, `Warning`, `ui`, `Bluesky`, `Gitea` (+50 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1156 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **123 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `ContentDatabase` connect `content/src/lib.rs` to `ContentDatabaseError`, `miniature/mod.rs`, `ContentStore`, `nav.rs`, `ContentDatabaseError`, `page.rs`, `main.rs`, `database/rss.rs`, `services/api.rs`, `build.rs`?**
  _High betweenness centrality (0.017) - this node is a cross-community bridge._
- **Are the 36 inferred relationships involving `use_translations()` (e.g. with `About()` and `DinoGame()`) actually correct?**
  _`use_translations()` has 36 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Error`, `Warning`, `ui` to the rest of the system?**
  _55 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `shiki.bundle.js` be split into smaller, more focused modules?**
  _Cohesion score 0.016265248670628715 - nodes in this community are weakly interconnected._
- **Why does `MarkdownNode` connect `MarkdownNode` to `content/src/lib.rs`, `content/src/markdown.rs`, `lint.rs`, `ContentDatabaseError`?**
  _High betweenness centrality (0.017) - this node is a cross-community bridge._
- **Should `miniature/mod.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07862679955703211 - nodes in this community are weakly interconnected._
- **Why does `use_translations()` connect `use_translations` to `stack_map.rs`, `MarkdownNode`, `pages/about.rs`, `navbar.rs`, `Language`, `services/api.rs`, `projects.rs`, `technologies.rs`, `content.rs`?**
  _High betweenness centrality (0.017) - this node is a cross-community bridge._
