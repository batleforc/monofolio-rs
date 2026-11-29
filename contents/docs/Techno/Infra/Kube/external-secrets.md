---
date: 2026-11-28T00:00:00Z
title: "External Secrets"
description: "External Secrets Operator - sync secrets from external stores"
image: "media#techno/external-secrets.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "External Secrets"
    url: "https://external-secrets.io/"
tags:
  - "Kubernetes"
  - "Secrets"
  - "ESO"
stack:
  layer: kubernetes
  depends_on:
    - openbao
lang: en
---

## External Secrets

External Secrets Operator reads secrets from an external store and reconciles them into Kubernetes secrets.

In Weebo SI, it reconciles secrets from OpenBao, for example for RustFS and the OpenBao OIDC setup.

In [Weebo SI](/docs/project/weebogitops): the [Sécurité](/docs/project/weebogitops/security) workstream. Related: [OpenBao](/docs/techno/data/secret/openbao) · [RustFS](/docs/techno/data/bucket/rustfs).
