---
date: 2026-11-28T00:00:00Z
title: "HyperDX"
description: "HyperDX - observability UI for logs, metrics and traces"
image: "media#techno/clickstack.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "HyperDX"
    url: "https://www.hyperdx.io/"
tags:
  - "Observability"
  - "HyperDX"
stack:
  layer: applications
  depends_on:
    - clickstack
lang: en
---

## HyperDX

HyperDX is the user interface of ClickStack: search and dashboards over logs, metrics and traces.

In Weebo SI, HyperDX is driven by the ClickStack gateway through OpAMP, and its dashboards are deployed through its API.

In [Weebo SI](/docs/project/weebogitops): the [Monitoring](/docs/project/weebogitops/monitoring) workstream. Related: [ClickStack](/docs/techno/infra/monitoring/clickstack).
