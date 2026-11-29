---
date: 2024-07-16T22:51:00Z
title: "Forgejo"
description: "Forgejo - The self-hosted Git service"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: advanced
links:
  - name: "Forgejo"
    url: "https://forgejo.org/"
  - name: "Forgejo Documentation"
    url: "https://docs.forgejo.org/en-us/"
techno:
  - "Go"
  - "Git"
  - "Web"
  - "Docker"
  - "Kubernetes"
tags:
  - "Git"
  - "Forgejo"
  - "Self-hosted"
  - "Web"
  - "Kubernetes"
image: "media#application/forgejo.png"
stack:
  layer: applications
  depends_on:
    - argocd
    - terraform
    - vault
    - authentik
    - golang
lang: en
---

## Forgejo

Forgejo is a self-hosted Git service. It's a lightweight solution to host your own Git repositories. It's a good alternative to Gitlab or Github. It's written in Go and it's pretty easy to setup. It's a good solution if you want to have your own Git service and don't want to rely on a third party service.

I use Forgejo to host my own repositories. It's a good solution to have a private repository and to have a good overview of your projects. It's a good solution to have a backup of your repositories and to have a good overview of your projects.

Forgejo is a fork of Gitea. It aims to provide a more community-driven and open development model while maintaining compatibility with Gitea.
