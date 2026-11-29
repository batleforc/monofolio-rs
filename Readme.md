# Monofolio V2

Personal portfolio, blog and docs of Maxime Leriche, live at <https://maxleriche.net>.
V2 replaces a Vue.js site with Rust: server-side rendered pages, hydrated in the browser, and a
documented public API so the site can grow modules beyond static pages.

## Stack

- [Leptos](https://github.com/leptos-rs/leptos) 0.8, SSR on Actix, hydrated as WASM
  ([cargo-leptos](https://github.com/leptos-rs/cargo-leptos)).
- [Rust/UI](https://github.com/rust-ui/ui) components and Tailwind CSS 4.
- Content compiled at build time by `content-build`: Markdown ([pulldown-cmark](https://pulldown-cmark.github.io/pulldown-cmark/))
  and YAML into one JSON database, with page miniatures (`image`), Mermaid diagrams rendered to
  images, and the RSS feed. Code blocks are highlighted in the browser by [Shiki](https://github.com/shikijs/shiki).
- Public API under `/api/v1`, OpenAPI from code ([utoipa](https://github.com/juhaku/utoipa)),
  browsable at `/api/docs` (Scalar).
- Tracing to the console and OTLP (`libs/trace`).

## Layout

```text
apps/frontend      Leptos app: pages, components, i18n, the SSR server (src/main.rs)
libs/api           HTTP handlers, the in-memory content store, OpenAPI doc
libs/content       content-build, content-watch, generate-signature, Markdown pipeline
libs/model         shared types and API payloads (server and WASM)
libs/trace         tracing setup
contents/          the site's content: blogs/, docs/, media/, home.yaml, config.yaml
e2e/               Playwright browser tests
perf/k6/           k6 load scenarios
```

Where new code goes: shared types and payloads in `libs/model`, queries and handlers in
`libs/api`, one function per endpoint in `apps/frontend/src/services/api.rs`, UI strings in
`apps/frontend/src/i18n/translations.rs`.

## Getting started

Tools are pinned in `mise.toml`; nothing is installed by hand.

```bash
mise install          # Rust (with the wasm32 target), node, pnpm, task, cocogitto, …
task init             # project CLIs + git hooks (cog)
pnpm install
task gen              # Shiki bundle + content database (target/content-build)
task dev              # SSR server on :3000, Rust/WASM/CSS and content hot reload
```

`task dev` runs `cargo leptos watch` and `content-watch` together: an edit under `contents/`
rebuilds the database, the server reloads it and the browser refreshes, with no Rust recompile.

`task --list` shows every task.

## Writing content

- Blog posts in `contents/blogs/`, docs and projects in `contents/docs/`, one Markdown file per
  page. The front matter drives the title, description, tags, release date, sidebar and stack
  map; `lang: en` marks a page written in English (French by default) and sets the `lang`
  attribute of its title and body; creation and update dates come from `git log`. A page shows
  up once it has a release date and is not a draft.
- `contents/home.yaml` holds the home and about pages (see below). Media go in `contents/media/`.

### `contents/home.yaml`

| Field | Description |
|---|---|
| `name` | Full display name |
| `presentation` / `presentationEn` | Multi-line bio (FR / EN, optional) |
| `shortDescription` / `shortDescriptionEn` | One-liner below the name |
| `coverTitle` / `coverTitleEn` | Rotating hero subtitles |
| `cvUrl` | Path/URL of the downloadable CV |
| `url[]` | Social links (`name`, `url`, `primaire`, `imgUrl`) |
| `history[]` | Career/education timeline entries |

`history[]` entries take `title`/`titleEn`, `lieux` (location), `date` (free text), `weight`
(sort order, ascending), `icoUrl` (`ico#school`, `ico#work`, `ico#handyman`), `imgUrl`
(`media#filename.png`) and `description`/`descriptionEn`.

### Translations

The URL carries the language: every page also answers under `/en` (`/en/about`), rendered in
English by the server, with `hreflang` links between the two. A content page is translated by a
file with a language suffix next to it: `helm.fr.md` is the French version of `helm.md`. It holds
only `title`, `description` and the body; dates, tags, links and the rest come from the original.
`/docs/...` then serves the French text and `/en/docs/...` the English one, each with its own
canonical URL. A page without a twin shows its only version under both URLs and keeps the
unprefixed URL as canonical. Internal
links go through `use_localize()` (`apps/frontend/src/i18n/mod.rs`) so a reader stays in their
language. To add a UI string, add a field to `Translations` in
`apps/frontend/src/i18n/translations.rs`, fill it in both `FR` and `EN`, and read it with
`t.get().<field>`.

## Quality gates

| Task | What it checks |
|---|---|
| `task lint` | rustfmt, clippy with the ANSSI workspace lints (SSR, WASM and feature-gated code) |
| `task check` | compilation for the SSR and WASM targets |
| `task test` | unit and in-process handler tests |
| `task coverage-check` | the same tests, failing under 80 % line coverage (`task coverage` for the HTML report) |
| `task e2e` | against a running server (`E2E_URL`, default `http://localhost:3000`): every sitemap page renders without console or hydration errors, has its SEO tags and passes axe (WCAG 2.1 AA); 404, language toggle, feeds, security headers. Run `task e2e:install` once. |
| `task perf:run:read` | k6 warm-read load test with latency thresholds, against `PERF_URL` |
| `task audit` | RustSec, cargo-deny, pnpm audit, Trivy on the image |
| `task deps` | outdated and unused dependencies, current advisories |

CI (GitHub, public mirror): `ci.yaml` runs lint, check and the coverage gate; `e2e.yaml` builds the
image, starts it and runs `task e2e` (and k6 on a `perf` label); security scanners run on their
own schedules.

## Running the image

```bash
podman compose up --build      # or docker compose; serves http://localhost:3000
```

| Variable | Default | Purpose |
|---|---|---|
| `LEPTOS_SITE_ADDR` | `0.0.0.0:3000` | listen address |
| `LEPTOS_HASH_FILES` | `true` in the image | `/pkg` files carry a content hash and are cached for a year; must match the build |
| `CONTENT_DB_PATH` | `target/content-build` | output of `content-build` |
| `MEDIA_PATH` | `contents/media` | files served at `/media` |
| `TRACKING_SCRIPT_SRC`, `TRACKING_SITE_ID` | unset | analytics script, added to the CSP when set |
| `POD_NAME` | `not_a_pod` | tracing resource attribute |
| `OTEL_SDK_DISABLED` | unset | `true` turns the OTLP exporter off |

Probes: `GET /api/v1/health` (liveness, the process answers) and `GET /api/v1/health/ready`
(readiness, `503` while the content database is empty).

## Deploy and release

Forgejo (`.forgejo/workflows/build.yaml`) builds the image on every push to `main` or `v*` tag,
pushes it, then syncs the ArgoCD application.

Releases are cut with cocogitto; the changelog is generated from the conventional commits:

```bash
cog bump --auto --dry-run                  # the next version
cog bump --auto                            # task version:set, CHANGELOG.md, commit, tag vX.Y.Z
git push --atomic origin HEAD vX.Y.Z       # the tag builds the image tagged vX.Y.Z
```
