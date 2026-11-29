---
date: 2026-11-29T00:00:00Z
title: "wska, le linker"
description: "wska relie une sélection de skills, d'agents et de plugins dans un projet, par liens symboliques et par profils."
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

## wska, le linker

`wska` est l'outil en ligne de commande de [Weebo-SkillsAgent](/docs/project/skillsagent). Il est écrit en Rust et publié en binaire pour Linux, macOS et Windows.

### Des liens, pas des copies

Un skill installé est un lien symbolique vers le dépôt. Une modification est donc visible tout de suite, dans tous les projets. Ce qui ne peut pas être relié (un outil à installer, un plugin) passe par une commande d'installation déclarée dans le dépôt.

`wska` ne touche qu'aux liens qui pointent vers son propre dépôt. Tout le reste est refusé, et nommé.

### Des profils

```sh
wska install --profile base --run-installers
```

Un `install` décrit l'état complet voulu : il ajoute ce qui manque et retire les liens en trop. On peut le relancer sans risque. La sélection est écrite dans `.claude/wska.toml`, que l'on commite ; sur une autre machine, `wska install` sans argument la rejoue.

Les autres commandes utiles au quotidien : `status`, `doctor`, `update` et `sync`.

### Plusieurs assistants

L'option `--agent` choisit l'assistant cible : Claude, Gemini, Codex ou Antigravity.

### Ce que j'ai écarté

- Un Taskfile et du shell : `ln -sfn` est un piège dès qu'on traverse une frontière de confiance.
- chezmoi.

[À compléter : pourquoi un outil maison valait le coup, et ce que je ne referais pas.]

**Technos et outils :** [Weebo-SkillsAgent](/docs/project/skillsagent) · [Rust](/docs/techno/language/back/rust)
