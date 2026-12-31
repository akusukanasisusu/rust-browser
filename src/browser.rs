use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub const HOME_URL: &str = "about:home";
pub const BOOKMARKS_URL: &str = "ferrum://bookmarks";
pub const HISTORY_URL: &str = "ferrum://history";
pub const DOWNLOADS_URL: &str = "ferrum://downloads";
pub const SETTINGS_URL: &str = "ferrum://settings";
pub const PRIVACY_URL: &str = "ferrum://privacy";

/// Returns true if the URL is a built-in Ferrum internal page.
pub fn is_internal_url(url: &str) -> bool {
    url == HOME_URL
        || url == BOOKMARKS_URL
        || url == HISTORY_URL
        || url == DOWNLOADS_URL
        || url == SETTINGS_URL
        || url == PRIVACY_URL
        || url.eq_ignore_ascii_case("ferrum://newtab")
}

/// Normalizes internal URL aliases to their canonical form.
pub fn canonical_internal_url(url: &str) -> Option<&'static str> {
    let lower = url.trim().to_ascii_lowercase();
    match lower.as_str() {
        "about:home" | "ferrum://newtab" | "chrome://newtab" | "about:newtab" => Some(HOME_URL),
        "ferrum://bookmarks" | "chrome://bookmarks" => Some(BOOKMARKS_URL),
        "ferrum://history" | "chrome://history" => Some(HISTORY_URL),
        "ferrum://downloads" | "chrome://downloads" => Some(DOWNLOADS_URL),
        "ferrum://settings" | "chrome://settings" => Some(SETTINGS_URL),
        "ferrum://privacy" | "chrome://privacy" => Some(PRIVACY_URL),
        _ => None,
    }
}

/// Supported search engines selectable in Settings.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SearchEngine {
    DuckDuckGo,
    Google,
    Bing,
    Brave,
    Startpage,
    Ecosia,
}

impl Default for SearchEngine {
    fn default() -> Self {
        Self::DuckDuckGo
    }
}

impl SearchEngine {
    pub fn name(self) -> &'static str {
        match self {
            Self::DuckDuckGo => "DuckDuckGo",
            Self::Google => "Google",
            Self::Bing => "Bing",
            Self::Brave => "Brave Search",
            Self::Startpage => "Startpage",
            Self::Ecosia => "Ecosia",
        }
    }

    pub fn search_url(self, query: &str) -> String {
        let encoded = percent_encode_query(query);
        match self {
            Self::DuckDuckGo => format!("https://duckduckgo.com/?q={encoded}"),
            Self::Google => format!("https://www.google.com/search?q={encoded}"),
            Self::Bing => format!("https://www.bing.com/search?q={encoded}"),
            Self::Brave => format!("https://search.brave.com/search?q={encoded}"),
            Self::Startpage => format!("https://www.startpage.com/sp/search?query={encoded}"),
            Self::Ecosia => format!("https://www.ecosia.org/search?q={encoded}"),
        }
    }
}

/// Theme preference selectable in Settings.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::Light
    }
}

/// Font preference selectable in Settings.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FontFamily {
    SfPro,
    Inter,
    System,
}

impl Default for FontFamily {
    fn default() -> Self {
        Self::SfPro
    }
}

impl FontFamily {
    pub fn css_stack(self) -> &'static str {
        match self {
            Self::SfPro => "\"SF Pro Display\", \"SF Pro Text\", \"SF Pro\", -apple-system, BlinkMacSystemFont, \"Inter\", \"Segoe UI\", system-ui, sans-serif",
            Self::Inter => "\"Inter\", \"SF Pro Text\", -apple-system, BlinkMacSystemFont, \"Segoe UI\", system-ui, sans-serif",
            Self::System => "-apple-system, BlinkMacSystemFont, \"Segoe UI\", Roboto, system-ui, sans-serif",
        }
    }
}

/// Toolbar layout density preference.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UiDensity {
    Comfortable,
    Compact,
}

impl Default for UiDensity {
    fn default() -> Self {
        Self::Comfortable
    }
}

/// Start Page background style.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WallpaperPreset {
    Clean,
    Aurora,
    Ocean,
    Sunset,
    Forest,
    Graphite,
    Custom,
}

impl Default for WallpaperPreset {
    fn default() -> Self {
        Self::Clean
    }
}

/// Extracted system wallpaper / OS theme palette.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SystemPalette {
    pub accent: String,
    pub accent_secondary: String,
    pub glow: String,
    pub source: String,
}

impl Default for SystemPalette {
    fn default() -> Self {
        Self {
            accent: "#007aff".to_string(),
            accent_secondary: "#64748b".to_string(),
            glow: "#93c5fd".to_string(),
            source: "default".to_string(),
        }
    }
}

/// Converts a hex string like "#007aff" or "007aff" into (r, g, b).
pub fn parse_hex_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let s = hex.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some((r, g, b))
}

