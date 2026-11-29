---
date: 2026-11-28T00:00:00Z
title: "Talos"
description: "Talos Linux - the Kubernetes operating system"
image: "media#techno/talos.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "Talos"
    url: "https://www.talos.dev/"
tags:
  - "Kubernetes"
  - "Talos"
  - "OS"
stack:
  layer: foundation
lang: en
---

## Talos

Talos Linux is an operating system built only to run Kubernetes. No SSH, no shell, no package manager: everything goes through an API, which makes nodes immutable and much harder to drift or break.

Talos replaced K3s as my production base with Weebo 5. In Weebo SI, Pulumi deploys it on the nodes.

In [Weebo SI](/docs/project/weebogitops): the [Infra](/docs/project/weebogitops/infra) workstream. Related: [Pulumi](/docs/techno/infra/pulumi) · [K3s](/docs/techno/infra/kube/k3s) · [Cilium](/docs/techno/infra/kube/cilium).
