---
date: 2026-11-29T00:00:00Z
title: "Weebo-SI Operator Kit"
description: "Le socle Rust commun aux operators Kubernetes de Weebo SI : pourquoi il existe et ce qu'il contient."
spec:
  blog: false
  project: true
  doc: true
tags:
  - "project"
  - "weebo-si"
techno:
  - "Rust"
  - "Kubernetes"
  - "Helm"
links:
  - name: "Doc du kit"
    url: "https://weebo-si-operator.github.io/weebo-operator-kit/"
  - name: "Organisation GitHub"
    url: "https://github.com/weebo-si-operator"
quest:
  kind: product
  parent: docs/project/weebogitops
  status: active
---

## Weebo-SI Operator Kit

Le Weebo-SI Operator Kit est le socle commun à tous les operators Kubernetes que je développe pour Weebo SI. Il est écrit en Rust et chaque operator le consomme comme une dépendance git épinglée sur un tag.

### Pourquoi un kit

Au départ, chaque operator avait sa propre copie de la plomberie : réconciliation, statuts, finalizers, métriques. Ces copies divergeaient. L'operator Forgejo a repris celle de l'operator Authentik, l'a fait évoluer, et rien n'est jamais revenu dans l'autre sens. Le kit existe pour que cette plomberie n'ait plus qu'un seul endroit où vivre.

Au-delà de la plomberie, le kit contient aussi des modules réutilisables pour les operators : un module de configuration, un module de gestion des secrets, un module de gestion des CRD, etc. Ces modules sont utilisés par plusieurs operators et sont donc dans le kit.

Ensuite, le kit contient aussi des outils pour les développeurs d'operators : un générateur de documentation à partir des CRD, un template pour démarrer un nouvel operator, des Taskfiles et une CI réutilisable.

Et enfin, le kit permet aussi de faciliter la mise à jour des operators : chaque operator peut être mis à jour en changeant simplement la version du kit qu'il consomme. Cela permet de propager les évolutions du kit à tous les operators sans avoir à faire de copier-coller ou de risquer des divergences.

### Ce qu'il contient

- Sept crates `weebo-kit-*`, une par couche d'une architecture hexagonale : domain, api, application, adapters, runtime, testkit et perf.
- Un chart Helm bibliothèque, `weebo-operator-lib`, dont héritent les charts de chaque operator.
- Des Taskfiles et une CI réutilisable.
- Un template pour démarrer un nouvel operator.
- Un générateur de documentation à partir des CRD.

### La règle d'entrée

Un module n'entre dans le kit que s'il ne nomme aucun produit et qu'au moins deux operators s'en servent. Le kit ne connaît ni Authentik, ni Forgejo : il ne connaît que ce qu'ils ont en commun.

L'autre choix important a été Rust. Non, je ne suis pas un fanatique de Rust (juste un peu 👀). Mais la vraie raison derrière ce choix est que je voulais tester l'écriture d'operators en Rust. L'expérience a été concluante et assez agréable : j'aurais pu me rabattre sur du Go pour la suite, mais je souhaite continuer sur cette voie.

Enfin, pourquoi un operator et pas un chart Helm ? Dans une logique de platform engineering et de service à la demande, je voulais apporter une séparation plus simple entre le code « Hub » et la logique technique de chaque outil ou service. L'operator permet de gérer la complexité de chaque service et de l'isoler du code commun, tout en permettant une intégration plus fine avec Kubernetes.

### Pour aller plus loin

- [Sept operators, un socle](/docs/project/weebogitops/operator-kit/les-operators)
- [Pourquoi weebo-si-hardening](/docs/project/weebogitops/operator-kit/weebo-si-hardening)
- [Livrer un operator proprement](/docs/project/weebogitops/operator-kit/supply-chain)

**Technos et outils :** [Rust](/docs/techno/language/back/rust) · [Helm](/docs/techno/infra/kube/helm) · [Weebo SI](/docs/project/weebogitops)