fn format_hex_rgb(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Derives a harmonious secondary and glow color from a primary RGB accent.
pub fn derive_palette(accent_hex: &str, source: &str) -> SystemPalette {
    let Some((r, g, b)) = parse_hex_rgb(accent_hex) else {
        return SystemPalette::default();
    };
    let shift = |x: u8, y: u8, z: u8| -> (u8, u8, u8) {
        let nr = ((x as u16 * 65 + z as u16 * 35) / 100).min(255) as u8;
        let ng = ((y as u16 * 70 + x as u16 * 20 + 25) / 100).min(255) as u8;
        let nb = ((z as u16 * 72 + y as u16 * 28 + 30) / 100).min(255) as u8;
        (nr, ng, nb)
    };
    let (sr, sg, sb) = shift(r, g, b);
    let gr = ((r as u16 + 72).min(255)) as u8;
    let gg = ((g as u16 + 108).min(255)) as u8;
    let gb = ((b as u16 + 96).min(255)) as u8;

    SystemPalette {
        accent: format_hex_rgb(r, g, b),
        accent_secondary: format_hex_rgb(sr, sg, sb),
        glow: format_hex_rgb(gr, gg, gb),
        source: source.to_string(),
    }
}

/// Reads the Windows DWM accent/colorization color (derived from the desktop wallpaper
/// when Windows auto-colorization is enabled). Falls back gracefully on other platforms.
pub fn detect_system_palette() -> SystemPalette {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let output = Command::new("reg")
            .args([
                "query",
                r"HKCU\SOFTWARE\Microsoft\Windows\DWM",
                "/v",
                "AccentColor",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        if let Ok(out) = output {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(hex) = parse_reg_dword_abgr(&text) {
                return derive_palette(&hex, "windows-wallpaper");
            }
        }

        let fallback = Command::new("reg")
            .args([
                "query",
                r"HKCU\SOFTWARE\Microsoft\Windows\DWM",
                "/v",
                "ColorizationColor",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        if let Ok(out) = fallback {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(hex) = parse_reg_dword_argb(&text) {
                return derive_palette(&hex, "windows-theme");
            }
        }
    }

    SystemPalette::default()
}

#[cfg(any(target_os = "windows", test))]
fn parse_reg_dword_abgr(stdout: &str) -> Option<String> {
    let token = stdout.split_whitespace().find(|t| t.starts_with("0x"))?;
    let val = u32::from_str_radix(token.trim_start_matches("0x"), 16).ok()?;
    let r = (val & 0xFF) as u8;
    let g = ((val >> 8) & 0xFF) as u8;
    let b = ((val >> 16) & 0xFF) as u8;
    Some(format_hex_rgb(r, g, b))
}

#[cfg(any(target_os = "windows", test))]
fn parse_reg_dword_argb(stdout: &str) -> Option<String> {
    let token = stdout.split_whitespace().find(|t| t.starts_with("0x"))?;
    let val = u32::from_str_radix(token.trim_start_matches("0x"), 16).ok()?;
    let r = ((val >> 16) & 0xFF) as u8;
    let g = ((val >> 8) & 0xFF) as u8;
    let b = (val & 0xFF) as u8;
    Some(format_hex_rgb(r, g, b))
}

/// Persisted browser settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BrowserSettings {
    pub search_engine: SearchEngine,
    pub theme: ThemeMode,
    pub show_bookmarks_bar: bool,
    pub home_url: String,
    pub default_zoom: f64,
    pub adaptive_theme: bool,
    pub accent_color: String,
    pub glass_blur: u32,
    pub glass_opacity: u32,
    pub density: UiDensity,
    pub font_family: FontFamily,
    pub start_page_bg: WallpaperPreset,
    pub custom_bg_url: String,
    pub show_quick_links: bool,
    pub onboarding_completed: bool,
    pub block_trackers: bool,
    pub strip_tracking_params: bool,
    pub https_only: bool,
    pub send_dnt: bool,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            search_engine: SearchEngine::DuckDuckGo,
            theme: ThemeMode::Light,
            show_bookmarks_bar: false,
            home_url: HOME_URL.to_string(),
            default_zoom: 1.0,
            adaptive_theme: false,
            accent_color: "#007aff".to_string(),
            glass_blur: 32,
            glass_opacity: 72,
            density: UiDensity::Comfortable,
            font_family: FontFamily::SfPro,
            start_page_bg: WallpaperPreset::Clean,
            custom_bg_url: String::new(),
            show_quick_links: true,
            onboarding_completed: false,
            block_trackers: true,
            strip_tracking_params: true,
            https_only: false,
            send_dnt: true,
        }
    }
}

impl BrowserSettings {
    pub fn effective_palette(&self, system_palette: &SystemPalette) -> SystemPalette {
        if self.adaptive_theme {
            system_palette.clone()
        } else {
            derive_palette(&self.accent_color, "custom")
        }
    }

    pub fn clamped_blur(&self) -> u32 {
        self.glass_blur.clamp(8, 56)
    }

    pub fn clamped_opacity(&self) -> u32 {
        self.glass_opacity.clamp(16, 85)
    }
}

/// Normalizes user input from the omnibox into a navigable URL or internal page.
#[cfg(test)]
pub fn normalize_input(raw: &str) -> String {
    normalize_input_with_engine(raw, SearchEngine::DuckDuckGo)
}

/// Normalizes user input using the selected search engine for queries.
pub fn normalize_input_with_engine(raw: &str, engine: SearchEngine) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return HOME_URL.to_string();
    }
    if let Some(internal) = canonical_internal_url(trimmed) {
        return internal.to_string();
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed.to_string();
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower == "localhost"
        || lower.starts_with("localhost:")
        || lower.starts_with("localhost/")
        || lower.starts_with("127.0.0.1")
    {
        return format!("http://{trimmed}");
    }

    if !trimmed.contains(char::is_whitespace) && trimmed.contains('.') {
        return format!("https://{trimmed}");
    }

    engine.search_url(trimmed)
}

/// Returns true if the URL uses HTTPS.
pub fn is_secure_url(url: &str) -> bool {
    url.starts_with("https://")
}

