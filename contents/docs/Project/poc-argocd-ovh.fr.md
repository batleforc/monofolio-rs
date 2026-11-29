---
title: "Poc ArgoCD OVH"
description: "Poc ArgoCD OVH est un proof of concept qui servira à tester l'intégration d'ArgoCD avec OVH Kubernetes Engine."
---

## Poc ArgoCD OVH

Ce projet est un proof of concept qui servira à tester en même temps l'intégration d'**ArgoCD** avec OVH Kubernetes Engine et le Public Cloud d'OVH.

Le but de ce projet est d'avoir une infrastructure basique (3 nodes) avec un load balancer (MetalLB X Ovh) et un système GitOps (ArgoCD) qui déploiera une stack simple.

La stack simple est composée de :

- Un Ingress controller (Haproxy)
- Un gestionnaire de certificats (Cert-manager)
- Une application web simple (Guestbook)
- Un endpoint pour accéder soit à l'application web, soit à l'UI d'ArgoCD

Le projet est disponible sur [Github](https://github.com/batleforc/poc-argocd-ovh)
