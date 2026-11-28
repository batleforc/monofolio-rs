# Graph Report - monofolio-v2  (2026-11-28)

## Corpus Check
- 201 files · ~83,500 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 22 file(s) not represented in the graph (top: .toml 12, (none) 4, .graphify-bak 1)

## Summary
- 2148 nodes · 3736 edges · 182 communities (95 shown, 87 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 209 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `faa65ece`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- shiki.bundle.js
- miniature/mod.rs
- markdown.rs
- P
- personal
- ContentDatabaseError
- nav.rs
- bt
- Language
- home.yaml
- tasks
- ie
- use_translations
- pages/home.rs
- pages/about.rs
- content_db.rs
- lt
- content/src/lib.rs
- content.rs
- spec
- spec
- trace/src/lib.rs
- spec
- package.json
- steps
- ContentDatabaseError
- technologies.rs
- build.rs
- content-watch.rs
- database/mod.rs
- tasks
- with
- Monofolio V2 UI Design Guide
- _tokenize
- with
- bs
- HomeConfig
- ContentStore
- monofolio
- loadLanguage
- render_heading
- steps
- prelude
- projects.rs
- Home Page - Developer Guide
- page.rs
- render_html
- services/api.rs
- workflows/deps.yaml
- database/rss.rs
- check-workspace-deps.py
- markdown/mod.rs
- content/src/lib.rs
- tracing
- Weebo GitOps
- on
- permissions
- list-codeblock-langs.mjs
- _n
- Rp
- manifest.json
- Déploiement de Forgejo
- with
- github
- pt
- constructor
- Goal
- build.yaml
- bn
- render_code_block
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
- render_inline_code
- render_container
- render_emphasis
- Qr
- render_paragraph
- render_strong
- render_table
- render_text
- compileAG
- allowBuilds
- Lo
- CLAUDE.md
- 2.forgejo-kube-runner.md
- Xa
- rust-ui
- dev-hot-reload.sh
- 2026-11-27T19-46-28Z__apps-frontend.md
- render_image
- main.rs
- da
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
- api/src/home.rs
- process-html.sh
- trace
- tasks
- Na
- 2026-11-27T17-04-07Z__apps-frontend.md
- UiIcon
- Security Policy
- pathbuf
- RenderMarkdownNode
- DocSidebarItemKind
- config.rs
- .trivyignore.yaml

## God Nodes (most connected - your core abstractions)
1. `ContentDatabaseError` - 54 edges
2. `use_translations()` - 48 edges
3. `ContentDatabase` - 32 edges
4. `build_content_database()` - 29 edges
5. `ContentStore` - 26 edges
6. `ContentEntry` - 25 edges
7. `use_language()` - 22 edges
8. `RenderMarkdownNode()` - 22 edges
9. `MarkdownNode` - 21 edges
10. `HomeResponse` - 20 edges

## Surprising Connections (you probably didn't know these)
- `get_sitemap()` --references--> `ContentStore`  [INFERRED]
  apps/frontend/src/main.rs → libs/api/src/store.rs
- `reload_content_on_change()` --references--> `ContentStore`  [INFERRED]
  apps/frontend/src/main.rs → libs/api/src/store.rs
- `with_db()` --references--> `ContentDatabase`  [INFERRED]
  apps/frontend/src/services/api.rs → libs/model/src/database.rs
- `Hero()` --references--> `HomeResponse`  [EXTRACTED]
  apps/frontend/src/components/hero.rs → libs/model/src/api.rs
- `filter_search_results()` --references--> `SearchEntry`  [EXTRACTED]
  apps/frontend/src/components/navbar.rs → libs/model/src/api.rs

## Import Cycles
- 1-file cycle: `apps/frontend/src/components/navbar.rs -> apps/frontend/src/components/navbar.rs`
- 1-file cycle: `apps/frontend/src/seo.rs -> apps/frontend/src/seo.rs`
- 1-file cycle: `apps/frontend/src/main.rs -> apps/frontend/src/main.rs`
- 1-file cycle: `libs/content/src/database/assets.rs -> libs/content/src/database/assets.rs`
- 2-file cycle: `libs/content/src/lib.rs -> libs/content/src/markdown.rs -> libs/content/src/lib.rs`
- 2-file cycle: `libs/content/src/lib.rs -> libs/content/src/post.rs -> libs/content/src/lib.rs`
- 2-file cycle: `libs/content/src/database/build.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/build.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/toc.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/paragraph.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/strong.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/table.rs -> apps/frontend/src/components/markdown/mod.rs`
- 2-file cycle: `libs/content/src/config.rs -> libs/content/src/lib.rs -> libs/content/src/config.rs`
- 2-file cycle: `libs/content/src/database/assets.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/assets.rs`
- 2-file cycle: `libs/content/src/database/bundle.rs -> libs/content/src/database/mod.rs -> libs/content/src/database/bundle.rs`
- 2-file cycle: `libs/model/src/home.rs -> libs/model/src/lib.rs -> libs/model/src/home.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/link.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/link.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/list.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/list.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/heading.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/heading.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/blockquote.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/blockquote.rs`
- 2-file cycle: `apps/frontend/src/components/markdown/container.rs -> apps/frontend/src/components/markdown/mod.rs -> apps/frontend/src/components/markdown/container.rs`

## Communities (182 total, 87 thin omitted)

### Community 0 - "shiki.bundle.js"
Cohesion: 0.02
Nodes (24): Co(), compileWhile(), compileWhileAG(), _equals(), fi(), getBinaryResult(), _getCachedCompiledWhilePatterns(), getResult() (+16 more)

### Community 1 - "miniature/mod.rs"
Cohesion: 0.06
Nodes (32): Node.js, BG, FG, INTER_FONT, main(), MUTED, parse_args(), parse_bg() (+24 more)

### Community 2 - "markdown.rs"
Cohesion: 0.13
Nodes (26): append_ast_node(), ast_node_from_tag(), AstFrame, Node, collect_headings(), container_node(), converts_media_handle_in_markdown_body(), extracts_markdown_headings_for_sidebar() (+18 more)

### Community 3 - "P"
Cohesion: 0.07
Nodes (41): AbsenceFunction(), Assertion(), Backreference(), be(), _c(), CharacterClass(), CharacterClassRange(), CharacterSet() (+33 more)

### Community 4 - "personal"
Cohesion: 0.04
Nodes (46): certifications, date, issuer, name, education, degree, description, endDate (+38 more)

### Community 5 - "ContentDatabaseError"
Cohesion: 0.12
Nodes (14): collect_cv_refs_in_yaml(), collect_non_history_media_refs_in_home_yaml(), copy_media_file(), create_parent_dir(), process_home_yaml_media_for_bundle(), render_mermaid_with_renderer(), rendered_mermaid_svg_uses_renderer_aligned_text_metrics(), replace_mermaid_blocks_in_nodes() (+6 more)

### Community 6 - "nav.rs"
Cohesion: 0.16
Nodes (25): apply_technology_item(), blog_nav_matches_timeline(), build_blog_nav(), build_doc_sidebar(), build_projects_nav(), build_search_index(), build_technology_mindmap(), doc_sidebar_item_from() (+17 more)

### Community 7 - "bt"
Cohesion: 0.07
Nodes (41): as(), bt(), cn(), debugName(), dr(), c(), e(), o() (+33 more)

### Community 8 - "Language"
Cohesion: 0.16
Nodes (14): load_lang_from_storage(), persist_language(), provide_i18n(), save_lang_to_storage(), toggle_language(), use_language(), EN, FR (+6 more)

### Community 9 - "home.yaml"
Cohesion: 0.06
Nodes (33): contactAvailability, contactAvailabilityEn, contactEmail, contactLocation, coverTitle, coverTitleEn, currentWork, cvUrl (+25 more)

### Community 10 - "tasks"
Cohesion: 0.05
Nodes (40): cmds, desc, cmds, desc, flatten, taskfile, cmds, cmds (+32 more)

### Community 11 - "ie"
Cohesion: 0.08
Nodes (24): ai(), Bo(), D(), di(), en(), Er(), Ho(), hs() (+16 more)

### Community 12 - "use_translations"
Cohesion: 0.11
Nodes (14): DinoGame(), SiteFooter(), nav_active_state(), NAV_ITEMS, nav_matches(), NavBar(), NavItem, ErrorScreen() (+6 more)

### Community 13 - "pages/home.rs"
Cohesion: 0.17
Nodes (12): About(), entry_description(), entry_title(), Timeline(), timeline_icon_type(), HomeContent(), HomePage(), LAST_PROJECTS_COUNT (+4 more)

### Community 14 - "pages/about.rs"
Cohesion: 0.11
Nodes (23): Hero(), social_icon_type(), SocialIconButton(), SocialIconType, Bluesky, Builtin, Gitea, Icomoon (+15 more)

### Community 15 - "content_db.rs"
Cohesion: 0.12
Nodes (8): get_content_database_status(), get_content_database_status_returns_json(), sample_database(), ApiDoc, health(), public_root_not_found(), get_rss(), get_rss_returns_xml_content_type()

### Community 16 - "lt"
Cohesion: 0.30
Nodes (10): lt(), b(), d(), k(), l(), m(), p(), r() (+2 more)

### Community 17 - "content/src/lib.rs"
Cohesion: 0.16
Nodes (18): find_page(), ApiErrorResponse, BlogSidebarEntry, ContentDatabaseStatusResponse, BlogTimelineEntry, ContentDatabase, ContentDates, ContentEntry (+10 more)

### Community 18 - "content.rs"
Cohesion: 0.12
Nodes (18): collect_active_path_folders(), render_doc_tree(), ContentHandlePage(), DocLink, find_doc_href_for_techno(), find_doc_neighbors(), flatten_doc_index(), HeaderImageSource (+10 more)

### Community 19 - "spec"
Cohesion: 0.08
Nodes (26): actions, default, autodiscovery, actionid, crawlers, scmid, dockerfile, kind (+18 more)

### Community 20 - "spec"
Cohesion: 0.08
Nodes (26): actions, forgejo, autodiscovery, actionid, crawlers, groupby, scmid, cargo (+18 more)

### Community 21 - "trace/src/lib.rs"
Cohesion: 0.06
Nodes (25): build_content_security_policy(), main(), reload_content_on_change(), icomoon_symbol_url(), media_url(), resolves_media_references(), api_v1_scope(), absolute_path_returns_404() (+17 more)

### Community 22 - "spec"
Cohesion: 0.08
Nodes (25): actions, default, autodiscovery, actionid, crawlers, scmid, npm, kind (+17 more)

### Community 23 - "package.json"
Cohesion: 0.10
Nodes (24): LANGS, lineNumberTransformer, dependencies, tailwindcss@^4.3.5, @tailwindcss/cli@^4.3.5, devDependencies, esbuild@^0.28.2, knip@^6.48.0 (+16 more)

### Community 24 - "steps"
Cohesion: 0.09
Nodes (22): GITHUB_TOKEN, jobs, updatecli, name, on, push, schedule, workflow_dispatch (+14 more)

### Community 25 - "ContentDatabaseError"
Cohesion: 0.13
Nodes (15): ContentDatabaseError, CopyFile, CreateDir, DecodeImage, DuplicateHandle, EncodeImage, Frontmatter, InvalidContentPath (+7 more)

### Community 26 - "technologies.rs"
Cohesion: 0.18
Nodes (18): branch_has_only_technology_children(), branch_technology_count(), count_visible_technologies(), decode_query_component(), encode_query_component(), filter_technology_tree(), node_matches_query(), read_search_query_from_url() (+10 more)

### Community 27 - "build.rs"
Cohesion: 0.12
Nodes (31): build_content_database(), collect_markdown_files(), git_history_dates(), handle_from_relative_path(), infer_kind(), is_technology_doc_handle(), now_unix(), reject_duplicate_handles() (+23 more)

### Community 28 - "content-watch.rs"
Cohesion: 0.18
Nodes (11): event_paths(), is_generated_path(), is_shiki_input(), keep_relevant_paths(), main(), parse_args(), run_command(), run_rebuild() (+3 more)

### Community 29 - "database/mod.rs"
Cohesion: 0.18
Nodes (19): process_markdown_media_for_bundle(), process_mermaid_codeblocks_for_bundle(), process_mermaid_codeblocks_for_bundle_with(), rewrite_media_urls_in_nodes(), write_content_database_json(), build_content_database_and_bundle(), finalize_content_output_bundle(), build_miniature_context() (+11 more)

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

### Community 36 - "HomeConfig"
Cohesion: 0.24
Nodes (3): HistoryEntry, HomeConfig, SocialLink

### Community 37 - "ContentStore"
Cohesion: 0.19
Nodes (10): Content, ContentLoadError, Parse, Read, ContentStore, empty_database(), reload_swaps_content_and_keeps_old_on_error(), sample_home() (+2 more)

### Community 38 - "monofolio"
Cohesion: 0.12
Nodes (15): context, dockerfile, CONTENT_DB_PATH, LEPTOS_SITE_ADDR, MEDIA_PATH, TRACKING_SCRIPT_SRC, TRACKING_SITE_ID, build (+7 more)

### Community 39 - "loadLanguage"
Cohesion: 0.14
Nodes (14): addGrammar(), _doLoadSingleGrammar(), getGrammar(), _grammarForScopeName(), hasCurrentInjections(), loadGrammar(), _loadGrammar(), loadGrammarWithConfiguration() (+6 more)

### Community 40 - "render_heading"
Cohesion: 0.25
Nodes (8): render_heading(), extract_text(), heading_anchor_id(), render_children(), slugify(), extract_headings(), TableOfContents(), TocEntry

### Community 41 - "steps"
Cohesion: 0.07
Nodes (33): name, permissions, runs-on, steps, name, permissions, runs-on, steps (+25 more)

### Community 42 - "prelude"
Cohesion: 0.11
Nodes (6): build_person_json_ld(), canonical_url(), canonical_url_handles_root_and_paths(), person_json_ld_contains_required_fields(), PersonJsonLd(), StaticPageSeo()

### Community 43 - "projects.rs"
Cohesion: 0.15
Nodes (12): format_display_date(), BlogReferencePage(), decode_query_component(), encode_query_component(), PROJECTS_PER_PAGE, ProjectsBrowser(), ProjectsPage(), read_projects_query_from_url() (+4 more)

### Community 44 - "Home Page - Developer Guide"
Cohesion: 0.14
Nodes (13): Adding / Updating Translations, Architecture, Development Hot Reload, Editing `contents/home.yaml`, Goals, `history[]` entry fields, Home Page - Developer Guide, i18n Language Toggle (+5 more)

### Community 45 - "page.rs"
Cohesion: 0.31
Nodes (5): get_page(), get_page_returns_200_when_found(), get_page_returns_404_when_missing(), page_response_from_entry(), sample_database()

### Community 47 - "services/api.rs"
Cohesion: 0.24
Nodes (13): filter_search_results(), static_search_entries(), blog_nav(), doc_nav(), fetch(), home(), page(), projects_nav() (+5 more)

### Community 48 - "workflows/deps.yaml"
Cohesion: 0.08
Nodes (30): if, runs-on, steps, env, GITHUB_TOKEN, jobs, cve-diff, outdated (+22 more)

### Community 49 - "database/rss.rs"
Cohesion: 0.36
Nodes (11): write_file_atomically(), blog_link_from_handle(), bundle_at(), escape_xml_strips_invalid_control_chars(), escapes_xml_sensitive_characters_in_rss_fields(), rfc822_date(), rfc822_date_handles_iso_variants(), temporary_directory() (+3 more)

### Community 50 - "check-workspace-deps.py"
Cohesion: 0.29
Nodes (5): collect_workspace_dependency_uses(), dep_keys_with_workspace_true(), main(), read_toml(), resolve_member_manifests()

### Community 51 - "markdown/mod.rs"
Cohesion: 0.25
Nodes (5): render_hard_break(), render_soft_break(), MarkdownHashScroll(), MarkdownRenderer(), MarkdownWithToc()

### Community 52 - "content/src/lib.rs"
Cohesion: 0.22
Nodes (14): FrontmatterError, Invalid, Missing, MarkdownDocument, MarkdownLink, MarkdownMeta, MarkdownSpec, MindmapMeta (+6 more)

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

### Community 59 - "Rp"
Cohesion: 0.14
Nodes (16): Ae(), a(), i(), ap(), dp(), ec(), Gt(), Hi() (+8 more)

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

### Community 64 - "pt"
Cohesion: 0.29
Nodes (7): Bc(), Character(), de(), Hc(), pc(), pt(), up()

### Community 65 - "constructor"
Cohesion: 0.12
Nodes (16): addLanguage(), Ao(), ba(), _buildAnchorCache(), _collectInjections(), constructor(), dispose(), _disposeCaches() (+8 more)

### Community 66 - "Goal"
Cohesion: 0.25
Nodes (7): Deploy flow, Deployment flow, Github Events to listen, Goal, Tasks, Test, Test flow

### Community 67 - "build.yaml"
Cohesion: 0.25
Nodes (7): concurrency, cancel-in-progress, group, env, REGISTRY, jobs, name

### Community 68 - "bn"
Cohesion: 0.43
Nodes (7): aa(), bn(), c(), o(), r(), to(), a()

### Community 69 - "render_code_block"
Cohesion: 0.48
Nodes (5): append_code_text(), clean_language(), extract_code_title(), highlight_code_blocks(), render_code_block()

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

### Community 89 - "Qr"
Cohesion: 0.73
Nodes (6): Qr(), c(), e(), i(), o(), t()

### Community 94 - "compileAG"
Cohesion: 0.50
Nodes (5): collectPatterns(), compile(), compileAG(), _getCachedCompiledPatterns(), _resolveAnchors()

### Community 95 - "allowBuilds"
Cohesion: 0.40
Nodes (4): allowBuilds, esbuild, @parcel/watcher, minimumReleaseAge

### Community 96 - "Lo"
Cohesion: 0.50
Nodes (4): Lo(), Po(), Ro(), Za()

### Community 104 - "main.rs"
Cohesion: 0.27
Nodes (5): build_sitemap_xml(), get_sitemap(), sitemap_contains_static_and_content_urls(), escape_xml(), SITE_URL

### Community 105 - "da"
Cohesion: 0.22
Nodes (10): createFromParsedTheme(), createFromRawTheme(), da(), _doInsertHere(), fc(), insert(), Jc(), ta() (+2 more)

### Community 157 - "api/src/home.rs"
Cohesion: 0.29
Nodes (4): get_home(), get_home_returns_json(), home_response_from_config(), sample_config()

### Community 172 - "tasks"
Cohesion: 0.11
Nodes (18): cmds, desc, cmds, desc, cmds, desc, task, cmds (+10 more)

### Community 173 - "Na"
Cohesion: 0.25
Nodes (9): getTheme(), loadTheme(), mt(), Na(), qa(), ut(), Wa(), yn() (+1 more)

### Community 176 - "Security Policy"
Cohesion: 0.25
Nodes (7): Disclosure, Reporting a vulnerability, Safe harbour, Scope, Security Policy, Supported versions, What happens next

### Community 178 - "RenderMarkdownNode"
Cohesion: 0.23
Nodes (5): render_link(), render_list(), render_list_item(), RenderMarkdownNode(), render_rule()

### Community 179 - "DocSidebarItemKind"
Cohesion: 0.50
Nodes (4): DocSidebarItemKind, Folder, FolderWithIndex, Markdown

## Knowledge Gaps
- **35 isolated node(s):** `Gitea`, `Bluesky`, `Icomoon`, `Gitea`, `Bluesky` (+30 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 923 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **87 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MarkdownContent` connect `content/src/lib.rs` to `markdown.rs`, `nav.rs`, `main.rs`, `page.rs`, `services/api.rs`, `markdown/mod.rs`, `content/src/lib.rs`?**
  _High betweenness centrality (0.008) - this node is a cross-community bridge._
- **Are the 25 inferred relationships involving `use_translations()` (e.g. with `About()` and `DinoGame()`) actually correct?**
  _`use_translations()` has 25 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Gitea`, `Bluesky`, `Icomoon` to the rest of the system?**
  _35 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `shiki.bundle.js` be split into smaller, more focused modules?**
  _Cohesion score 0.016473189607517966 - nodes in this community are weakly interconnected._
- **Why does `ContentDatabaseError` connect `ContentDatabaseError` to `miniature/mod.rs`, `ContentDatabaseError`, `database/rss.rs`, `content/src/lib.rs`, `content/src/lib.rs`, `build.rs`, `database/mod.rs`?**
  _High betweenness centrality (0.007) - this node is a cross-community bridge._
- **Are the 15 inferred relationships involving `build_content_database()` (e.g. with `parse_markdown_document()` and `build_content_database_and_bundle()`) actually correct?**
  _`build_content_database()` has 15 INFERRED edges - model-reasoned connections that need verification._
- **Should `miniature/mod.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05952380952380952 - nodes in this community are weakly interconnected._
