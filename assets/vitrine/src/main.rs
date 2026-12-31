//! Vitrine : un même écran dans plusieurs styles. Imitations pour comparer, pas des contrôles natifs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod prefs;
mod theme;

use eframe::egui::{
    self, Align, Button, Color32, CornerRadius, FontFamily, Layout, Margin, RichText, Sense,
    Stroke, TextFormat, Ui, pos2, text::LayoutJob, vec2,
};
use theme::{Metrics, Nav, Palette, Rgb, Style};

const PAGES: [&str; 3] = ["Sauvegarde", "Dossiers", "Réglages"];
const FREQUENCIES: [&str; 3] = ["Toutes les heures", "Chaque jour", "Chaque semaine"];

struct Demo {
    style: Style,
    dark: bool,
    page: usize,
    automatic: bool,
    frequency: usize,
    destination: String,
    status: String,
}

struct Look {
    p: Palette,
    m: Metrics,
}

fn color([r, g, b]: Rgb) -> Color32 {
    Color32::from_rgb(r, g, b)
}

impl Look {
    fn text(&self, content: &str, size: f32, tone: Rgb) -> RichText {
        RichText::new(content).size(size).color(color(tone))
    }

    fn body(&self, content: &str) -> RichText {
        self.text(content, self.m.body, self.p.text)
    }

    fn muted(&self, content: &str) -> RichText {
        self.text(content, self.m.caption, self.p.muted)
    }
}

