---
date: 2026-11-28T00:00:00Z
title: "Renovate"
description: "Renovate - automated dependency updates"
image: "media#techno/renovate.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "Renovate"
    url: "https://docs.renovatebot.com/"
tags:
  - "CI/CD"
  - "Renovate"
  - "Dependencies"
stack:
  layer: cicd
lang: en
---

## Renovate

Renovate watches dependencies (packages, images, charts, versions in YAML) and opens update pull requests on its own.

In Weebo SI, Renovate watches the database values.yaml files to propose operator updates.

In [Weebo SI](/docs/project/weebogitops): the [Database](/docs/project/weebogitops/database) workstream. Related: [CloudNativePG](/docs/techno/data/database/cloudnativepg).
