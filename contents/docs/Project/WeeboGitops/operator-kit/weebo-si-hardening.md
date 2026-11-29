---
date: 2026-11-29T00:00:00Z
title: "Pourquoi weebo-si-hardening"
description: "Pourquoi j'ai écrit un operator de durcissement pour Weebo SI plutôt que d'utiliser Kyverno."
spec:
  blog: false
  project: true
  doc: true
tags:
  - "project"
  - "weebo-si"
links:
  - name: "Doc weebo-si-hardening"
    url: "https://batleforc.github.io/weebo-si-hardening/"
quest:
  parent: docs/project/weebogitops/operator-kit
  status: active
---

## Pourquoi weebo-si-hardening

weebo-si-hardening regroupe le durcissement de Weebo SI : un operator à webhooks d'admission, et quelques binaires qu'il injecte ou déploie (`passwd-append`, `preauth-proxy`, `endpoint-gateway`).

### Trois modes par fonction

Chaque fonction de durcissement se règle dans une ressource `WeeboSiConfig`, sur trois modes : `Off`, `DryRun` ou `Enforce`. Je peux donc observer ce qu'une règle aurait refusé avant de la rendre bloquante. Les ressources `WeeboSiTeam` et `WeeboSiUser` décrivent qui a droit à quoi.

Parmi les réglages, on trouve par exemple :

- Application de régles KuberArmor pour durcir le noyau et les workloads
- Injection du middleware `preauth-proxy` pour vérifier les tokens d'authentification avant de passer à l'application
- Filtrages des images accessibles.

### Pourquoi pas Kyverno

[Kyverno](/docs/techno/infra/kube/kyverno) a été étudié, puis écarté pour la politique d'images, pour trois raisons :

- le routage par équipe ;
- la portée par workspace ;
- le refus d'ajouter un second moteur d'admission à côté de l'operator.

La décision sera revue le jour où il faudra vérifier des signatures ou des SBOM à l'admission.

Kyverno est utilisé pour le durcissement de l'OS et des workloads, mais pas pour la politique d'images. Il est donc un complément de weebo-si-hardening, pas un concurrent. Weebo-si-hardening va permettre par exemple d'avoir des policys d'images différentes par équipe, et de refuser les images non signées ou sans SBOM. Kyverno le permet mais sera beaucoup plus lourd.

### Une RFC avant chaque brique

Toute nouvelle brique de durcissement passe par une RFC, parce qu'elle réécrit ou rejette les workloads des autres. Le dépôt en compte une vingtaine.

**Technos et outils :** [Weebo-SI Operator Kit](/docs/project/weebogitops/operator-kit) · [Kyverno](/docs/techno/infra/kube/kyverno)
