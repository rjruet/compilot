//! Dedicated keyboard-shortcut catalog and native registry.
//!
//! All global and ghost-visible bindings are validated, conflict-checked and
//! registered through this module. Legacy settings fields remain synchronized
//! for compatibility; the new `shortcutBindings` map is authoritative once the
//! catalog version is present. Soft application conflicts require an explicit
//! persisted Force flag; hard OS-reserved chords can never be overridden.

use std::collections::BTreeMap;
use std::sync::Mutex;

use serde::Serialize;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::DesktopSettings;

const CATALOG_VERSION: u32 = 1;
const EMPTY: &str = "none";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutEntry {
    pub id: &'static str,
    pub category: &'static str,
    pub scope: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub default_binding: &'static str,
    pub editable: bool,
    pub allow_none: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutRow {
    pub id: String,
    pub category: String,
    pub scope: String,
    pub label: String,
    pub description: String,
    pub default_binding: String,
    pub default_display: String,
    pub binding: String,
    pub display_binding: String,
    pub forced: String,
    pub status: String,
    pub editable: bool,
    pub allow_none: bool,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutCatalogView {
    pub rows: Vec<ShortcutRow>,
    pub categories: Vec<CategoryCount>,
    pub active_count: usize,
    pub forced_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryCount {
    pub id: &'static str,
    pub label: &'static str,
    pub count: usize,
}

/// Canonical defaults. Public to the UI through `desktop_shortcut_catalog`.
pub const CATALOG: &[ShortcutEntry] = &[
    ShortcutEntry {
        id: "global.language",
        category: "global",
        scope: "global",
        label: "Change language",
        description: "Cycles Auto, English and Bengali anywhere in Windows.",
        default_binding: "ctrl+alt+l",
        editable: true,
        allow_none: false,
    },
    ShortcutEntry {
        id: "global.layout",
        category: "global",
        scope: "global",
        label: "Bengali layout",
        description: "Switches to Bengali and cycles UniBijoy, UniBijoy Old and Avro.",
        default_binding: "ctrl+alt+b",
        editable: true,
        allow_none: false,
    },
    ShortcutEntry {
        id: "global.meaning",
        category: "global",
        scope: "global",
        label: "Meaning lookup",
        description: "Opens local dictionary meaning for the selected word or caret word.",
        default_binding: "ctrl+shift+backtick",
        editable: true,
        allow_none: false,
    },
    ShortcutEntry {
        id: "global.force",
        category: "global",
        scope: "global",
        label: "Suggest now",
        description: "Paints the inline ghost immediately without waiting for the pause.",
        default_binding: "ctrl+space",
        editable: true,
        allow_none: false,
    },
    ShortcutEntry {
        id: "global.toggle_bar",
        category: "global",
        scope: "global",
        label: "Toggle floating bar",
        description: "Show or hide the compact floating typing bar.",
        default_binding: "ctrl+alt+k",
        editable: true,
        allow_none: false,
    },
    ShortcutEntry {
        id: "global.pause_ghost",
        category: "global",
        scope: "global",
        label: "Pause or resume ghost line",
        description: "Pause or resume automatic ghost suggestions.",
        default_binding: "ctrl+alt+p",
        editable: true,
        allow_none: false,
    },
    ShortcutEntry {
        id: "global.review_line",
        category: "global",
        scope: "global",
        label: "Review focused line",
        description: "Run an explicit spelling and grammar review of the focused line.",
        default_binding: "ctrl+alt+f",
        editable: true,
        allow_none: false,
    },
    ShortcutEntry {
        id: "global.ai_assist",
        category: "global",
        scope: "global",
        label: "Open AI Assist",
        description: "Open the text-only AI Assist panel for selected or pasted text.",
        default_binding: "ctrl+alt+a",
        editable: true,
        allow_none: false,
    },
    ShortcutEntry {
        id: "global.caret_menu",
        category: "global",
        scope: "global",
        label: "Toggle caret action panel",
        description: "Open or close the caret actions beside the caret.",
        default_binding: "ctrl+shift+space",
        editable: true,
        allow_none: false,
    },
    ShortcutEntry {
        id: "global.grammar_check",
        category: "global",
        scope: "global",
        label: "Check grammar",
        description: "Run an explicit grammar check in the editor or focused app.",
        default_binding: "ctrl+shift+g",
        editable: true,
        allow_none: false,
    },
    ShortcutEntry {
        id: "global.typo_check",
        category: "global",
        scope: "global",
        label: "Check typos",
        description: "Run an explicit typo check in the editor or focused app.",
        default_binding: "ctrl+shift+t",
        editable: true,
        allow_none: false,
    },
    ShortcutEntry {
        id: "ghost.accept",
        category: "ghost",
        scope: "ghost",
        label: "Accept suggestion",
        description: "Accepts the whole suggestion only while a ghost is visible.",
        default_binding: "tab",
        editable: true,
        allow_none: true,
    },
    ShortcutEntry {
        id: "ghost.word",
        category: "ghost",
        scope: "ghost",
        label: "Accept next word",
        description: "Accepts one word of the ghost suggestion while visible.",
        default_binding: "right",
        editable: true,
        allow_none: true,
    },
    ShortcutEntry {
        id: "ghost.dismiss",
        category: "ghost",
        scope: "ghost",
        label: "Dismiss ghost",
        description: "Dismisses the visible ghost suggestion.",
        default_binding: "esc",
        editable: true,
        allow_none: true,
    },
    ShortcutEntry {
        id: "ghost.cycle",
        category: "ghost",
        scope: "ghost",
        label: "Cycle suggestions",
        description: "Cycles to the next ranked suggestion while a ghost is visible.",
        default_binding: "alt+right",
        editable: true,
        allow_none: true,
    },
    ShortcutEntry {
        id: "editor.accept",
        category: "editor",
        scope: "editor",
        label: "Accept inline fix or suggestion",
        description: "In the editor, accept the highlighted correction chip or ghost suggestion.",
        default_binding: "tab",
        editable: true,
        allow_none: true,
    },
    ShortcutEntry {
        id: "editor.next_word",
        category: "editor",
        scope: "editor",
        label: "Accept next word",
        description: "At the end of the editor text, accept one word of the suggestion.",
        default_binding: "right",
        editable: true,
        allow_none: true,
    },
    ShortcutEntry {
        id: "editor.dismiss",
        category: "editor",
        scope: "editor",
        label: "Dismiss in editor",
        description: "Close inline correction chips or the ghost suggestion in the editor.",
        default_binding: "esc",
        editable: true,
        allow_none: true,
    },
    ShortcutEntry {
        id: "editor.commit",
        category: "editor",
        scope: "editor",
        label: "Commit editor line",
        description: "Commit the current editor line for learning when learning is on.",
        default_binding: "enter",
        editable: true,
        allow_none: true,
    },
    ShortcutEntry {
        id: "settings.search",
        category: "editor",
        scope: "editor",
        label: "Search settings",
        description: "Focus Settings search while Settings is open.",
        default_binding: "ctrl+f",
        editable: true,
        allow_none: true,
    },
    ShortcutEntry {
        id: "compose.accept_chip",
        category: "compose",
        scope: "compose",
        label: "Accept selected compose chip",
        description: "While the compose overlay shows a selected chip, inserts its exact text plus a space. Plain Space commits the raw preview. Number keys 1-4 accept the matching visible chip.",
        default_binding: "shift+space",
        editable: true,
        allow_none: false,
    },
];

const HARD_RESERVED: &[&str] = &[
    "alt+f4",
    "win+l",
    "win+d",
    "alt+tab",
    "ctrl+alt+delete",
    "ctrl+shift+esc",
    "ctrl+esc",
    "alt+esc",
];
const SOFT_APP_CHORDS: &[&str] = &[
    "ctrl+c",
    "ctrl+v",
    "ctrl+x",
    "ctrl+z",
    "ctrl+a",
    "ctrl+s",
    "ctrl+p",
    "ctrl+o",
    "ctrl+n",
    "ctrl+w",
    "ctrl+t",
    "ctrl+y",
    "ctrl+shift+z",
];

#[derive(Default, Clone)]
struct ActiveRegistry {
    globals: BTreeMap<String, Shortcut>,
    statuses: BTreeMap<String, String>,
}

static ACTIVE: Mutex<Option<ActiveRegistry>> = Mutex::new(None);

pub fn catalog() -> &'static [ShortcutEntry] {
    CATALOG
}

fn catalog_entry(id: &str) -> Option<&'static ShortcutEntry> {
    CATALOG.iter().find(|entry| entry.id == id)
}

fn key_alias(raw: &str) -> Option<&'static str> {
    let key = raw.trim().to_ascii_lowercase();
    Some(match key.as_str() {
        "space" | "spacebar" => "space",
        "tab" => "tab",
        "enter" | "return" => "enter",
        "esc" | "escape" => "esc",
        "right" | "arrowright" => "right",
        "left" | "arrowleft" => "left",
        "up" | "arrowup" => "up",
        "down" | "arrowdown" => "down",
        "home" => "home",
        "end" => "end",
        "pageup" => "pageup",
        "pagedown" => "pagedown",
        "insert" => "insert",
        "delete" | "del" => "delete",
        "backspace" => "backspace",
        "backtick" | "backquote" | "`" => "backtick",
        "-" | "minus" => "minus",
        "=" | "equal" => "equal",
        "," | "comma" => "comma",
        "." | "period" => "period",
        "/" | "slash" => "slash",
        ";" | "semicolon" => "semicolon",
        "'" | "quote" => "quote",
        "[" | "bracketleft" => "bracketleft",
        "]" | "bracketright" => "bracketright",
        "\\" | "backslash" => "backslash",
        _ if key.len() == 1 && key.as_bytes()[0].is_ascii_alphanumeric() => {
            // Return static matching the ASCII byte without allocating.
            const KEYS: [&str; 36] = [
                "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p",
                "q", "r", "s", "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5",
                "6", "7", "8", "9",
            ];
            let byte = key.as_bytes()[0];
            let index = if byte.is_ascii_lowercase() {
                (byte - b'a') as usize
            } else {
                26 + (byte - b'0') as usize
            };
            KEYS.get(index).copied()?
        }
        _ if key.starts_with('f') => {
            let number: u32 = key[1..].parse().ok()?;
            if (1..=12).contains(&number) {
                const FKEYS: [&str; 12] = [
                    "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12",
                ];
                FKEYS.get(number as usize - 1).copied()?
            } else {
                return None;
            }
        }
        _ => return None,
    })
}