/// Returns a short display label (first letter) for a tab or bookmark icon badge.
pub fn icon_label_for_url(url: &str) -> String {
    if is_internal_url(url) || url.trim().is_empty() {
        return "F".to_string();
    }
    let without_scheme = url
        .trim()
        .strip_prefix("https://")
        .or_else(|| url.trim().strip_prefix("http://"))
        .unwrap_or(url.trim());
    let first_seg = without_scheme.split('/').next().unwrap_or(without_scheme);
    let host = first_seg.strip_prefix("www.").unwrap_or(first_seg);
    host.chars()
        .next()
        .map(|c| c.to_ascii_uppercase().to_string())
        .unwrap_or_else(|| "W".to_string())
}

/// Human-friendly default title for an internal page URL.
pub fn internal_page_title(url: &str) -> Option<&'static str> {
    match url {
        HOME_URL => Some("New Tab"),
        BOOKMARKS_URL => Some("Bookmarks"),
        HISTORY_URL => Some("History"),
        DOWNLOADS_URL => Some("Downloads"),
        SETTINGS_URL => Some("Settings"),
        PRIVACY_URL => Some("Privacy Report"),
        _ => None,
    }
}

fn percent_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Manages per-tab navigation history (back/forward stacks and current URL).
#[derive(Debug, Clone)]
pub struct History {
    back: Vec<String>,
    forward: Vec<String>,
    current: String,
}

impl Default for History {
    fn default() -> Self {
        Self::new(HOME_URL)
    }
}

impl History {
    pub fn new(initial_url: impl Into<String>) -> Self {
        Self {
            back: Vec::new(),
            forward: Vec::new(),
            current: initial_url.into(),
        }
    }

    pub fn current(&self) -> &str {
        &self.current
    }

    pub fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }

    pub fn can_go_forward(&self) -> bool {
        !self.forward.is_empty()
    }

    pub fn push(&mut self, url: impl Into<String>) {
        let next = url.into();
        if next == self.current {
            return;
        }
        let prev = std::mem::replace(&mut self.current, next);
        self.back.push(prev);
        self.forward.clear();
    }

    pub fn replace_current(&mut self, url: impl Into<String>) {
        self.current = url.into();
    }

    pub fn go_back(&mut self) -> Option<&str> {
        let prev = self.back.pop()?;
        let old_current = std::mem::replace(&mut self.current, prev);
        self.forward.push(old_current);
        Some(&self.current)
    }

    pub fn go_forward(&mut self) -> Option<&str> {
        let next = self.forward.pop()?;
        let old_current = std::mem::replace(&mut self.current, next);
        self.back.push(old_current);
        Some(&self.current)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Bookmark {
    #[serde(default)]
    pub id: u64,
    pub title: String,
    pub url: String,
    #[serde(default = "default_folder_name")]
    pub folder: String,
}

fn default_folder_name() -> String {
    "Bookmarks Bar".to_string()
}

/// Persistent bookmark store with full CRUD, folders, and import/export.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkStore {
    #[serde(default = "default_folders")]
    folders: Vec<String>,
    items: Vec<Bookmark>,
    #[serde(default = "default_next_id")]
    next_id: u64,
}

fn default_folders() -> Vec<String> {
    vec![
        "Bookmarks Bar".to_string(),
        "Reading List".to_string(),
        "Work".to_string(),
    ]
}

fn default_next_id() -> u64 {
    100
}

impl Default for BookmarkStore {
    fn default() -> Self {
        Self {
            folders: default_folders(),
            items: vec![
                Bookmark {
                    id: 1,
                    title: "Google".to_string(),
                    url: "https://www.google.com/".to_string(),
                    folder: "Bookmarks Bar".to_string(),
                },
                Bookmark {
                    id: 2,
                    title: "YouTube".to_string(),
                    url: "https://www.youtube.com/".to_string(),
                    folder: "Bookmarks Bar".to_string(),
                },
                Bookmark {
                    id: 3,
                    title: "GitHub".to_string(),
                    url: "https://github.com/".to_string(),
                    folder: "Bookmarks Bar".to_string(),
                },
                Bookmark {
                    id: 4,
                    title: "Wikipedia".to_string(),
                    url: "https://en.wikipedia.org/".to_string(),
                    folder: "Bookmarks Bar".to_string(),
                },
                Bookmark {
                    id: 5,
                    title: "DuckDuckGo".to_string(),
                    url: "https://duckduckgo.com/".to_string(),
                    folder: "Bookmarks Bar".to_string(),
                },
                Bookmark {
                    id: 6,
                    title: "MDN Web Docs".to_string(),
                    url: "https://developer.mozilla.org/".to_string(),
                    folder: "Reading List".to_string(),
                },
                Bookmark {
                    id: 7,
                    title: "Rust Lang".to_string(),
                    url: "https://www.rust-lang.org/".to_string(),
                    folder: "Work".to_string(),
                },
            ],
            next_id: 8,
        }
    }
}

impl BookmarkStore {
    pub fn list(&self) -> &[Bookmark] {
        &self.items
    }

    pub fn bar_items(&self) -> Vec<Bookmark> {
        self.items
            .iter()
            .filter(|b| b.folder == "Bookmarks Bar")
            .cloned()
            .collect()
    }

    pub fn folders(&self) -> &[String] {
        &self.folders
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        let target = canonical_url(url);
        self.items.iter().any(|b| canonical_url(&b.url) == target)
    }

