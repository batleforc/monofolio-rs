---
title: "Monofolio-CICD"
description: "Monofolio CICD"
---

## Objectif

- Créer une version « beta » du site Monofolio, déployée automatiquement et qui suit la branche `main` du dépôt.
- Créer une version « production » du site Monofolio, déployée automatiquement et qui correspond à un `tag` du dépôt, avec un lien vers une Release Note contenant le Changelog.
- S'assurer que la version « production » est testée en profondeur

### Flux de déploiement

- Build du Frontend si un dossier lié au Frontend a changé.
  - apps/front
  - libs/front/*
- Build du Backend si un dossier lié au Backend a changé.
  - apps/back
  - libs/back/*
  - folio_content
- Push des images vers un registry de conteneurs.
- Déploiement des images sur un cluster Kubernetes.

### Flux de test

- Lancer les tests de Code Coverage sur le Backend
- Lancer les tests E2E sur le Frontend
- Lancer les tests Lighthouse sur le Frontend/backend <https://github.com/jenkins-x/lighthouse/blob/main/docs/install_lighthouse_with_tekton.md>
- Lancer les tests de sécurité sur le Backend et le Frontend

### Déroulé d'un déploiement

- Écrire le code dans une nouvelle branche
- Créer une Pull Request
- La PR est testée par Github Actions, puis le flux de test est exécuté.
- Si le flux de test et les checks de la PR passent, la PR est mergée dans la branche `main`.
- Le flux de release est exécuté et la version `beta` est déployée.
- Si la version `beta` est stable, un nouveau tag est créé et la version `production` est déployée.

#### Test

test 12345

```mermaid
flowchart TD;
    subgraph "Development flow"
      A([Write code in a new branch]) --> B[Create a Pull Request];
    end
    subgraph "Test flow"
      B --> C{Test Start};
      C --> GA[Test by Github Actions]
      C --> TKT[Test flow by Tekton];
      GA --> D{Test ok?};
      TKT --> D;
      D -- If test nok --> E[PR is updated with information];
    end
    subgraph "Release flow"
      D -- If test ok --> F[PR is merged into the `main` branch];
      F -- If Front changed --> G[Build the Frontend];
      F -- If Back changed --> H[Build the Backend];
      G --> I[Push the images to a conteneur registry];
      H --> I;
      I --> J[Deploy the helm chart];
    end

```

## Tâches

- [x] Mettre à jour Github avec le statut du pipeline <https://hub.tekton.dev/tekton/task/github-set-status>
- [ ] Générer un Software Bill of Materials (SBOM) <https://hub.tekton.dev/tekton/task/syft>
- [ ] Analyser le SBOM à la recherche de vulnérabilités <https://hub.tekton.dev/tekton/task/grype>
- [ ] Envoyer une notification sur discord <https://hub.tekton.dev/tekton/task/send-to-webhook-discord>
  - Quand une PR passe le flux de test
  - Quand une PR est mergée
  - Quand une nouvelle version est déployée (beta ou production)
  - Quand une vulnérabilité est trouvée (je ne sais pas s'il est possible d'envoyer la vulnérabilité de github vers discord)
- [x] Créer un chart Helm pour le backend/frontend
- [x] Build du Frontend/Backend
- [ ] Vérifier que le chart helm du Frontend/Backend est correct <https://hub.tekton.dev/tekton/task/pluto>
- [ ] Vérifier les secrets <https://hub.tekton.dev/tekton/task/kube-linter>

## Événements Github à écouter

- [ ] Pull Request « opened, synchronized »
- [x] Push sur la branche `main`
- [ ] Tag créé