/// Normalize any accepted shortcut spelling into `ctrl+alt+shift+win+key`.
pub fn canonicalize(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Choose a keyboard combination.".into());
    }
    if trimmed.eq_ignore_ascii_case(EMPTY) {
        return Ok(EMPTY.into());
    }
    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;
    let mut win = false;
    let mut key: Option<&'static str> = None;
    for part in trimmed.split('+') {
        let token = part.trim().to_ascii_lowercase();
        if token.is_empty() {
            continue;
        }
        match token.as_str() {
            "ctrl" | "control" => ctrl = true,
            "alt" | "option" => alt = true,
            "shift" => shift = true,
            "win" | "super" | "meta" => win = true,
            _ => {
                if let Some(found) = key_alias(&token) {
                    key = Some(found);
                } else {
                    return Err(format!(
                        "'{}' is not a supported shortcut key.",
                        part.trim()
                    ));
                }
            }
        }
    }
    let Some(key) = key else {
        return Err(format!(
            "'{trimmed}' has no main key. Include a key and modifiers."
        ));
    };
    let mut parts: Vec<&str> = Vec::new();
    if ctrl {
        parts.push("ctrl");
    }
    if alt {
        parts.push("alt");
    }
    if shift {
        parts.push("shift");
    }
    if win {
        parts.push("win");
    }
    parts.push(key);
    Ok(parts.join("+"))
}

