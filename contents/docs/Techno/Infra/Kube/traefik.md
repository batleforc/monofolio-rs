---
date: 2026-11-28T00:00:00Z
title: "Traefik"
description: "Traefik - cloud native reverse proxy and ingress"
image: "media#techno/traefik.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "Traefik"
    url: "https://traefik.io/"
tags:
  - "Kubernetes"
  - "Traefik"
  - "Ingress"
  - "Reverse proxy"
stack:
  layer: kubernetes
  depends_on:
    - cilium
lang: en
---

## Traefik

Traefik is a reverse proxy and ingress controller that configures itself from Kubernetes resources. Routes, middlewares and TLS are declared next to the apps.

Traefik is the ingress and reverse proxy of Weebo SI.

In [Weebo SI](/docs/project/weebogitops): the [Infra](/docs/project/weebogitops/infra) workstream. Related: [Cilium](/docs/techno/infra/kube/cilium) · [cert-manager](/docs/techno/infra/kube/cert-manager).
