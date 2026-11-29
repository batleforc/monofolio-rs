---
date: 2024-07-16T22:51:00Z
title: "Authentik"
description: "Authentik - The IAM solution"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "Authentik"
    url: "https://goauthentik.io/"
  - name: "Authentik Documentation"
    url: "https://goauthentik.io/docs/"
tags:
  - "IAM"
  - "Authentik"
  - "Cloud"
  - "Web"
  - "Kubernetes"
image: "media#application/authentik.png"
stack:
  layer: applications
  depends_on:
    - python
    - rust
lang: en
---

## Authentik

Authentik is an Identity and Access Management solution. Written in Go, it's a good self-hosted solution to manage your users and their access to your applications.

Authentik is my main authentication solution that i orchestrate with Terraform.