fn is_modifier(token: &str) -> bool {
    matches!(token, "ctrl" | "alt" | "shift" | "win")
}

fn has_modifier(canonical: &str) -> bool {
    canonical.split('+').any(is_modifier)
}

fn key_part(canonical: &str) -> &str {
    canonical.rsplit('+').next().unwrap_or(canonical)
}

fn is_printable_key(key: &str) -> bool {
    key.len() == 1 && key.as_bytes()[0].is_ascii_alphanumeric()
}

fn display_key(key: &str) -> String {
    match key {
        "space" => "Space".into(),
        "tab" => "Tab".into(),
        "enter" => "Enter".into(),
        "esc" => "Esc".into(),
        "right" => "→".into(),
        "left" => "←".into(),
        "up" => "↑".into(),
        "down" => "↓".into(),
        "backtick" => "`".into(),
        "backspace" => "Backspace".into(),
        "delete" => "Delete".into(),
        "home" => "Home".into(),
        "end" => "End".into(),
        "pageup" => "PageUp".into(),
        "pagedown" => "PageDown".into(),
        "insert" => "Insert".into(),
        other => other.to_ascii_uppercase(),
    }
}

pub fn display_binding(canonical: &str) -> String {
    if canonical == EMPTY || canonical.is_empty() {
        return "None".into();
    }
    let mut out: Vec<String> = Vec::new();
    for part in canonical.split('+') {
        if part.is_empty() {
            continue;
        }
        if is_modifier(part) {
            out.push(match part {
                "ctrl" => "Ctrl".into(),
                "alt" => "Alt".into(),
                "shift" => "Shift".into(),
                "win" => "Win".into(),
                other => other.into(),
            });
        } else {
            out.push(display_key(part));
        }
    }
    out.join("+")
}

fn legacy_global_label(canonical: &str) -> String {
    display_binding(canonical)
}