impl Demo {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        load_system_font(&cc.egui_ctx);
        let saved = prefs::default_path().and_then(|path| prefs::load(&path));
        Self {
            style: saved.unwrap_or(Style::Fluent),
            dark: false,
            page: 0,
            automatic: true,
            frequency: 1,
            destination: "D:\\Sauvegardes".to_owned(),
            status: String::new(),
        }
    }

    /// Barre propre à la vitrine, identique dans tous les styles.
    fn chooser(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            for style in Style::ALL {
                if ui
                    .selectable_value(&mut self.style, style, style.label())
                    .changed()
                {
                    self.status.clear();
                }
            }
            ui.separator();
            ui.checkbox(&mut self.dark, "Sombre");
            ui.separator();
            if ui.button("Choisir ce style").clicked() {
                self.status = self.remember();
            }
        });
    }

    fn remember(&self) -> String {
        let Some(path) = prefs::default_path() else {
            return "Dossier utilisateur introuvable : style non enregistré.".to_owned();
        };
        match prefs::save(&path, self.style) {
            Ok(()) => format!(
                "Style « {} » enregistré dans {}",
                self.style.label(),
                path.display()
            ),
            Err(error) => format!("Enregistrement impossible : {error}"),
        }
    }

    fn navigation(&mut self, ui: &mut Ui, look: &Look, horizontal: bool) {
        let dark = self.dark;
        let mut items = |ui: &mut Ui| {
            for (index, name) in PAGES.iter().enumerate() {
                let selected = self.page == index;
                if self.style == Style::Material {
                    if rail_item(ui, look, dark, index, name, selected).clicked() {
                        self.page = index;
                    }
                    continue;
                }
                let tone = if selected {
                    look.p.on_select
                } else {
                    look.p.text
                };
                let label = if self.style == Style::Terminal {
                    format!("{} {name}", index + 1)
                } else {
                    (*name).to_owned()
                };
                let width = match look.m.nav {
                    Nav::Sidebar => 180.0,
                    Nav::Rail => 96.0,
                    Nav::Header | Nav::Toolbar => 0.0,
                };
                let fill = if selected {
                    color(look.p.select)
                } else {
                    Color32::TRANSPARENT
                };
                let button = Button::new(look.text(&label, look.m.body, tone))
                    .fill(fill)
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(look.m.control_radius))
                    .min_size(vec2(width, look.m.row.min(44.0)));
                let response = ui.add(button);
                if selected && self.style == Style::Fluent {
                    // Indicateur le long du bord gauche.
                    let edge = response.rect.left_center();
                    let bar =
                        egui::Rect::from_min_size(pos2(edge.x, edge.y - 8.0), vec2(3.0, 16.0));
                    ui.painter()
                        .rect_filled(bar, CornerRadius::same(2), color(look.p.accent));
                }
                if response.clicked() {
                    self.page = index;
                }
            }
        };
        if horizontal {
            ui.horizontal(&mut items);
        } else {
            ui.vertical(&mut items);
        }
    }

    fn content(&mut self, ui: &mut Ui, look: &Look) {
        let mut title = look.text(PAGES[self.page], look.m.title, look.p.text);
        if self.style != Style::Terminal {
            title = title.family(FontFamily::Name(SEMIBOLD.into()));
        }
        ui.label(title);
        ui.add_space(12.0);
        match self.page {
            0 => self.backup_page(ui, look),
            1 => {
                // État vide : il dit quoi faire.
                ui.label(look.body("Aucun dossier à sauvegarder."));
                ui.label(look.muted("Ajoutez un dossier pour lancer la première sauvegarde."));
            }
            _ => group(ui, look, |ui| {
                setting(
                    ui,
                    look,
                    "Thème sombre",
                    "Change toute la fenêtre",
                    |ui, _| {
                        switch(ui, look, "Thème sombre", &mut self.dark);
                    },
                );
            }),
        }
        if !self.status.is_empty() {
            ui.add_space(8.0);
            ui.label(look.muted(&self.status));
        }
    }

    fn backup_page(&mut self, ui: &mut Ui, look: &Look) {
        group(ui, look, |ui| {
            setting(
                ui,
                look,
                "Sauvegarde automatique",
                "Pendant que l'ordinateur est allumé",
                |ui, _| switch(ui, look, "Sauvegarde automatique", &mut self.automatic),
            );
            divider(ui, look);
            setting(
                ui,
                look,
                "Fréquence",
                "Entre deux sauvegardes",
                |ui, label| {
                    ui.add_enabled_ui(self.automatic, |ui| {
                        egui::ComboBox::from_id_salt("frequence")
                            .selected_text(look.body(FREQUENCIES[self.frequency]))
                            .show_ui(ui, |ui| {
                                for (index, name) in FREQUENCIES.iter().enumerate() {
                                    ui.selectable_value(&mut self.frequency, index, *name);
                                }
                            })
                            .response
                            .labelled_by(label);
                    });
                },
            );
            divider(ui, look);
            setting(
                ui,
                look,
                "Destination",
                "Dossier ou disque externe",
                |ui, label| {
                    let margin = if self.style == Style::Material {
                        Margin::symmetric(16, 12)
                    } else {
                        Margin::symmetric(8, 4)
                    };
                    ui.scope(|ui| {
                        let accent = color(look.p.accent);
                        let selection = &mut ui.visuals_mut().selection;
                        selection.stroke = Stroke::new(2.0, accent);
                        selection.bg_fill = accent.gamma_multiply(0.3);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.destination)
                                .desired_width(200.0)
                                .margin(margin),
                        )
                        .labelled_by(label);
                    });
                },
            );
        });
        ui.add_space(16.0);
        ui.scope(|ui| {
            if self.style == Style::Material {
                ui.spacing_mut().button_padding.x = 24.0;
            } else {
                ui.spacing_mut().button_padding.x = 12.0;
            }
            let label = look.text("Sauvegarder maintenant", look.m.body, look.p.on_accent);
            let primary = Button::new(label)
                .fill(color(look.p.accent))
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(look.m.button_radius))
                .min_size(vec2(0.0, look.m.button_height));
            if ui.add(primary).clicked() {
                self.status = "Démonstration : aucun fichier n'est copié.".to_owned();
            }
        });
    }
}

