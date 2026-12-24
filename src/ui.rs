/// Logical height of the tab strip row.
pub const TAB_BAR_HEIGHT: f64 = 38.0;
/// Logical height of the main navigation / omnibox row.
pub const NAV_BAR_HEIGHT: f64 = 44.0;
/// Logical height of the optional bookmarks bar row.
pub const BOOKMARKS_BAR_HEIGHT: f64 = 30.0;
/// Logical height of the collapsible quick-tools menu strip.
pub const MENU_BAR_HEIGHT: f64 = 38.0;

/// Computes the exact logical height of the toolbar WebView.
pub fn toolbar_height(show_bookmarks_bar: bool, menu_open: bool) -> f64 {
    let mut h = TAB_BAR_HEIGHT + NAV_BAR_HEIGHT;
    if show_bookmarks_bar {
        h += BOOKMARKS_BAR_HEIGHT;
    }
    if menu_open {
        h += MENU_BAR_HEIGHT;
    }
    h
}

/// HTML/CSS/JS for the browser chrome (Chrome/Firefox-style tabs, pill omnibox, bookmarks bar).
pub const TOOLBAR_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Ferrum Toolbar</title>
<style>
  :root {
    --tab-strip-bg: #dee1e6;
    --tab-hover: rgba(255, 255, 255, 0.55);
    --tab-sep: rgba(60, 64, 67, 0.28);
    --chrome-bg: #ffffff;
    --omnibox-bg: #f1f3f4;
    --omnibox-hover: #e8eaed;
    --omnibox-focus-bg: #ffffff;
    --border: #dadce0;
    --text: #202124;
    --muted: #5f6368;
    --hover: rgba(60, 64, 67, 0.08);
    --active: rgba(60, 64, 67, 0.14);
    --accent: #1a73e8;
    --accent-soft: rgba(26, 115, 232, 0.18);
    --secure: #188038;
    --star: #1a73e8;
    --menu-bg: #f8f9fa;
    --chip-icon-bg: #e8eaed;
  }

  @media (prefers-color-scheme: dark) {
    :root {
      --tab-strip-bg: #202124;
      --tab-hover: rgba(255, 255, 255, 0.07);
      --tab-sep: rgba(255, 255, 255, 0.16);
      --chrome-bg: #35363a;
      --omnibox-bg: #202124;
      --omnibox-hover: #292a2d;
      --omnibox-focus-bg: #202124;
      --border: #3c4043;
      --text: #e8eaed;
      --muted: #9aa0a6;
      --hover: rgba(232, 234, 237, 0.08);
      --active: rgba(232, 234, 237, 0.14);
      --accent: #8ab4f8;
      --accent-soft: rgba(138, 180, 248, 0.22);
      --secure: #81c995;
      --star: #8ab4f8;
      --menu-bg: #292a2d;
      --chip-icon-bg: #45474c;
    }
  }

  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: var(--chrome-bg);
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
    user-select: none;
    -webkit-user-select: none;
  }

  .chrome {
    display: flex;
    flex-direction: column;
    width: 100%;
    height: 100%;
    position: relative;
    border-bottom: 1px solid var(--border);
  }

  /* Tab Strip */
  .tab-strip {
    height: 38px;
    background: var(--tab-strip-bg);
    display: flex;
    align-items: flex-end;
    padding: 6px 8px 0;
    gap: 2px;
    overflow: hidden;
  }

  .tabs-list {
    display: flex;
    align-items: flex-end;
    flex: 1;
    min-width: 0;
    height: 32px;
    gap: 1px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tabs-list::-webkit-scrollbar { display: none; }

  .tab {
    position: relative;
    display: flex;
    align-items: center;
    gap: 7px;
    height: 32px;
    min-width: 96px;
    max-width: 220px;
    flex: 1 1 180px;
    padding: 0 8px 0 10px;
    border-radius: 9px 9px 0 0;
    color: var(--muted);
    font-size: 12px;
    cursor: pointer;
    transition: background 0.12s, color 0.12s;
  }

  .tab:not(.active):hover {
    background: var(--tab-hover);
    color: var(--text);
  }

  .tab.active {
    background: var(--chrome-bg);
    color: var(--text);
    font-weight: 500;
    z-index: 2;
  }

  .tab:not(.active)::after {
    content: "";
    position: absolute;
    right: 0;
    top: 8px;
    bottom: 8px;
    width: 1px;
    background: var(--tab-sep);
  }

  .tab:hover::after,
  .tab.active::after,
  .tab.before-active::after {
    opacity: 0;
  }

  .tab-icon {
    width: 16px;
    height: 16px;
    border-radius: 4px;
    background: var(--chip-icon-bg);
    color: var(--text);
    font-size: 10px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .tab-icon.home {
    background: var(--accent-soft);
    color: var(--accent);
  }

  .tab-spinner {
    width: 14px;
    height: 14px;
    border: 2px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.75s linear infinite;
    flex-shrink: 0;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .tab-title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    line-height: 1.2;
  }

  .tab-close {
    width: 18px;
    height: 18px;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    padding: 0;
    transition: background 0.12s, color 0.12s;
  }
  .tab-close:hover {
    background: var(--active);
    color: var(--text);
  }

  .new-tab-btn {
    width: 28px;
    height: 28px;
    margin: 0 2px 2px 4px;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    transition: background 0.12s, color 0.12s;
  }
  .new-tab-btn:hover {
    background: var(--hover);
    color: var(--text);
  }

  /* Navigation Row */
  .nav-row {
    height: 44px;
    background: var(--chrome-bg);
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 0 8px;
  }

  .icon-btn {
    width: 30px;
    height: 30px;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--text);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    transition: background 0.12s, opacity 0.12s, color 0.12s;
  }
  .icon-btn:hover:not(:disabled) { background: var(--hover); }
  .icon-btn:active:not(:disabled) { background: var(--active); }
  .icon-btn:disabled { opacity: 0.35; cursor: default; }
  .icon-btn.toggled {
    background: var(--accent-soft);
    color: var(--accent);
  }

  .omnibox {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    margin: 0 4px;
    padding: 0 6px 0 12px;
    background: var(--omnibox-bg);
    border: 1px solid transparent;
    border-radius: 999px;
    transition: background 0.12s, border-color 0.12s, box-shadow 0.12s;
    min-width: 0;
  }
  .omnibox:hover:not(:focus-within) {
    background: var(--omnibox-hover);
  }
  .omnibox:focus-within {
    background: var(--omnibox-focus-bg);
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-soft);
  }

  .site-badge {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--muted);
    flex-shrink: 0;
  }
  .site-badge.secure {
    color: var(--secure);
  }

  .omnibox input {
    flex: 1;
    min-width: 0;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text);
    font-size: 13.5px;
    line-height: 1;
  }
  .omnibox input::placeholder { color: var(--muted); }

  .star-btn {
    width: 24px;
    height: 24px;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    transition: background 0.12s, color 0.12s;
  }
  .star-btn:hover:not(:disabled) {
    background: var(--hover);
    color: var(--text);
  }
  .star-btn.bookmarked {
    color: var(--star);
  }
  .star-btn:disabled {
    opacity: 0.3;
    cursor: default;
  }

  /* Quick Tools Menu Strip (expands cleanly below nav row) */
  .menu-strip {
    display: none;
    height: 38px;
    background: var(--menu-bg);
    border-top: 1px solid var(--border);
    align-items: center;
    gap: 6px;
    padding: 0 12px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .menu-strip.open { display: flex; }
  .menu-strip::-webkit-scrollbar { display: none; }

  .menu-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--chrome-bg);
    color: var(--text);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
    transition: background 0.12s, border-color 0.12s;
  }
  .menu-btn:hover { background: var(--hover); }
  .menu-btn.active {
    border-color: var(--accent);
    color: var(--accent);
  }

  .menu-sep {
    width: 1px;
    height: 18px;
    background: var(--border);
    margin: 0 2px;
    flex-shrink: 0;
  }

  .zoom-group {
    display: inline-flex;
    align-items: center;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--chrome-bg);
    overflow: hidden;
    height: 26px;
  }
  .zoom-group button {
    border: none;
    background: transparent;
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    height: 100%;
    padding: 0 9px;
    cursor: pointer;
    transition: background 0.12s;
  }
  .zoom-group button:hover { background: var(--hover); }
  .zoom-group .zoom-val {
    font-size: 11.5px;
    font-weight: 500;
    color: var(--muted);
    min-width: 44px;
    text-align: center;
    border-left: 1px solid var(--border);
    border-right: 1px solid var(--border);
    line-height: 24px;
    cursor: pointer;
  }

  .shortcut-hint {
    margin-left: auto;
    font-size: 11px;
    color: var(--muted);
    white-space: nowrap;
  }

  /* Bookmarks Bar */
  .bookmarks-bar {
    display: none;
    height: 30px;
    background: var(--chrome-bg);
    align-items: center;
    gap: 2px;
    padding: 0 8px 2px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .bookmarks-bar.open { display: flex; }
  .bookmarks-bar::-webkit-scrollbar { display: none; }

  .bm-chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 8px;
    border: none;
    border-radius: 999px;
    background: transparent;
    color: var(--text);
    font-size: 12px;
    cursor: pointer;
    white-space: nowrap;
    max-width: 170px;
    transition: background 0.12s;
  }
  .bm-chip:hover { background: var(--hover); }
  .bm-chip-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .bm-dot {
    width: 14px;
    height: 14px;
    border-radius: 3px;
    font-size: 9px;
    font-weight: 700;
    color: #fff;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  /* Progress Line */
  .progress {
    position: absolute;
    left: 0;
    bottom: 0;
    height: 2px;
    width: 0%;
    background: var(--accent);
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.2s;
  }
  .progress.active {
    opacity: 1;
    animation: loadbar 1.2s ease-in-out infinite;
  }
  @keyframes loadbar {
    0% { width: 12%; margin-left: 0; }
    50% { width: 42%; margin-left: 34%; }
    100% { width: 12%; margin-left: 88%; }
  }
</style>
</head>
<body>
  <div class="chrome">
    <div class="tab-strip">
      <div class="tabs-list" id="tabs-list"></div>
      <button type="button" class="new-tab-btn" id="btn-new-tab" title="New tab (Ctrl+T)">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>
      </button>
    </div>

    <form class="nav-row" id="nav-form">
      <button type="button" class="icon-btn" id="btn-back" title="Back (Alt+Left)" disabled>
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 12H5M12 19l-7-7 7-7"/></svg>
      </button>
      <button type="button" class="icon-btn" id="btn-forward" title="Forward (Alt+Right)" disabled>
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14M12 5l7 7-7 7"/></svg>
      </button>
      <button type="button" class="icon-btn" id="btn-reload" title="Reload (Ctrl+R)">
        <svg id="reload-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><polyline points="21 3 21 9 15 9"/></svg>
      </button>
      <button type="button" class="icon-btn" id="btn-home" title="Home">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 10.5 12 3l9 7.5"/><path d="M5 9.5V20a1 1 0 0 0 1 1h4v-6h4v6h4a1 1 0 0 0 1-1V9.5"/></svg>
      </button>

      <div class="omnibox">
        <span class="site-badge" id="site-badge" title="Search or address"></span>
        <input id="url-input" type="text" placeholder="Search DuckDuckGo or type a URL" autocomplete="off" spellcheck="false" />
        <button type="button" class="star-btn" id="btn-bookmark" title="Bookmark this page">
          <svg id="star-icon" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
        </button>
      </div>

      <button type="button" class="icon-btn" id="btn-bm-toggle" title="Toggle bookmarks bar (Ctrl+B)">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 6h16M4 12h10M4 18h16"/><path d="m17 10 2 2 2-2"/></svg>
      </button>
      <button type="button" class="icon-btn" id="btn-menu" title="Customize and control Ferrum">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor"><circle cx="12" cy="5" r="1.8"/><circle cx="12" cy="12" r="1.8"/><circle cx="12" cy="19" r="1.8"/></svg>
      </button>
    </form>

    <div class="menu-strip" id="menu-strip">
      <button type="button" class="menu-btn" id="menu-new-tab">New Tab</button>
      <button type="button" class="menu-btn" id="menu-bm-bar">Bookmarks Bar</button>
      <div class="menu-sep"></div>
      <div class="zoom-group" title="Zoom">
        <button type="button" id="btn-zoom-out">&minus;</button>
        <span class="zoom-val" id="zoom-val" title="Reset zoom (Ctrl+0)">100%</span>
        <button type="button" id="btn-zoom-in">+</button>
      </div>
      <div class="menu-sep"></div>
      <button type="button" class="menu-btn" id="btn-devtools">DevTools (F12)</button>
      <span class="shortcut-hint">Ctrl+T New &middot; Ctrl+W Close &middot; Ctrl+L Address</span>
    </div>

    <div class="bookmarks-bar open" id="bookmarks-bar"></div>
    <div class="progress" id="progress"></div>
  </div>

<script>
  const send = (payload) => window.ipc.postMessage(JSON.stringify(payload));
  const form = document.getElementById("nav-form");
  const input = document.getElementById("url-input");
  const tabsList = document.getElementById("tabs-list");
  const btnNewTab = document.getElementById("btn-new-tab");
  const btnBack = document.getElementById("btn-back");
  const btnForward = document.getElementById("btn-forward");
  const btnReload = document.getElementById("btn-reload");
  const reloadIcon = document.getElementById("reload-icon");
  const btnHome = document.getElementById("btn-home");
  const siteBadge = document.getElementById("site-badge");
  const btnBookmark = document.getElementById("btn-bookmark");
  const starIcon = document.getElementById("star-icon");
  const btnBmToggle = document.getElementById("btn-bm-toggle");
  const btnMenu = document.getElementById("btn-menu");
  const menuStrip = document.getElementById("menu-strip");
  const menuNewTab = document.getElementById("menu-new-tab");
  const menuBmBar = document.getElementById("menu-bm-bar");
  const btnZoomOut = document.getElementById("btn-zoom-out");
  const btnZoomIn = document.getElementById("btn-zoom-in");
  const zoomVal = document.getElementById("zoom-val");
  const btnDevtools = document.getElementById("btn-devtools");
  const bookmarksBar = document.getElementById("bookmarks-bar");
  const progress = document.getElementById("progress");

  let isLoading = false;

  const CHIP_COLORS = [
    "#1a73e8", "#e37400", "#1e8e3e", "#d93025",
    "#9334e6", "#00897b", "#5f6368", "#e52592"
  ];
  function colorForLabel(text) {
    let h = 0;
    for (let i = 0; i < text.length; i++) h = (h * 31 + text.charCodeAt(i)) | 0;
    return CHIP_COLORS[Math.abs(h) % CHIP_COLORS.length];
  }

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    send({ type: "navigate", url: input.value });
    input.blur();
  });

  btnNewTab.addEventListener("click", () => send({ type: "new_tab" }));
  btnBack.addEventListener("click", () => send({ type: "back" }));
  btnForward.addEventListener("click", () => send({ type: "forward" }));
  btnReload.addEventListener("click", () => send({ type: isLoading ? "stop" : "reload" }));
  btnHome.addEventListener("click", () => send({ type: "home" }));
  btnBookmark.addEventListener("click", () => send({ type: "toggle_bookmark" }));
  btnBmToggle.addEventListener("click", () => send({ type: "toggle_bookmarks_bar" }));
  btnMenu.addEventListener("click", () => send({ type: "toggle_menu" }));
  menuNewTab.addEventListener("click", () => send({ type: "new_tab" }));
  menuBmBar.addEventListener("click", () => send({ type: "toggle_bookmarks_bar" }));
  btnZoomOut.addEventListener("click", () => send({ type: "zoom_out" }));
  btnZoomIn.addEventListener("click", () => send({ type: "zoom_in" }));
  zoomVal.addEventListener("click", () => send({ type: "zoom_reset" }));
  btnDevtools.addEventListener("click", () => send({ type: "open_devtools" }));

  window.addEventListener("keydown", (e) => {
    const mod = e.ctrlKey || e.metaKey;
    const key = e.key.toLowerCase();
    if (mod && key === "l") {
      e.preventDefault();
      input.focus();
      input.select();
    } else if (mod && key === "t") {
      e.preventDefault();
      send({ type: "new_tab" });
    } else if (mod && key === "w") {
      e.preventDefault();
      send({ type: "close_active_tab" });
    } else if ((mod && key === "r") || e.key === "F5") {
      e.preventDefault();
      send({ type: "reload" });
    } else if (mod && key === "b") {
      e.preventDefault();
      send({ type: "toggle_bookmarks_bar" });
    } else if (mod && key === "tab") {
      e.preventDefault();
      send({ type: e.shiftKey ? "prev_tab" : "next_tab" });
    } else if (e.altKey && e.key === "ArrowLeft") {
      e.preventDefault();
      send({ type: "back" });
    } else if (e.altKey && e.key === "ArrowRight") {
      e.preventDefault();
      send({ type: "forward" });
    } else if (mod && (key === "=" || key === "+")) {
      e.preventDefault();
      send({ type: "zoom_in" });
    } else if (mod && key === "-") {
      e.preventDefault();
      send({ type: "zoom_out" });
    } else if (mod && key === "0") {
      e.preventDefault();
      send({ type: "zoom_reset" });
    } else if (e.key === "F12") {
      e.preventDefault();
      send({ type: "open_devtools" });
    }
  });

  function renderTabs(tabs) {
    tabsList.innerHTML = "";
    const activeIdx = tabs.findIndex((t) => t.active);
    tabs.forEach((tab, idx) => {
      const el = document.createElement("div");
      el.className = "tab" + (tab.active ? " active" : "") + (idx === activeIdx - 1 ? " before-active" : "");
      el.title = tab.title || "New Tab";

      if (tab.loading) {
        const spinner = document.createElement("span");
        spinner.className = "tab-spinner";
        el.appendChild(spinner);
      } else {
        const icon = document.createElement("span");
        icon.className = "tab-icon" + (tab.is_home ? " home" : "");
        icon.textContent = tab.initial || "F";
        el.appendChild(icon);
      }

      const title = document.createElement("span");
      title.className = "tab-title";
      title.textContent = tab.title || "New Tab";
      el.appendChild(title);

      const close = document.createElement("button");
      close.type = "button";
      close.className = "tab-close";
      close.title = "Close tab";
      close.innerHTML = '<svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>';
      close.addEventListener("click", (ev) => {
        ev.stopPropagation();
        send({ type: "close_tab", id: tab.id });
      });
      el.appendChild(close);

      el.addEventListener("click", () => {
        if (!tab.active) send({ type: "select_tab", id: tab.id });
      });
      el.addEventListener("auxclick", (ev) => {
        if (ev.button === 1) {
          ev.preventDefault();
          send({ type: "close_tab", id: tab.id });
        }
      });

      tabsList.appendChild(el);
    });
  }

  function renderBookmarks(bookmarks) {
    bookmarksBar.innerHTML = "";
    (bookmarks || []).forEach((bm) => {
      const chip = document.createElement("button");
      chip.type = "button";
      chip.className = "bm-chip";
      chip.title = bm.url;

      const dot = document.createElement("span");
      dot.className = "bm-dot";
      const letter = (bm.title || "W").trim().charAt(0).toUpperCase();
      dot.textContent = letter;
      dot.style.background = colorForLabel(bm.title || bm.url);

      const label = document.createElement("span");
      label.className = "bm-chip-label";
      label.textContent = bm.title;

      chip.appendChild(dot);
      chip.appendChild(label);
      chip.addEventListener("click", () => send({ type: "navigate", url: bm.url }));
      bookmarksBar.appendChild(chip);
    });
  }

  window.__updateToolbarState = (state) => {
    isLoading = !!state.loading;
    if (document.activeElement !== input) {
      input.value = state.display_url || "";
    }

    btnBack.disabled = !state.can_go_back;
    btnForward.disabled = !state.can_go_forward;

    // Reload / Stop toggle icon
    if (isLoading) {
      btnReload.title = "Stop loading";
      reloadIcon.innerHTML = '<path d="M18 6 6 18M6 6l12 12"/>';
    } else {
      btnReload.title = "Reload (Ctrl+R)";
      reloadIcon.innerHTML = '<path d="M21 12a9 9 0 1 1-2.64-6.36"/><polyline points="21 3 21 9 15 9"/>';
    }

    // Site security badge inside omnibox
    if (state.is_home) {
      siteBadge.className = "site-badge";
      siteBadge.title = "Search";
      siteBadge.innerHTML = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>';
    } else if (state.is_secure) {
      siteBadge.className = "site-badge secure";
      siteBadge.title = "Connection is secure (HTTPS)";
      siteBadge.innerHTML = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>';
    } else {
      siteBadge.className = "site-badge";
      siteBadge.title = "Not secure (HTTP)";
      siteBadge.innerHTML = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M12 8v5M12 16h.01"/></svg>';
    }

    // Bookmark star
    btnBookmark.disabled = !!state.is_home;
    btnBookmark.classList.toggle("bookmarked", !!state.is_bookmarked);
    starIcon.setAttribute("fill", state.is_bookmarked ? "currentColor" : "none");

    // Bars & controls
    bookmarksBar.classList.toggle("open", !!state.show_bookmarks_bar);
    btnBmToggle.classList.toggle("toggled", !!state.show_bookmarks_bar);
    menuBmBar.classList.toggle("active", !!state.show_bookmarks_bar);
    menuStrip.classList.toggle("open", !!state.menu_open);
    btnMenu.classList.toggle("toggled", !!state.menu_open);
    zoomVal.textContent = (state.zoom_percent || 100) + "%";
    progress.classList.toggle("active", isLoading);

    renderTabs(state.tabs || []);
    renderBookmarks(state.bookmarks || []);
  };

  send({ type: "ready" });
