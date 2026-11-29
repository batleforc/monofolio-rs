---
date: 2024-07-16T22:51:00Z
title: "ArgoCD"
description: "ArgoCD - Declarative GitOps CD for Kubernetes"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: advanced
links:
  - name: "ArgoCD"
    url: "https://argo-cd.readthedocs.io/en/stable/"
techno:
  - "Kubernetes"
  - "Helm"
  - "Yaml"
  - "GitOps"
tags:
  - "GitOps"
  - "Continous Deployment"
image: "media#techno/argo.png"
stack:
  layer: gitops
  depends_on:
    - golang
lang: en
---

## ArgoCD

ArgoCD is a Gitops toul for kubernetes. This tool is used to define the desired state of defined resources on the kubernetes cluster.
