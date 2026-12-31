//! Jetons de chaque style, sans dépendance à la bibliothèque d'interface.

/// Couleur sRGB.
pub type Rgb = [u8; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Fluent,
    Apple,
    Material,
    Adwaita,
    Terminal,
}

/// Place de la navigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Sidebar,
    Rail,
    Header,
    Toolbar,
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub background: Rgb,
    pub navigation: Rgb,
    pub surface: Rgb,
    pub border: Rgb,
    pub text: Rgb,
    pub muted: Rgb,
    pub accent: Rgb,
    pub on_accent: Rgb,
    /// Fond et texte de l'entrée de navigation active.
    pub select: Rgb,
    pub on_select: Rgb,
    /// Contour des champs et des interrupteurs, piste éteinte.
    pub outline: Rgb,
    pub track_off: Rgb,
}

#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    pub body: f32,
    pub title: f32,
    pub row: f32,
    pub card_radius: u8,
    pub control_radius: u8,
    pub gap: f32,
    pub nav: Nav,
    /// Une carte par réglage.
    pub cards: bool,
    /// Une seule carte à séparateurs pour tous les réglages.
    pub grouped: bool,
    pub caption: f32,
    pub switch: [f32; 2],
    pub button_height: f32,
    pub button_radius: u8,
    pub field_radius: u8,
}

impl Style {
    pub const ALL: [Self; 5] = [
        Self::Fluent,
        Self::Apple,
        Self::Material,
        Self::Adwaita,
        Self::Terminal,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Fluent => "fluent",
            Self::Apple => "apple",
            Self::Material => "material",
            Self::Adwaita => "adwaita",
            Self::Terminal => "terminal",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Fluent => "Fluent (Windows 11)",
            Self::Apple => "Apple (macOS)",
            Self::Material => "Material 3",
            Self::Adwaita => "GNOME Adwaita",
            Self::Terminal => "Terminal",
        }
    }

    /// Libellé actif du rail Material 3 (rôle « secondary »).
    pub const fn rail_label(dark: bool) -> Rgb {
        rgb(if dark { 0xccc2dc } else { 0x625b71 })
    }

    pub const fn metrics(self) -> Metrics {
        // Base Fluent ; chaque autre style ne redéfinit que ce qui le distingue.
        let base = Metrics {
            body: 14.0,
            title: 28.0,
            row: 56.0,
            card_radius: 4,
            control_radius: 4,
            gap: 4.0,
            nav: Nav::Sidebar,
            cards: true,
            grouped: false,
            caption: 12.0,
            switch: [40.0, 20.0],
            button_height: 32.0,
            button_radius: 4,
            field_radius: 4,
        };
        match self {
            Self::Fluent => base,
            Self::Apple => Metrics {
                body: 13.0,
                title: 22.0,
                row: 40.0,
                card_radius: 8,
                control_radius: 6,
                gap: 0.0,
                cards: false,
                grouped: true,
                caption: 11.0,
                switch: [26.0, 16.0],
                button_height: 28.0,
                button_radius: 6,
                field_radius: 6,
                ..base
            },
            Self::Material => Metrics {
                body: 15.0,
                title: 26.0,
                row: 60.0,
                card_radius: 12,
                control_radius: 20,
                gap: 8.0,
                nav: Nav::Rail,
                switch: [52.0, 32.0],
                button_height: 40.0,
                button_radius: 20,
                ..base
            },
            Self::Adwaita => Metrics {
                title: 20.0,
                row: 52.0,
                card_radius: 12,
                control_radius: 6,
                gap: 0.0,
                nav: Nav::Header,
                cards: false,
                grouped: true,
                switch: [40.0, 22.0],
                button_height: 36.0,
                button_radius: 18,
                field_radius: 6,
                ..base
            },
            Self::Terminal => Metrics {
                body: 13.0,
                title: 16.0,
                row: 24.0,
                card_radius: 0,
                control_radius: 0,
                gap: 2.0,
                nav: Nav::Toolbar,
                cards: false,
                caption: 13.0,
                button_height: 24.0,
                button_radius: 0,
                field_radius: 0,
                ..base
            },
        }
    }

    pub const fn palette(self, dark: bool) -> Palette {
        // Ordre : fond, navigation, surface, bordure, texte, secondaire, accent, sur accent,
        // sélection, sur sélection, contour, piste éteinte.
        let c: [u32; 12] = match (self, dark) {
            (Self::Fluent, false) => [
                0xf3f3f3, 0xebebeb, 0xffffff, 0xe0e0e0, 0x1a1a1a, 0x5d5d5d, 0x005fb8, 0xffffff,
                0xdedede, 0x1a1a1a, 0x5d5d5d, 0x5d5d5d,
            ],
            (Self::Fluent, true) => [
                0x202020, 0x1c1c1c, 0x2b2b2b, 0x3a3a3a, 0xffffff, 0xc8c8c8, 0x60cdff, 0x000000,
                0x2f2f2f, 0xffffff, 0xc8c8c8, 0xc8c8c8,
            ],
            (Self::Apple, false) => [
                0xffffff, 0xe8e8ed, 0xf5f5f7, 0xd2d2d7, 0x1d1d1f, 0x5f5f64, 0x0066cc, 0xffffff,
                0x0066cc, 0xffffff, 0x6e6e73, 0x8e8e93,
            ],
            (Self::Apple, true) => [
                0x1e1e1e, 0x2a2a2c, 0x2c2c2e, 0x3a3a3c, 0xf5f5f7, 0xaeaeb2, 0x0066cc, 0xffffff,
                0x0066cc, 0xffffff, 0x8e8e93, 0x636366,
            ],
            (Self::Material, false) => [
                0xfef7ff, 0xf3edf7, 0xf3edf7, 0xcac4d0, 0x1d1b20, 0x49454f, 0x6750a4, 0xffffff,
                0xe8def8, 0x1d192b, 0x79747e, 0xe6e0e9,
            ],
            (Self::Material, true) => [
                0x141218, 0x211f26, 0x211f26, 0x49454f, 0xe6e0e9, 0xcac4d0, 0xd0bcff, 0x381e72,
                0x4a4458, 0xe8def8, 0x938f99, 0x36343b,
            ],
            (Self::Adwaita, false) => [
                0xfafafb, 0xffffff, 0xffffff, 0xdeddda, 0x1e1e1e, 0x5e5c64, 0x1c71d8, 0xffffff,
                0xe6e6e7, 0x1e1e1e, 0x8a888f, 0x8a888f,
            ],
            (Self::Adwaita, true) => [
                0x222226, 0x2e2e32, 0x36363a, 0x4a4a4e, 0xffffff, 0xc0bfbc, 0x1c71d8, 0xffffff,
                0x46464a, 0xffffff, 0x9a999f, 0x77767b,
            ],
            (Self::Terminal, false) => [
                0xffffff, 0xf2f2f2, 0xffffff, 0x777777, 0x111111, 0x444444, 0x006400, 0xffffff,
                0x006400, 0xffffff, 0x444444, 0x444444,
            ],
            (Self::Terminal, true) => [
                0x0c0c0c, 0x141414, 0x0c0c0c, 0x6a6a6a, 0xd0d0d0, 0x9e9e9e, 0x4ec94e, 0x000000,
                0x4ec94e, 0x000000, 0x9e9e9e, 0x9e9e9e,
            ],
        };
        Palette {
            background: rgb(c[0]),
            navigation: rgb(c[1]),
            surface: rgb(c[2]),
            border: rgb(c[3]),
            text: rgb(c[4]),
            muted: rgb(c[5]),
            accent: rgb(c[6]),
            on_accent: rgb(c[7]),
            select: rgb(c[8]),
            on_select: rgb(c[9]),
            outline: rgb(c[10]),
            track_off: rgb(c[11]),
        }
    }
}