    pub fn ensure_ids(&mut self) {
        let mut max_id = self.next_id;
        for b in &mut self.items {
            if b.id == 0 {
                b.id = max_id;
                max_id += 1;
            } else if b.id >= max_id {
                max_id = b.id + 1;
            }
            if b.folder.trim().is_empty() {
                b.folder = "Bookmarks Bar".to_string();
            }
            if !self.folders.iter().any(|f| f == &b.folder) {
                self.folders.push(b.folder.clone());
            }
        }
        if !self.folders.iter().any(|f| f == "Bookmarks Bar") {
            self.folders.insert(0, "Bookmarks Bar".to_string());
        }
        self.next_id = max_id;
    }

    /// Toggles a bookmark in the Bookmarks Bar. Returns `true` if now bookmarked.
    pub fn toggle(&mut self, title: &str, url: &str) -> bool {
        if is_internal_url(url) || url.trim().is_empty() {
            return false;
        }
        let target = canonical_url(url);
        if let Some(pos) = self.items.iter().position(|b| canonical_url(&b.url) == target) {
            self.items.remove(pos);
            false
        } else {
            self.add(title, url, "Bookmarks Bar");
            true
        }
    }

    pub fn add(&mut self, title: &str, url: &str, folder: &str) -> Option<u64> {
        let clean_url = url.trim();
        if clean_url.is_empty() || canonical_internal_url(clean_url).is_some() {
            return None;
        }
        let clean_url = if clean_url.starts_with("http://") || clean_url.starts_with("https://") {
            clean_url.to_string()
        } else {
            format!("https://{clean_url}")
        };
        let clean_title = if title.trim().is_empty() {
            clean_url.clone()
        } else {
            title.trim().to_string()
        };
        let clean_folder = if folder.trim().is_empty() {
            "Bookmarks Bar".to_string()
        } else {
            folder.trim().to_string()
        };
        if !self.folders.iter().any(|f| f == &clean_folder) {
            self.folders.push(clean_folder.clone());
        }
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(Bookmark {
            id,
            title: clean_title,
            url: clean_url,
            folder: clean_folder,
        });
        Some(id)
    }

    pub fn update(&mut self, id: u64, title: &str, url: &str, folder: &str) -> bool {
        let clean_url = url.trim();
        if !clean_url.is_empty() && canonical_internal_url(clean_url).is_some() {
            return false;
        }
        let Some(bm) = self.items.iter_mut().find(|b| b.id == id) else {
            return false;
        };
        if !title.trim().is_empty() {
            bm.title = title.trim().to_string();
        }
        if !clean_url.is_empty() {
            bm.url = if clean_url.starts_with("http://") || clean_url.starts_with("https://") {
                clean_url.to_string()
            } else {
                format!("https://{clean_url}")
            };
        }
        let clean_folder = folder.trim();
        if !clean_folder.is_empty() {
            bm.folder = clean_folder.to_string();
            if !self.folders.iter().any(|f| f == clean_folder) {
                self.folders.push(clean_folder.to_string());
            }
        }
        true
    }

    pub fn delete(&mut self, id: u64) -> bool {
        if let Some(pos) = self.items.iter().position(|b| b.id == id) {
            self.items.remove(pos);
            true
        } else {
            false
        }
    }

    #[cfg(test)]
    pub fn move_item(&mut self, id: u64, delta: i32) -> bool {
        self.move_item_in_folder(id, delta, None)
    }

    pub fn move_item_in_folder(&mut self, id: u64, delta: i32, folder_filter: Option<&str>) -> bool {
        let matching_indices: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, b)| match folder_filter {
                Some(folder) if !folder.is_empty() && folder != "ALL" => b.folder == folder,
                _ => true,
            })
            .map(|(i, _)| i)
            .collect();

        let Some(local_pos) = matching_indices
            .iter()
            .position(|&idx| self.items[idx].id == id)
        else {
            return false;
        };
        let target_local = local_pos as i32 + delta;
        if target_local < 0 || target_local >= matching_indices.len() as i32 {
            return false;
        }
        let from_idx = matching_indices[local_pos];
        let to_idx = matching_indices[target_local as usize];
        self.items.swap(from_idx, to_idx);
        true
    }

    pub fn add_folder(&mut self, name: &str) -> bool {
        let clean = name.trim();
        if clean.is_empty() || self.folders.iter().any(|f| f.eq_ignore_ascii_case(clean)) {
            return false;
        }
        self.folders.push(clean.to_string());
        true
    }

    pub fn delete_folder(&mut self, name: &str) -> bool {
        let clean = name.trim();
        if clean == "Bookmarks Bar" || clean.is_empty() {
            return false;
        }
        let Some(pos) = self.folders.iter().position(|f| f == clean) else {
            return false;
        };
        self.folders.remove(pos);
        for bm in &mut self.items {
            if bm.folder == clean {
                bm.folder = "Bookmarks Bar".to_string();
            }
        }
        true
    }

    pub fn import_json(&mut self, raw: &str) -> Result<usize, String> {
        let imported: Vec<Bookmark> =
            serde_json::from_str(raw).map_err(|e| format!("Invalid JSON: {e}"))?;
        let mut count = 0;
        for bm in imported {
            if self.add(&bm.title, &bm.url, &bm.folder).is_some() {
                count += 1;
            }
        }
        Ok(count)
    }

    #[cfg(test)]
    pub fn export_json(&self) -> String {
        serde_json::to_string_pretty(&self.items).unwrap_or_else(|_| "[]".to_string())
    }
}

/// Customizable New Tab shortcut tile.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Shortcut {
    pub id: u64,
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutStore {
    pub items: Vec<Shortcut>,
    #[serde(default = "default_next_id")]
    pub next_id: u64,
}