/// Entrée de rail Material 3 : icône dans sa pilule, libellé dessous.
fn rail_item(
    ui: &mut Ui,
    look: &Look,
    dark: bool,
    index: usize,
    name: &str,
    selected: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(96.0, 64.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, name)
    });
    let center = pos2(rect.center().x, rect.top() + 20.0);
    let pill = egui::Rect::from_center_size(center, vec2(56.0, 32.0));
    let painter = ui.painter();
    let radius = CornerRadius::same(16);
    if selected {
        painter.rect_filled(pill, radius, color(look.p.select));
    } else if response.hovered() {
        painter.rect_filled(pill, radius, color(look.p.select).gamma_multiply(0.5));
    }
    if response.has_focus() {
        painter.rect_stroke(
            pill,
            radius,
            Stroke::new(2.0, color(look.p.accent)),
            egui::StrokeKind::Outside,
        );
    }
    let (icon, label) = if selected {
        (look.p.on_select, Style::rail_label(dark))
    } else {
        (look.p.muted, look.p.muted)
    };
    rail_icon(painter, center, index, color(icon));
    painter.text(
        pos2(center.x, rect.top() + 40.0),
        egui::Align2::CENTER_TOP,
        name,
        egui::FontId::proportional(look.m.caption),
        color(label),
    );
    response
}

/// Icônes au trait dans un carré de 24 : sauvegarde, dossier, réglages.
fn rail_icon(painter: &egui::Painter, center: egui::Pos2, index: usize, tint: Color32) {
    let at = |x: f32, y: f32| center + vec2(x, y);
    let pen = Stroke::new(2.0, tint);
    let path = |points: Vec<egui::Pos2>| {
        painter.add(egui::Shape::line(points, pen));
    };
    match index {
        0 => {
            path(vec![at(0.0, 3.0), at(0.0, -8.0)]);
            path(vec![at(-4.0, -4.0), at(0.0, -8.0), at(4.0, -4.0)]);
            path(vec![
                at(-8.0, 2.0),
                at(-8.0, 8.0),
                at(8.0, 8.0),
                at(8.0, 2.0),
            ]);
        }
        1 => {
            path(vec![
                at(-9.0, -7.0),
                at(-2.0, -7.0),
                at(0.0, -4.0),
                at(9.0, -4.0),
                at(9.0, 7.0),
                at(-9.0, 7.0),
                at(-9.0, -7.0),
            ]);
        }
        _ => {
            for (y, knob) in [(-6.0, 3.0), (0.0, -4.0), (6.0, 1.0)] {
                path(vec![at(-9.0, y), at(9.0, y)]);
                painter.circle_filled(at(knob, y), 3.0, tint);
            }
        }
    }
}

/// Carte unique autour des réglages, pour les styles à liste groupée.
fn group(ui: &mut Ui, look: &Look, rows: impl FnOnce(&mut Ui)) {
    if !look.m.grouped {
        rows(ui);
        return;
    }
    egui::Frame::new()
        .fill(color(look.p.surface))
        .stroke(Stroke::new(1.0, color(look.p.border)))
        .corner_radius(CornerRadius::same(look.m.card_radius))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            rows(ui);
        });
}

/// Séparateur entre deux lignes d'une liste groupée.
fn divider(ui: &mut Ui, look: &Look) {
    if look.m.grouped {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().hline(
            rect.x_range().shrink(12.0),
            rect.center().y,
            Stroke::new(1.0, color(look.p.border)),
        );
    }
}

