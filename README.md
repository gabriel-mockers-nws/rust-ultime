# rust-ultime

**Une skill pour Claude Code qui aide à construire des applications de bureau en Rust, avec une interface choisie par vous et non par défaut.**

![Rust 2024](https://img.shields.io/badge/Rust-%C3%A9dition%202024-b7410e) ![Licence MIT](https://img.shields.io/badge/licence-MIT-blue) ![Claude Code](https://img.shields.io/badge/Claude%20Code-skill-5a4fcf)

![La vitrine en style Fluent](docs/fluent.jpg)

Demandez à un assistant une « app Rust avec une interface » : vous obtenez souvent une fenêtre au hasard, de la logique mêlée à l'affichage et du code jamais lancé. Cette skill impose l'ordre inverse : choisir le style, cadrer, choisir la pile, construire un cœur testé, puis contrôler sur l'application ouverte.

## Sommaire

- [Choisir son style en le voyant](#choisir-son-style-en-le-voyant)
- [Ce que fait la skill](#ce-que-fait-la-skill)
- [Installation](#installation)
- [Utilisation](#utilisation)
- [Piles proposées](#piles-proposées)
- [Contenu du dépôt](#contenu-du-dépôt)
- [Limites connues](#limites-connues)
- [Licence](#licence)

## Choisir son style en le voyant

La skill embarque une **vitrine** : un petit programme qui montre le même écran dans cinq styles, en clair et en sombre. Un clic sur « Choisir ce style » enregistre la préférence dans `~/.claude/rust-ui-style.txt`, que la skill relit ensuite.

| Apple (macOS) | Material 3 |
|---|---|
| ![Style Apple](docs/apple.jpg) | ![Style Material 3](docs/material.jpg) |
| **GNOME Adwaita** | **Terminal** |
| ![Style Adwaita](docs/adwaita.jpg) | ![Style terminal](docs/terminal.jpg) |

<details>
<summary>Exemple en thème sombre</summary>

![Material 3 en sombre](docs/material-sombre.jpg)

</details>

La vitrine **imite** ces styles avec `egui` pour permettre de comparer. Elle n'utilise pas les contrôles natifs de chaque plateforme.

## Ce que fait la skill

| Étape | Contenu | Terminé quand |
|---|---|---|
| 1. Style | Lit la préférence, sinon propose la vitrine | un style est nommé |
| 2. Cadrage | Spec de dix lignes : action principale, états vide, chargement, erreur | chaque état a son contenu |
| 3. Pile | Une seule bibliothèque, justifiée ; toute dépendance est demandée | la pile est retenue |
| 4. Construction | `core/` sans interface et testé, `app/` mince | chaque règle a un test |
| 5. Contrôle | fmt, clippy, tests, captures, clavier, contraste, échelle 200 % | chaque ligne est cochée ou déclarée non vérifiée |

Quelques règles qu'elle fait respecter :

- la vue ne calcule rien : elle envoie des messages et affiche un état ;
- tout travail de plus de 16 ms sort du fil d'interface ;
- aucune API écrite de mémoire sans être compilée ;
- aucune donnée inventée présentée comme réelle, aucun contrôle sans effet.

## Installation

Il faut [Claude Code](https://claude.com/claude-code), Git et, pour compiler, [Rust](https://rustup.rs).

Windows (PowerShell) :

```powershell
git clone https://github.com/gabriel-mockers-nws/rust-ultime.git "$env:USERPROFILE\.claude\skills\rust-ultime"
```

macOS et Linux :

```sh
git clone https://github.com/gabriel-mockers-nws/rust-ultime.git ~/.claude/skills/rust-ultime
```

## Utilisation

Dans Claude Code, appelez `/rust-ultime`, ou décrivez simplement votre besoin :

> Crée une app de bureau en Rust qui renomme des photos par date de prise de vue.

Pour lancer la vitrine seule :

```sh
cd assets/vitrine
cargo run --release
```

La première compilation télécharge `eframe` et ses dépendances.

La skill s'appuie, **si vous les avez**, sur d'autres skills : `rust-best-practices`, `frontend-design`, `tdd`, `diagnosing-bugs`, `security-audit`, entre autres. Elles ne sont pas fournies ici et ne sont pas obligatoires.

## Piles proposées

| Besoin | Bibliothèque |
|---|---|
| WinUI 3 véritable, Windows seul | `windows-reactor` (préversion) |
| Multiplateforme avec styles prêts | `slint` (vérifier la licence) |
| Outil interne, thème sur mesure | `eframe` / `egui` |
| Architecture à messages | `iced` |
| Interface web | `tauri` |
| Web et bureau tout en Rust | `dioxus` |
| Terminal | `ratatui` |

Les versions et les réserves sont dans [references/piles.md](references/piles.md), relevées le 31 décembre 2026.

## Contenu du dépôt

```text
SKILL.md              la démarche suivie par Claude
references/
  piles.md            choisir la bibliothèque d'interface
  styles.md           jetons de chaque style et guides officiels
  winui.md            notes sur WinUI 3 en Rust
  controle.md         liste de contrôle avant livraison
assets/
  vitrine/            programme de comparaison des styles (egui)
  winui/              point de départ WinUI 3
docs/                 captures de ce README
```

## Limites connues

- La vitrine n'a été compilée et essayée que sous **Windows 11**.
- `assets/winui` n'a **jamais été compilé** : considérez-le comme une ébauche.
- La navigation au clavier et l'affichage à 200 % n'ont pas été entièrement vérifiés.
- La skill et la vitrine sont rédigées en français.

## Licence

[MIT](LICENSE). Les noms et styles évoqués (Fluent, Apple, Material, GNOME) appartiennent à leurs détenteurs ; ce projet n'est affilié à aucun d'eux et n'embarque ni leurs polices ni leurs icônes.
