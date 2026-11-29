---
date: 2026-11-29T00:00:00Z
title: "Suivre l'amont sans le subir"
description: "Comment Weebo-SkillsAgent suit les skills tiers qu'il copie : détection de dérive, licences et relecture."
spec:
  blog: false
  project: true
  doc: true
tags:
  - "project"
  - "weebo-si"
quest:
  parent: docs/project/skillsagent
  status: active
---

## Suivre l'amont sans le subir

Copier un skill tiers, c'est en devenir responsable : il faut savoir quand son auteur le change, et ce que j'ai moi-même modifié. C'est le rôle de `wska sync` dans [Weebo-SkillsAgent](/docs/project/skillsagent).

### Quatre issues

Pour chaque skill copié, `sync` compare l'arbre local, l'empreinte enregistrée et l'amont :

- **inchangé** ;
- **en retard** : l'amont a avancé, la mise à jour est directe ;
- **patché** : je l'ai modifié, la mise à jour demande une relecture ;
- **licence manquante**.

### Dans l'audit

`sync --check` fait partie de l'audit du dépôt : un skill sans licence le fait échouer. Chaque lundi, un workflow compare avec l'amont et ouvre une pull request, que je relis avant de la fusionner.

### Les limites que j'assume

- Les skills installés par une commande externe n'ont ni empreinte ni commit enregistré : leur dérive est invisible.
- Les binaires de `wska` ne sont pas encore signés.

[À compléter : une mise à jour amont que la relecture a bloquée, ou un patch que j'ai remonté à son auteur.]

**Technos et outils :** [Weebo-SkillsAgent](/docs/project/skillsagent)
