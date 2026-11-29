---
title: "Talos"
description: "Talos Linux - le système d'exploitation de Kubernetes"
---

## Talos

Talos Linux est un système d'exploitation conçu uniquement pour faire tourner Kubernetes. Pas de SSH, pas de shell, pas de gestionnaire de paquets : tout passe par une API, ce qui rend les nodes immuables et bien plus difficiles à faire dériver ou à casser.

Talos a remplacé K3s comme base de ma production avec Weebo 5. Dans Weebo SI, Pulumi le déploie sur les nodes.

Dans [Weebo SI](/docs/project/weebogitops) : le chantier [Infra](/docs/project/weebogitops/infra). Voir aussi : [Pulumi](/docs/techno/infra/pulumi) · [K3s](/docs/techno/infra/kube/k3s) · [Cilium](/docs/techno/infra/kube/cilium).
