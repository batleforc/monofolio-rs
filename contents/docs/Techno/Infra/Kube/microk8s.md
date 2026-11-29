---
date: 2024-07-16T22:51:00Z
title: "Microk8s"
description: "MicroK8S - Canonical Kubernetes"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "MicroK8S"
    url: "https://microk8s.io/"
techno:
  - "Kubernetes"
  - "Go"
  - "Yaml"
tags:
  - "Kubernetes"
  - "MicroK8s"
  - "Canonical"
  - "K8s"
image: "media#techno/microk8s.png"
stack:
  layer: kubernetes
  depends_on:
    - golang
lang: en
---

## MicroK8S

MicroK8S is the Kubernetes environment from Canonical. It can be setup in a few minutes but isn't as lightweight as K3s. If you set it up on mono node, you will have to deal with the fact that you can't restart the node without losing a part of the cluster or having to set it back up from the ground.

Well i'm not a big fan of MicroK8S, so im biased by the downside i encountered.