impl Default for ShortcutStore {
    fn default() -> Self {
        Self {
            items: vec![
                Shortcut { id: 1, title: "Google".into(), url: "https://www.google.com/".into() },
                Shortcut { id: 2, title: "YouTube".into(), url: "https://www.youtube.com/".into() },
                Shortcut { id: 3, title: "GitHub".into(), url: "https://github.com/".into() },
                Shortcut { id: 4, title: "Wikipedia".into(), url: "https://en.wikipedia.org/".into() },
                Shortcut { id: 5, title: "Reddit".into(), url: "https://www.reddit.com/".into() },
                Shortcut { id: 6, title: "DuckDuckGo".into(), url: "https://duckduckgo.com/".into() },
                Shortcut { id: 7, title: "MDN Docs".into(), url: "https://developer.mozilla.org/".into() },
                Shortcut { id: 8, title: "Rust".into(), url: "https://www.rust-lang.org/".into() },
            ],
            next_id: 9,
        }
    }
}

impl ShortcutStore {
    pub fn add(&mut self, title: &str, url: &str) {
        let clean_url = url.trim();
        if clean_url.is_empty() {
            return;
        }
        let full_url = if let Some(internal) = canonical_internal_url(clean_url) {
            internal.to_string()
        } else if clean_url.starts_with("http://") || clean_url.starts_with("https://") {
            clean_url.to_string()
        } else {
            format!("https://{clean_url}")
        };
        let label = if title.trim().is_empty() {
            full_url.clone()
        } else {
            title.trim().to_string()
        };
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(Shortcut { id, title: label, url: full_url });
    }

    pub fn delete(&mut self, id: u64) {
        self.items.retain(|s| s.id != id);
    }
}

/// Global browsing history record for `ferrum://history`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub visited_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HistoryLog {
    pub entries: Vec<HistoryEntry>,
    #[serde(default = "default_next_id")]
    pub next_id: u64,
}

impl HistoryLog {
    pub fn record(&mut self, title: &str, url: &str) {
        if is_internal_url(url) || url.trim().is_empty() {
            return;
        }
        let clean_url = url.trim().to_string();
        let clean_title = if title.trim().is_empty() || title.trim() == "New Tab" {
            clean_url.clone()
        } else {
            title.trim().to_string()
        };

        // Deduplicate if the most recent entry is the exact same URL.
        if let Some(last) = self.entries.first_mut() {
            if last.url == clean_url {
                if !title.trim().is_empty() && title.trim() != "New Tab" {
                    last.title = clean_title;
                }
                last.visited_at = now_unix_secs();
                return;
            }
        }

        let id = self.next_id;
        self.next_id += 1;
        self.entries.insert(
            0,
            HistoryEntry {
                id,
                title: clean_title,
                url: clean_url,
                visited_at: now_unix_secs(),
            },
        );
        if self.entries.len() > 1000 {
            self.entries.truncate(1000);
        }
    }

    pub fn update_title_for_url(&mut self, url: &str, title: &str) -> bool {
        let clean = title.trim();
        if clean.is_empty() || is_internal_url(url) {
            return false;
        }
        if let Some(entry) = self.entries.iter_mut().find(|e| e.url == url) {
            if entry.title != clean {
                entry.title = clean.to_string();
                return true;
            }
        }
        false
    }

