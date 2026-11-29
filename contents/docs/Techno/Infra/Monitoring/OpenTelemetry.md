---
date: 2026-11-28T00:00:00Z
title: "OpenTelemetry"
description: "OpenTelemetry - vendor-neutral observability standard"
image: "media#techno/opentelemetry.png"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "OpenTelemetry"
    url: "https://opentelemetry.io/"
tags:
  - "Observability"
  - "OpenTelemetry"
  - "Tracing"
stack:
  layer: applications
lang: en
---

## OpenTelemetry

OpenTelemetry is the open standard to instrument applications and carry their traces, metrics and logs.

In Weebo SI, apps are instrumented with OpenTelemetry, data goes through the OpenTelemetry Collector, and the eBPF instrumentation covers apps at kernel level.

In [Weebo SI](/docs/project/weebogitops): the [Monitoring](/docs/project/weebogitops/monitoring) workstream. Related: [ClickStack](/docs/techno/infra/monitoring/clickstack).
