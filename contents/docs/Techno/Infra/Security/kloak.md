---
date: 2026-11-28T00:00:00Z
title: "Kloak"
description: "Kloak - eBPF-based secret protection for Kubernetes workloads"
image: "media#techno/kloak.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "Kloak"
    url: "https://une-tasse-de.cafe/blog/kloak/"
tags:
  - "Kubernetes"
  - "Kloak"
  - "Security"
stack:
  layer: kubernetes
lang: en
---

## Kloak

Kloak is a Kubernetes security tool that uses eBPF to inject secrets into the container runtime. For example, it prevents the exfiltration of secrets from containers by replacing a real token (`gpat-**`) with a fake one (`kloak-**`) inside the container. If the request targets the right endpoint (github.com), the fake token is swapped for the real one; otherwise the fake token is sent and the request fails.

Kloak will be part of the runtime security work around Weebo SI.

In [Weebo SI](/docs/project/weebogitops): the [Sécurité](/docs/project/weebogitops/security) workstream. Related: [KubeArmor](/docs/techno/infra/security/kubearmor) · [Tetragon](/docs/techno/infra/security/tetragon).