fn legacy_ghost_value(canonical: &str) -> String {
    canonical.to_string()
}

fn normalize_for_scope(entry: &ShortcutEntry, raw: &str) -> Result<String, String> {
    let canonical = canonicalize(raw)?;
    if canonical == EMPTY {
        if entry.id == "compose.accept_chip" {
            return Err(format!("{} needs a key combination.", entry.label));
        }
        return Ok(canonical);
    }
    if entry.id == "compose.accept_chip" && canonical == "space" {
        return Err(
            "Plain Space is reserved for the raw compose preview. Add a modifier or choose another key."
                .into(),
        );
    }
    if entry.scope == "global" && !has_modifier(&canonical) {
        return Err(format!(
            "{} needs Ctrl, Alt, Shift or Win so normal typing is not captured.",
            entry.label
        ));
    }
    if entry.scope != "global"
        && !has_modifier(&canonical)
        && is_printable_key(key_part(&canonical))
    {
        return Err(format!("{} must use a navigation key or a modifier combination; a plain letter would be swallowed while typing.", entry.label));
    }
    if HARD_RESERVED.contains(&canonical.as_str()) {
        return Err(format!(
            "{} is reserved by Windows and cannot be used.",
            display_binding(&canonical)
        ));
    }
    Ok(canonical)
}

fn conflicts_overlap(a: &ShortcutEntry, b: &ShortcutEntry) -> bool {
    a.scope == b.scope
        || a.scope == "global"
        || b.scope == "global"
        || a.scope == "compose"
        || b.scope == "compose"
}

fn entry_label(id: &str) -> String {
    catalog_entry(id)
        .map(|entry| entry.label.to_string())
        .unwrap_or_else(|| id.to_string())
}

pub fn ensure_migrated(settings: &mut DesktopSettings) {
    if settings.shortcut_catalog_version < CATALOG_VERSION {
        let legacy: [(&str, &str); 15] = [
            ("global.language", &settings.language_shortcut),
            ("global.layout", &settings.layout_shortcut),
            ("global.meaning", &settings.meaning_shortcut),
            ("global.force", &settings.force_key),
            ("global.toggle_bar", "ctrl+alt+k"),
            ("global.pause_ghost", "ctrl+alt+p"),
            ("global.review_line", "ctrl+alt+f"),
            ("global.ai_assist", "ctrl+alt+a"),
            ("global.caret_menu", "ctrl+shift+space"),
            ("global.grammar_check", "ctrl+shift+g"),
            ("global.typo_check", "ctrl+shift+t"),
            ("ghost.accept", &settings.accept_key),
            ("ghost.word", &settings.word_key),
            ("ghost.dismiss", &settings.dismiss_key),
            ("ghost.cycle", &settings.cycle_key),
        ];
        let mut bindings = settings.shortcut_bindings.clone();
        for (id, raw) in legacy {
            if let Some(entry) = catalog_entry(id) {
                if let Ok(canonical) = normalize_for_scope(entry, raw) {
                    bindings.entry(id.to_string()).or_insert(canonical);
                }
            }
        }
        settings.shortcut_bindings = bindings;
        settings.shortcut_catalog_version = CATALOG_VERSION;
    }
    for entry in CATALOG {
        settings
            .shortcut_bindings
            .entry(entry.id.to_string())
            .or_insert_with(|| entry.default_binding.to_string());
    }
    let known: Vec<String> = CATALOG.iter().map(|entry| entry.id.to_string()).collect();
    settings
        .shortcut_bindings
        .retain(|id, _| known.contains(id));
    settings.shortcut_forced.retain(|id, _| known.contains(id));
    if settings.shortcut_bindings.get("global.force").is_none() {
        settings
            .shortcut_bindings
            .insert("global.force".into(), "ctrl+space".into());
    }
}

pub fn sync_legacy_fields(settings: &mut DesktopSettings) {
    let value = |id: &str| {
        settings
            .shortcut_bindings
            .get(id)
            .cloned()
            .unwrap_or_else(|| {
                catalog_entry(id)
                    .map(|e| e.default_binding.to_string())
                    .unwrap_or_default()
            })
    };
    settings.language_shortcut = legacy_global_label(&value("global.language"));
    settings.layout_shortcut = legacy_global_label(&value("global.layout"));
    settings.meaning_shortcut = legacy_global_label(&value("global.meaning"));
    settings.force_key = legacy_global_label(&value("global.force"));
    settings.accept_key = legacy_ghost_value(&value("ghost.accept"));
    settings.word_key = legacy_ghost_value(&value("ghost.word"));
    settings.dismiss_key = legacy_ghost_value(&value("ghost.dismiss"));
    settings.cycle_key = legacy_ghost_value(&value("ghost.cycle"));
}

