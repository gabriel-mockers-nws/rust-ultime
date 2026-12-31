# Choisir la pile d'interface

Versions relevées sur docs.rs le 2026-12-31 : les revérifier avant d'écrire un `Cargo.toml`.

| Besoin | Pile | Version | À savoir |
|---|---|---|---|
| Vrai WinUI 3, Windows seul | `windows-reactor` (Microsoft) | 0.101 | **préversion**, API mouvante, peu documentée |
| Natif multiplateforme, styles prêts | `slint` | 1.19 | styles `fluent`, `material`, `cupertino`, `cosmic`, `native` ; licence GPLv3, gratuite avec mention, ou commerciale : la faire choisir |
| Outil interne, visualisation, thème sur mesure | `eframe` / `egui` | 0.38 | MIT/Apache ; rendu maison, accessibilité à contrôler |
| Architecture à messages, rendu maison | `iced` | 0.14 | pas encore 1.0 |
| Interface web, équipe à l'aise en HTML/CSS | `tauri` | 2.13 | WebView ; la 3 est en alpha |
| Tout en Rust, web et bureau | `dioxus` | 0.7 | la 0.8 est en alpha |
| Terminal | `ratatui` | à relever | pas de fenêtre |

Effet de fond (Mica, Acrylic, vibrancy, Liquid Glass) hors WinUI : `window-vibrancy` 0.9, fenêtre transparente requise.

Défaut selon le style : `fluent` sur Windows seul → `windows-reactor`, avec repli `slint` style `fluent` si la préversion bloque ; `apple`, `material`, multiplateforme → `slint` ; `adwaita` réel sous Linux → `relm4`/`gtk4` (à relever) ; `terminal` → `ratatui`.

Une fonction absente de la documentation se lit dans les sources de la crate (`~/.cargo/registry/src`) ou ses exemples, puis se compile. Écrire une API de mémoire sans la compiler est un échec.