</script>
</body>
</html>
"##;

/// Built-in New Tab page styled like Chrome/Firefox, adapting to system Light/Dark mode.
pub const HOME_PAGE_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>New Tab</title>
<style>
  :root {
    --bg: #ffffff;
    --surface: #f1f3f4;
    --surface-hover: #e8eaed;
    --search-bg: #ffffff;
    --border: #dadce0;
    --text: #202124;
    --muted: #5f6368;
    --shadow: 0 1px 6px rgba(32, 33, 36, 0.16);
    --shadow-hover: 0 2px 10px rgba(32, 33, 36, 0.22);
    --accent: #1a73e8;
  }

  @media (prefers-color-scheme: dark) {
    :root {
      --bg: #202124;
      --surface: #303134;
      --surface-hover: #3c4043;
      --search-bg: #303134;
      --border: #3c4043;
      --text: #e8eaed;
      --muted: #9aa0a6;
      --shadow: 0 1px 6px rgba(0, 0, 0, 0.35);
      --shadow-hover: 0 2px 12px rgba(0, 0, 0, 0.5);
      --accent: #8ab4f8;
    }
  }

  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    min-height: 100vh;
    background: var(--bg);
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 40px 20px 80px;
  }

  .wrap {
    width: 100%;
    max-width: 580px;
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .logo {
    font-size: 56px;
    font-weight: 700;
    letter-spacing: -0.04em;
    margin-bottom: 30px;
    color: var(--text);
    display: flex;
    align-items: center;
    gap: 10px;
    user-select: none;
  }
  .logo .dot {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--accent);
    display: inline-block;
    margin-top: 22px;
  }

  .search-box {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 12px;
    height: 46px;
    padding: 0 18px;
    background: var(--search-bg);
    border: 1px solid var(--border);
    border-radius: 999px;
    box-shadow: var(--shadow);
    margin-bottom: 38px;
    transition: box-shadow 0.15s, border-color 0.15s;
  }
  .search-box:hover,
  .search-box:focus-within {
    box-shadow: var(--shadow-hover);
    border-color: transparent;
  }
  .search-icon {
    color: var(--muted);
    display: inline-flex;
    flex-shrink: 0;
  }
  .search-box input {
    flex: 1;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font-size: 15px;
    width: 100%;
  }
  .search-box input::placeholder { color: var(--muted); }

  .shortcuts {
    width: 100%;
    max-width: 480px;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
  }

  .tile {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    padding: 14px 6px;
    border-radius: 10px;
    text-decoration: none;
    color: var(--text);
    transition: background 0.15s;
  }
  .tile:hover {
    background: var(--hover, var(--surface));
  }
  .tile-circle {
    width: 48px;
    height: 48px;
    border-radius: 50%;
    background: var(--surface);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 19px;
    font-weight: 700;
    color: #fff;
    transition: transform 0.15s;
  }
  .tile:hover .tile-circle {
    transform: translateY(-1px);
  }
  .tile-label {
    font-size: 12.5px;
    color: var(--text);
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .c-google { background: #4285f4; }
  .c-youtube { background: #e52d27; }
  .c-github { background: #24292e; }
  .c-wiki { background: #5f6368; }
  .c-reddit { background: #ff4500; }
  .c-ddg { background: #de5833; }
  .c-mdn { background: #1a73e8; }
  .c-rust { background: #b7410e; }

  @media (max-width: 460px) {
    .shortcuts { grid-template-columns: repeat(2, 1fr); }
    .logo { font-size: 42px; }
  }
</style>
</head>
<body>
  <div class="wrap">
    <div class="logo">Ferrum<span class="dot"></span></div>

    <form class="search-box" id="home-search">
      <span class="search-icon">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>
      </span>
      <input id="q" type="text" placeholder="Search DuckDuckGo or type a URL" autocomplete="off" autofocus />
    </form>

    <div class="shortcuts">
      <a class="tile" href="https://www.google.com/">
        <div class="tile-circle c-google">G</div>
        <span class="tile-label">Google</span>
      </a>
      <a class="tile" href="https://www.youtube.com/">
        <div class="tile-circle c-youtube">&#9654;</div>
        <span class="tile-label">YouTube</span>
      </a>
      <a class="tile" href="https://github.com/">
        <div class="tile-circle c-github">GH</div>
        <span class="tile-label">GitHub</span>
      </a>
      <a class="tile" href="https://en.wikipedia.org/">
        <div class="tile-circle c-wiki">W</div>
        <span class="tile-label">Wikipedia</span>
      </a>
      <a class="tile" href="https://www.reddit.com/">
        <div class="tile-circle c-reddit">R</div>
        <span class="tile-label">Reddit</span>
      </a>
      <a class="tile" href="https://duckduckgo.com/">
        <div class="tile-circle c-ddg">D</div>
        <span class="tile-label">DuckDuckGo</span>
      </a>
      <a class="tile" href="https://developer.mozilla.org/">
        <div class="tile-circle c-mdn">M</div>
        <span class="tile-label">MDN Docs</span>
      </a>
      <a class="tile" href="https://www.rust-lang.org/">
        <div class="tile-circle c-rust">Rs</div>
        <span class="tile-label">Rust</span>
      </a>
    </div>
  </div>

<script>
  document.getElementById("home-search").addEventListener("submit", (e) => {
    e.preventDefault();
    const raw = document.getElementById("q").value.trim();
    if (!raw) return;
    if (raw.startsWith("http://") || raw.startsWith("https://")) {
      window.location.href = raw;
    } else if (/^localhost(:\d+|\/|$)/i.test(raw) || raw.startsWith("127.0.0.1")) {
      window.location.href = "http://" + raw;
    } else if (!/\s/.test(raw) && raw.includes(".")) {
      window.location.href = "https://" + raw;
    } else {
      window.location.href = "https://duckduckgo.com/?q=" + encodeURIComponent(raw);
    }
  });
</script>
</body>
</html>
"##;
