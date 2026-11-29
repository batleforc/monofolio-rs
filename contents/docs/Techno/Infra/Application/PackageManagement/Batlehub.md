---
date: 2026-11-29T00:00:00Z
title: "Batlehub"
description: "Batlehub - the self-hosted artifact registry I build"
image: "media#techno/batlehub.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: advanced
links:
  - name: "Batlehub"
    url: "https://github.com/batleforc/batlehub"
tags:
  - "Registry"
  - "Batlehub"
  - "Packages"
stack:
  layer: applications
  depends_on:
    - valkey
    - cloudnativepg
lang: en
---

## Batlehub

Batlehub is a self-hosted artifact registry that I build myself: binaries, container images and packages (npm, pip, Maven…) in one place, more than 29 formats so far. The why, the VS Code extension and the feedback after months of use are on [its project page](/docs/project/batlehub).

In [Weebo SI](/docs/project/weebogitops): the [Registry](/docs/project/weebogitops/registry) workstream, with its [setup](/docs/project/weebogitops/batlehub). Related: [Angos](/docs/techno/infra/application/registry/angos) · [Valkey](/docs/techno/data/database/valkey) · [CloudNativePG](/docs/techno/data/database/cloudnativepg).
