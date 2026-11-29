---
date: 2026-11-29T00:00:00Z
title: "Weebo-SkillsAgent"
description: "Un dépôt unique pour les skills, agents et plugins de mes assistants de code, utilisable hors ligne et en environnement air-gapped."
spec:
  blog: false
  project: true
  doc: true
tags:
  - "project"
  - "weebo-si"
techno:
  - "Rust"
links:
  - name: "Doc Weebo-SkillsAgent"
    url: "https://batleforc.github.io/weebo-skillsagent/"
  - name: "Dépôt GitHub"
    url: "https://github.com/batleforc/weebo-skillsagent"
quest:
  kind: product
  parent: docs/project/weebogitops
  status: active
---

## Weebo-SkillsAgent

Weebo-SkillsAgent est le dépôt où vivent les skills, les agents et les plugins que j'utilise avec mes assistants de code, sur tous mes projets. Il est livré avec `wska`, un outil en ligne de commande qui relie une sélection de ces skills dans un projet.

### Pourquoi copier plutôt que s'abonner

Les skills tiers sont copiés dans le dépôt, pas tirés d'une marketplace au moment de l'installation. Trois raisons :

- **le contrôle** : je sais exactement ce qui tourne, et je relis ce qui change ;
- **le hors-ligne et l'air-gapped** : un environnement sans accès à Internet doit pouvoir s'installer depuis un seul dépôt ;
- **le patch** : je peux corriger un skill sans attendre son auteur.

Il remplace `weebo-skills`, ma première tentative, qui était une marketplace de plugins.

[À compléter : ce qui n'allait pas avec la marketplace, et le déclic air-gapped dans Weebo SI.]

Le marketplace n'écessitait forcément un accès à Internet pour installer un skill, et je ne pouvais pas corriger un skill tiers sans attendre que son auteur le fasse. Weebo-SkillsAgent est un dépôt unique, qui peut être cloné et utilisé hors ligne. Il permet aussi de faciliter de le support d'autre provider comme Mistral.

### Pour aller plus loin

- [wska, le linker](/docs/project/skillsagent/wska)
- [Ce qu'il y a dedans](/docs/project/skillsagent/catalogue)
- [Suivre l'amont sans le subir](/docs/project/skillsagent/derive-et-licences)

**Technos et outils :** [Rust](/docs/techno/language/back/rust) · [Weebo SI](/docs/project/weebogitops)
