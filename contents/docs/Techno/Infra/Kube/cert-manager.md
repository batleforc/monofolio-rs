---
date: 2026-11-28T00:00:00Z
title: "cert-manager"
description: "cert-manager - certificate management for Kubernetes"
image: "media#techno/cert-manager.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "cert-manager"
    url: "https://cert-manager.io/"
tags:
  - "Kubernetes"
  - "cert-manager"
  - "TLS"
stack:
  layer: kubernetes
lang: en
---

## cert-manager

cert-manager issues and renews certificates inside Kubernetes, from ACME, an internal CA or other issuers.

cert-manager manages the certificates of Weebo SI, with trust-manager propagating the trust bundle across namespaces.

In [Weebo SI](/docs/project/weebogitops): the [Sécurité](/docs/project/weebogitops/security) workstream. Related: [Traefik](/docs/techno/infra/kube/traefik).
