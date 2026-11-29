---
title: "Kloak"
description: "Kloak - protection des secrets par eBPF pour les workloads Kubernetes"
---

## Kloak

Kloak est un outil de sécurité pour Kubernetes qui s'appuie sur eBPF pour injecter les secrets dans le runtime des conteneurs. Par exemple, il empêche l'exfiltration des secrets depuis un conteneur en remplaçant le vrai token (`gpat-**`) par un faux (`kloak-**`) à l'intérieur du conteneur. Si la requête vise le bon endpoint (github.com), le faux token est remplacé par le vrai ; sinon, c'est le faux qui part et la requête échoue.

Kloak fera partie du travail sur la sécurité runtime autour de Weebo SI.

Dans [Weebo SI](/docs/project/weebogitops) : le chantier [Sécurité](/docs/project/weebogitops/security). Voir aussi : [KubeArmor](/docs/techno/infra/security/kubearmor) · [Tetragon](/docs/techno/infra/security/tetragon).