/// Une ligne de réglage, en carte ou en liste selon le style.
fn setting(
    ui: &mut Ui,
    look: &Look,
    title: &str,
    detail: &str,
    control: impl FnOnce(&mut Ui, egui::Id),
) {
    let mut frame = egui::Frame::new().inner_margin(Margin::symmetric(12, 4));
    if !look.m.grouped {
        frame = frame.fill(color(look.p.surface));
    }
    if look.m.cards {
        frame = frame
            .corner_radius(CornerRadius::same(look.m.card_radius))
            .stroke(Stroke::new(1.0, color(look.p.border)));
    }
    frame.show(ui, |ui| {
        let size = vec2(ui.available_width(), look.m.row);
        ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_height(look.m.row);
            // Un seul bloc de texte : il se centre verticalement face au contrôle.
            let font = |size: f32| {
                let family = if look.m.control_radius == 0 {
                    FontFamily::Monospace
                } else {
                    FontFamily::Proportional
                };
                egui::FontId::new(size, family)
            };
            let mut job = LayoutJob::default();
            job.append(
                title,
                0.0,
                TextFormat::simple(font(look.m.body), color(look.p.text)),
            );
            if look.m.row >= 40.0 {
                job.append(
                    &format!("\n{detail}"),
                    0.0,
                    TextFormat::simple(font(look.m.caption), color(look.p.muted)),
                );
            }
            // Le contrôle reçoit l'identifiant du libellé pour les lecteurs d'écran.
            let label = ui.label(job).id;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                control(ui, label)
            });
        });
    });
    ui.add_space(look.m.gap);
}

/// Interrupteur dessiné, ou case texte en style terminal.
fn switch(ui: &mut Ui, look: &Look, name: &str, on: &mut bool) {
    if look.m.control_radius == 0 {
        let mark = if *on { "[x]" } else { "[ ]" };
        let response = ui.add(Button::new(look.body(mark)).frame(false));
        if response.clicked() {
            *on = !*on;
        }
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *on, name)
        });
        return;
    }
    let [width, height] = look.m.switch;
    let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *on, name)
    });
    // Material 3 : piste 52x32, poignée 24 allumé et 16 éteint, contour de 2 éteint.
    let material = height >= 32.0;
    let half = height / 2.0;
    let radius = CornerRadius::same(if material { 16 } else { half as u8 });
    let painter = ui.painter();
    let (track, knob) = if *on {
        (look.p.accent, look.p.on_accent)
    } else if material {
        (look.p.track_off, look.p.outline)
    } else {
        (look.p.track_off, look.p.surface)
    };
    painter.rect_filled(rect, radius, color(track));
    if material && !*on {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(2.0, color(look.p.outline)),
            egui::StrokeKind::Inside,
        );
    }
    let knob_radius = match (material, *on) {
        (true, true) => 12.0,
        (true, false) => 8.0,
        (false, _) => half - 3.0,
    };
    let x = if *on {
        rect.right() - half
    } else {
        rect.left() + half
    };
    painter.circle_filled(pos2(x, rect.center().y), knob_radius, color(knob));
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(3.0),
            CornerRadius::same(20),
            Stroke::new(2.0, color(look.p.accent)),
            egui::StrokeKind::Outside,
        );
    }
}