    pub fn delete(&mut self, id: u64) {
        self.entries.retain(|e| e.id != id);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Download item tracked for `ferrum://downloads`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadItem {
    pub id: u64,
    pub url: String,
    pub filename: String,
    pub path: String,
    pub status: String, // "downloading" | "completed" | "failed"
    pub started_at: u64,
}

#[derive(Debug, Clone, Default)]
pub struct DownloadStore {
    pub items: Vec<DownloadItem>,
    pub next_id: u64,
}

impl DownloadStore {
    pub fn start(&mut self, url: &str, path: &str) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        let filename = std::path::Path::new(path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("download")
            .to_string();
        self.items.insert(
            0,
            DownloadItem {
                id,
                url: url.to_string(),
                filename,
                path: path.to_string(),
                status: "downloading".to_string(),
                started_at: now_unix_secs(),
            },
        );
        id
    }

    pub fn finish(&mut self, url: &str, path: Option<&str>, success: bool) {
        if let Some(item) = self
            .items
            .iter_mut()
            .find(|d| d.url == url && d.status == "downloading")
        {
            if let Some(p) = path {
                item.path = p.to_string();
                if let Some(name) = std::path::Path::new(p).file_name().and_then(|s| s.to_str()) {
                    item.filename = name.to_string();
                }
            }
            item.status = if success {
                "completed".to_string()
            } else {
                "failed".to_string()
            };
        }
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }
}

/// Persisted snapshot helper for app data directory.
pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    #[cfg(not(target_os = "windows"))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));

    let dir = base.join("FerrumBrowser");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn downloads_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("USERPROFILE").map(PathBuf::from);
    #[cfg(not(target_os = "windows"))]
    let base = std::env::var_os("HOME").map(PathBuf::from);

    let dir = base
        .map(|h| h.join("Downloads"))
        .unwrap_or_else(data_dir);
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn load_json<T: for<'de> Deserialize<'de> + Default>(filename: &str) -> T {
    let path = data_dir().join(filename);
    fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<T>(&s).ok())
        .unwrap_or_default()
}

pub fn save_json<T: Serialize>(filename: &str, value: &T) {
    let dir = data_dir();
    let path = dir.join(filename);
    let tmp = dir.join(format!("{filename}.tmp"));
    if let Ok(json) = serde_json::to_string_pretty(value) {
        if fs::write(&tmp, &json).is_ok() {
            if fs::rename(&tmp, &path).is_err() {
                let _ = fs::remove_file(&tmp);
                let _ = fs::write(&path, &json);
            }
        } else {
            let _ = fs::write(&path, &json);
        }
    }
}

fn canonical_url(url: &str) -> &str {
    url.trim().trim_end_matches('/')
}

/// Summary of an open browser tab sent to the toolbar tab strip.
#[derive(Debug, Clone, Serialize)]
pub struct TabInfo {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub initial: String,
    pub is_home: bool,
    pub is_internal: bool,
    pub loading: bool,
    pub active: bool,
}

/// Full browser snapshot sent to the toolbar UI whenever state changes.
#[derive(Debug, Clone, Serialize)]
pub struct ToolbarState {
    pub active_tab_id: u64,
    pub url: String,
    pub display_url: String,
    pub is_secure: bool,
    pub is_home: bool,
    pub is_internal: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub is_bookmarked: bool,
    pub loading: bool,
    pub show_bookmarks_bar: bool,
    pub menu_open: bool,
    pub theme: ThemeMode,
    pub palette: SystemPalette,
    pub glass_blur: u32,
    pub glass_opacity: u32,
    pub density: UiDensity,
    pub font_stack: String,
    pub search_engine_name: String,
    pub zoom_percent: u32,
    pub can_reopen_tab: bool,
    pub tabs: Vec<TabInfo>,
    pub bar_bookmarks: Vec<Bookmark>,
    pub folders: Vec<String>,
    pub privacy_blocked_current: u64,
    pub privacy_total_blocked: u64,
}

/// Snapshot sent to internal `ferrum://` pages so they stay live & interactive.
#[derive(Debug, Clone, Serialize)]
pub struct InternalPageState {
    pub settings: BrowserSettings,
    pub palette: SystemPalette,
    pub font_stack: String,
    pub bookmarks: Vec<Bookmark>,
    pub folders: Vec<String>,
    pub shortcuts: Vec<Shortcut>,
    pub history: Vec<HistoryEntry>,
    pub downloads: Vec<DownloadItem>,
    pub privacy: PrivacySummary,
}

/// Built-in cross-site tracker domain list used by Intelligent Tracking Prevention.
pub const TRACKER_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "google-analytics.com",
    "googletagmanager.com",
    "googleadservices.com",
    "scorecardresearch.com",
    "amazon-adsystem.com",
    "contextual.media.net",
    "optimizely.com",
    "connect.facebook.net",
    "facebook.net",
    "hotjar.com",
    "quantserve.com",
    "taboola.com",
    "outbrain.com",
    "criteo.com",
    "adsrvr.org",
    "adnxs.com",
    "pubmatic.com",
    "rubiconproject.com",
    "segment.io",
    "mixpanel.com",
    "amplitude.com",
    "clarity.ms",
    "analytics.tiktok.com",
    "ads.tiktok.com",
];

/// Returns true if the string looks like a safe, bare ASCII hostname.
fn is_valid_hostname(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
}

/// Extracts the bare lowercase host from an http(s) URL.
pub fn extract_host(url: &str) -> String {
    let trimmed = url.trim();
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);
    let authority = without_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("");
    authority
        .split(':')
        .next()
        .unwrap_or("")
        .trim_start_matches("www.")
        .to_ascii_lowercase()
}

/// Upgrades external `http://` URLs to `https://` while preserving localhost/loopback.
pub fn upgrade_http_to_https(url: &str) -> String {
    let trimmed = url.trim();
    if let Some(rest) = trimmed.strip_prefix("http://") {
        let host = rest.split(['/', '?', '#', ':']).next().unwrap_or("").to_ascii_lowercase();
        if host == "localhost" || host == "127.0.0.1" || host == "::1" || host.starts_with('[') {
            return trimmed.to_string();
        }
        return format!("https://{rest}");
    }
    trimmed.to_string()
}

/// Strips common cross-site tracking query parameters (`utm_*`, `fbclid`, `gclid`, etc.).
pub fn strip_url_tracking_params(url: &str) -> (String, usize) {
    let Some((base, rest)) = url.split_once('?') else {
        return (url.to_string(), 0);
    };
    let (query, fragment) = match rest.split_once('#') {
        Some((q, f)) => (q, Some(f)),
        None => (rest, None),
    };
    let mut kept = Vec::new();
    let mut removed = 0usize;
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let key = pair.split('=').next().unwrap_or("").to_ascii_lowercase();
        let is_tracking = key.starts_with("utm_")
            || matches!(
                key.as_str(),
                "fbclid"
                    | "gclid"
                    | "dclid"
                    | "msclkid"
                    | "mc_cid"
                    | "mc_eid"
                    | "ref_src"
                    | "igshid"
                    | "yclid"
                    | "s_kwcid"
                    | "_hsenc"
                    | "_hsmi"
                    | "vero_id"
            );
        if is_tracking {
            removed += 1;
        } else {
            kept.push(pair);
        }
    }
    if removed == 0 {
        return (url.to_string(), 0);
    }
    let mut out = base.to_string();
    if !kept.is_empty() {
        out.push('?');
        out.push_str(&kept.join("&"));
    }
    if let Some(frag) = fragment {
        out.push('#');
        out.push_str(frag);
    }
    (out, removed)
}

