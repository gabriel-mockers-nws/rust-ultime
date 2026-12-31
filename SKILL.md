---
name: rust-ultime
description: "Développer une application Rust avec interface graphique (WinUI 3 / Fluent par défaut, ou style Apple, Material, GNOME, terminal, web). Utiliser pour créer ou refondre une app de bureau Rust, choisir une bibliothèque d'interface, ou montrer les styles possibles à l'utilisateur."
---

# Rust ultime

Une app réussie a un **cœur** sans interface, testé, et une **coque** graphique mince au style choisi par l'utilisateur.

Autres skills à appeler au moment utile, **si elles sont installées** (sinon, continuer sans) : `rust-best-practices` (tout code Rust), `global-efficient-sdd-coding` (spec, budget, dépendances, secrets), `frontend-design` et `frontend-orchestrator` (direction visuelle et anti-slop), `tdd`, `diagnosing-bugs`, `security-audit`. Leurs règles restent chez elles.

## 1. Style par défaut

Lire `~/.claude/rust-ui-style.txt` (un identifiant : `fluent`, `apple`, `material`, `adwaita`, `terminal`). Une demande explicite de l'utilisateur prime sur le fichier.

Fichier absent : lancer la **vitrine** (`assets/vitrine/`), un exécutable autonome qui montre le même écran dans chaque style, clair et sombre. La copier dans un dossier de travail, la compiler (`cargo build --release`), l'ouvrir, et laisser l'utilisateur cliquer sur « Choisir ce style ». La compilation télécharge `eframe` : demander avant.

La vitrine **imite** les styles pour comparer ; elle n'utilise pas les contrôles natifs. Le dire à l'utilisateur.

Terminé quand : un style est nommé par l'utilisateur ou lu dans le fichier.

## 2. Cadrer

Spec de dix lignes au plus : ce que fait l'app, pour qui, l'action principale de l'écran, les plateformes, les états vide / chargement / erreur. Lire les manifestes existants avant de proposer une pile.

Terminé quand : chaque état a son contenu et l'action principale est unique.

## 3. Choisir la pile

Suivre `references/piles.md`. Toute dépendance nouvelle demande l'accord de l'utilisateur, avec son nom, sa licence et la raison.

Terminé quand : une seule pile est retenue, avec une phrase qui la justifie.

## 4. Construire

- Disposition : un workspace, `core/` (logique, erreurs typées, tests) et `app/` (interface). `core` ne dépend d'aucune bibliothèque d'interface.
- L'interface envoie des **messages**, le cœur renvoie un **état** : la vue ne calcule rien.
- Tout travail de plus de 16 ms sort du fil d'interface et se montre (progression, annulation).
- Écrire le test du cœur avant le comportement.
- Style : lire la section du style retenu dans `references/styles.md`. Pour WinUI, lire aussi `references/winui.md`.

Terminé quand : chaque règle de la spec a un test dans `core`, et chaque état de la spec est atteignable à l'écran.

## 5. Contrôler

Passer `references/controle.md` en entier. Une preuve manquante se déclare : « non vérifié », avec la raison.

Terminé quand : chaque ligne est cochée ou déclarée non vérifiée.
