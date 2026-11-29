---
date: 2026-11-28T00:00:00Z
title: "CloudNativePG"
description: "CloudNativePG - PostgreSQL operator for Kubernetes"
image: "media#techno/cloudnative-pg.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "CloudNativePG"
    url: "https://cloudnative-pg.io/"
tags:
  - "PostgreSQL"
  - "Operator"
  - "Kubernetes"
stack:
  layer: data
  depends_on:
    - postgresql
lang: en
---

## CloudNativePG

CloudNativePG is a Kubernetes operator that runs PostgreSQL clusters: replication, failover, backups and upgrades handled declaratively.

In Weebo SI, it runs the PostgreSQL instances, for example for Batlehub and Angos.

In [Weebo SI](/docs/project/weebogitops): the [Database](/docs/project/weebogitops/database) workstream. Related: [PostgreSQL](/docs/techno/data/database/postgresql) · [Batlehub](/docs/project/weebogitops/batlehub) · [Angos](/docs/techno/infra/application/angos).
