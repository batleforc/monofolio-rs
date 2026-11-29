---
date: 2024-07-16T22:51:00Z
title: "Harbor"
description: "Harbor - The container registry"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "Harbor"
    url: "https://goharbor.io/"
  - name: "Harbor Documentation"
    url: "https://goharbor.io/docs/"
tags:
  - "Container"
  - "Registry"
  - "Kubernetes"
  - "Harbor"
  - "Security"
image: "media#application/harbor.png"
stack:
  layer: applications
  depends_on:
    - golang
lang: en
---

## Harbor

Harbor is a container registry. It's a good solution to store your container images. It provide a good way to analyze your images.

I use Harbor to store my images. It's the best solution to store and cache the images used accross my kube clusters.
