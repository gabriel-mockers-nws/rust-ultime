# Styles

Un style fixe des **jetons** (couleurs, rayons, échelle de texte, espacement, place de la navigation). Les déclarer dans un seul module `theme` ; aucune couleur ni taille en dur ailleurs. La couleur d'accent du système prime sur les valeurs ci-dessous.

Valeurs de départ, issues des guides publics de chaque plateforme ; pour une livraison native, vérifier le guide cité.

## fluent (Windows 11) — learn.microsoft.com/windows/apps/design
Segoe UI Variable. Texte 14/20, légende 12, sous-titre 20 semi-gras, titre 28. Grille de 4. Rayon 4 (contrôles), 8 (surfaces et fenêtres). Mica sur le fond de fenêtre, Acrylic sur l'éphémère (menus). Navigation à gauche (`NavigationView`). Réglages en cartes pleine largeur : libellé et description à gauche, contrôle à droite. Accent `#005FB8` clair, `#60CDFF` sombre. Icônes Fluent System Icons (MIT).

## apple (macOS, iOS) — developer.apple.com/design/human-interface-guidelines
Texte 13 sur macOS, 17 sur iOS ; cibles tactiles 44 pt. Barre latérale translucide, listes groupées à séparateurs, interrupteurs, bouton principal à droite. Liquid Glass réservé à la couche de navigation, jamais au contenu, et l'utilisateur peut en régler la transparence : le contraste tient sans lui. La police San Francisco et les SF Symbols sont licenciés pour les plateformes Apple : sur Windows ou Linux, utiliser une autre police et d'autres icônes.

## material (Material 3) — m3.material.io
Texte 14 à 16, titres 22 à 28. Grille de 8, cibles 48 dp. Rayon 12 à 16 (cartes), boutons en pilule. Rail de navigation, surfaces teintées plutôt qu'ombres, un bouton d'action proéminent.

## adwaita (GNOME) — developer.gnome.org/hig
Barre d'en-tête portant le titre centré et les actions, pas de barre de menus. Listes encadrées dans une colonne centrée d'environ 600. Rayon 12 (cartes), 6 (contrôles). Espacement 6 / 12 / 18.

## terminal
`ratatui` : chasse fixe, tout au clavier, aide des touches en bas, lisible sans couleur.

## Autre demande
Demander une capture ou un nom d'app de référence, en tirer les mêmes jetons, les montrer avant de coder. S'inspirer d'une disposition est permis ; logos, icônes, polices et illustrations d'un tiers ne se copient pas.

## Sources officielles

- Fluent : fluent2.microsoft.design/get-started/design, /get-started/develop, /shapes ; learn.microsoft.com/fr-fr/windows/apps/design/ ; github.com/microsoft/microsoft-ui-xaml
- Apple : developer.apple.com/design/human-interface-guidelines/
- Material 3 : m3.material.io (/components, /styles, /foundations, /develop) ; pages en JavaScript, à lire avec un navigateur
- Adwaita : developer.gnome.org/hig/ ; gitlab.gnome.org/GNOME/libadwaita (refuse la lecture automatisée)
- Terminal : trends.daisyui.com/trend/terminal-cli-ui/
