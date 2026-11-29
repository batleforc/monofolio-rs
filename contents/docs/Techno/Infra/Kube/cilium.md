---
date: 2026-11-28T00:00:00Z
title: "Cilium"
description: "Cilium - eBPF-based networking, security and observability"
image: "media#techno/cilium.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "Cilium"
    url: "https://cilium.io/"
tags:
  - "Kubernetes"
  - "Cilium"
  - "eBPF"
  - "CNI"
stack:
  layer: kubernetes
  depends_on:
    - talos
lang: en
---

## Cilium

Cilium is a Kubernetes CNI built on eBPF. Beyond pod networking, it brings network policies, load balancing and deep observability of the traffic, straight from the kernel.

In Weebo SI, Cilium handles networking and network security, deployed by Pulumi right after Talos.

In [Weebo SI](/docs/project/weebogitops): the [Infra](/docs/project/weebogitops/infra) workstream. Related: [Talos](/docs/techno/infra/kube/talos) · [Tetragon](/docs/techno/infra/security/tetragon).
