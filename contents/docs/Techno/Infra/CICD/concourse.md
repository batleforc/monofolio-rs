---
date: 2024-07-16T22:51:00Z
title: "Concourse"
description: "Concourse - Another CI/CD tool"
spec:
  blog: false
  project: false
  doc: true
mindmap:
  include: true
  maturity: intermediate
links:
  - name: "Concourse"
    url: "https://concourse-ci.org/"
techno:
  - "Yaml"
  - "CI/CD"
  - "Concourse"
tags:
  - "Runners"
  - "Continous Integration"
  - "Continous Deployment"
image: "media#techno/concourse.png"
stack:
  layer: cicd
  depends_on:
    - golang
lang: en
---

## Concourse

Concourse was my first selfhosted CI/CD tool, disliking Gitlab CI/CD and Jenkins, i've tried Concourse. It's a pretty good tool, based on Yaml files, it's not that easy to use at first. I would recommend it to docker only projects, it's a pretty good tool for that. On the long run, i've switched to Tekton and dumped Concourse. But if you need a CI/CD and enjoin Docker, you should give it a try.
