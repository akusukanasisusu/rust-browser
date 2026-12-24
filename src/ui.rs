/// Logical height of the tab strip row.
pub const TAB_BAR_HEIGHT: f64 = 38.0;
/// Logical height of the main navigation / omnibox row.
pub const NAV_BAR_HEIGHT: f64 = 44.0;
/// Logical height of the optional bookmarks bar row.
pub const BOOKMARKS_BAR_HEIGHT: f64 = 30.0;
/// Logical height of the collapsible quick-tools menu strip.
pub const MENU_BAR_HEIGHT: f64 = 40.0;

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

/// HTML/CSS/JS for the Chrome-inspired browser toolbar chrome.
pub const TOOLBAR_HTML: &str = r##"<!DOCTYPE html>
<html lang="en" data-theme="system">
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
    --accent-soft: rgba(26, 115, 232, 0.16);
    --secure: #188038;
    --star: #1a73e8;
    --menu-bg: #f8f9fa;
    --chip-icon-bg: #e8eaed;
  }

  @media (prefers-color-scheme: dark) {
    :root[data-theme="system"], :root:not([data-theme]) {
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
  :root[data-theme="dark"] {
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

  /* Unlimited Tab Strip */
  .tab-strip {
    height: 38px;
    background: var(--tab-strip-bg);
    display: flex;
    align-items: flex-end;
    padding: 6px 8px 0;
    gap: 2px;
    overflow: hidden;
  }

  .tab-scroll-btn {
    width: 24px;
    height: 28px;
    margin-bottom: 2px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--muted);
    display: none;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
  }
  .tab-scroll-btn.show { display: inline-flex; }
  .tab-scroll-btn:hover { background: var(--hover); color: var(--text); }

  .tabs-list {
    display: flex;
    align-items: flex-end;
    flex: 1;
    min-width: 0;
    height: 32px;
    gap: 1px;
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: none;
    scroll-behavior: smooth;
  }
  .tabs-list::-webkit-scrollbar { display: none; }

  .tab {
    position: relative;
    display: flex;
    align-items: center;
    gap: 6px;
    height: 32px;
    min-width: 68px;
    max-width: 220px;
    flex: 1 0 120px;
    padding: 0 6px 0 9px;
    border-radius: 9px 9px 0 0;
    color: var(--muted);
    font-size: 12px;
    cursor: pointer;
    transition: background 0.1s, color 0.1s;
  }
  .tab.compact { flex: 0 0 88px; min-width: 64px; }
  .tab:not(.active):hover { background: var(--tab-hover); color: var(--text); }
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
  .tab.before-active::after { opacity: 0; }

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
  .tab-icon.internal {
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
  @keyframes spin { to { transform: rotate(360deg); } }

  .tab-title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tab-close {
    width: 17px;
    height: 17px;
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
  }
  .tab-close:hover { background: var(--active); color: var(--text); }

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
  }
  .new-tab-btn:hover { background: var(--hover); color: var(--text); }

  .tab-count {
    font-size: 10.5px;
    font-weight: 600;
    color: var(--muted);
    border: 1px solid var(--tab-sep);
    border-radius: 4px;
    padding: 1px 5px;
    margin: 0 4px 7px 2px;
    flex-shrink: 0;
  }

  /* Navigation Row */
  .nav-row {
    height: 44px;
    background: var(--chrome-bg);
    display: flex;
    align-items: center;
    gap: 3px;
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
    transition: background 0.1s, opacity 0.1s, color 0.1s;
  }
  .icon-btn:hover:not(:disabled) { background: var(--hover); }
  .icon-btn:active:not(:disabled) { background: var(--active); }
  .icon-btn:disabled { opacity: 0.35; cursor: default; }
  .icon-btn.toggled { background: var(--accent-soft); color: var(--accent); }

  .omnibox {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    margin: 0 5px;
    padding: 0 6px 0 12px;
    background: var(--omnibox-bg);
    border: 1px solid transparent;
    border-radius: 999px;
    min-width: 0;
  }
  .omnibox:hover:not(:focus-within) { background: var(--omnibox-hover); }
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
    font-size: 11px;
    font-weight: 600;
    gap: 4px;
  }
  .site-badge.secure { color: var(--secure); }
  .site-badge.internal { color: var(--accent); }

  .omnibox input {
    flex: 1;
    min-width: 0;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text);
    font-size: 13.5px;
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
  }
  .star-btn:hover:not(:disabled) { background: var(--hover); color: var(--text); }
  .star-btn.bookmarked { color: var(--star); }
  .star-btn:disabled { opacity: 0.3; cursor: default; }

  /* Quick Tools Menu Strip */
  .menu-strip {
    display: none;
    height: 40px;
    background: var(--menu-bg);
    border-top: 1px solid var(--border);
    align-items: center;
    gap: 5px;
    padding: 0 10px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .menu-strip.open { display: flex; }
  .menu-strip::-webkit-scrollbar { display: none; }

  .menu-btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 26px;
    padding: 0 9px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--chrome-bg);
    color: var(--text);
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
  }
  .menu-btn:hover:not(:disabled) { background: var(--hover); }
  .menu-btn:disabled { opacity: 0.4; cursor: default; }
  .menu-btn.active { border-color: var(--accent); color: var(--accent); }

  .menu-sep { width: 1px; height: 18px; background: var(--border); flex-shrink: 0; margin: 0 2px; }

  .zoom-group {
    display: inline-flex;
    align-items: center;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--chrome-bg);
    overflow: hidden;
    height: 26px;
    flex-shrink: 0;
  }
  .zoom-group button {
    border: none;
    background: transparent;
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    height: 100%;
    padding: 0 8px;
    cursor: pointer;
  }
  .zoom-group button:hover { background: var(--hover); }
  .zoom-group .zoom-val {
    font-size: 11.5px;
    color: var(--muted);
    min-width: 42px;
    text-align: center;
    border-left: 1px solid var(--border);
    border-right: 1px solid var(--border);
    line-height: 24px;
    cursor: pointer;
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
    flex-shrink: 0;
  }
  .bm-chip:hover { background: var(--hover); }
  .bm-chip.folder { color: var(--muted); font-weight: 500; }
  .bm-chip-label { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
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
  .bm-sep { width: 1px; height: 14px; background: var(--border); margin: 0 4px; flex-shrink: 0; }

  /* Loading Progress Bar */
  .progress {
    position: absolute;
    left: 0;
    bottom: 0;
    height: 2px;
    width: 0%;
    background: var(--accent);
    opacity: 0;
    pointer-events: none;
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
    <div class="tab-strip" id="tab-strip">
      <button type="button" class="tab-scroll-btn" id="scroll-left" title="Scroll tabs left">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="m15 18-6-6 6-6"/></svg>
      </button>
      <div class="tabs-list" id="tabs-list"></div>
      <button type="button" class="tab-scroll-btn" id="scroll-right" title="Scroll tabs right">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="m9 18 6-6-6-6"/></svg>
      </button>
      <button type="button" class="new-tab-btn" id="btn-new-tab" title="New tab (Ctrl+T)">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>
      </button>
      <span class="tab-count" id="tab-count" title="Open tabs">1</span>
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
        <span class="site-badge" id="site-badge"></span>
        <input id="url-input" type="text" placeholder="Search or type a URL" autocomplete="off" spellcheck="false" />
        <button type="button" class="star-btn" id="btn-bookmark" title="Bookmark this page (Ctrl+D)">
          <svg id="star-icon" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
        </button>
      </div>

      <button type="button" class="icon-btn" id="btn-open-bookmarks" title="Bookmarks Manager (Ctrl+Shift+O)">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/></svg>
      </button>
      <button type="button" class="icon-btn" id="btn-open-history" title="History (Ctrl+H)">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l3 3"/></svg>
      </button>
      <button type="button" class="icon-btn" id="btn-open-downloads" title="Downloads (Ctrl+J)">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>
      </button>
      <button type="button" class="icon-btn" id="btn-menu" title="Customize and control Ferrum">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor"><circle cx="12" cy="5" r="1.8"/><circle cx="12" cy="12" r="1.8"/><circle cx="12" cy="19" r="1.8"/></svg>
      </button>
    </form>

    <div class="menu-strip" id="menu-strip">
      <button type="button" class="menu-btn" id="m-new-tab">New Tab</button>
      <button type="button" class="menu-btn" id="m-dup-tab">Duplicate</button>
      <button type="button" class="menu-btn" id="m-reopen">Reopen Closed</button>
      <button type="button" class="menu-btn" id="m-close-others">Close Others</button>
      <div class="menu-sep"></div>
      <button type="button" class="menu-btn" id="m-bm-bar">Bookmarks Bar</button>
      <button type="button" class="menu-btn" id="m-settings">Settings</button>
      <button type="button" class="menu-btn" id="m-theme">Theme: System</button>
      <div class="menu-sep"></div>
      <div class="zoom-group" title="Zoom">
        <button type="button" id="btn-zoom-out">&minus;</button>
        <span class="zoom-val" id="zoom-val" title="Reset zoom (Ctrl+0)">100%</span>
        <button type="button" id="btn-zoom-in">+</button>
      </div>
      <div class="menu-sep"></div>
      <button type="button" class="menu-btn" id="btn-devtools">DevTools</button>
    </div>

    <div class="bookmarks-bar open" id="bookmarks-bar"></div>
    <div class="progress" id="progress"></div>
  </div>

<script>
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  const form = document.getElementById("nav-form");
  const input = document.getElementById("url-input");
  const tabStrip = document.getElementById("tab-strip");
  const tabsList = document.getElementById("tabs-list");
  const scrollLeft = document.getElementById("scroll-left");
  const scrollRight = document.getElementById("scroll-right");
  const tabCount = document.getElementById("tab-count");
  const btnNewTab = document.getElementById("btn-new-tab");
  const btnBack = document.getElementById("btn-back");
  const btnForward = document.getElementById("btn-forward");
  const btnReload = document.getElementById("btn-reload");
  const reloadIcon = document.getElementById("reload-icon");
  const btnHome = document.getElementById("btn-home");
  const siteBadge = document.getElementById("site-badge");
  const btnBookmark = document.getElementById("btn-bookmark");
  const starIcon = document.getElementById("star-icon");
  const btnMenu = document.getElementById("btn-menu");
  const menuStrip = document.getElementById("menu-strip");
  const mBmBar = document.getElementById("m-bm-bar");
  const mReopen = document.getElementById("m-reopen");
  const mTheme = document.getElementById("m-theme");
  const zoomVal = document.getElementById("zoom-val");
  const bookmarksBar = document.getElementById("bookmarks-bar");
  const progress = document.getElementById("progress");

  let isLoading = false;
  let lastActiveTabId = null;
  let currentTheme = "system";

  const CHIP_COLORS = [
    "#1a73e8", "#e37400", "#1e8e3e", "#d93025",
    "#9334e6", "#00897b", "#5f6368", "#e52592"
  ];
  function colorForLabel(text) {
    let h = 0;
    for (let i = 0; i < text.length; i++) h = (h * 31 + text.charCodeAt(i)) | 0;
    return CHIP_COLORS[Math.abs(h) % CHIP_COLORS.length];
  }

  function updateScrollButtons() {
    const overflow = tabsList.scrollWidth > tabsList.clientWidth + 2;
    scrollLeft.classList.toggle("show", overflow);
    scrollRight.classList.toggle("show", overflow);
  }

  tabsList.addEventListener("wheel", (e) => {
    if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) {
      e.preventDefault();
      tabsList.scrollLeft += e.deltaY;
    }
  }, { passive: false });
  scrollLeft.onclick = () => { tabsList.scrollLeft -= 180; };
  scrollRight.onclick = () => { tabsList.scrollLeft += 180; };
  window.addEventListener("resize", updateScrollButtons);

  // Double-clicking empty space in tab strip opens a new tab (like Chrome).
  tabStrip.addEventListener("dblclick", (e) => {
    if (e.target === tabStrip || e.target === tabsList) {
      send({ type: "new_tab" });
    }
  });

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    send({ type: "navigate", url: input.value });
    input.blur();
  });

  btnNewTab.onclick = () => send({ type: "new_tab" });
  btnBack.onclick = () => send({ type: "back" });
  btnForward.onclick = () => send({ type: "forward" });
  btnReload.onclick = () => send({ type: isLoading ? "stop" : "reload" });
  btnHome.onclick = () => send({ type: "home" });
  btnBookmark.onclick = () => send({ type: "toggle_bookmark" });
  document.getElementById("btn-open-bookmarks").onclick = () => send({ type: "navigate", url: "ferrum://bookmarks" });
  document.getElementById("btn-open-history").onclick = () => send({ type: "navigate", url: "ferrum://history" });
  document.getElementById("btn-open-downloads").onclick = () => send({ type: "navigate", url: "ferrum://downloads" });
  btnMenu.onclick = () => send({ type: "toggle_menu" });

  document.getElementById("m-new-tab").onclick = () => send({ type: "new_tab" });
  document.getElementById("m-dup-tab").onclick = () => send({ type: "duplicate_tab" });
  mReopen.onclick = () => send({ type: "reopen_closed_tab" });
  document.getElementById("m-close-others").onclick = () => send({ type: "close_other_tabs" });
  mBmBar.onclick = () => send({ type: "toggle_bookmarks_bar" });
  document.getElementById("m-settings").onclick = () => send({ type: "navigate", url: "ferrum://settings" });
  mTheme.onclick = () => {
    const order = ["system", "light", "dark"];
    const next = order[(order.indexOf(currentTheme) + 1) % order.length];
    send({ type: "set_theme", theme: next });
  };
  document.getElementById("btn-zoom-out").onclick = () => send({ type: "zoom_out" });
  document.getElementById("btn-zoom-in").onclick = () => send({ type: "zoom_in" });
  zoomVal.onclick = () => send({ type: "zoom_reset" });
  document.getElementById("btn-devtools").onclick = () => send({ type: "open_devtools" });

  window.addEventListener("keydown", (e) => {
    const mod = e.ctrlKey || e.metaKey;
    const key = e.key.toLowerCase();
    if (mod && key === "l") { e.preventDefault(); input.focus(); input.select(); }
    else if (mod && e.shiftKey && key === "t") { e.preventDefault(); send({ type: "reopen_closed_tab" }); }
    else if (mod && e.shiftKey && key === "o") { e.preventDefault(); send({ type: "navigate", url: "ferrum://bookmarks" }); }
    else if (mod && e.shiftKey && key === "b") { e.preventDefault(); send({ type: "toggle_bookmarks_bar" }); }
    else if (mod && key === "t") { e.preventDefault(); send({ type: "new_tab" }); }
    else if (mod && key === "w") { e.preventDefault(); send({ type: "close_active_tab" }); }
    else if (mod && key === "d") { e.preventDefault(); send({ type: "toggle_bookmark" }); }
    else if (mod && key === "h") { e.preventDefault(); send({ type: "navigate", url: "ferrum://history" }); }
    else if (mod && key === "j") { e.preventDefault(); send({ type: "navigate", url: "ferrum://downloads" }); }
    else if (mod && key === ",") { e.preventDefault(); send({ type: "navigate", url: "ferrum://settings" }); }
    else if (mod && key === "b") { e.preventDefault(); send({ type: "toggle_bookmarks_bar" }); }
    else if ((mod && key === "r") || e.key === "F5") { e.preventDefault(); send({ type: "reload" }); }
    else if (mod && key === "tab") { e.preventDefault(); send({ type: e.shiftKey ? "prev_tab" : "next_tab" }); }
    else if (mod && key >= "1" && key <= "9") { e.preventDefault(); send({ type: "select_tab_index", index: Number(key) }); }
    else if (e.altKey && e.key === "ArrowLeft") { e.preventDefault(); send({ type: "back" }); }
    else if (e.altKey && e.key === "ArrowRight") { e.preventDefault(); send({ type: "forward" }); }
    else if (mod && (key === "=" || key === "+")) { e.preventDefault(); send({ type: "zoom_in" }); }
    else if (mod && key === "-") { e.preventDefault(); send({ type: "zoom_out" }); }
    else if (mod && key === "0") { e.preventDefault(); send({ type: "zoom_reset" }); }
    else if (e.key === "F12") { e.preventDefault(); send({ type: "open_devtools" }); }
  });

  function renderTabs(tabs, activeId) {
    tabsList.innerHTML = "";
    const activeIdx = tabs.findIndex((t) => t.active);
    const compact = tabs.length >= 6;
    tabCount.textContent = String(tabs.length);

    tabs.forEach((tab, idx) => {
      const el = document.createElement("div");
      el.className = "tab"
        + (tab.active ? " active" : "")
        + (compact ? " compact" : "")
        + (idx === activeIdx - 1 ? " before-active" : "");
      el.title = tab.title || "New Tab";

      if (tab.loading) {
        const sp = document.createElement("span");
        sp.className = "tab-spinner";
        el.appendChild(sp);
      } else {
        const ic = document.createElement("span");
        ic.className = "tab-icon" + (tab.is_internal ? " internal" : "");
        ic.textContent = tab.initial || "F";
        el.appendChild(ic);
      }

      const title = document.createElement("span");
      title.className = "tab-title";
      title.textContent = tab.title || "New Tab";
      el.appendChild(title);

      const close = document.createElement("button");
      close.type = "button";
      close.className = "tab-close";
      close.title = "Close tab (Ctrl+W)";
      close.innerHTML = '<svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>';
      close.onclick = (ev) => { ev.stopPropagation(); send({ type: "close_tab", id: tab.id }); };
      el.appendChild(close);

      el.onclick = () => { if (!tab.active) send({ type: "select_tab", id: tab.id }); };
      el.addEventListener("auxclick", (ev) => {
        if (ev.button === 1) { ev.preventDefault(); send({ type: "close_tab", id: tab.id }); }
      });

      tabsList.appendChild(el);
      if (tab.active && activeId !== lastActiveTabId) {
        requestAnimationFrame(() => el.scrollIntoView({ block: "nearest", inline: "nearest" }));
      }
    });
    lastActiveTabId = activeId;
    requestAnimationFrame(updateScrollButtons);
  }

  function renderBookmarks(items, folders) {
    bookmarksBar.innerHTML = "";
    (items || []).forEach((bm) => {
      const chip = document.createElement("button");
      chip.type = "button";
      chip.className = "bm-chip";
      chip.title = bm.url;
      const dot = document.createElement("span");
      dot.className = "bm-dot";
      dot.textContent = (bm.title || "W").trim().charAt(0).toUpperCase();
      dot.style.background = colorForLabel(bm.title || bm.url);
      const label = document.createElement("span");
      label.className = "bm-chip-label";
      label.textContent = bm.title;
      chip.append(dot, label);
      chip.onclick = () => send({ type: "navigate", url: bm.url });
      bookmarksBar.appendChild(chip);
    });

    const extraFolders = (folders || []).filter((f) => f !== "Bookmarks Bar");
    if (extraFolders.length) {
      const sep = document.createElement("span");
      sep.className = "bm-sep";
      bookmarksBar.appendChild(sep);
      extraFolders.forEach((f) => {
        const chip = document.createElement("button");
        chip.type = "button";
        chip.className = "bm-chip folder";
        chip.title = "Open folder in Bookmarks Manager";
        chip.innerHTML = '<svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor"><path d="M10 4H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-8l-2-2z"/></svg><span class="bm-chip-label"></span>';
        chip.querySelector(".bm-chip-label").textContent = f;
        chip.onclick = () => send({ type: "navigate", url: "ferrum://bookmarks" });
        bookmarksBar.appendChild(chip);
      });
    }

    const manage = document.createElement("button");
    manage.type = "button";
    manage.className = "bm-chip folder";
    manage.style.marginLeft = "auto";
    manage.textContent = "+ Customize";
    manage.title = "Open Bookmark Manager";
    manage.onclick = () => send({ type: "navigate", url: "ferrum://bookmarks" });
    bookmarksBar.appendChild(manage);
  }

  window.__updateToolbarState = (state) => {
    currentTheme = state.theme || "system";
    document.documentElement.dataset.theme = currentTheme;
    mTheme.textContent = "Theme: " + currentTheme.charAt(0).toUpperCase() + currentTheme.slice(1);

    isLoading = !!state.loading;
    if (document.activeElement !== input) {
      input.value = state.display_url || "";
    }
    input.placeholder = "Search " + (state.search_engine_name || "the web") + " or type a URL";

    btnBack.disabled = !state.can_go_back;
    btnForward.disabled = !state.can_go_forward;
    mReopen.disabled = !state.can_reopen_tab;

    if (isLoading) {
      btnReload.title = "Stop loading";
      reloadIcon.innerHTML = '<path d="M18 6 6 18M6 6l12 12"/>';
    } else {
      btnReload.title = "Reload (Ctrl+R)";
      reloadIcon.innerHTML = '<path d="M21 12a9 9 0 1 1-2.64-6.36"/><polyline points="21 3 21 9 15 9"/>';
    }

    if (state.is_home) {
      siteBadge.className = "site-badge";
      siteBadge.title = "Search";
      siteBadge.innerHTML = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>';
    } else if (state.is_internal) {
      siteBadge.className = "site-badge internal";
      siteBadge.title = "Ferrum internal page";
      siteBadge.innerHTML = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><path d="M12 8v8M8 12h8"/></svg><span>Ferrum</span>';
    } else if (state.is_secure) {
      siteBadge.className = "site-badge secure";
      siteBadge.title = "Connection is secure (HTTPS)";
      siteBadge.innerHTML = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>';
    } else {
      siteBadge.className = "site-badge";
      siteBadge.title = "Not secure (HTTP)";
      siteBadge.innerHTML = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M12 8v5M12 16h.01"/></svg>';
    }

    btnBookmark.disabled = !!state.is_internal;
    btnBookmark.classList.toggle("bookmarked", !!state.is_bookmarked);
    starIcon.setAttribute("fill", state.is_bookmarked ? "currentColor" : "none");

    bookmarksBar.classList.toggle("open", !!state.show_bookmarks_bar);
    mBmBar.classList.toggle("active", !!state.show_bookmarks_bar);
    menuStrip.classList.toggle("open", !!state.menu_open);
    btnMenu.classList.toggle("toggled", !!state.menu_open);
    zoomVal.textContent = (state.zoom_percent || 100) + "%";
    progress.classList.toggle("active", isLoading);

    renderTabs(state.tabs || [], state.active_tab_id);
    renderBookmarks(state.bar_bookmarks || [], state.folders || []);
  };

  send({ type: "ready" });
</script>
</body>
</html>
"##;
