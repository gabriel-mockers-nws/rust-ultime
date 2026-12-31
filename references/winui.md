# WinUI 3 avec windows-reactor 0.101 (préversion)

Sources : dépôt `microsoft/windows-rs` (MIT/Apache-2.0), `crates/libs/reactor/readme.md` et `crates/samples/reactor/`. Point de départ dans `assets/winui/`, **jamais compilé** : le compiler et le corriger avant de s'y fier.

## Exécution
- Runtime attendu : Windows App Runtime 2.6.4 installé.
- Autonome : `[build-dependencies] windows-reactor-setup = "0.101"` et `build.rs` appelant `windows_reactor_setup::as_self_contained()`. On livre l'exe **avec** ses DLL : ce n'est pas un fichier unique.

## Modèle
`trait Component { type Input; type Message; fn create; fn update; fn view }`, lancé par `App::run_component::<C>(input)`.
`update` et `view` tournent sur le fil d'interface.

## Gestes (relevés dans les exemples officiels)
- Événement : `.on_click(context.message(Message::X))`, `.on_text_changed(context.callback(Message::Text))`, enfant vers parent : `.on_click(context.forward())`.
- Tâche de fond : `_ = context.spawn_background(move |_| Message::Completed(n));` et `.is_enabled(!self.busy)`.
- Liste à clés : `KeyedView::new(clé, View::component::<Row>(input))`, `StackPanel::new().keyed_children(rows)`.
- Saisie : `TextBox::new().text(..).placeholder_text(..).on_text_changed(..)` ; `NumberBox::new().minimum(..).maximum(..).value(..)`.
- Navigation : `NavigationView::new().pane_display_mode(NavigationViewPaneDisplayMode::Left)`, `NavigationViewItem::new().tag(..).content(..).icon(..)`, `.on_selection_changed(..)`.
- Grille : `Grid::new().rows([GridLength::Auto, GridLength::Star(1.0)])`, enfants avec `.grid_row(n)`.
- Fenêtre : `context.window_visuals(WindowVisuals::new().client_size(760.0, 500.0).theme(WindowTheme::System).backdrop(SystemBackdrop::Mica))`.
- Fonds : `SystemBackdrop::{None, Mica, MicaAlt, Acrylic}`, `ThemeBrush::SolidBackground`.

## Non documenté au 2026-12-31
Colonnes de grille, noms d'accessibilité (AutomationProperties), outillage de test. Chercher dans les sources de la crate avant d'en écrire, et signaler à l'utilisateur ce qui reste impossible.