const fn rgb(value: u32) -> Rgb {
    let [_, r, g, b] = value.to_be_bytes();
    [r, g, b]
}

#[cfg(test)]
mod tests {
    use super::*;

    // Formule de contraste WCAG 2.
    fn contrast(a: Rgb, b: Rgb) -> f64 {
        let luminance = |color: Rgb| {
            let [r, g, b] = color.map(|channel| {
                let c = f64::from(channel) / 255.0;
                if c <= 0.04045 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn material_rail_label_should_be_readable() {
        for dark in [false, true] {
            let navigation = Style::Material.palette(dark).navigation;
            assert!(contrast(Style::rail_label(dark), navigation) >= 4.5);
        }
    }

    #[test]
    fn every_control_outline_should_be_visible() {
        for style in Style::ALL {
            for dark in [false, true] {
                let p = style.palette(dark);
                for back in [p.background, p.surface] {
                    let ratio = contrast(p.outline, back);
                    assert!(ratio >= 3.0, "{} sombre={dark} : {ratio:.2}", style.id());
                }
            }
        }
    }

    #[test]
    fn every_text_pair_should_be_readable() {
        for style in Style::ALL {
            for dark in [false, true] {
                let p = style.palette(dark);
                let pairs = [
                    ("texte/fond", p.text, p.background),
                    ("texte/surface", p.text, p.surface),
                    ("texte/navigation", p.text, p.navigation),
                    ("secondaire/fond", p.muted, p.background),
                    ("secondaire/surface", p.muted, p.surface),
                    ("secondaire/navigation", p.muted, p.navigation),
                    ("sur accent/accent", p.on_accent, p.accent),
                    ("sur sélection/sélection", p.on_select, p.select),
                ];
                for (name, front, back) in pairs {
                    let ratio = contrast(front, back);
                    assert!(
                        ratio >= 4.5,
                        "{} sombre={dark} {name} : {ratio:.2}",
                        style.id()
                    );
                }
            }
        }
    }
}
