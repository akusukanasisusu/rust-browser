<div align="center">

<img src="assets/app-icon.png" alt="Ferrum Browser logo" width="120" />

# Ferrum Browser

---

A lightweight desktop web browser built with Rust, `tao`, and `wry`.<br />
Frameless Liquid Glass UI on Windows, Linux, and macOS.<br />
No Electron. No bundled engine. Native OS WebView.

[Download (.exe)](https://github.com/akusukanasisusu/rust-browser/releases/latest) · [Features](#features) · [Internal Pages](#internal-pages) · [Build from Source](#build-from-source) · [Logo Concepts](assets/logos/README.md)

</div>

Ferrum Browser renders modern websites directly through your OS WebView (WebView2 on Windows, WebKit on macOS, WebKitGTK on Linux) using a frameless window with custom Liquid Glass controls and IPC-backed `ferrum://` internal pages. It keeps browsing history, bookmarks, shortcuts, downloads, and theme settings as plain JSON inside your local app data directory: see [Internal Pages](#internal-pages).

> **Work in progress.** Expect rough edges and evolving features. Windows 10/11 includes the WebView2 Runtime out of the box; Linux builds use WebKitGTK 4.1.

## Features

- **Frameless Liquid Glass Chrome** — Native OS title bar replaced with custom window controls (`—`, `□`, `×`), window drag region, and double-click maximize.
- **Adaptive Appearance** — Windows wallpaper/accent color adaptation, Light/Dark/System themes, customizable glass blur & frost opacity, SF Pro / Inter / System font switcher, toolbar density, and default zoom (`50%–200%`).
- **Multi-Tab Browsing** — Unlimited tabs sharing a single `WebContext`, with duplicate, reopen closed tab, close other tabs, and tab cycling.
- **Smart Omnibox** — Detects URLs, `localhost`, domains, internal pages, and search queries across 6 engines (DuckDuckGo, Google, Bing, Brave, Startpage, Ecosia).
- **Persistent Data** — Bookmarks (with folders & import/export), Reading List, shortcuts, history log, downloads tracker, privacy telemetry, and settings saved as JSON.
- **Privacy Suite** — Built-in cross-site tracker blocking, URL tracking parameter stripping (`utm_*`, `fbclid`, `gclid`, etc.), optional HTTPS-Only mode, Do Not Track / Global Privacy Control signals, and a live Privacy Report.
- **Built-in Tools** — First-run welcome setup, zoom controls, DevTools access, toast notifications, and clean slim scrollbars.

## Internal Pages

| Page | Aliases | Purpose |
|---|---|---|
| `about:home` | `ferrum://newtab`, `chrome://newtab`, `about:newtab` | Start page with search box, favorites, Reading List, Privacy Report card, and first-run welcome |
| `ferrum://bookmarks` | `chrome://bookmarks` | Bookmark manager with folders, reordering, and import/export |
| `ferrum://history` | `chrome://history` | Searchable persistent browsing history |
| `ferrum://downloads` | `chrome://downloads` | Downloads tracker |
| `ferrum://privacy` | `chrome://privacy` | Privacy Report showing prevented trackers and websites |
| `ferrum://settings` | `chrome://settings` | Theme, wallpaper sync, Liquid Glass sliders, privacy toggles, font, search engine, and zoom |

## Project Structure

```text
├── .github/workflows/ci.yml   # Windows & Linux CI (test, release build, Windows .exe release)
├── assets/
│   ├── app-icon.ico           # Multi-resolution Windows executable icon (16/32/48/256)
│   ├── app-icon.png           # 256×256 transparent squircle icon
│   ├── app-icon.rgba          # 64×64 raw RGBA embedded for runtime window/taskbar icon
│   └── logos/                 # All 4 generated logo concepts + gallery
├── build.rs                   # Embeds app-icon.ico into the Windows executable via winres
├── Cargo.toml                 # Dependencies (tao 0.38, wry 0.58, serde, serde_json, winres)
└── src/
    ├── browser.rs             # Core state, URL normalization, themes, stores & unit tests
    ├── main.rs                # tao event loop, frameless window, multi-tab WebViews & IPC
    ├── pages.rs               # Built-in about:home & ferrum:// internal pages
    └── ui.rs                  # Liquid Glass toolbar chrome & window controls
```

## Build from Source

### Prerequisites

Install Rust using [rustup](https://rustup.rs/):

- **Windows**: Windows 10/11 (WebView2 Runtime is built in).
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
