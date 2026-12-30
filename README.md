# Ferrum Browser

A lightweight desktop web browser built with **Rust**, [`tao`](https://crates.io/crates/tao) (windowing), and [`wry`](https://crates.io/crates/wry) (cross-platform OS WebView bindings).

## Download (Windows)

Grab the latest pre-built Windows executable directly from GitHub Releases:

- **[Download `ferrum-browser-windows-x86_64.exe`](https://github.com/akusukanasisusu/rust-browser/releases/latest)**

Requires Windows 10/11 (Microsoft Edge WebView2 Runtime is built in).

## Features

- **Real Web Rendering**: Uses the native OS WebView (WebView2 on Windows, WebKit on macOS, WebKitGTK on Linux) to render modern HTML, CSS, and JavaScript.
- **Multi-Tab Browsing**: Unlimited tabs sharing a single `WebContext`, with duplicate, reopen closed tab, close other tabs, and tab cycling.
- **Liquid Glass Chrome**: Safari-inspired navigation bar (Back, Forward, Reload/Stop, Home, Omnibox, Bookmark star, toggleable Bookmarks bar, Quick-Tools menu, and loading indicator) with Light, Dark, and System themes communicating with Rust via IPC.
- **Smart Omnibox**: Automatically detects URLs, `localhost` addresses, domain names, internal pages, and search queries with selectable search engines (DuckDuckGo, Google, Bing, Brave, Startpage, Ecosia).
- **Built-in Internal Pages**:
  - `about:home` — Start page with search box and customizable quick-access shortcuts (`ferrum://newtab`, `chrome://newtab`, `about:newtab` aliases)
  - `ferrum://bookmarks` — Bookmark manager with folders, editing, reordering, and import/export (`chrome://bookmarks` alias)
  - `ferrum://history` — Persistent browsing history log with search and clear (`chrome://history` alias)
  - `ferrum://downloads` — Downloads tracker (`chrome://downloads` alias)
  - `ferrum://settings` — Theme, search engine, home page, bookmarks bar, and default zoom settings (`chrome://settings` alias)
- **Persistence**: Bookmarks, shortcuts, history, downloads, and settings are saved as JSON in the browser data directory.
- **Developer & Utility Controls**: Zoom in/out/reset, DevTools access, toast notifications, and Windows subsystem hiding of the console window in release builds.

## Project Structure

```text
├── .github/workflows/ci.yml   # Windows & Linux CI (test, release build, Windows .exe release)
├── Cargo.toml                 # Dependencies (tao 0.38, wry 0.58, serde, serde_json)
└── src/
    ├── browser.rs             # Core state, URL normalization, search engines, stores, persistence & unit tests
    ├── main.rs                # tao event loop, multi-tab wry WebViews, IPC handlers & layout
    ├── pages.rs               # Built-in about:home & ferrum:// internal pages (HTML/CSS/JS)
    └── ui.rs                  # Liquid Glass toolbar chrome (HTML/CSS/JS)
```

## Getting Started

### Prerequisites

Install Rust using [rustup](https://rustup.rs/):

- **Windows**: Download and run `rustup-init.exe` from https://rustup.rs/ (Microsoft Edge WebView2 Runtime is built into Windows 10/11).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y --no-install-recommends \
    libgtk-3-dev \
    libwebkit2gtk-4.1-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev \
    libsoup-3.0-dev \
    libjavascriptcoregtk-4.1-dev
  ```

### Run & Test

```bash
# Run unit tests
cargo test

# Run in debug mode
cargo run

# Build optimized release binary
cargo build --release
```

## License

MIT — see [LICENSE](LICENSE).
