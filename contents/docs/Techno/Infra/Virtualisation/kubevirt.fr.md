---
title: "KubeVirt"
description: "KubeVirt - La virtualisation sur Kubernetes"
---

## KubeVirt

KubeVirt est de loin mon moteur de virtualisation préféré. Il permet, en suivant les mêmes principes que Kubernetes, de faire tourner des machines virtuelles dans son cluster Kubernetes. Il permet aussi de suivre les mêmes principes GitOps que ceux qu'on applique à son cluster Kubernetes.

J'utilise KubeVirt pour faire tourner différents types de VM et, comme avec Proxmox, je m'en sers pour orchestrer la création de nodes Talos à l'aide de Cluster API. C'est la [V2 de Weebo-SI](https://batleforc.github.io/weebo-si/1.Kubevirt/architecture.html).