/// Validate the full table, resolve explicit forced overrides and update legacy
/// fields. Returns warning strings for overridden/unbound actions and fallback
/// metadata; hard conflicts return an actionable error before anything is saved.
pub fn normalize_settings(settings: &mut DesktopSettings) -> Result<Vec<String>, String> {
    ensure_migrated(settings);
    let mut warnings = Vec::new();
    let mut canonical: BTreeMap<String, String> = BTreeMap::new();
    for entry in CATALOG {
        let value = if entry.editable {
            let raw = settings
                .shortcut_bindings
                .get(entry.id)
                .cloned()
                .unwrap_or_else(|| entry.default_binding.to_string());
            normalize_for_scope(entry, &raw).map_err(|error| format!("{}: {error}", entry.label))?
        } else {
            // Fixed catalog rows always use their built-in binding.
            entry.default_binding.to_string()
        };
        canonical.insert(entry.id.to_string(), value);
    }
    let mut ordered: Vec<&ShortcutEntry> = CATALOG.iter().filter(|entry| !entry.editable).collect();
    ordered.extend(
        CATALOG
            .iter()
            .filter(|entry| entry.editable && settings.shortcut_forced.contains_key(entry.id)),
    );
    ordered.extend(
        CATALOG
            .iter()
            .filter(|entry| entry.editable && !settings.shortcut_forced.contains_key(entry.id)),
    );
    let mut resolved: BTreeMap<String, String> = BTreeMap::new();
    let mut claims: BTreeMap<String, Vec<(String, &'static ShortcutEntry, bool)>> = BTreeMap::new();
    for entry in ordered {
        let value = canonical
            .get(entry.id)
            .cloned()
            .unwrap_or_else(|| entry.default_binding.into());
        if value == EMPTY {
            resolved.insert(entry.id.into(), value);
            continue;
        }
        let is_forced = entry.editable && settings.shortcut_forced.contains_key(entry.id);
        if entry.editable
            && !is_forced
            && SOFT_APP_CHORDS.contains(&value.as_str())
            && value != entry.default_binding
        {
            return Err(format!(
                "{} ({}) is commonly used by other applications. Choose another key or enable Force override.",
                display_binding(&value), entry.label
            ));
        }
        let mut conflict = false;
        for (owner_id, owner_entry, owner_forced) in claims.get(&value).cloned().unwrap_or_default()
        {
            if !conflicts_overlap(entry, owner_entry) {
                continue;
            }
            conflict = true;
            if !entry.editable {
                return Err(format!(
                    "{} conflicts with {}.",
                    display_binding(&value),
                    entry_label(&owner_id)
                ));
            }
            if !owner_entry.editable {
                resolved.insert(entry.id.into(), EMPTY.into());
                warnings.push(format!(
                    "{} is disabled because {} is fixed for {}.",
                    entry.label,
                    entry_label(&owner_id),
                    display_binding(&value)
                ));
                break;
            }
            if is_forced && !owner_forced {
                resolved.insert(owner_id.clone(), EMPTY.into());
                warnings.push(format!(
                    "{} was unbound because {} forces {}.",
                    entry_label(&owner_id),
                    entry.label,
                    display_binding(&value)
                ));
                claims
                    .get_mut(&value)
                    .map(|owners| owners.retain(|(id, _, _)| id != &owner_id));
            } else if !is_forced && owner_forced {
                resolved.insert(entry.id.into(), EMPTY.into());
                warnings.push(format!(
                    "{} is disabled because {} already forces {}.",
                    entry.label,
                    entry_label(&owner_id),
                    display_binding(&value)
                ));
                break;
            } else {
                return Err(format!(
                    "{} conflicts with {}. Choose another key or enable Force override.",
                    display_binding(&value),
                    entry_label(&owner_id)
                ));
            }
        }
        if !conflict || resolved.get(entry.id).map(String::as_str) != Some(EMPTY) {
            resolved
                .entry(entry.id.into())
                .or_insert_with(|| value.clone());
            claims
                .entry(value)
                .or_default()
                .push((entry.id.into(), entry, is_forced));
        }
    }
    settings.shortcut_bindings = resolved;
    let stale_forced: Vec<String> = settings
        .shortcut_forced
        .keys()
        .filter(|id| {
            !catalog_entry(id).is_some_and(|entry| entry.editable)
                || settings
                    .shortcut_bindings
                    .get(id.as_str())
                    .map(String::as_str)
                    == Some(EMPTY)
        })
        .cloned()
        .collect();
    for id in stale_forced {
        settings.shortcut_forced.remove(&id);
    }
    settings.shortcut_catalog_version = CATALOG_VERSION;
    sync_legacy_fields(settings);
    Ok(warnings)
}

fn parse_tauri_shortcut(canonical: &str) -> Result<Shortcut, String> {
    let label = display_binding(canonical);
    label
        .parse::<Shortcut>()
        .map_err(|_| format!("'{label}' is not a valid global shortcut."))
}

fn set_status(map: &mut BTreeMap<String, String>, id: &str, status: &str) {
    map.insert(id.to_string(), status.to_string());
}

/// Register every global action from the normalized settings. Registration
/// failures warn and fall back to the action's default, keeping the previous
/// working behavior for unavailable accelerators. Forced `local-only` bindings
/// remain saved without claiming an OS global chord.
pub fn apply_shortcuts(
    app: &tauri::AppHandle,
    settings: &mut DesktopSettings,
) -> Result<Vec<String>, String> {
    let warnings = normalize_settings(settings)?;
    let mut registry = ActiveRegistry::default();
    let previous = ACTIVE.lock().ok().and_then(|slot| slot.clone());
    let previous_globals = previous.map(|value| value.globals).unwrap_or_default();
    let global_entries: Vec<&ShortcutEntry> = CATALOG
        .iter()
        .filter(|entry| entry.scope == "global")
        .collect();
    for old in previous_globals.values() {
        let _ = app.global_shortcut().unregister(*old);
    }
    let mut fallback_ws = warnings;
    for entry in &global_entries {
        let binding = settings
            .shortcut_bindings
            .get(entry.id)
            .cloned()
            .unwrap_or_else(|| entry.default_binding.to_string());
        if binding == EMPTY {
            set_status(&mut registry.statuses, entry.id, "disabled");
            continue;
        }
        let forced = settings
            .shortcut_forced
            .get(entry.id)
            .cloned()
            .unwrap_or_default();
        if forced == "local-only" {
            set_status(&mut registry.statuses, entry.id, "local-only");
            fallback_ws.push(format!(
                "{} is forced local-only because the global chord is owned by another application.",
                entry.label
            ));
            continue;
        }
        let mut chosen = binding.clone();
        let parsed = parse_tauri_shortcut(&chosen)?;
        let mut registered = false;
        for attempt in 0..2 {
            let candidate = if attempt == 0 {
                chosen.clone()
            } else {
                entry.default_binding.to_string()
            };
            let Ok(shortcut) = parse_tauri_shortcut(&candidate) else {
                continue;
            };
            if app.global_shortcut().register(shortcut).is_err()
                && !app.global_shortcut().is_registered(shortcut)
            {
                if attempt == 0 {
                    fallback_ws.push(format!(
                        "{} ({}) is already in use by another application. {} is active instead. Enable Force local-only to keep it off the global registry.",
                        entry.label, display_binding(&candidate), display_binding(&entry.default_binding)
                    ));
                }
                continue;
            }
            chosen = candidate;
            registry.globals.insert(entry.id.to_string(), shortcut);
            set_status(
                &mut registry.statuses,
                entry.id,
                if chosen == binding {
                    "active"
                } else {
                    "fallback"
                },
            );
            registered = true;
            break;
        }
        if !registered {
            set_status(&mut registry.statuses, entry.id, "unavailable");
            let _ = parsed;
            fallback_ws.push(format!(
                "{} could not be registered; choose another combination.",
                entry.label
            ));
        } else if chosen != binding {
            settings
                .shortcut_bindings
                .insert(entry.id.to_string(), chosen);
        }
    }
    sync_legacy_fields(settings);
    // Keep the ghost hook's ignore list in sync: pressing a registered global
    // shortcut while a ghost is visible must pass through without hiding it.
    let global_keys: Vec<String> = global_entries
        .iter()
        .filter_map(|entry| settings.shortcut_bindings.get(entry.id).cloned())
        .filter(|binding| binding != EMPTY)
        .collect();
    crate::assist::bind_global_keys(&global_keys);
    crate::assist::bind_keys(
        &settings.accept_key,
        &settings.word_key,
        &settings.dismiss_key,
        &settings.cycle_key,
        &settings.force_key,
    );
    let compose_accept = settings
        .shortcut_bindings
        .get("compose.accept_chip")
        .map(String::as_str)
        .unwrap_or("shift+space");
    crate::keyboard_input::bind_compose_accept(compose_accept);
    if let Ok(mut slot) = ACTIVE.lock() {
        *slot = Some(registry);
    }
    Ok(fallback_ws)
}

pub fn global_action_for(shortcut: Shortcut) -> Option<String> {
    let guard = ACTIVE.lock().ok()?;
    let registry = guard.as_ref()?;
    registry
        .globals
        .iter()
        .find(|(_, registered)| **registered == shortcut)
        .map(|(id, _)| id.clone())
}

pub fn catalog_view(settings: &DesktopSettings) -> ShortcutCatalogView {
    let registry = ACTIVE.lock().ok().and_then(|slot| slot.clone());
    let mut rows = Vec::new();
    let mut active_count = 0usize;
    let mut forced_count = 0usize;
    let category_specs = [
        ("global", "Global / system"),
        ("ghost", "Ghost overlay"),
        ("compose", "Compose overlay"),
        ("editor", "Editor & Settings"),
    ];
    for entry in CATALOG {
        let binding = if entry.editable {
            settings
                .shortcut_bindings
                .get(entry.id)
                .cloned()
                .unwrap_or_else(|| entry.default_binding.to_string())
        } else {
            entry.default_binding.to_string()
        };
        let forced = if entry.editable {
            settings
                .shortcut_forced
                .get(entry.id)
                .cloned()
                .unwrap_or_default()
        } else {
            String::new()
        };
        let status = if binding == EMPTY {
            "disabled".to_string()
        } else if entry.scope == "global" {
            registry
                .as_ref()
                .and_then(|reg| reg.statuses.get(entry.id).cloned())
                .unwrap_or_else(|| "pending".to_string())
        } else if forced.is_empty() {
            "active".to_string()
        } else if forced == "local-only" {
            "local-only".to_string()
        } else {
            "forced".to_string()
        };
        if status == "active"
            || status == "forced"
            || status == "local-only"
            || status == "fallback"
        {
            active_count += 1;
        }
        if !forced.is_empty() {
            forced_count += 1;
        }
        rows.push(ShortcutRow {
            id: entry.id.into(),
            category: entry.category.into(),
            scope: entry.scope.into(),
            label: entry.label.into(),
            description: entry.description.into(),
            default_binding: entry.default_binding.into(),
            default_display: display_binding(entry.default_binding),
            binding: binding.clone(),
            display_binding: display_binding(&binding),
            forced: forced.clone(),
            status,
            editable: entry.editable,
            allow_none: entry.allow_none,
        });
    }
    let categories = category_specs
        .iter()
        .map(|(id, label)| CategoryCount {
            id,
            label,
            count: rows
                .iter()
                .filter(|row| row.category.as_str() == *id)
                .count(),
        })
        .collect();
    ShortcutCatalogView {
        rows,
        categories,
        active_count,
        forced_count,
    }
}

/// Remove the one-shot warning helper for the new registry.
pub fn take_warning_text(app: &tauri::AppHandle, _unused: &str) -> Result<(), String> {
    let _ = app;
    Ok(())
}

pub fn canonical_for_persist(entry: &ShortcutEntry, raw: &str) -> Result<String, String> {
    normalize_for_scope(entry, raw)
}

pub fn display_for_test(raw: &str) -> String {
    canonicalize(raw)
        .map(|value| display_binding(&value))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings_with(bindings: &[(&str, &str)], forced: &[(&str, &str)]) -> DesktopSettings {
        let mut settings = DesktopSettings::default();
        settings.shortcut_bindings = bindings
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        settings.shortcut_forced = forced
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        settings.shortcut_catalog_version = 1;
        settings
    }

    #[test]
    fn catalog_defaults_are_valid_and_legacy_migrates_without_conflicts() {
        let mut settings = DesktopSettings::default();
        ensure_migrated(&mut settings);
        assert_eq!(
            settings
                .shortcut_bindings
                .get("global.language")
                .map(String::as_str),
            Some("ctrl+alt+l")
        );
        assert_eq!(
            settings
                .shortcut_bindings
                .get("global.toggle_bar")
                .map(String::as_str),
            Some("ctrl+alt+k")
        );
        assert_eq!(
            settings
                .shortcut_bindings
                .get("ghost.accept")
                .map(String::as_str),
            Some("tab")
        );
        assert_eq!(
            settings
                .shortcut_bindings
                .get("editor.accept")
                .map(String::as_str),
            Some("tab")
        );
        let warnings = normalize_settings(&mut settings).expect("defaults valid");
        assert!(warnings.is_empty());
        assert_eq!(settings.language_shortcut, "Ctrl+Alt+L");
        assert_eq!(settings.meaning_shortcut, "Ctrl+Shift+`");
    }

    #[test]
    fn duplicate_requires_force_and_force_unbinds_previous_owner() {
        let mut settings = settings_with(&[("global.force", "ctrl+alt+l")], &[]);
        let error = normalize_settings(&mut settings).expect_err("duplicate must warn");
        assert!(error.contains("Change language") || error.contains("conflicts"));
        let mut forced = settings_with(
            &[("global.force", "ctrl+alt+l")],
            &[("global.force", "override")],
        );
        let warnings = normalize_settings(&mut forced).expect("forced override accepted");
        assert!(warnings
            .iter()
            .any(|line| line.contains("forces") && line.contains("Change language")));
        assert_eq!(
            forced
                .shortcut_bindings
                .get("global.language")
                .map(String::as_str),
            Some("none")
        );
        assert_eq!(
            forced
                .shortcut_bindings
                .get("global.force")
                .map(String::as_str),
            Some("ctrl+alt+l")
        );
    }

    #[test]
    fn soft_and_hard_chords_enforce_warning_and_safety() {
        let mut soft = settings_with(&[("global.force", "ctrl+c")], &[]);
        assert!(normalize_settings(&mut soft)
            .expect_err("soft needs force")
            .contains("Force"));
        let mut forced = settings_with(&[("global.force", "ctrl+c")], &[("global.force", "soft")]);
        assert!(normalize_settings(&mut forced).is_ok());
        let mut hard = settings_with(
            &[("global.force", "alt+f4")],
            &[("global.force", "override")],
        );
        assert!(normalize_settings(&mut hard)
            .expect_err("hard reserved blocked")
            .contains("reserved"));
        let mut plain_ghost = settings_with(&[("ghost.accept", "a")], &[]);
        assert!(normalize_settings(&mut plain_ghost).is_err());
    }

    #[test]
    fn disjoint_editor_and_ghost_defaults_can_share_chords_but_global_cannot() {
        let mut settings = DesktopSettings::default();
        ensure_migrated(&mut settings);
        normalize_settings(&mut settings).expect("tab/right/esc shared by editor and ghost only");
        let mut global_conflict = settings_with(
            &[("global.force", "ctrl+f")],
            &[("global.force", "override")],
        );
        assert!(normalize_settings(&mut global_conflict).is_ok());
        assert_eq!(
            global_conflict
                .shortcut_bindings
                .get("settings.search")
                .map(String::as_str),
            Some("none")
        );
    }

    #[test]
    fn compose_chip_shortcut_is_editable_listed_and_validated() {
        let mut settings = DesktopSettings::default();
        ensure_migrated(&mut settings);
        normalize_settings(&mut settings).expect("defaults normalize");
        let view = catalog_view(&settings);
        let row = view
            .rows
            .iter()
            .find(|row| row.id == "compose.accept_chip")
            .expect("compose chip shortcut row");
        assert_eq!(row.category, "compose");
        assert_eq!(row.binding, "shift+space");
        assert_eq!(row.display_binding, "Shift+Space");
        assert!(row.editable, "compose shortcut should have an Edit button");
        assert_eq!(row.status, "active");
        assert!(view
            .categories
            .iter()
            .any(|category| category.id == "compose"
                && category.label == "Compose overlay"
                && category.count == 1));

        // Any supported custom chord can be stored and displayed.
        let mut custom = settings_with(&[("compose.accept_chip", "ctrl+alt+y")], &[]);
        normalize_settings(&mut custom).expect("custom compose chord");
        assert_eq!(
            custom
                .shortcut_bindings
                .get("compose.accept_chip")
                .map(String::as_str),
            Some("ctrl+alt+y")
        );
        let view = catalog_view(&custom);
        let row = view
            .rows
            .iter()
            .find(|row| row.id == "compose.accept_chip")
            .expect("custom compose row");
        assert_eq!(row.display_binding, "Ctrl+Alt+Y");
        assert!(row.editable);

        // Plain Space stays reserved for raw preview and none is not allowed.
        let mut plain_space = settings_with(&[("compose.accept_chip", "space")], &[]);
        assert!(normalize_settings(&mut plain_space)
            .expect_err("plain space reserved")
            .contains("Plain Space"));
        let mut empty = settings_with(&[("compose.accept_chip", "none")], &[]);
        assert!(normalize_settings(&mut empty).is_err());
    }

    #[test]
    fn canonicalization_formats_common_shortcuts() {
        assert_eq!(canonicalize("Ctrl+Shift+`").unwrap(), "ctrl+shift+backtick");
        assert_eq!(canonicalize("Alt+ArrowRight").unwrap(), "alt+right");
        assert_eq!(canonicalize("ctrl+space").unwrap(), "ctrl+space");
        assert_eq!(display_binding("ctrl+shift+backtick"), "Ctrl+Shift+`");
        assert_eq!(display_binding("alt+right"), "Alt+→");
        assert!(canonicalize("Ctrl+Nope").is_err());
    }
}
