---
date: 2026-11-28T00:00:00Z
title: "Longhorn"
description: "Longhorn - distributed block storage for Kubernetes"
image: "media#techno/longhorn.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "Longhorn"
    url: "https://longhorn.io/"
tags:
  - "Kubernetes"
  - "Longhorn"
  - "Storage"
stack:
  layer: kubernetes
  depends_on:
    - talos
lang: en
---

## Longhorn

Longhorn is a distributed block storage system for Kubernetes: volumes are replicated across nodes, with snapshots and backups built in.

Longhorn provides persistent storage in Weebo SI, with local-path-provisioner kept for a few local-storage edge cases.

In [Weebo SI](/docs/project/weebogitops): the [Infra](/docs/project/weebogitops/infra) workstream. Related: [Talos](/docs/techno/infra/kube/talos).
