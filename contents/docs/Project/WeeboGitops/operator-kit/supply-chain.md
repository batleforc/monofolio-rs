---
date: 2026-11-29T00:00:00Z
title: "Livrer un operator proprement"
description: "Signature, SBOM, provenance et budget de ressources : la chaîne de livraison commune aux operators de Weebo SI."
spec:
  blog: false
  project: true
  doc: true
tags:
  - "project"
  - "weebo-si"
quest:
  parent: docs/project/weebogitops/operator-kit
  status: active
---

## Livrer un operator proprement

Un operator a des droits étendus sur le cluster. La chaîne qui le construit et le publie compte donc autant que son code. Elle est fournie par le [Weebo-SI Operator Kit](/docs/project/weebogitops/operator-kit) : chaque operator l'hérite au lieu de la réécrire.

### Ce que fait la CI

- Signature des images et des charts avec cosign, sans clé à gérer.
- Un SBOM par image.
- Une provenance SLSA.
- cargo-deny sur les dépendances et Trivy sur l'image.

### Versions et releases

Les versions suivent SemVer, calculées par cocogitto à partir des commits, avec un seul tag `vX.Y.Z` par dépôt. Les charts sont publiés dans un registre OCI.

### Un budget de ressources

Le kit mesure chaque semaine la consommation des operators et la compare à un budget. Un operator qui grossit se voit avant d'arriver sur le cluster.

[À compléter : ce que cette chaîne a déjà attrapé, et ce qu'elle coûte en temps de CI.]

**Technos et outils :** [Weebo-SI Operator Kit](/docs/project/weebogitops/operator-kit) · [Rust](/docs/techno/language/back/rust) · [Helm](/docs/techno/infra/kube/helm)
