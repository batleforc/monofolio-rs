---
title: "Proxmox"
description: "Proxmox VE - Plateforme de virtualisation"
---

## Proxmox VE

Proxmox VE (Virtual Environment) est une plateforme open source de virtualisation de serveurs. Elle permet de faire tourner des machines virtuelles et des conteneurs sur un seul serveur physique, et offre une solution puissante et flexible pour gérer son infrastructure virtuelle. Proxmox VE prend en charge à la fois KVM pour la virtualisation complète et LXC pour la virtualisation par conteneurs, ce qui en fait un choix polyvalent pour différents cas d'usage.

J'ai d'abord utilisé Proxmox pour faire tourner quelques VM de test. Au bout d'un moment, je me suis enfoncé plus loin dans le terrier du lapin et j'ai commencé à m'en servir pour orchestrer la création de nodes Talos à l'aide de Cluster API. C'est la [V1 de Weebo-SI](https://batleforc.github.io/weebo-si/1.Proxmox/architecture.html).
