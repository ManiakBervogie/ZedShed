use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum UiLanguage {
    De = 0,
    En = 1,
}

impl UiLanguage {
    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" | "en-us" | "en-gb" | "english" => Self::En,
            _ => Self::De,
        }
    }
}

static CURRENT_LANG: AtomicU8 = AtomicU8::new(UiLanguage::De as u8);

pub fn set_ui_language(lang: UiLanguage) {
    CURRENT_LANG.store(lang as u8, Ordering::Relaxed);
}

pub fn current_ui_language() -> UiLanguage {
    match CURRENT_LANG.load(Ordering::Relaxed) {
        1 => UiLanguage::En,
        _ => UiLanguage::De,
    }
}

pub fn tr(key: &str) -> &'static str {
    if current_ui_language() == UiLanguage::En {
        return translate_en(key).unwrap_or(key);
    }
    translate_de(key).unwrap_or(key)
}

fn translate_en(key: &str) -> Option<&'static str> {
    Some(match key {
        "menu.file" => "File",
        "menu.edit" => "Edit",
        "menu.selection" => "Selection",
        "menu.view" => "View",
        "menu.go" => "Go",
        "menu.run" => "Run",
        "menu.terminal" => "Terminal",
        "menu.window" => "Window",
        "menu.help" => "Help",
        "language.select" => "Select Language",
        "language.unknown" => "Unknown",
        _ => return None,
    })
}

fn translate_de(key: &str) -> Option<&'static str> {
    Some(match key {
        "menu.file" => "Datei",
        "menu.edit" => "Bearbeiten",
        "menu.selection" => "Auswahl",
        "menu.view" => "Ansicht",
        "menu.go" => "Gehe zu",
        "menu.run" => "Ausführen",
        "menu.terminal" => "Terminal",
        "menu.window" => "Fenster",
        "menu.help" => "Hilfe",
        "language.select" => "Sprache wählen",
        "language.unknown" => "Unbekannt",
        "File" => "Datei",
        "Edit" => "Bearbeiten",
        "Selection" => "Auswahl",
        "View" => "Ansicht",
        "Go" => "Gehe zu",
        "Run" => "Ausführen",
        "Terminal" => "Terminal",
        "Window" => "Fenster",
        "Help" => "Hilfe",
        "Select Language" => "Sprache wählen",
        "Unknown" => "Unbekannt",
        "New File" => "Neue Datei",
        "New Window" => "Neues Fenster",
        "Open..." => "Öffnen...",
        "Open Folder..." => "Ordner öffnen...",
        "Save" => "Speichern",
        "Save As..." => "Speichern unter...",
        "Save All" => "Alle speichern",
        "Close Editor" => "Editor schließen",
        "Close Window" => "Fenster schließen",
        "Settings" => "Einstellungen",
        "Quit" => "Beenden",
        "Undo" => "Rückgängig",
        "Redo" => "Wiederholen",
        "Cut" => "Ausschneiden",
        "Copy" => "Kopieren",
        "Paste" => "Einfügen",
        "Find" => "Suchen",
        "Replace" => "Ersetzen",
        "Find in Files" => "In Dateien suchen",
        "Select All" => "Alles auswählen",
        "Command Palette..." => "Befehlspalette...",
        "Toggle Soft Wrap" => "Zeilenumbruch umschalten",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_german_and_english_lookup() {
        set_ui_language(UiLanguage::De);
        assert_eq!(tr("File"), "Datei");
        assert_eq!(tr("Select Language"), "Sprache wählen");

        set_ui_language(UiLanguage::En);
        assert_eq!(tr("menu.file"), "File");
        set_ui_language(UiLanguage::De);
    }
}