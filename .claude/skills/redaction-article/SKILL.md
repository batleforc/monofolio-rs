---
name: redaction-article
description: Écrire, relire ou mettre en forme un article de blog Monofolio (contents/blogs/*.md) — créer le brouillon, remplir le front matter, transformer des notes en article, corriger l'orthographe et la typographie française sans changer la voix de l'auteur, puis vérifier avec task lint:content et task spell. Use when the user asks to write, draft, review, proofread or publish a blog post or article on this site.
---

# Rédaction d'un article Monofolio

Les articles sont des fichiers Markdown dans `contents/blogs/<slug>.md`, en français. Le slug, donc l'URL `/blogs/<slug>`, vient du nom du fichier.

## Déroulé

1. **Créer** : `task new:post -- "Titre de l'article"` crée `contents/blogs/<slug>.md` en brouillon (`draft: true`), daté de maintenant en UTC. La commande n'écrase jamais un fichier qui existe déjà.
2. **Écrire** : remplir le front matter (voir plus bas), puis le corps.
3. **Prévisualiser** : avec `task dev`, les brouillons sont publiés en local, avec le titre préfixé par `[Brouillon]`. Les builds de production ne les montrent jamais.
4. **Vérifier** :
   - `task lint:content` : liens internes cassés, médias absents, liens vers un brouillon, champ de front matter inconnu (faute de frappe), description vide ou trop longue, technos sans page, tags écrits de plusieurs façons. Une erreur bloque le commit, un avertissement non.
   - `task spell` : orthographe et grammaire françaises (LTeX+). Ajouter les noms propres et le jargon légitimes au `dictionary.fr` de `.ltex.json`, pas les vraies fautes.
5. **Publier** : passer `draft: false` et mettre `date` à la date de publication réelle.

## Front matter

```yaml
---
date: 2026-11-29T10:00:00Z     # publication, RFC 3339 UTC; sans date ni historique git, la page reste cachée
title: "Titre affiché"
description: "Une phrase d'accroche, 160 caractères au plus (SEO, carte de partage, RSS)."
spec:
  blog: true
  project: false
  doc: false
draft: true
tags:                           # minuscules, kebab-case, réutiliser les tags existants
  - weebo-si
techno:                         # exactement le `title` d'une page de contents/docs/Techno
  - ArgoCD
image: "media#mon-image.png"    # optionnelle
---
```

- Les seules clés reconnues sont : `title`, `description`, `tags`, `draft`, `date`, `spec`, `links`, `techno`, `image`, `mindmap`, `stack`, `quest`, `release`. Toute autre clé est ignorée par le build et signalée par le lint.
- Pour retrouver les tags existants : `grep -rh -A20 '^tags:' contents/blogs | grep '^  -' | sort | uniq -c | sort -rn`.

## Markdown pris en charge

- Le titre de la page vient du front matter : le corps commence aux `##`.
- Les liens internes passent par des handles, qui sont vérifiés par le lint :
  - `media#chemin/fichier.png` → fichier dans `contents/media/` ;
  - `blog#slug` → un autre article ;
  - `doc#chemin/page` → une page de doc, par exemple `doc#techno/infra/kube/cilium` ;
  - `project#nom` → une page de projet.
- Les blocs de code ont la coloration syntaxique (shiki). Un bloc ` ```mermaid ` est rendu en SVG au build.
- Tables, notes de bas de page `[^1]`, listes de tâches `- [ ]` et texte ~~barré~~ sont disponibles.

## Voix et style de l'auteur

Ce qui suit est tiré des articles existants. C'est à respecter, pas à « améliorer ».

- On écrit à la première personne (« je ») et on s'adresse au lecteur en « vous ». Le ton est direct et enthousiaste, avec des points d'exclamation mesurés.
- Les paragraphes sont courts. Les listes à puces servent pour les programmes et les énumérations de technos, avec un lien vers le site officiel de chaque outil la première fois qu'il apparaît.
- L'article se termine par un appel à l'action concret : rendez-vous sur Twitch, retours sur Bluesky, etc.
- Si une IA a aidé à écrire l'article, l'auteur le dit dans une courte mention en fin d'article. Ne pas l'enlever.

## À partir d'une dictée

Pour dicter, l'auteur lance `task dictate -- <nom>` : la commande enregistre jusqu'à ce qu'il appuie sur Entrée. Avec `task dictate -- <nom> fichier.m4a`, elle transcrit un enregistrement existant. La transcription se fait hors ligne avec whisper.cpp et arrive dans `.dictation/<nom>.txt` (gitignoré). La première fois, il faut lancer `task dictate:setup`, qui télécharge le modèle (~550 Mo).

Pour transformer une transcription en article :

- Créer d'abord le brouillon avec `task new:post`, puis y verser le texte.
- Retirer les tics de l'oral (« du coup », « en fait », « voilà », répétitions, faux départs) et découper en paragraphes courts et en `##`.
- Garder les phrases, les tournures et l'humour de l'auteur : c'est sa voix, on nettoie l'oral, on ne réécrit pas.
- Les noms techniques sont souvent mal transcrits (« si y'en » pour Cilium). Corriger seulement ce qui est évident, lister les cas douteux en fin de réponse et ne jamais deviner un nom de projet.
- La dictée n'a ni liens ni front matter. Proposer des liens officiels pour les outils cités, puis demander à l'auteur la description, les tags et les technos s'ils ne ressortent pas clairement du texte.
- Un mot que whisper rate souvent va dans le `dictionary.fr` de `.ltex.json` : cette liste lui sert aussi de vocabulaire.

## Relire un brouillon

- Corriger l'orthographe, l'accord et la typographie française :
  - espace avant `: ; ! ?` ;
  - `à` et non `a` quand c'est la préposition ;
  - heures sous la forme « 16 h » ;
  - guillemets « » dans la prose.
- Ne pas réécrire les phrases qui sont seulement un choix de style. Proposer une reformulation pour les passages ambigus et laisser l'auteur décider.
- Signaler les affirmations techniques douteuses ou datées au lieu de les corriger sans le dire.
- Toujours finir par `task lint:content` et `task spell -- contents/blogs/<slug>.md`, puis rapporter ce qui reste.
