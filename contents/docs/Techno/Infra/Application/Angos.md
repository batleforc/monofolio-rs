---
date: 2026-11-28T00:00:00Z
title: "Angos"
description: "Angos - container image and Helm chart registry"
image: "media#techno/angos.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
tags:
  - "Registry"
  - "Angos"
  - "OCI"
stack:
  layer: applications
  depends_on:
    - valkey
    - rustfs
    - authentik
    - openbao
lang: en
---

## Angos

Angos is a registry for container images and Helm charts.

In Weebo SI, Angos serves the Docker images and Helm charts of the cluster, on registry.pkg.weebo.poc, next to Batlehub.

In [Weebo SI](/docs/project/weebogitops): the [Registry](/docs/project/weebogitops/registry) workstream. Related: [Batlehub](/docs/project/weebogitops/batlehub) · [Valkey](/docs/techno/data/database/valkey) · [RustFS](/docs/techno/data/bucket/rustfs).
