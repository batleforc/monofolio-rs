# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users
Three audiences read the same pages: recruiters and clients skimming for proof of technical depth; the author himself, returning to find a config, command or past decision; developers and homelabbers landing from a search engine on one technology and wanting to reproduce the setup.

## Product Purpose
Monofolio is Maxime Leriche's personal portfolio: projects, blog, technology map and a technical documentation space. The docs (`/docs`) hold write-ups on the technologies he runs (data, infra, CI/CD, GitOps, languages) and multi-part project series (e.g. Weebo GitOps). Success: a reader finds the page they need in seconds, understands where it sits in the whole, and can read it comfortably to the end.

## Positioning
Docs written from a real self-hosted stack (Kubernetes, ArgoCD, Vault, Forgejo…) by the person who runs it, not generic tutorials. Opinions and choices are stated ("I tend to choose PostgreSQL when…").

## Constraints
- Leptos SSR (Rust) frontend, Tailwind v4; content is Markdown with front matter, built into a content database at build time.
- Content tree comes from the folder structure; folders may carry an `index.md`.
- Bilingual UI (FR/EN); content is mostly French, some English.
- Accessibility: RGAA 4 / WCAG 2.1 AA.
