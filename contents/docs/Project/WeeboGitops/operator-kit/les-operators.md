---
date: 2026-11-29T00:00:00Z
title: "Sept operators, un socle"
description: "Tour d'horizon des operators Kubernetes construits sur le Weebo-SI Operator Kit, et de leur état réel."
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

## Sept operators, un socle

Chaque application de Weebo SI qui se configure par API a son operator : je décris ce que je veux dans une ressource Kubernetes, l'operator le fait dans l'application. Tous reposent sur le [Weebo-SI Operator Kit](/docs/project/weebogitops/operator-kit).

| Operator           | Ce qu'il pilote                                            | Ressources marquantes                                                   | État                                                                       |
| ------------------ | ---------------------------------------------------------- | ----------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| weebo-authentik    | [Authentik](/docs/techno/infra/application/auth/authentik) | `AuthentikInstance`, `AuthentikApplication`, `AuthentikNamespacePolicy` | Le plus avancé, 11 CRD. Remplace un module Terraform.                      |
| weebo-forgejo      | [Forgejo](/docs/techno/infra/application/git/forgejo)      | `ForgejoUser`, `ForgejoRepository`, `ForgejoOAuth2Application`          | En service.                                                                |
| weebo-batlehub     | [Batlehub](/docs/project/batlehub)                         | `BatleHubLocalInstance`, `BatleHubPackageGrant`, `BatleHubMaintenance`  | Instances gérées ou externes.                                              |
| weebo-angos        | [Angos](/docs/techno/infra/application/registry/angos)     | `AngosLocalInstance`, `AngosRepository`, `AngosIdentity`                | Déployé.                                                                   |
| weebo-stalwart     | Stalwart (mail)                                            | `StalwartDomain`, `StalwartAccount`                                     | En cours.                                                                  |
| weebo-openbao      | [OpenBao](/docs/techno/data/secret/openbao)                | `OpenbaoInstance`                                                       | Seule l'instance est réconciliée aujourd'hui.                              |
| weebo-si-hardening | Le cluster lui-même                                        | `WeeboSiConfig`, `WeeboSiTeam`, `WeeboSiUser`                           | Voir [sa page](/docs/project/weebogitops/operator-kit/weebo-si-hardening). |

Ces operators ont été beaucoup plus faciles à implémenter que prévu, grâce au kit, mais aussi à l'existence, pour certains, de spécifications d'API claires (Authentik, Forgejo, Angos) ou simplement de contrats d'interface (Batlehub, OpenBao). Le kit a permis de se concentrer sur la logique métier de chaque operator, et non sur la plomberie.

### Ce qu'ils ont en commun

- Une liste d'autorisation par namespace, avec refus par défaut : un namespace ne peut créer que ce qu'on lui a accordé.
- Les secrets générés vont dans Kubernetes, dans Vault ou OpenBao, ou les deux.
- Une documentation générée depuis les CRD, publiée sur un site par operator.

**Technos et outils :** [Weebo-SI Operator Kit](/docs/project/weebogitops/operator-kit) · [Rust](/docs/techno/language/back/rust)