#[derive(Debug, Clone, Serialize)]
pub struct PrivacySiteStat {
    pub host: String,
    pub count: u64,
    pub trackers: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PrivacyTrackerStat {
    pub tracker: String,
    pub count: u64,
    pub sites_count: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PrivacySummary {
    pub total_blocked: u64,
    pub sites_visited: u64,
    pub sites_with_trackers_pct: u32,
    pub most_contacted_tracker: String,
    pub most_contacted_sites: u64,
    pub top_websites: Vec<PrivacySiteStat>,
    pub top_trackers: Vec<PrivacyTrackerStat>,
    pub current_site_trackers: Vec<String>,
}

/// Persisted privacy telemetry for Safari-style Privacy Report.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PrivacyStore {
    pub sites_visited: u64,
    pub total_blocked: u64,
    /// Maps visited site host -> (tracker host -> block count).
    pub site_trackers: BTreeMap<String, BTreeMap<String, u64>>,
}

impl PrivacyStore {
    pub fn record_visit(&mut self, url: &str) {
        if is_internal_url(url) || !url.starts_with("http") {
            return;
        }
        let host = extract_host(url);
        if host.is_empty() {
            return;
        }
        self.sites_visited += 1;
        self.site_trackers.entry(host).or_default();
    }

    pub fn record_tracker(&mut self, site_url: &str, tracker_host: &str) {
        if is_internal_url(site_url) || tracker_host.trim().is_empty() {
            return;
        }
        let site = extract_host(site_url);
        let tracker = extract_host(tracker_host);
        if !is_valid_hostname(&site) || !is_valid_hostname(&tracker) {
            return;
        }
        self.total_blocked += 1;
        let entry = self.site_trackers.entry(site).or_default();
        *entry.entry(tracker).or_insert(0) += 1;
    }

    pub fn blocked_for_site(&self, url: &str) -> u64 {
        if is_internal_url(url) {
            return 0;
        }
        let host = extract_host(url);
        self.site_trackers
            .get(&host)
            .map(|m| m.values().sum())
            .unwrap_or(0)
    }

    pub fn summary(&self, current_url: &str) -> PrivacySummary {
        let mut tracker_totals: BTreeMap<String, (u64, u64)> = BTreeMap::new();
        let mut top_websites = Vec::new();
        let mut sites_with_trackers = 0u64;

        for (site, trackers) in &self.site_trackers {
            let site_sum: u64 = trackers.values().sum();
            if site_sum > 0 {
                sites_with_trackers += 1;
                let mut tracker_names: Vec<String> = trackers.keys().cloned().collect();
                tracker_names.sort();
                top_websites.push(PrivacySiteStat {
                    host: site.clone(),
                    count: site_sum,
                    trackers: tracker_names,
                });
            }
            for (t, c) in trackers {
                let entry = tracker_totals.entry(t.clone()).or_insert((0, 0));
                entry.0 += *c;
                entry.1 += 1;
            }
        }

        top_websites.sort_by(|a, b| b.count.cmp(&a.count));
        top_websites.truncate(20);

        let mut top_trackers: Vec<PrivacyTrackerStat> = tracker_totals
            .into_iter()
            .map(|(tracker, (count, sites_count))| PrivacyTrackerStat {
                tracker,
                count,
                sites_count,
            })
            .collect();
        top_trackers.sort_by(|a, b| b.count.cmp(&a.count));

        let (most_contacted_tracker, most_contacted_sites) = top_trackers
            .first()
            .map(|t| (t.tracker.clone(), t.sites_count))
            .unwrap_or_default();
        top_trackers.truncate(20);

        let denom = self.sites_visited.max(self.site_trackers.len() as u64);
        let pct = if denom == 0 {
            0
        } else {
            ((sites_with_trackers as f64 / denom as f64) * 100.0)
                .round()
                .min(100.0) as u32
        };

        let current_host = extract_host(current_url);
        let current_site_trackers = self
            .site_trackers
            .get(&current_host)
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();

        PrivacySummary {
            total_blocked: self.total_blocked,
            sites_visited: denom,
            sites_with_trackers_pct: pct,
            most_contacted_tracker,
            most_contacted_sites,
            top_websites,
            top_trackers,
            current_site_trackers,
        }
    }

