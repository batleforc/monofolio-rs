---
date: 2026-11-28T00:00:00Z
title: "Batlehub"
description: "Votre hub de paquets. Proxy, cache et hébergement."
spec:
  blog: false
  project: true
  doc: true
tags:
  - "project"
  - "weebo-si"
techno:
  - "Batlehub"
image: "media#techno/batlehub.png"
links:
  - name: "Doc Batlehub"
    url: "https://batlehub.dev/"
quest:
  kind: product
  parent: docs/project/weebogitops
  status: active
---

## Batlehub

Batlehub est un projet de registre d'artefacts. La genèse de ce projet est liée à la volonté de Weebo SI de disposer d'un environnement de développement complet et intégré. Afin de faciliter cette isolation, la notion de package management est très vite apparue : un « npm i » qui ne fonctionne pas dès le début du projet montre assez rapidement un manque.

### Registre d'artefacts

Le concept de registre d'artefacts est la capacité de stocker et de gérer des « artefacts » de manière centralisée. Un artefact prend plusieurs formes : il peut s'agir d'un binaire, d'une image Docker, d'un « package » (npm, pip, Maven, etc.), d'un fichier de configuration, d'une signature, d'un certificat, etc. L'objectif est simple : centraliser la gestion de ces artefacts pour faciliter leur réutilisation, leur versioning et leur distribution. MAIS surtout être résilient à la panne d'un service externe (npm, Docker Hub, etc.) et pouvoir travailler en mode « offline » ou « airgap ».

Actuellement, Batlehub supporte **plus de 29 formats d'artefacts** différents.

**Technos et outils :** [Registry](/docs/project/weebogitops/registry) · [Angos](/docs/techno/infra/application/registry/angos) · [Valkey](/docs/techno/data/database/valkey) · [CloudNativePG](/docs/techno/data/database/cloudnativepg)

Dans Weebo SI : [mise en place](/docs/project/weebogitops/batlehub).
