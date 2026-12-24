use serde::{Deserialize, Serialize};

pub const HOME_URL: &str = "about:home";

/// Normalizes user input from the omnibox into a navigable URL or `about:home`.
///
/// Examples:
/// - `""` -> `"about:home"`
/// - `"about:home"` -> `"about:home"`
/// - `"https://rust-lang.org"` -> `"https://rust-lang.org"`
/// - `"github.com"` -> `"https://github.com"`
/// - `"localhost:3000"` -> `"http://localhost:3000"`
/// - `"rust programming language"` -> `"https://duckduckgo.com/?q=rust+programming+language"`
pub fn normalize_input(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case(HOME_URL) {
        return HOME_URL.to_string();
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

    // Treat single-token strings containing a dot as hostnames/URLs.
    if !trimmed.contains(char::is_whitespace) && trimmed.contains('.') {
        return format!("https://{trimmed}");
    }

    // Otherwise, treat the input as a web search query.
    let encoded = percent_encode_query(trimmed);
    format!("https://duckduckgo.com/?q={encoded}")
}

/// Returns true if the URL uses HTTPS.
pub fn is_secure_url(url: &str) -> bool {
    url.starts_with("https://")
}

/// Returns a short display label (first letter) for a tab or bookmark icon badge.
pub fn icon_label_for_url(url: &str) -> String {
    if url == HOME_URL || url.trim().is_empty() {
        return "F".to_string();
    }
    let without_scheme = url
        .trim()
        .strip_prefix("https://")
        .or_else(|| url.trim().strip_prefix("http://"))
        .unwrap_or(url.trim());
    let host = without_scheme
        .split('/')
        .next()
        .unwrap_or(without_scheme)
        .strip_prefix("www.")
        .unwrap_or(without_scheme.split('/').next().unwrap_or(without_scheme));
    host.chars()
        .next()
        .map(|c| c.to_ascii_uppercase().to_string())
        .unwrap_or_else(|| "W".to_string())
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

/// Manages browser navigation history (back/forward stacks and current URL).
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

    /// Records a user-initiated navigation to `url`, clearing the forward stack.
    pub fn push(&mut self, url: impl Into<String>) {
        let next = url.into();
        if next == self.current {
            return;
        }
        let prev = std::mem::replace(&mut self.current, next);
        self.back.push(prev);
        self.forward.clear();
    }

    /// Replaces the current URL (e.g. after a redirect) without adding a duplicate entry.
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
    pub title: String,
    pub url: String,
}

/// In-memory bookmark store initialized with common everyday defaults.
#[derive(Debug, Clone)]
pub struct BookmarkStore {
    items: Vec<Bookmark>,
}

impl Default for BookmarkStore {
    fn default() -> Self {
        Self {
            items: vec![
                Bookmark {
                    title: "Google".to_string(),
                    url: "https://www.google.com/".to_string(),
                },
                Bookmark {
                    title: "YouTube".to_string(),
                    url: "https://www.youtube.com/".to_string(),
                },
                Bookmark {
                    title: "GitHub".to_string(),
                    url: "https://github.com/".to_string(),
                },
                Bookmark {
                    title: "Wikipedia".to_string(),
                    url: "https://en.wikipedia.org/".to_string(),
                },
                Bookmark {
                    title: "DuckDuckGo".to_string(),
                    url: "https://duckduckgo.com/".to_string(),
                },
            ],
        }
    }
}

impl BookmarkStore {
    pub fn list(&self) -> &[Bookmark] {
        &self.items
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        let target = canonical_url(url);
        self.items.iter().any(|b| canonical_url(&b.url) == target)
    }

    /// Toggles a bookmark for `url`. Returns `true` if the URL is now bookmarked.
    pub fn toggle(&mut self, title: &str, url: &str) -> bool {
        if url == HOME_URL || url.trim().is_empty() {
            return false;
        }
        let target = canonical_url(url);
        if let Some(pos) = self.items.iter().position(|b| canonical_url(&b.url) == target) {
            self.items.remove(pos);
            false
        } else {
            let clean_title = if title.trim().is_empty() {
                url.to_string()
            } else {
                title.trim().to_string()
            };
            self.items.push(Bookmark {
                title: clean_title,
                url: url.to_string(),
            });
            true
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
    pub loading: bool,
    pub active: bool,
}

/// Snapshot sent from Rust to the toolbar UI whenever browser state changes.
#[derive(Debug, Clone, Serialize)]
pub struct ToolbarState {
    pub active_tab_id: u64,
    pub url: String,
    pub display_url: String,
    pub is_secure: bool,
    pub is_home: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub is_bookmarked: bool,
    pub loading: bool,
    pub show_bookmarks_bar: bool,
    pub menu_open: bool,
    pub zoom_percent: u32,
    pub tabs: Vec<TabInfo>,
    pub bookmarks: Vec<Bookmark>,
}

/// Computes the next zoom level clamped between 50% and 200%.
pub fn clamp_zoom(factor: f64) -> f64 {
    factor.clamp(0.5, 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_empty_and_home() {
        assert_eq!(normalize_input(""), HOME_URL);
        assert_eq!(normalize_input("   "), HOME_URL);
        assert_eq!(normalize_input("about:home"), HOME_URL);
        assert_eq!(normalize_input("ABOUT:HOME"), HOME_URL);
    }

    #[test]
    fn normalize_urls_and_hosts() {
        assert_eq!(
            normalize_input("https://www.rust-lang.org"),
            "https://www.rust-lang.org"
        );
        assert_eq!(normalize_input("http://example.com"), "http://example.com");
        assert_eq!(normalize_input("github.com"), "https://github.com");
        assert_eq!(
            normalize_input("localhost:8080/test"),
            "http://localhost:8080/test"
        );
        assert_eq!(normalize_input("127.0.0.1:3000"), "http://127.0.0.1:3000");
    }

    #[test]
    fn normalize_search_query() {
        assert_eq!(
            normalize_input("rust programming language"),
            "https://duckduckgo.com/?q=rust+programming+language"
        );
        assert_eq!(
            normalize_input("c++ vs rust"),
            "https://duckduckgo.com/?q=c%2B%2B+vs+rust"
        );
    }

    #[test]
    fn history_back_forward_flow() {
        let mut history = History::new(HOME_URL);
        assert!(!history.can_go_back());
        assert!(!history.can_go_forward());

        history.push("https://a.example");
        history.push("https://b.example");
        assert_eq!(history.current(), "https://b.example");
        assert!(history.can_go_back());

        assert_eq!(history.go_back(), Some("https://a.example"));
        assert!(history.can_go_forward());

        assert_eq!(history.go_forward(), Some("https://b.example"));
        assert!(!history.can_go_forward());

        // Pushing after going back clears forward stack.
        history.go_back();
        history.push("https://c.example");
        assert!(!history.can_go_forward());
        assert_eq!(history.current(), "https://c.example");
    }

    #[test]
    fn bookmark_toggle() {
        let mut store = BookmarkStore::default();
        assert!(store.is_bookmarked("https://www.google.com"));
        assert!(store.is_bookmarked("https://www.google.com/"));

        assert!(store.toggle("Example", "https://example.com"));
        assert!(store.is_bookmarked("https://example.com/"));

        assert!(!store.toggle("Example", "https://example.com/"));
        assert!(!store.is_bookmarked("https://example.com"));

        // Home page should not be bookmarked.
        assert!(!store.toggle("Home", HOME_URL));
    }

    #[test]
    fn security_and_icon_labels() {
        assert!(is_secure_url("https://example.com"));
        assert!(!is_secure_url("http://example.com"));
        assert!(!is_secure_url(HOME_URL));

        assert_eq!(icon_label_for_url(HOME_URL), "F");
        assert_eq!(icon_label_for_url("https://www.github.com/rust-lang"), "G");
        assert_eq!(icon_label_for_url("http://example.com"), "E");
    }

    #[test]
    fn zoom_clamping() {
        assert_eq!(clamp_zoom(0.2), 0.5);
        assert_eq!(clamp_zoom(1.0), 1.0);
        assert_eq!(clamp_zoom(3.5), 2.0);
    }
}