    pub fn clear(&mut self) {
        self.sites_visited = 0;
        self.total_blocked = 0;
        self.site_trackers.clear();
    }
}

/// Computes the next zoom level clamped between 50% and 200%.
pub fn clamp_zoom(factor: f64) -> f64 {
    factor.clamp(0.5, 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_empty_and_internal() {
        assert_eq!(normalize_input(""), HOME_URL);
        assert_eq!(normalize_input("about:home"), HOME_URL);
        assert_eq!(normalize_input("ferrum://bookmarks"), BOOKMARKS_URL);
        assert_eq!(normalize_input("chrome://history"), HISTORY_URL);
        assert_eq!(normalize_input("chrome://settings"), SETTINGS_URL);
        assert_eq!(normalize_input("ferrum://downloads"), DOWNLOADS_URL);
    }

    #[test]
    fn normalize_urls_and_search_engines() {
        assert_eq!(normalize_input("github.com"), "https://github.com");
        assert_eq!(
            normalize_input("localhost:8080/test"),
            "http://localhost:8080/test"
        );
        assert_eq!(
            normalize_input_with_engine("rust browser", SearchEngine::Google),
            "https://www.google.com/search?q=rust+browser"
        );
        assert_eq!(
            normalize_input_with_engine("c++ vs rust", SearchEngine::DuckDuckGo),
            "https://duckduckgo.com/?q=c%2B%2B+vs+rust"
        );
    }

    #[test]
    fn history_back_forward_flow() {
        let mut history = History::new(HOME_URL);
        history.push("https://a.example");
        history.push("https://b.example");
        assert_eq!(history.go_back(), Some("https://a.example"));
        assert_eq!(history.go_forward(), Some("https://b.example"));
        history.go_back();
        history.push("https://c.example");
        assert!(!history.can_go_forward());
        assert_eq!(history.current(), "https://c.example");
    }

    #[test]
    fn bookmark_crud_and_folders() {
        let mut store = BookmarkStore::default();
        assert!(store.add_folder("News"));
        assert!(!store.add_folder("News"));
        let id = store.add("Example", "example.com", "News").unwrap();
        assert!(store.is_bookmarked("https://example.com/"));
        assert!(store.update(id, "Updated", "https://example.org", "Work"));
        assert!(store.is_bookmarked("https://example.org"));
        assert!(store.move_item(id, -1));
        assert!(store.delete(id));
        assert!(!store.is_bookmarked("https://example.org"));
        assert!(store.delete_folder("News"));
        assert!(!store.delete_folder("Bookmarks Bar"));
    }

    #[test]
    fn bookmark_import_export() {
        let store = BookmarkStore::default();
        let exported = store.export_json();
        let mut empty = BookmarkStore {
            folders: default_folders(),
            items: Vec::new(),
            next_id: 1,
        };
        let count = empty.import_json(&exported).unwrap();
        assert_eq!(count, store.list().len());
    }

    #[test]
    fn history_log_records_and_dedups() {
        let mut log = HistoryLog::default();
        log.record("Example", "https://example.com");
        log.record("Example 2", "https://example.com");
        assert_eq!(log.entries.len(), 1);
        assert_eq!(log.entries[0].title, "Example 2");
        log.record("Home", HOME_URL);
        assert_eq!(log.entries.len(), 1);
        log.clear();
        assert!(log.entries.is_empty());
    }

    #[test]
    fn security_and_zoom() {
        assert!(is_secure_url("https://example.com"));
        assert!(!is_secure_url("http://example.com"));
        assert_eq!(icon_label_for_url("https://www.github.com"), "G");
        assert_eq!(clamp_zoom(0.1), 0.5);
        assert_eq!(clamp_zoom(4.0), 2.0);
    }

    #[test]
    fn bookmark_update_rejects_internal_and_moves_in_folder() {
        let mut store = BookmarkStore::default();
        let a = store.add("Alpha", "https://alpha.example", "Work").unwrap();
        let b = store.add("Beta", "https://beta.example", "Reading List").unwrap();
        let c = store.add("Gamma", "https://gamma.example", "Work").unwrap();
        assert!(!store.update(a, "Home", HOME_URL, "Work"));
        assert!(store.move_item_in_folder(c, -1, Some("Work")));
        let work_ids: Vec<u64> = store
            .list()
            .iter()
            .filter(|bm| bm.folder == "Work")
            .map(|bm| bm.id)
            .collect();
        let pos_c = work_ids.iter().position(|&id| id == c).unwrap();
        let pos_a = work_ids.iter().position(|&id| id == a).unwrap();
        assert!(pos_c < pos_a);
        assert!(store.list().iter().any(|bm| bm.id == b));
    }

    #[test]
    fn shortcut_preserves_internal_urls() {
        let mut shortcuts = ShortcutStore::default();
        shortcuts.add("Bookmarks", "chrome://bookmarks");
        let last = shortcuts.items.last().unwrap();
        assert_eq!(last.url, BOOKMARKS_URL);
    }

    #[test]
    fn palette_parsing_and_derivation() {
        let abgr = "    AccentColor    REG_DWORD    0xffd65658\n";
        assert_eq!(parse_reg_dword_abgr(abgr).as_deref(), Some("#5856d6"));
        let argb = "    ColorizationColor    REG_DWORD    0xc4007aff\n";
        assert_eq!(parse_reg_dword_argb(argb).as_deref(), Some("#007aff"));

        let pal = derive_palette("#007aff", "custom");
        assert_eq!(pal.accent, "#007aff");
        assert!(pal.accent_secondary.starts_with('#'));
        assert_eq!(pal.source, "custom");

        let mut settings = BrowserSettings::default();
        assert_eq!(settings.theme, ThemeMode::Light);
        assert!(!settings.adaptive_theme);
        assert!(!settings.onboarding_completed);
        assert!(settings.block_trackers);
        settings.adaptive_theme = false;
        settings.accent_color = "#ff2d55".to_string();
        assert_eq!(settings.effective_palette(&SystemPalette::default()).accent, "#ff2d55");
    }

    #[test]
    fn privacy_helpers_and_report() {
        let (clean, removed) = strip_url_tracking_params(
            "https://example.com/article?utm_source=x&id=42&fbclid=abc&gclid=xyz#top",
        );
        assert_eq!(clean, "https://example.com/article?id=42#top");
        assert_eq!(removed, 3);

        assert_eq!(
            upgrade_http_to_https("http://example.com/page"),
            "https://example.com/page"
        );
        assert_eq!(
            upgrade_http_to_https("http://localhost:8080/api"),
            "http://localhost:8080/api"
        );

        let mut privacy = PrivacyStore::default();
        privacy.record_visit("https://news.example/");
        privacy.record_tracker("https://news.example/", "https://doubleclick.net/ad.js");
        privacy.record_tracker("https://news.example/", "https://www.google-analytics.com/g");
        privacy.record_tracker("https://news.example/", "<img src=x onerror=alert(1)>");
        let summary = privacy.summary("https://news.example/");
        assert_eq!(summary.total_blocked, 2);
        assert_eq!(summary.sites_with_trackers_pct, 100);
        assert_eq!(summary.current_site_trackers.len(), 2);
    }
}
