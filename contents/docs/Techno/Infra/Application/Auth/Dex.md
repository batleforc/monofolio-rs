---
date: 2026-11-28T00:00:00Z
title: "Dex"
description: "Dex - federated OpenID Connect provider"
image: "media#techno/dex.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "Dex"
    url: "https://dexidp.io/"
tags:
  - "OIDC"
  - "Dex"
  - "Auth"
stack:
  layer: applications
  depends_on:
    - authentik
lang: en
---

## Dex

Dex is an OpenID Connect provider that federates other identity sources behind a single OIDC endpoint.

In Weebo SI, Dex handles auth for some sub-components and acts as the OIDC intermediary for the Kubernetes API, with Authentik behind it.

In [Weebo SI](/docs/project/weebogitops): the [Sécurité](/docs/project/weebogitops/security) workstream. Related: [Authentik](/docs/techno/infra/application/auth/authentik).
