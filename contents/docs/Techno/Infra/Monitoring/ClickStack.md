---
date: 2026-11-28T00:00:00Z
title: "ClickStack"
description: "ClickStack - observability stack on ClickHouse"
image: "media#techno/clickstack.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
tags:
  - "Observability"
  - "ClickStack"
  - "Logs"
  - "Metrics"
stack:
  layer: applications
  depends_on:
    - clickhouse
    - opentelemetry
lang: en
---

## ClickStack

ClickStack is an observability stack built on ClickHouse, OpenTelemetry and HyperDX, for logs, metrics and traces in one place.

ClickStack centralises the logs and metrics of Weebo SI; its dashboards are replayed by a Job managed through ArgoCD.

In [Weebo SI](/docs/project/weebogitops): the [Monitoring](/docs/project/weebogitops/monitoring) workstream. Related: [ClickHouse](/docs/techno/data/database/clickhouse) · [HyperDX](/docs/techno/infra/monitoring/hyperdx) · [OpenTelemetry](/docs/techno/infra/monitoring/opentelemetry).
