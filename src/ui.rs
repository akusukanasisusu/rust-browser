/// Logical height of the floating Safari-style Liquid Glass tab strip.
pub const TAB_STRIP_HEIGHT: f64 = 44.0;
/// Logical height of the unified Liquid Glass navigation capsule row.
pub const NAV_BAR_HEIGHT: f64 = 50.0;
/// Logical height of the optional frosted bookmarks bar row.
pub const BOOKMARKS_BAR_HEIGHT: f64 = 32.0;
/// Logical height of the collapsible quick-tools glass strip.
pub const MENU_BAR_HEIGHT: f64 = 42.0;

/// Computes the exact logical height of the toolbar WebView.
pub fn toolbar_height(show_bookmarks_bar: bool, menu_open: bool) -> f64 {
    let mut h = TAB_STRIP_HEIGHT + NAV_BAR_HEIGHT;
    if show_bookmarks_bar {
        h += BOOKMARKS_BAR_HEIGHT;
    }
    if menu_open {
        h += MENU_BAR_HEIGHT;
    }
    h
}

/// HTML/CSS/JS for the Safari-inspired macOS Liquid Glass browser chrome.
pub const TOOLBAR_HTML: &str = r##"<!DOCTYPE html>
<html lang="en" data-theme="light">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Ferrum Chrome</title>
<style>
  :root {
    --font-stack: "SF Pro Display", "SF Pro Text", "SF Pro", -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", system-ui, sans-serif;
    --accent: #007aff;
    --accent-2: #64748b;
    --glow: #93c5fd;
    --glass-blur: 32px;
    --glass-alpha: 0.72;
    --chrome-base: linear-gradient(180deg,
      rgba(255, 255, 255, 0.94) 0%,
      rgba(247, 247, 249, 0.92) 100%);
    --chrome-sheen: linear-gradient(180deg,
      rgba(255, 255, 255, 0.95) 0%,
      rgba(255, 255, 255, 0.55) 100%);
    --glass: rgba(255, 255, 255, var(--glass-alpha));
    --glass-strong: rgba(255, 255, 255, 0.96);
    --glass-hover: rgba(0, 0, 0, 0.05);
    --glass-active: rgba(0, 0, 0, 0.09);
    --glass-border: rgba(0, 0, 0, 0.09);
    --glass-edge: rgba(0, 0, 0, 0.06);
    --spec-top: rgba(255, 255, 255, 0.98);
    --spec-bottom: rgba(0, 0, 0, 0.04);
    --shadow-sm: 0 1px 4px rgba(0, 0, 0, 0.05), 0 0 0 0.5px rgba(0, 0, 0, 0.06);
    --shadow-md: 0 4px 16px rgba(0, 0, 0, 0.08), 0 1px 3px rgba(0, 0, 0, 0.04);
    --shadow-focus: 0 0 0 3px color-mix(in srgb, var(--accent) 26%, transparent), 0 4px 16px rgba(0, 0, 0, 0.06);
    --text: #1d1d1f;
    --muted: rgba(29, 29, 31, 0.55);
    --accent-soft: color-mix(in srgb, var(--accent) 12%, transparent);
    --accent-glow: color-mix(in srgb, var(--accent) 22%, transparent);
    --secure: #248a3d;
    --star: var(--accent);
    --divider: rgba(0, 0, 0, 0.08);
  }

  @media (prefers-color-scheme: dark) {
    :root[data-theme="system"], :root:not([data-theme]) {
      --chrome-base: linear-gradient(180deg,
        #232326 0%,
        #1c1c1e 100%);
      --chrome-sheen: linear-gradient(180deg,
        rgba(255, 255, 255, 0.05) 0%,
        rgba(255, 255, 255, 0.01) 100%);
      --glass: rgba(44, 44, 46, var(--glass-alpha));
      --glass-strong: rgba(58, 58, 60, 0.94);
      --glass-hover: rgba(255, 255, 255, 0.10);
      --glass-active: rgba(255, 255, 255, 0.16);
      --glass-border: rgba(255, 255, 255, 0.14);
      --glass-edge: rgba(0, 0, 0, 0.45);
      --spec-top: rgba(255, 255, 255, 0.18);
      --spec-bottom: rgba(255, 255, 255, 0.04);
      --shadow-sm: 0 2px 8px rgba(0, 0, 0, 0.28), 0 0 0 0.5px rgba(255, 255, 255, 0.08);
      --shadow-md: 0 6px 20px rgba(0, 0, 0, 0.38), 0 1px 4px rgba(0, 0, 0, 0.24);
      --shadow-focus: 0 0 0 3px color-mix(in srgb, var(--accent) 34%, transparent), 0 6px 20px rgba(0, 0, 0, 0.32);
      --text: #f5f5f7;
      --muted: rgba(245, 245, 247, 0.60);
      --accent-soft: color-mix(in srgb, var(--accent) 24%, transparent);
      --accent-glow: color-mix(in srgb, var(--accent) 34%, transparent);
      --secure: #30d158;
      --star: var(--accent);
      --divider: rgba(255, 255, 255, 0.12);
    }
  }

  :root[data-theme="dark"] {
    --chrome-base: linear-gradient(180deg,
      #232326 0%,
      #1c1c1e 100%);
    --chrome-sheen: linear-gradient(180deg,
      rgba(255, 255, 255, 0.05) 0%,
      rgba(255, 255, 255, 0.01) 100%);
    --glass: rgba(44, 44, 46, var(--glass-alpha));
    --glass-strong: rgba(58, 58, 60, 0.94);
    --glass-hover: rgba(255, 255, 255, 0.10);
    --glass-active: rgba(255, 255, 255, 0.16);
    --glass-border: rgba(255, 255, 255, 0.14);
    --glass-edge: rgba(0, 0, 0, 0.45);
    --spec-top: rgba(255, 255, 255, 0.18);
    --spec-bottom: rgba(255, 255, 255, 0.04);
    --shadow-sm: 0 2px 8px rgba(0, 0, 0, 0.28), 0 0 0 0.5px rgba(255, 255, 255, 0.08);
    --shadow-md: 0 6px 20px rgba(0, 0, 0, 0.38), 0 1px 4px rgba(0, 0, 0, 0.24);
    --shadow-focus: 0 0 0 3px color-mix(in srgb, var(--accent) 34%, transparent), 0 6px 20px rgba(0, 0, 0, 0.32);
    --text: #f5f5f7;
    --muted: rgba(245, 245, 247, 0.60);
    --accent-soft: color-mix(in srgb, var(--accent) 24%, transparent);
    --accent-glow: color-mix(in srgb, var(--accent) 34%, transparent);
    --secure: #30d158;
    --star: var(--accent);
    --divider: rgba(255, 255, 255, 0.12);
  }

  * { box-sizing: border-box; margin: 0; padding: 0; }
  ::-webkit-scrollbar { width: 6px; height: 6px; }
  ::-webkit-scrollbar-track { background: transparent; }
  ::-webkit-scrollbar-thumb { background: var(--divider); border-radius: 999px; }
  html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: transparent;
    color: var(--text);
    font-family: var(--font-stack);
    -webkit-font-smoothing: antialiased;
    user-select: none;
  }

  /* Main Liquid Glass Surface */
  .chrome {
    position: relative;
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--chrome-base);
    border-bottom: 1px solid var(--divider);
  }
  .chrome::before {
    content: "";
    position: absolute;
    inset: 0;
    background:
      var(--chrome-sheen);
    pointer-events: none;
    z-index: 0;
  }
  .chrome > * { position: relative; z-index: 1; }

  /* Floating Glass Capsule Primitive (concentric Liquid Glass container) */
  .glass-capsule {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 3px;
    border-radius: 999px;
    background: var(--glass);
    backdrop-filter: blur(var(--glass-blur)) saturate(215%);
    -webkit-backdrop-filter: blur(var(--glass-blur)) saturate(215%);
    border: 1px solid var(--glass-border);
    box-shadow:
      var(--shadow-sm),
      inset 0 1px 0 var(--spec-top),
      inset 0 -1px 0 var(--spec-bottom);
    transition: background 0.22s ease, box-shadow 0.22s ease, border-color 0.22s ease;
    flex-shrink: 0;
  }
  .glass-capsule:hover {
    background: var(--glass-hover);
  }
  :root[data-density="compact"] .nav-row { gap: 5px; padding: 0 8px; }
  :root[data-density="compact"] .icon-btn { width: 27px; height: 27px; }
  :root[data-density="compact"] .omnibox { height: 32px; }
  :root[data-density="compact"] .tab { height: 27px; font-size: 11.6px; }
  :root[data-density="compact"] .new-tab-btn { width: 31px; height: 31px; }

  /* Navigation Row — Safari Unified Toolbar */
  .nav-row {
    height: 50px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
  }

  .icon-btn {
    width: 30px;
    height: 30px;
    border: none;
    border-radius: 999px;
    background: transparent;
    color: var(--text);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    transition:
      background 0.18s ease,
      color 0.18s ease,
      transform 0.22s cubic-bezier(0.22, 1, 0.36, 1),
      opacity 0.18s ease;
  }
  .icon-btn:hover:not(:disabled) {
    background: var(--glass-hover);
    transform: scale(1.06);
  }
  .icon-btn:active:not(:disabled) {
    background: var(--glass-active);
    transform: scale(0.92);
  }
  .icon-btn:disabled { opacity: 0.32; cursor: default; }
  .icon-btn.toggled {
    background: var(--accent-soft);
    color: var(--accent);
  }
  .win-controls {
    margin-left: 2px;
  }
  .win-btn {
    width: 28px;
    height: 28px;
  }
  .win-btn.close:hover:not(:disabled) {
    background: rgba(239, 68, 68, 0.85);
    color: #fff;
  }
  .win-btn.close:active:not(:disabled) {
    background: rgba(220, 38, 38, 0.95);
    color: #fff;
  }

  /* Safari Unified Smart Search Field (Liquid Glass Pill) */
  .omnibox {
    flex: 1;
    min-width: 120px;
    max-width: 780px;
    margin: 0 auto;
    height: 36px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 6px 0 13px;
    border-radius: 999px;
    background: var(--glass);
    backdrop-filter: blur(28px) saturate(200%);
    -webkit-backdrop-filter: blur(28px) saturate(200%);
    border: 1px solid var(--glass-border);
    box-shadow:
      var(--shadow-sm),
      inset 0 1px 0 var(--spec-top),
      inset 0 -1px 0 var(--spec-bottom);
    transition:
      background 0.22s ease,
      box-shadow 0.25s cubic-bezier(0.22, 1, 0.36, 1),
      border-color 0.22s ease,
      transform 0.22s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .omnibox:hover:not(:focus-within) {
    background: var(--glass-hover);
    box-shadow:
      var(--shadow-md),
      inset 0 1px 0 var(--spec-top);
  }
  .omnibox:focus-within {
    background: var(--glass-strong);
    border-color: var(--accent);
    box-shadow: var(--shadow-focus), inset 0 1px 0 var(--spec-top);
    transform: scale(1.005);
  }

  .site-badge {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    color: var(--muted);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.01em;
    flex-shrink: 0;
  }
  .site-badge.secure { color: var(--secure); }
  .site-badge.internal { color: var(--accent); }

  .omnibox input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font-size: 13.5px;
    font-weight: 450;
    letter-spacing: -0.005em;
    text-align: center;
    transition: text-align 0.1s ease;
  }
  .omnibox:focus-within input,
  .omnibox input:not(:placeholder-shown) {
    text-align: left;
  }
  .omnibox input::placeholder { color: var(--muted); }

  .star-btn {
    width: 26px;
    height: 26px;
    border: none;
    border-radius: 999px;
    background: transparent;
    color: var(--muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    transition:
      background 0.18s ease,
      color 0.18s ease,
      transform 0.22s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .star-btn:hover:not(:disabled) {
    background: var(--glass-hover);
    color: var(--text);
    transform: scale(1.1);
  }
  .star-btn:active:not(:disabled) { transform: scale(0.9); }
  .star-btn.bookmarked { color: var(--star); }
  .star-btn:disabled { opacity: 0.28; cursor: default; }

  /* Floating Safari Pill Tab Strip */
  .tab-strip {
    height: 44px;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 12px 6px;
    overflow: hidden;
  }

  .tab-scroll-btn {
    width: 28px;
    height: 28px;
    border: 1px solid var(--glass-border);
    border-radius: 999px;
    background: var(--glass);
    color: var(--muted);
    display: none;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    box-shadow: var(--shadow-sm), inset 0 1px 0 var(--spec-top);
    transition: background 0.18s ease, color 0.18s ease, transform 0.2s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .tab-scroll-btn.show { display: inline-flex; }
  .tab-scroll-btn:hover { background: var(--glass-hover); color: var(--text); transform: scale(1.06); }

  .tabs-list {
    display: flex;
    align-items: center;
    flex: 1;
    min-width: 0;
    height: 34px;
    gap: 6px;
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: none;
    scroll-behavior: smooth;
    padding: 1px 2px;
  }
  .tabs-list::-webkit-scrollbar { display: none; }

  .tab {
    position: relative;
    display: flex;
    align-items: center;
    gap: 7px;
    height: 30px;
    min-width: 82px;
    max-width: 240px;
    flex: 1 0 132px;
    padding: 0 7px 0 10px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.20);
    border: 1px solid transparent;
    color: var(--muted);
    font-size: 12.2px;
    font-weight: 480;
    cursor: pointer;
    transition:
      background 0.22s ease,
      color 0.18s ease,
      border-color 0.22s ease,
      box-shadow 0.24s cubic-bezier(0.22, 1, 0.36, 1),
      transform 0.24s cubic-bezier(0.22, 1, 0.36, 1);
  }
  :root[data-theme="dark"] .tab { background: rgba(255, 255, 255, 0.05); }
  @media (prefers-color-scheme: dark) {
    :root[data-theme="system"] .tab, :root:not([data-theme]) .tab {
      background: rgba(255, 255, 255, 0.05);
    }
  }
  .tab.compact { flex: 0 0 104px; min-width: 72px; }
  .tab:not(.active):hover {
    background: var(--glass);
    color: var(--text);
    border-color: var(--glass-border);
    box-shadow: inset 0 1px 0 var(--spec-top);
  }
  .tab.active {
    background: var(--glass-strong);
    color: var(--text);
    font-weight: 600;
    border-color: var(--glass-border);
    backdrop-filter: blur(26px) saturate(195%);
    -webkit-backdrop-filter: blur(26px) saturate(195%);
    box-shadow:
      var(--shadow-sm),
      inset 0 1px 0 var(--spec-top),
      inset 0 -1px 0 var(--spec-bottom);
    transform: translateY(-0.5px);
  }

  .tab-icon {
    width: 17px;
    height: 17px;
    border-radius: 50%;
    background: var(--accent-soft);
    color: var(--accent);
    font-size: 9.5px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .tab-icon.internal {
    background: linear-gradient(135deg, #007aff, #0a84ff);
    color: #ffffff;
  }
  .tab-spinner {
    width: 14px;
    height: 14px;
    border: 2px solid var(--accent-soft);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.72s linear infinite;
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
    opacity: 0.72;
    transition: background 0.16s ease, color 0.16s ease, opacity 0.16s ease, transform 0.16s ease;
  }
  .tab-close:hover {
    background: var(--glass-active);
    color: var(--text);
    opacity: 1;
    transform: scale(1.08);
  }

  /* Bigger, prominent Liquid Glass '+' New Tab button */
  .new-tab-btn {
    width: 34px;
    height: 34px;
    border-radius: 999px;
    border: 1px solid var(--glass-border);
    background: var(--glass-strong);
    backdrop-filter: blur(26px) saturate(200%);
    -webkit-backdrop-filter: blur(26px) saturate(200%);
    color: var(--text);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    box-shadow:
      var(--shadow-sm),
      inset 0 1px 0 var(--spec-top),
      inset 0 -1px 0 var(--spec-bottom);
    transition:
      background 0.2s ease,
      color 0.2s ease,
      border-color 0.2s ease,
      box-shadow 0.25s cubic-bezier(0.22, 1, 0.36, 1),
      transform 0.26s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .new-tab-btn:hover {
    background: linear-gradient(135deg, var(--accent), #0a84ff);
    border-color: rgba(255, 255, 255, 0.48);
    color: #ffffff;
    box-shadow: 0 6px 18px var(--accent-glow), inset 0 1px 0 rgba(255, 255, 255, 0.55);
    transform: scale(1.10) rotate(90deg);
  }
  .new-tab-btn:active {
    transform: scale(0.94) rotate(90deg);
  }

  .tab-count {
    font-size: 11px;
    font-weight: 600;
    color: var(--muted);
    background: var(--glass);
    border: 1px solid var(--glass-border);
    border-radius: 999px;
    padding: 3px 8px;
    min-width: 26px;
    text-align: center;
    box-shadow: inset 0 1px 0 var(--spec-top);
    flex-shrink: 0;
  }

  /* Quick Tools Liquid Glass Strip */
  .menu-strip {
    display: none;
    height: 42px;
    background: var(--glass);
    backdrop-filter: blur(28px) saturate(190%);
    -webkit-backdrop-filter: blur(28px) saturate(190%);
    border-top: 1px solid var(--divider);
    align-items: center;
    gap: 6px;
    padding: 0 12px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .menu-strip::-webkit-scrollbar { display: none; }
  .menu-strip.open { display: flex; }

  .menu-btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 28px;
    padding: 0 11px;
    border: 1px solid var(--glass-border);
    border-radius: 999px;
    background: var(--glass-strong);
    color: var(--text);
    font-size: 11.8px;
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
    box-shadow: inset 0 1px 0 var(--spec-top);
    transition: background 0.18s ease, color 0.18s ease, transform 0.2s cubic-bezier(0.22, 1, 0.36, 1), border-color 0.18s ease;
  }
  .menu-btn:hover:not(:disabled) {
    background: var(--glass-active);
    transform: translateY(-0.5px);
  }
  .menu-btn:disabled { opacity: 0.38; cursor: default; }
  .menu-btn.active {
    background: var(--accent-soft);
    border-color: var(--accent);
    color: var(--accent);
  }

  .menu-sep {
    width: 1px;
    height: 18px;
    background: var(--divider);
    flex-shrink: 0;
    margin: 0 2px;
  }

  .zoom-group {
    display: inline-flex;
    align-items: center;
    border: 1px solid var(--glass-border);
    border-radius: 999px;
    background: var(--glass-strong);
    overflow: hidden;
    height: 28px;
    flex-shrink: 0;
    box-shadow: inset 0 1px 0 var(--spec-top);
  }
  .zoom-group button {
    border: none;
    background: transparent;
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
    height: 100%;
    padding: 0 10px;
    cursor: pointer;
    transition: background 0.16s ease;
  }
  .zoom-group button:hover { background: var(--glass-hover); }
  .zoom-group .zoom-val {
    font-size: 11.5px;
    font-weight: 500;
    color: var(--muted);
    min-width: 44px;
    text-align: center;
    border-left: 1px solid var(--divider);
    border-right: 1px solid var(--divider);
    padding: 0 6px;
    cursor: pointer;
  }

  /* Bookmarks Bar */
  .bookmarks-bar {
    display: none;
    height: 32px;
    background: rgba(255, 255, 255, 0.16);
    border-top: 1px solid var(--divider);
    align-items: center;
    gap: 4px;
    padding: 0 12px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  :root[data-theme="dark"] .bookmarks-bar { background: rgba(0, 0, 0, 0.14); }
  @media (prefers-color-scheme: dark) {
    :root[data-theme="system"] .bookmarks-bar, :root:not([data-theme]) .bookmarks-bar {
      background: rgba(0, 0, 0, 0.14);
    }
  }
  .bookmarks-bar::-webkit-scrollbar { display: none; }
  .bookmarks-bar.open { display: flex; }

  .bm-chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 23px;
    padding: 0 9px;
    border: 1px solid transparent;
    border-radius: 999px;
    background: transparent;
    color: var(--text);
    font-size: 11.6px;
    font-weight: 480;
    cursor: pointer;
    white-space: nowrap;
    max-width: 170px;
    flex-shrink: 0;
    transition: background 0.18s ease, border-color 0.18s ease, transform 0.18s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .bm-chip:hover {
    background: var(--glass);
    border-color: var(--glass-border);
    box-shadow: inset 0 1px 0 var(--spec-top);
    transform: translateY(-0.5px);
  }
  .bm-chip.folder { color: var(--muted); font-weight: 500; }
  .bm-chip-label { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .bm-dot {
    width: 15px;
    height: 15px;
    border-radius: 5px;
    font-size: 9px;
    font-weight: 700;
    color: #fff;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.35);
  }
  .bm-sep { width: 1px; height: 14px; background: var(--divider); margin: 0 4px; flex-shrink: 0; }

  /* Fluid Loading Progress Shimmer */
  .progress {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 2.5px;
    background: linear-gradient(90deg, #007aff, #38bdf8, #007aff);
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.25s ease;
  }
  .progress.active {
    opacity: 1;
    animation: loadbar 1.3s cubic-bezier(0.22, 1, 0.36, 1) infinite;
    transform-origin: left center;
  }
  @keyframes loadbar {
    0% { transform: scaleX(0.08) translateX(0); opacity: 0.9; }
    55% { transform: scaleX(0.65) translateX(18%); opacity: 1; }
    100% { transform: scaleX(1.0) translateX(0); opacity: 0.7; }
  }
</style>
</head>
<body>
  <div class="chrome">
    <form class="nav-row" id="nav-form">
      <div class="glass-capsule">
        <button type="button" class="icon-btn" id="btn-back" title="Back (Alt+Left)">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>
        </button>
        <button type="button" class="icon-btn" id="btn-forward" title="Forward (Alt+Right)">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>
        </button>
        <button type="button" class="icon-btn" id="btn-reload" title="Reload (Ctrl+R)">
          <svg id="reload-icon" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><polyline points="21 3 21 9 15 9"/></svg>
        </button>
      </div>

      <div class="glass-capsule">
        <button type="button" class="icon-btn" id="btn-home" title="Start Page">
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m3 10.5 9-7.5 9 7.5"/><path d="M5 9.5V20a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9.5"/></svg>
        </button>
        <button type="button" class="icon-btn" id="btn-privacy-shield" title="Privacy Report" style="position:relative">
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"><path d="M12 2 4 5v6c0 5.25 3.4 9.74 8 11 4.6-1.26 8-5.75 8-11V5l-8-3z"/><path d="M12 2v20" opacity="0.5"/><path d="M12 2 4 5v6c0 5.25 3.4 9.74 8 11V2z" fill="currentColor" opacity="0.22"/></svg>
          <span id="privacy-badge" style="display:none;position:absolute;top:1px;right:0;min-width:13px;height:13px;padding:0 3px;border-radius:999px;background:#248a3d;color:#fff;font-size:8.5px;font-weight:700;line-height:13px;text-align:center"></span>
        </button>
      </div>

      <div class="omnibox">
        <span class="site-badge" id="site-badge"></span>
        <input id="url-input" type="text" placeholder="Search or enter website name" autocomplete="off" spellcheck="false" />
        <button type="button" class="star-btn" id="btn-bookmark" title="Bookmark this page (Ctrl+D)">
          <svg id="star-icon" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
        </button>
      </div>

      <div class="glass-capsule">
        <button type="button" class="icon-btn" id="btn-open-bookmarks" title="Bookmarks Manager (Ctrl+Shift+O)">
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/></svg>
        </button>
        <button type="button" class="icon-btn" id="btn-open-history" title="History (Ctrl+H)">
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l3 3"/></svg>
        </button>
        <button type="button" class="icon-btn" id="btn-open-downloads" title="Downloads (Ctrl+J)">
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>
        </button>
        <button type="button" class="icon-btn" id="btn-menu" title="Customize and control Ferrum">
          <svg width="15" height="15" viewBox="0 0 24 24" fill="currentColor"><circle cx="12" cy="5" r="1.8"/><circle cx="12" cy="12" r="1.8"/><circle cx="12" cy="19" r="1.8"/></svg>
        </button>
      </div>

      <div class="glass-capsule win-controls" aria-label="Window controls">
        <button type="button" class="icon-btn win-btn" id="btn-win-min" title="Minimize">
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"><path d="M5 12h14"/></svg>
        </button>
        <button type="button" class="icon-btn win-btn" id="btn-win-max" title="Maximize / Restore">
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="4" width="16" height="16" rx="3"/></svg>
        </button>
        <button type="button" class="icon-btn win-btn close" id="btn-win-close" title="Close">
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>
        </button>
      </div>
    </form>

    <div class="tab-strip" id="tab-strip">
      <button type="button" class="tab-scroll-btn" id="scroll-left" title="Scroll tabs left">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="m15 18-6-6 6-6"/></svg>
      </button>
      <div class="tabs-list" id="tabs-list"></div>
      <button type="button" class="tab-scroll-btn" id="scroll-right" title="Scroll tabs right">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="m9 18 6-6-6-6"/></svg>
      </button>
      <span class="tab-count" id="tab-count" title="Open tabs">1</span>
      <button type="button" class="new-tab-btn" id="btn-new-tab" title="New tab (Ctrl+T)">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>
      </button>
    </div>

    <div class="menu-strip" id="menu-strip">
      <button type="button" class="menu-btn" id="m-new-tab">New Tab</button>
      <button type="button" class="menu-btn" id="m-dup-tab">Duplicate</button>
      <button type="button" class="menu-btn" id="m-reopen">Reopen Closed</button>
      <button type="button" class="menu-btn" id="m-close-others">Close Others</button>
      <div class="menu-sep"></div>
      <button type="button" class="menu-btn" id="m-bm-bar">Favorites Bar</button>
      <button type="button" class="menu-btn" id="m-settings">Settings</button>
      <button type="button" class="menu-btn" id="m-theme">Theme: System</button>
      <div class="menu-sep"></div>
      <div class="zoom-group" title="Zoom">
        <button type="button" id="btn-zoom-out">&minus;</button>
        <span class="zoom-val" id="zoom-val" title="Reset zoom (Ctrl+0)">100%</span>
        <button type="button" id="btn-zoom-in">+</button>
      </div>
      <div class="menu-sep"></div>
      <button type="button" class="menu-btn" id="btn-devtools">Web Inspector</button>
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
    "linear-gradient(135deg,#007aff,#5ac8fa)",
    "linear-gradient(135deg,#5856d6,#af52de)",
    "linear-gradient(135deg,#ff2d55,#ff6b6b)",
    "linear-gradient(135deg,#ff9500,#ffcc00)",
    "linear-gradient(135deg,#34c759,#30d158)",
    "linear-gradient(135deg,#0ea5e9,#6366f1)",
    "linear-gradient(135deg,#ec4899,#f43f5e)",
    "linear-gradient(135deg,#14b8a6,#06b6d4)",
  ];
  function colorForLabel(label) {
    let h = 0;
    for (let i = 0; i < label.length; i++) h = (h * 31 + label.charCodeAt(i)) | 0;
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
  scrollLeft.onclick = () => { tabsList.scrollLeft -= 200; };
  scrollRight.onclick = () => { tabsList.scrollLeft += 200; };
  window.addEventListener("resize", updateScrollButtons);

  tabStrip.addEventListener("dblclick", (e) => {
    if (e.target === tabStrip || e.target === tabsList) {
      send({ type: "new_tab" });
    }
  });

  // Frameless window dragging & double-click maximize on empty chrome space.
  form.addEventListener("mousedown", (e) => {
    if (e.button !== 0) return;
    if (e.target === form || e.target.classList.contains("nav-row")) {
      send({ type: "drag_window" });
    }
  });
  form.addEventListener("dblclick", (e) => {
    if (e.target === form || e.target.classList.contains("nav-row")) {
      send({ type: "toggle_maximize" });
    }
  });
  tabStrip.addEventListener("mousedown", (e) => {
    if (e.button !== 0) return;
    if (e.target === tabStrip || e.target === tabsList) {
      send({ type: "drag_window" });
    }
  });

  document.getElementById("btn-win-min").onclick = () => send({ type: "minimize_window" });
  document.getElementById("btn-win-max").onclick = () => send({ type: "toggle_maximize" });
  document.getElementById("btn-win-close").onclick = () => send({ type: "close_window" });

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
  const btnPrivacyShield = document.getElementById("btn-privacy-shield");
  const privacyBadge = document.getElementById("privacy-badge");
  btnPrivacyShield.onclick = () => send({ type: "navigate", url: "ferrum://privacy" });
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
    const compact = tabs.length >= 6;
    tabCount.textContent = String(tabs.length);

    tabs.forEach((tab) => {
      const el = document.createElement("div");
      el.className = "tab"
        + (tab.active ? " active" : "")
        + (compact ? " compact" : "");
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
      close.innerHTML = '<svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>';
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
    manage.textContent = "Edit Favorites";
    manage.title = "Open Bookmarks Manager";
    manage.onclick = () => send({ type: "navigate", url: "ferrum://bookmarks" });
    bookmarksBar.appendChild(manage);
  }

  window.addEventListener("contextmenu", (e) => e.preventDefault());

  window.__updateToolbarState = (state) => {
    const root = document.documentElement;
    currentTheme = state.theme || "light";
    root.dataset.theme = currentTheme;
    const siteBlocked = state.privacy_blocked_current || 0;
    const totalBlocked = state.privacy_total_blocked || 0;
    if (siteBlocked > 0) {
      privacyBadge.style.display = "inline-block";
      privacyBadge.textContent = siteBlocked > 99 ? "99+" : String(siteBlocked);
      btnPrivacyShield.title = siteBlocked + " tracker(s) prevented on this site (" + totalBlocked + " total) — Click for Privacy Report";
      btnPrivacyShield.style.color = "var(--secure)";
    } else {
      privacyBadge.style.display = "none";
      btnPrivacyShield.title = "Privacy Report (" + totalBlocked + " trackers prevented)";
      btnPrivacyShield.style.color = "";
    }
    root.dataset.density = state.density || "comfortable";
    if (state.palette) {
      root.style.setProperty("--accent", state.palette.accent);
      root.style.setProperty("--accent-2", state.palette.accent_secondary);
      root.style.setProperty("--glow", state.palette.glow);
    }
    if (typeof state.glass_blur === "number") {
      root.style.setProperty("--glass-blur", state.glass_blur + "px");
    }
    if (typeof state.glass_opacity === "number") {
      root.style.setProperty("--glass-alpha", (state.glass_opacity / 100).toFixed(2));
    }
    if (state.font_stack) {
      root.style.setProperty("--font-stack", state.font_stack);
    }
    mTheme.textContent = "Theme: " + currentTheme.charAt(0).toUpperCase() + currentTheme.slice(1);

    isLoading = !!state.loading;
    if (document.activeElement !== input) {
      input.value = state.display_url || "";
    }
    input.placeholder = "Search " + (state.search_engine_name || "the web") + " or enter website name";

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
      siteBadge.innerHTML = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="11" width="16" height="10" rx="2.5"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>';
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
