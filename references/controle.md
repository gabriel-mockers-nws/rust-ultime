# Contrôle avant de conclure

## Code
- `cargo fmt --check`
- `cargo clippy --all-targets --locked -- -D warnings`
- `cargo test --locked`
- Logique qui analyse, calcule ou met en cache : un test aléatoire comparé à une référence simple.
- Performance annoncée : mesurée en `--release`, avant et après.

## Interface, sur l'app réellement ouverte
- Capture de chaque écran, en clair et en sombre, puis la regarder.
- Tout au clavier : ordre de tabulation, focus visible, Échap.
- Contraste 4,5:1 (texte) et 3:1 (contrôles).
- Échelle Windows 100 % et 200 % ; fenêtre à sa taille minimale, rien de coupé.
- États vide, chargement, erreur ; textes longs et accentués.
- Aucune donnée inventée présentée comme réelle ; aucun contrôle sans effet.
- Le style tient à l'identité du sujet : une couleur, un moment fort, le reste calme.

## Livraison
- `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` : pas de console en version finale, console gardée en débogage.
- Exe testé hors du dossier de compilation ; dépendances d'exécution listées.