impl eframe::App for Demo {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let look = Look {
            p: self.style.palette(self.dark),
            m: self.style.metrics(),
        };
        let mut visuals = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        // Pas de couleur de texte forcée : elle écraserait celle des éléments sélectionnés.
        visuals.widgets.noninteractive.fg_stroke.color = color(look.p.text);
        visuals.widgets.inactive.fg_stroke.color = color(look.p.text);
        // Le contour des champs doit rester visible : 3:1 au moins (voir `theme::tests`).
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, color(look.p.outline));
        visuals.extreme_bg_color = color(look.p.surface);
        let radius = CornerRadius::same(look.m.field_radius);
        for widget in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            widget.corner_radius = radius;
        }
        if self.style == Style::Terminal {
            // Rendu texte : ni fond gris ni arrondi.
            visuals.widgets.inactive.weak_bg_fill = color(look.p.background);
            visuals.extreme_bg_color = color(look.p.background);
            visuals.menu_corner_radius = CornerRadius::ZERO;
        }
        visuals.selection.bg_fill = color(look.p.accent);
        visuals.selection.stroke = Stroke::new(1.0, color(look.p.on_accent));
        ui.ctx().set_visuals(visuals.clone());
        ui.style_mut().visuals = visuals;
        ui.painter()
            .rect_filled(ui.max_rect(), 0.0, color(look.p.background));

        egui::Frame::new()
            .inner_margin(Margin::same(8))
            .show(ui, |ui| {
                self.chooser(ui);
            });
        ui.separator();
        if self.style == Style::Terminal {
            ui.style_mut().override_font_id =
                Some(egui::FontId::new(look.m.body, FontFamily::Monospace));
            if !ui.ctx().text_edit_focused() {
                let keys = [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3];
                for (index, key) in keys.into_iter().enumerate() {
                    if ui.input(|input| input.key_pressed(key)) {
                        self.page = index;
                    }
                }
            }
        }

        let nav_frame = egui::Frame::new()
            .fill(color(look.p.navigation))
            .inner_margin(Margin::same(8));
        match look.m.nav {
            Nav::Sidebar | Nav::Rail => {
                ui.horizontal_top(|ui| {
                    nav_frame.show(ui, |ui| {
                        ui.set_min_height(ui.available_height());
                        self.navigation(ui, &look, false);
                    });
                    egui::Frame::new()
                        .inner_margin(Margin::same(20))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_max_width(ui.available_width().min(720.0));
                                self.content(ui, &look);
                            });
                        });
                });
            }
            Nav::Header | Nav::Toolbar => {
                let centered = look.m.nav == Nav::Header;
                nav_frame.show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if centered {
                        let offset = ((ui.available_width() - 320.0) / 2.0).max(0.0);
                        ui.horizontal(|ui| {
                            ui.add_space(offset);
                            self.navigation(ui, &look, true);
                        });
                    } else {
                        self.navigation(ui, &look, true);
                    }
                });
                let width = if centered {
                    600.0
                } else {
                    ui.available_width() - 24.0
                };
                let width = width.min(ui.available_width() - 24.0);
                let margin = if centered {
                    ((ui.available_width() - width) / 2.0).max(12.0)
                } else {
                    12.0
                };
                ui.add_space(16.0);
                ui.horizontal_top(|ui| {
                    ui.add_space(margin);
                    if self.style == Style::Terminal {
                        let frame = egui::Frame::new()
                            .stroke(Stroke::new(1.0, color(look.p.border)))
                            .inner_margin(Margin::same(8));
                        let height = (ui.available_height() - 48.0).max(0.0);
                        frame.show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(width - 18.0);
                                ui.set_min_height(height);
                                self.content(ui, &look);
                            });
                        });
                    } else {
                        ui.vertical(|ui| {
                            ui.set_width(width);
                            self.content(ui, &look);
                        });
                    }
                });
                if self.style == Style::Terminal {
                    ui.add_space(4.0);
                    ui.label(look.muted(
                        "  1 2 3 : changer de page    Tab : contrôle suivant    Espace : activer",
                    ));
                }
            }
        }
    }
}

const SEMIBOLD: &str = "semi-gras";

/// Utilise Segoe UI si Windows la fournit ; elle n'est pas redistribuée.
fn load_system_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let windows = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
    let folder = std::path::Path::new(&windows).join("Fonts");
    let mut load = |name: &str, file: &str| {
        let bytes = std::fs::read(folder.join(file)).ok()?;
        fonts
            .font_data
            .insert(name.to_owned(), egui::FontData::from_owned(bytes).into());
        Some(name.to_owned())
    };
    let regular = load("systeme", "segoeui.ttf");
    let semibold = load(SEMIBOLD, "seguisb.ttf");
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    if let Some(name) = regular {
        proportional.insert(0, name);
    }
    // La famille existe toujours, avec repli sur la police courante.
    let mut family = proportional.clone();
    if let Some(name) = semibold {
        family.insert(0, name);
    }
    fonts
        .families
        .insert(FontFamily::Name(SEMIBOLD.into()), family);
    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 640.0])
            .with_min_inner_size([760.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Vitrine des styles",
        options,
        Box::new(|cc| Ok(Box::new(Demo::new(cc)))),
    )
}
