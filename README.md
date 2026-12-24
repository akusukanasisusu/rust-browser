# Ferrum Browser

A lightweight desktop web browser built with **Rust**, [`tao`](https://crates.io/crates/tao) (windowing), and [`wry`](https://crates.io/crates/wry) (cross-platform OS WebView bindings).

## Download (Windows)

Grab the latest pre-built Windows executable directly from GitHub Releases:

- **[Download `ferrum-browser-windows-x86_64.exe`](https://github.com/akusukanasisusu/rust-browser/releases/latest)**

Requires Windows 10/11 (Microsoft Edge WebView2 Runtime is built in).

## Features

- **Real Web Rendering**: Uses the native OS WebView (WebView2 on Windows, WebKit on macOS, WebKitGTK on Linux) to render modern HTML, CSS, and JavaScript.
- **Dual-WebView Chrome**: Clean dark-themed navigation bar (Back, Forward, Reload, Home, Omnibox, Bookmark star, Bookmarks bar, and loading indicator) communicating with Rust via IPC.
- **Smart Omnibox**: Automatically detects URLs, `localhost` addresses, domain names, and plain search queries (DuckDuckGo).
- **History & Bookmarks**: In-memory Back/Forward history stack and toggleable bookmark bar with unit-tested core logic in `src/browser.rs`.
- **Built-in Start Page**: Custom `about:home` page with search box and quick-access links.
- **Keyboard Shortcut**: Press `Ctrl+L` / `Cmd+L` inside the toolbar to focus the address bar.

## Project Structure

```text
├── .github/workflows/ci.yml   # Windows & Linux CI (test + release build)
├── Cargo.toml                 # Dependencies (tao, wry, serde, serde_json)
└── src/
    ├── browser.rs             # URL normalization, history, bookmarks, unit tests
    ├── main.rs                # tao event loop + dual wry child WebViews
    └── ui.rs                  # Toolbar chrome & about:home HTML/CSS/JS
```

## Getting Started

### Prerequisites

Install Rust using [rustup](https://rustup.rs/):

- **Windows**: Download and run `rustup-init.exe` from https://rustup.rs/ (Microsoft Edge WebView2 Runtime is built into Windows 10/11).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y libgtk-3-dev libwebkit2gtk-4.1-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev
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
