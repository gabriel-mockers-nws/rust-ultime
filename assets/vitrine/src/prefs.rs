//! Lecture et écriture du style préféré.

use std::io;
use std::path::{Path, PathBuf};

use crate::theme::Style;

/// Fichier lu par la skill : `~/.claude/rust-ui-style.txt`.
pub fn default_path() -> Option<PathBuf> {
    // Une variable vide donnerait un chemin relatif au dossier courant.
    let read = |name| std::env::var_os(name).filter(|value| !value.is_empty());
    let home = read("USERPROFILE").or_else(|| read("HOME"))?;
    Some(
        PathBuf::from(home)
            .join(".claude")
            .join("rust-ui-style.txt"),
    )
}

pub fn load(path: &Path) -> Option<Style> {
    let text = std::fs::read_to_string(path).ok()?;
    Style::ALL
        .into_iter()
        .find(|style| style.id() == text.trim())
}

pub fn save(path: &Path, style: Style) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, style.id())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("vitrine-{name}-{}", std::process::id()))
    }

    #[test]
    fn saved_style_should_be_loaded_back() {
        let dir = scratch("aller-retour");
        let path = dir.join("style.txt");
        save(&path, Style::Apple).unwrap();
        let loaded = load(&path);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(loaded, Some(Style::Apple));
    }

    #[test]
    fn missing_file_should_give_none() {
        assert_eq!(load(&scratch("absent")), None);
    }
}
