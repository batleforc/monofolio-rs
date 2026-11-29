---
date: 2026-11-28T00:00:00Z
title: "OpenBao"
description: "OpenBao - open source secrets management"
image: "media#techno/openbao.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "OpenBao"
    url: "https://openbao.org/"
tags:
  - "Secrets"
  - "OpenBao"
  - "Vault"
stack:
  layer: data
lang: en
---

## OpenBao

OpenBao is the community fork of HashiCorp Vault under an open source licence: secrets, dynamic credentials and encryption as a service.

OpenBao stores the secrets of Weebo SI. It is deployed and managed by the bank-vaults operator, and its root namespace is handled with Terraform.

In [Weebo SI](/docs/project/weebogitops): the [Sécurité](/docs/project/weebogitops/security) workstream. Related: [External Secrets](/docs/techno/infra/kube/external-secrets) · [Vault](/docs/techno/data/secret/vault) · [Terraform](/docs/techno/infra/terraform).
