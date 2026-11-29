---
date: 2026-11-28T00:00:00Z
title: "Batlehub : les extensions VS Code maison"
description: "Les quinze extensions VS Code développées autour de Batlehub, en trois familles : Batlehub, Eclipse Che et Java."
spec:
  blog: false
  project: true
  doc: true
tags:
  - "project"
  - "weebo-si"
quest:
  parent: docs/project/batlehub
  status: active
---

## Batlehub : les extensions VS Code maison

Afin de répondre au mieux aux besoins des développeurs, Batlehub propose aussi une suite d'extensions VS Code. Ces extensions couvrent autant l'interaction avec Batlehub que la qualité de vie du développeur dans son IDE. Les extensions sont disponibles pour le moment sur le [marketplace Open VSX](https://open-vsx.org/search?q=batlehub) et bientôt sur le [marketplace officiel de VS Code](https://marketplace.visualstudio.com/).

### Les extensions

La suite compte quinze extensions, en trois familles.

#### Autour de Batlehub

| Extension | Ce qu'elle fait |
| --- | --- |
| **BatleHub** | Se connecter à un registre d'extensions Batlehub depuis l'éditeur, garder l'identifiant à jour, puis chercher, installer et mettre à jour les extensions du registre. |
| **BatleHub Theme** | Le thème de couleurs de Batlehub, en sombre, clair et contraste élevé, tenu aux ratios de contraste du design system. |
| **BatleHub Seasons** | L'éditeur remarque la date : à Halloween, à Noël, au Nouvel An et à trois autres occasions, les barres prennent les couleurs de saison. Les réglages d'origine sont sauvegardés puis restaurés. |

L'extension BatleHub est celle qui donne son nom à la suite. Certains éditeurs ne permettent pas de changer la galerie d'extensions qu'ils interrogent : impossible alors de les faire pointer vers un registre interne. Elle contourne le problème en apportant sa propre vue sur le registre.

#### Pour Eclipse Che

| Extension | Ce qu'elle fait |
| --- | --- |
| **Che Remote SSH** | Connecter l'éditeur local en SSH à un workspace Eclipse Che qui tourne sur un Kubernetes standard, avec un kubeconfig qui lui appartient et ne touche jamais à `~/.kube/config`. |
| **Che Clipboard** | `pbcopy`, `pbpaste` et `xclip` dans le terminal intégré, branchés sur le presse-papiers de l'éditeur, pour des conteneurs qui n'en ont pas. |
| **Che Notify** | Afficher dans l'éditeur les notifications écrites par les processus du workspace, y compris celles des agents IA, avec en option les notifications du navigateur. |
| **Che Resources** | Surveiller la place du workspace : disque et inodes du volume des projets, mémoire, CPU et processus face aux limites du pod, avec une alerte au-delà de chaque seuil. |
| **BatleHub Che Pack** | Les indispensables pour Che en une installation : presse-papiers, notifications, alertes de ressources et thème. |

Ces extensions répondent aux petites frictions d'un [Eclipse Che](/docs/techno/infra/application/devenv/eclipseche) au quotidien : un terminal sans presse-papiers, un build qui finit sans prévenir, un volume qui se remplit en silence.

#### Pour Java

| Extension | Ce qu'elle fait |
| --- | --- |
| **BatleHub Java** | Le cœur : le JDK utilisé, la mémoire du conteneur, les configurations de lancement, l'intégration Maven et Gradle et un menu à la IntelliJ IDEA, par-dessus la pile de langage Red Hat. |
| **BatleHub Java: Groovy** | Groovy, le DSL Gradle et les Jenkinsfile, sur le JDK et le classpath résolus par le cœur. |
| **BatleHub Java: Kotlin** | Kotlin et le DSL Gradle Kotlin, avec le serveur de langage de JetBrains. |
| **BatleHub Java: Quarkus** | Le mode dev de Quarkus comme un processus géré : démarrage, sonde de disponibilité, vrai arrêt, et un onglet Quarkus. |
| **BatleHub Java: Spring Boot** | Spring Boot dans le panneau Java : détection, profils Spring à côté des profils Maven, modèle de lancement. |
| **BatleHub Java Pack** | Java « à la Batlehub » en une installation : le cœur, Groovy, la pile Red Hat et Microsoft, et les raccourcis IntelliJ. |
| **BatleHub Java Pack: Frameworks** | Les extensions Quarkus et Spring Boot, à la demande. |

L'idée de cette famille est d'avoir un seul cœur qui décide du JDK, de la mémoire et du classpath, et des satellites qui s'appuient dessus au lieu de refaire ces choix chacun de leur côté.

**Technos et outils :** [Batlehub](/docs/project/batlehub) · [Eclipse Che](/docs/techno/infra/application/devenv/eclipseche)
