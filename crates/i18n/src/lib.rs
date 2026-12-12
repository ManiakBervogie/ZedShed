use gpui::{Menu, MenuItem};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum UiLanguage {
    De = 0,
    En = 1,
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

pub fn translate_menus(menus: Vec<Menu>) -> Vec<Menu> {
    if current_ui_language() == UiLanguage::En {
        return menus;
    }
    menus.into_iter().map(translate_menu).collect()
}

fn translate_menu(mut menu: Menu) -> Menu {
    if let Some(translated) = translate_de(menu.name.as_ref()) {
        menu.name = translated.into();
    }
    menu.items = menu.items.into_iter().map(translate_menu_item).collect();
    menu
}

fn translate_menu_item(item: MenuItem) -> MenuItem {
    match item {
        MenuItem::Action { name, action, os_action } => {
            let name = translate_de(name.as_ref()).map(Into::into).unwrap_or(name);
            MenuItem::Action { name, action, os_action }
        }
        MenuItem::Submenu(submenu) => MenuItem::Submenu(translate_menu(submenu)),
        other => other,
    }
}

fn translate_en(key: &str) -> Option<&'static str> {
    Some(match key {
        "language.select" => "Select Language",
        "language.unknown" => "Unknown",
        _ => return None,
    })
}

fn translate_de(key: &str) -> Option<&'static str> {
    Some(match key {
        "language.select" | "Select Language" => "Sprache wählen",
        "language.unknown" | "Unknown" => "Unbekannt",
        "File" => "Datei",
        "Edit" => "Bearbeiten",
        "Selection" => "Auswahl",
        "View" => "Ansicht",
        "Go" => "Gehe zu",
        "Run" => "Ausführen",
        "Terminal" => "Terminal",
        "Window" => "Fenster",
        "Help" => "Hilfe",
        "New" => "Neu",
        "New File" => "Neue Datei",
        "New Window" => "Neues Fenster",
        "Open..." => "Öffnen...",
        "Open Folder..." => "Ordner öffnen...",
        "Open Recent" => "Zuletzt geöffnet",
        "Add Folder to Project..." => "Ordner zum Projekt hinzufügen...",
        "Save" => "Speichern",
        "Save As..." => "Speichern unter...",
        "Save All" => "Alle speichern",
        "Close Editor" => "Editor schließen",
        "Close Window" => "Fenster schließen",
        "Quit" => "Beenden",
        "Undo" => "Rückgängig",
        "Redo" => "Wiederholen",
        "Cut" => "Ausschneiden",
        "Copy" => "Kopieren",
        "Paste" => "Einfügen",
        "Find" => "Suchen",
        "Replace" => "Ersetzen",
        "Find in Files" => "In Dateien suchen",
        "Toggle Line Comment" => "Zeilenkommentar umschalten",
        "Toggle Block Comment" => "Blockkommentar umschalten",
        "Format Document" => "Dokument formatieren",
        "Select All" => "Alles auswählen",
        "Expand Selection" => "Auswahl erweitern",
        "Shrink Selection" => "Auswahl verkleinern",
        "Select Next Occurrence" => "Nächstes Vorkommen auswählen",
        "Select All Occurrences" => "Alle Vorkommen auswählen",
        "Add Cursor Above" => "Cursor darüber hinzufügen",
        "Add Cursor Below" => "Cursor darunter hinzufügen",
        "Zoom In" => "Vergrößern",
        "Zoom Out" => "Verkleinern",
        "Reset Zoom" => "Zoom zurücksetzen",
        "Reset All Zoom" => "Gesamten Zoom zurücksetzen",
        "Toggle Left Dock" => "Linkes Dock umschalten",
        "Toggle Right Dock" => "Rechtes Dock umschalten",
        "Toggle Bottom Dock" => "Unteres Dock umschalten",
        "Toggle All Docks" => "Alle Docks umschalten",
        "Editor Layout" => "Editor-Layout",
        "Split Up" => "Nach oben teilen",
        "Split Down" => "Nach unten teilen",
        "Split Left" => "Nach links teilen",
        "Split Right" => "Nach rechts teilen",
        "Project Panel" => "Projekt-Panel",
        "Outline Panel" => "Gliederungs-Panel",
        "Collab Panel" => "Kollaborations-Panel",
        "Terminal Panel" => "Terminal-Panel",
        "Debugger Panel" => "Debugger-Panel",
        "Agent Panel" => "Agent-Panel",
        "Git Panel" => "Git-Panel",
        "Diagnostics" => "Diagnose",
        "Toggle GPUI Inspector" => "GPUI-Inspektor umschalten",
        "Command Palette..." => "Befehlspalette...",
        "Back" => "Zurück",
        "Forward" => "Vorwärts",
        "Go to File..." => "Gehe zu Datei...",
        "Go to Symbol in Editor..." => "Gehe zu Symbol im Editor...",
        "Go to Symbol in Project..." => "Gehe zu Symbol im Projekt...",
        "Go to Line/Column..." => "Gehe zu Zeile/Spalte...",
        "Go to Definition" => "Gehe zu Definition",
        "Go to Type Definition" => "Gehe zu Typdefinition",
        "Go to Implementation" => "Gehe zu Implementierung",
        "Go to References" => "Gehe zu Referenzen",
        "Next Problem" => "Nächstes Problem",
        "Previous Problem" => "Vorheriges Problem",
        "Start Debugging" => "Debugging starten",
        "Stop Debugging" => "Debugging stoppen",
        "Continue" => "Fortsetzen",
        "Step Over" => "Überspringen",
        "Step Into" => "Hineinspringen",
        "Step Out" => "Herausspringen",
        "Toggle Breakpoint" => "Haltepunkt umschalten",
        "Spawn Task" => "Aufgabe ausführen",
        "New Terminal" => "Neues Terminal",
        "Split Terminal" => "Terminal teilen",
        "Minimize" => "Minimieren",
        "Zoom" => "Zoomen",
        "View Release Notes Locally" => "Versionshinweise lokal anzeigen",
        "View Telemetry" => "Telemetrie anzeigen",
        "View Dependency Licenses" => "Abhängigkeitslizenzen anzeigen",
        "Show Welcome" => "Willkommensseite anzeigen",
        "File Bug Report..." => "Fehler melden...",
        "Request Feature..." => "Funktion vorschlagen...",
        "Email Us..." => "E-Mail senden...",
        "Documentation" => "Dokumentation",
        "Zed Repository" => "Zed-Repository",
        "Join the Team" => "Dem Team beitreten",
        _ => return None,
    })
}