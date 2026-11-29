---
date: 2026-11-28T00:00:00Z
title: "Tetragon"
description: "Tetragon - eBPF-based security observability and enforcement"
image: "media#techno/tetragon.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "Tetragon"
    url: "https://tetragon.io/"
tags:
  - "Kubernetes"
  - "Tetragon"
  - "eBPF"
  - "Security"
stack:
  layer: kubernetes
  depends_on:
    - cilium
lang: en
---

## Tetragon

Tetragon, from the Cilium project, observes and enforces security at runtime with eBPF: process executions, syscalls, file and network access.

Tetragon is part of the runtime security work around Weebo SI.

In [Weebo SI](/docs/project/weebogitops): the [Sécurité](/docs/project/weebogitops/security) workstream. Related: [Cilium](/docs/techno/infra/kube/cilium) · [KubeArmor](/docs/techno/infra/security/kubearmor).
