/// Shared macOS Liquid Glass CSS variables and base styling for `ferrum://` pages.
const SHARED_CSS: &str = r##"
  :root {
    --font-stack: "SF Pro Display", "SF Pro Text", "SF Pro", -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", system-ui, sans-serif;
    --accent: #007aff;
    --accent-2: #64748b;
    --glow: #93c5fd;
    --glass-blur: 32px;
    --glass-alpha: 0.72;
    --bg: linear-gradient(180deg, #ffffff 0%, #f5f5f7 100%);
    --card: rgba(255, 255, 255, var(--glass-alpha));
    --card-strong: rgba(255, 255, 255, 0.92);
    --surface: rgba(255, 255, 255, 0.78);
    --hover: rgba(0, 0, 0, 0.05);
    --border: rgba(0, 0, 0, 0.08);
    --divider: rgba(0, 0, 0, 0.08);
    --spec-top: rgba(255, 255, 255, 0.98);
    --text: #1d1d1f;
    --muted: rgba(29, 29, 31, 0.56);
    --accent-soft: color-mix(in srgb, var(--accent) 12%, transparent);
    --danger: #ff3b30;
    --success: #248a3d;
    --shadow: 0 10px 30px rgba(0, 0, 0, 0.06), 0 1px 3px rgba(0, 0, 0, 0.04);
    --shadow-sm: 0 2px 10px rgba(0, 0, 0, 0.05), 0 0 0 0.5px rgba(0, 0, 0, 0.05);
  }
  @media (prefers-color-scheme: dark) {
    :root[data-theme="system"], :root:not([data-theme]) {
      --bg: linear-gradient(180deg, #1c1c1e 0%, #141416 100%);
      --card: rgba(44, 44, 46, var(--glass-alpha));
      --card-strong: rgba(58, 58, 60, 0.88);
      --surface: rgba(255, 255, 255, 0.07);
      --hover: rgba(255, 255, 255, 0.10);
      --border: rgba(255, 255, 255, 0.14);
      --divider: rgba(255, 255, 255, 0.11);
      --spec-top: rgba(255, 255, 255, 0.18);
      --text: #f5f5f7;
      --muted: rgba(245, 245, 247, 0.60);
      --accent-soft: color-mix(in srgb, var(--accent) 24%, transparent);
      --danger: #ff6961;
      --success: #30d158;
      --shadow: 0 16px 40px rgba(0, 0, 0, 0.40), 0 2px 6px rgba(0, 0, 0, 0.24);
      --shadow-sm: 0 4px 14px rgba(0, 0, 0, 0.28), 0 0 0 0.5px rgba(255, 255, 255, 0.08);
    }
  }
  :root[data-theme="dark"] {
    --bg: linear-gradient(180deg, #1c1c1e 0%, #141416 100%);
    --card: rgba(44, 44, 46, var(--glass-alpha));
    --card-strong: rgba(58, 58, 60, 0.88);
    --surface: rgba(255, 255, 255, 0.07);
    --hover: rgba(255, 255, 255, 0.10);
    --border: rgba(255, 255, 255, 0.14);
    --divider: rgba(255, 255, 255, 0.11);
    --spec-top: rgba(255, 255, 255, 0.18);
    --text: #f5f5f7;
    --muted: rgba(245, 245, 247, 0.60);
    --accent-soft: color-mix(in srgb, var(--accent) 24%, transparent);
    --danger: #ff6961;
    --success: #30d158;
    --shadow: 0 16px 40px rgba(0, 0, 0, 0.40), 0 2px 6px rgba(0, 0, 0, 0.24);
    --shadow-sm: 0 4px 14px rgba(0, 0, 0, 0.28), 0 0 0 0.5px rgba(255, 255, 255, 0.08);
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  ::-webkit-scrollbar { width: 8px; height: 8px; }
  ::-webkit-scrollbar-track { background: transparent; }
  ::-webkit-scrollbar-thumb { background: var(--divider); border-radius: 999px; }
  ::-webkit-scrollbar-thumb:hover { background: var(--muted); }
  body {
    background: var(--bg);
    background-attachment: fixed;
    background-size: cover;
    background-position: center;
    color: var(--text);
    font-family: var(--font-stack);
    -webkit-font-smoothing: antialiased;
    min-height: 100vh;
    position: relative;
  }
  body::before {
    content: "";
    position: fixed;
    inset: 0;
    background: none;
    pointer-events: none;
    z-index: 0;
  }
  body > * { position: relative; z-index: 1; }
  .btn {
    border: 1px solid var(--border);
    background: var(--card-strong);
    color: var(--text);
    border-radius: 999px;
    padding: 7px 14px;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    box-shadow: var(--shadow-sm), inset 0 1px 0 var(--spec-top);
    transition: background 0.18s ease, transform 0.2s cubic-bezier(0.22, 1, 0.36, 1), border-color 0.18s ease;
  }
  .btn:hover { background: var(--card-strong); transform: translateY(-1px); }
  .btn:active { transform: scale(0.96); }
  .btn.primary {
    background: var(--accent);
    border-color: rgba(255, 255, 255, 0.22);
    color: #fff;
  }
  .btn.danger { color: var(--danger); }
  .btn.danger.confirm {
    background: var(--danger);
    border-color: var(--danger);
    color: #fff;
  }
  .input, select, textarea {
    background: var(--surface);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 8px 12px;
    font-size: 13px;
    outline: none;
    font-family: inherit;
    box-shadow: inset 0 1px 0 var(--spec-top);
    transition: border-color 0.18s ease, box-shadow 0.2s ease;
  }
  .input:focus, select:focus, textarea:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  .topbar {
    position: sticky;
    top: 0;
    z-index: 10;
    height: 62px;
    background: var(--card);
    backdrop-filter: blur(28px) saturate(195%);
    -webkit-backdrop-filter: blur(28px) saturate(195%);
    border-bottom: 1px solid var(--divider);
    box-shadow: inset 0 -1px 0 var(--spec-top);
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 0 24px;
  }
  .topbar h1 {
    font-size: 19px;
    font-weight: 650;
    letter-spacing: -0.02em;
    white-space: nowrap;
  }
  .search-pill {
    flex: 1;
    max-width: 560px;
    height: 38px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 15px;
    border-radius: 999px;
    background: var(--surface);
    border: 1px solid var(--border);
    box-shadow: inset 0 1px 0 var(--spec-top);
  }
  .search-pill:focus-within {
    background: var(--card-strong);
    border-color: var(--accent);
    box-shadow: 0 0 0 3.5px var(--accent-soft);
  }
  .search-pill input {
    flex: 1;
    border: none;
    background: transparent;
    color: var(--text);
    outline: none;
    font-size: 13.5px;
  }
  .empty {
    text-align: center;
    padding: 52px 16px;
    color: var(--muted);
    font-size: 14px;
  }
  .toast {
    position: fixed;
    bottom: 22px;
    left: 50%;
    transform: translateX(-50%) translateY(16px);
    padding: 10px 18px;
    border-radius: 999px;
    background: var(--card-strong);
    backdrop-filter: blur(28px) saturate(200%);
    -webkit-backdrop-filter: blur(28px) saturate(200%);
    border: 1px solid var(--border);
    box-shadow: var(--shadow), inset 0 1px 0 var(--spec-top);
    font-size: 13px;
    font-weight: 500;
    color: var(--text);
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.24s ease, transform 0.28s cubic-bezier(0.22, 1, 0.36, 1);
    z-index: 100;
  }
  .toast.show { opacity: 1; transform: translateX(-50%) translateY(0); }
  .toast.error { color: var(--danger); border-color: rgba(255, 59, 48, 0.45); }
"##;

const TOAST_SCRIPT: &str = r##"
  let __toastTimer = null;
  window.__showToast = (msg, isError) => {
    let el = document.getElementById("ferrum-toast");
    if (!el) {
      el = document.createElement("div");
      el.id = "ferrum-toast";
      el.className = "toast";
      document.body.appendChild(el);
    }
    el.textContent = msg;
    el.className = "toast show" + (isError ? " error" : "");
    clearTimeout(__toastTimer);
    __toastTimer = setTimeout(() => el.classList.remove("show"), 3200);
  };
  window.__applyVisualTheme = (state) => {
    const root = document.documentElement;
    const s = state.settings || {};
    root.dataset.theme = s.theme || "system";
    if (state.palette) {
      root.style.setProperty("--accent", state.palette.accent);
      root.style.setProperty("--accent-2", state.palette.accent_secondary);
      root.style.setProperty("--glow", state.palette.glow);
    }
    if (typeof s.glass_blur === "number") {
      root.style.setProperty("--glass-blur", s.glass_blur + "px");
    }
    if (typeof s.glass_opacity === "number") {
      root.style.setProperty("--glass-alpha", (s.glass_opacity / 100).toFixed(2));
    }
    if (state.font_stack) {
      root.style.setProperty("--font-stack", state.font_stack);
    }
  };
"##;

/// Safari-inspired Liquid Glass Start Page (`about:home`).
pub fn home_page_html() -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="system">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Start Page</title>
<style>
{SHARED_CSS}
  body {{
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 44px 24px 72px;
  }}
  .top-links {{
    position: fixed;
    top: 16px;
    right: 20px;
    display: inline-flex;
    gap: 4px;
    padding: 4px;
    border-radius: 999px;
    background: var(--card);
    backdrop-filter: blur(26px) saturate(190%);
    -webkit-backdrop-filter: blur(26px) saturate(190%);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-sm), inset 0 1px 0 var(--spec-top);
  }}
  .top-links button {{
    background: transparent;
    border: none;
    color: var(--text);
    cursor: pointer;
    padding: 6px 12px;
    border-radius: 999px;
    font-size: 12.2px;
    font-weight: 500;
    transition: background 0.18s ease, transform 0.2s cubic-bezier(0.22, 1, 0.36, 1);
  }}
  .top-links button:hover {{ background: var(--hover); transform: translateY(-0.5px); }}
  .wrap {{
    width: 100%;
    max-width: 680px;
    display: flex;
    flex-direction: column;
    align-items: center;
  }}
  .brand {{
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    margin-bottom: 30px;
  }}
  .logo {{
    font-size: 46px;
    font-weight: 700;
    letter-spacing: -0.04em;
    color: var(--text);
    user-select: none;
  }}
  .reading-grid {{
    width: 100%;
    max-width: 820px;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
    margin-bottom: 30px;
  }}
  .rl-card {{
    display: flex;
    gap: 11px;
    align-items: center;
    padding: 12px;
    background: var(--card);
    backdrop-filter: blur(var(--glass-blur)) saturate(180%);
    -webkit-backdrop-filter: blur(var(--glass-blur)) saturate(180%);
    border: 1px solid var(--border);
    border-radius: 16px;
    box-shadow: var(--shadow-sm), inset 0 1px 0 var(--spec-top);
    cursor: pointer;
    transition: transform 0.2s ease, background 0.2s ease;
    text-align: left;
  }}
  .rl-card:hover {{ transform: translateY(-2px); background: var(--card-strong); }}
  .rl-icon {{
    width: 40px; height: 40px; border-radius: 10px;
    display: flex; align-items: center; justify-content: center;
    font-weight: 700; color: #fff; font-size: 14px; flex-shrink: 0;
  }}
  .rl-meta {{ min-width: 0; display: flex; flex-direction: column; gap: 2px; }}
  .rl-title {{ font-size: 12.5px; font-weight: 600; color: var(--text); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
  .rl-domain {{ font-size: 11px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
  .privacy-card {{
    width: 100%;
    max-width: 820px;
    display: grid;
    grid-template-columns: 1fr 1.35fr;
    gap: 18px;
    padding: 20px;
    background: var(--card);
    backdrop-filter: blur(var(--glass-blur)) saturate(180%);
    -webkit-backdrop-filter: blur(var(--glass-blur)) saturate(180%);
    border: 1px solid var(--border);
    border-radius: 20px;
    box-shadow: var(--shadow-sm), inset 0 1px 0 var(--spec-top);
    margin-bottom: 18px;
  }}
  .priv-left {{ display: flex; flex-direction: column; justify-content: space-between; gap: 10px; }}
  .priv-left p {{ font-size: 13.5px; color: var(--text); line-height: 1.4; }}
  .priv-more {{ background: none; border: none; color: var(--accent); font-size: 12.5px; font-weight: 500; cursor: pointer; padding: 0; text-align: left; }}
  .priv-right {{ display: flex; flex-direction: column; gap: 8px; }}
  .priv-sublabel {{ font-size: 11.5px; color: var(--muted); font-weight: 600; }}
  .priv-stats {{ display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }}
  .priv-box {{
    background: var(--card-strong);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 10px 12px;
  }}
  .priv-box.wide {{ grid-column: 1 / -1; }}
  .priv-box span {{ display: block; font-size: 11px; color: var(--muted); margin-bottom: 3px; }}
  .priv-box strong {{ font-size: 19px; font-weight: 700; color: var(--text); }}
  .priv-box.wide strong {{ font-size: 13px; font-weight: 600; line-height: 1.35; }}
  .sugg-list {{ display: flex; flex-direction: column; gap: 6px; max-height: 180px; overflow-y: auto; }}
  .sugg-item {{ display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 8px 10px; border-radius: 10px; background: var(--surface); border: 1px solid var(--border); font-size: 12.5px; }}
  @media (max-width: 720px) {{
    .reading-grid {{ grid-template-columns: 1fr; }}
    .privacy-card {{ grid-template-columns: 1fr; }}
  }}
  .subtitle {{
    font-size: 13.5px;
    color: var(--muted);
    font-weight: 500;
    letter-spacing: 0.01em;
  }}
  .search-box {{
    width: 100%;
    max-width: 620px;
    display: flex;
    align-items: center;
    gap: 12px;
    height: 54px;
    padding: 0 22px;
    background: var(--card-strong);
    backdrop-filter: blur(30px) saturate(200%);
    -webkit-backdrop-filter: blur(30px) saturate(200%);
    border: 1px solid var(--border);
    border-radius: 999px;
    box-shadow: var(--shadow), inset 0 1px 0 var(--spec-top);
    margin-bottom: 42px;
    transition: transform 0.25s cubic-bezier(0.22, 1, 0.36, 1), box-shadow 0.25s ease, border-color 0.2s ease;
  }}
  .search-box:focus-within {{
    border-color: var(--accent);
    box-shadow: 0 0 0 4px var(--accent-soft), var(--shadow), inset 0 1px 0 var(--spec-top);
    transform: scale(1.015);
  }}
  .search-box input {{
    flex: 1;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font-size: 15.5px;
  }}
  .search-box input::placeholder {{ color: var(--muted); }}
  .section-label {{
    width: 100%;
    max-width: 620px;
    font-size: 13px;
    font-weight: 650;
    color: var(--muted);
    letter-spacing: 0.02em;
    margin-bottom: 14px;
    padding-left: 6px;
  }}
  .shortcuts {{
    width: 100%;
    max-width: 620px;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 14px;
    margin-bottom: 30px;
  }}
  .tile {{
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    padding: 18px 8px 14px;
    border-radius: 22px;
    background: var(--card);
    backdrop-filter: blur(24px) saturate(185%);
    -webkit-backdrop-filter: blur(24px) saturate(185%);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-sm), inset 0 1px 0 var(--spec-top);
    color: var(--text);
    cursor: pointer;
    transition: transform 0.26s cubic-bezier(0.22, 1, 0.36, 1), box-shadow 0.26s ease, background 0.2s ease;
  }}
  .tile:hover {{
    background: var(--card-strong);
    box-shadow: var(--shadow), inset 0 1px 0 var(--spec-top);
    transform: translateY(-4px) scale(1.02);
  }}
  .tile:active {{ transform: translateY(-1px) scale(0.98); }}
  .tile-remove {{
    position: absolute;
    top: 8px;
    right: 8px;
    width: 22px;
    height: 22px;
    border: 1px solid var(--border);
    border-radius: 50%;
    background: var(--card-strong);
    color: var(--muted);
    font-size: 13px;
    display: none;
    align-items: center;
    justify-content: center;
    cursor: pointer;
  }}
  .tile:hover .tile-remove {{ display: inline-flex; }}
  .tile-remove:hover {{ color: var(--danger); }}
  .tile-circle {{
    width: 56px;
    height: 56px;
    border-radius: 16px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 20px;
    font-weight: 700;
    color: #fff;
    box-shadow: 0 6px 16px rgba(15, 23, 42, 0.16), inset 0 1px 0 rgba(255, 255, 255, 0.42);
  }}
  .tile-circle.add {{
    background: var(--surface);
    color: var(--accent);
    font-size: 28px;
    font-weight: 400;
    border: 1px dashed var(--accent);
    box-shadow: none;
  }}
  .tile-label {{
    font-size: 12.5px;
    font-weight: 520;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .modal-backdrop {{
    position: fixed;
    inset: 0;
    background: rgba(15, 23, 42, 0.35);
    backdrop-filter: blur(10px);
    display: none;
    align-items: center;
    justify-content: center;
    z-index: 50;
  }}
  .modal-backdrop.open {{ display: flex; }}
  .modal {{
    width: 390px;
    max-width: 92vw;
    background: var(--card-strong);
    backdrop-filter: blur(32px) saturate(200%);
    border: 1px solid var(--border);
    border-radius: 22px;
    padding: 24px;
    box-shadow: var(--shadow), inset 0 1px 0 var(--spec-top);
    display: flex;
    flex-direction: column;
    gap: 14px;
  }}
  .modal h2 {{ font-size: 17px; font-weight: 650; }}
  .modal label {{ font-size: 12px; color: var(--muted); display: flex; flex-direction: column; gap: 5px; }}
  .modal-actions {{ display: flex; justify-content: flex-end; gap: 8px; margin-top: 6px; }}
  @media (max-width: 560px) {{
    .shortcuts {{ grid-template-columns: repeat(2, 1fr); }}
  }}
</style>
</head>
<body>
  <div class="top-links">
    <button type="button" onclick="nav('ferrum://bookmarks')">Bookmarks</button>
    <button type="button" onclick="nav('ferrum://privacy')">Privacy</button>
    <button type="button" onclick="nav('ferrum://history')">History</button>
    <button type="button" onclick="nav('ferrum://downloads')">Downloads</button>
    <button type="button" onclick="nav('ferrum://settings')">Settings</button>
  </div>

  <div class="wrap">
    <div class="brand">
      <div class="logo">Ferrum</div>
      <div class="subtitle">Private &middot; Fast &middot; Frosted Glass</div>
    </div>

    <form class="search-box" id="home-search">
      <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="var(--muted)" stroke-width="2.1" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>
      <input id="q" type="text" placeholder="Search the web or enter website name" autocomplete="off" autofocus />
    </form>

    <div class="section-label">Favorites</div>
    <div class="shortcuts" id="shortcuts"></div>

    <div class="section-label">Reading List</div>
    <div class="reading-grid" id="reading-list"></div>

    <div class="section-label">Privacy Report</div>
    <div class="privacy-card">
      <div class="priv-left">
        <div>
          <svg width="32" height="32" viewBox="0 0 24 24" fill="none" style="margin-bottom:8px">
            <path d="M12 2 4 5v6c0 5.25 3.4 9.74 8 11 4.6-1.26 8-5.75 8-11V5l-8-3z" fill="#e5f7ea" stroke="#248a3d" stroke-width="1.6"/>
            <path d="M12 2 4 5v6c0 5.25 3.4 9.74 8 11V2z" fill="#34c759"/>
          </svg>
          <p>Ferrum prevents trackers from profiling you.</p>
        </div>
        <button type="button" class="priv-more" onclick="nav('ferrum://privacy')">Show More</button>
      </div>
      <div class="priv-right">
        <div class="priv-sublabel">Last 30 days</div>
        <div class="priv-stats">
          <div class="priv-box">
            <span>Trackers prevented from profiling you</span>
            <strong id="pr-total">0</strong>
          </div>
          <div class="priv-box">
            <span>Websites that contacted trackers</span>
            <strong id="pr-pct">0%</strong>
          </div>
          <div class="priv-box wide">
            <span>Most contacted tracker</span>
            <strong id="pr-top">No cross-site trackers detected yet.</strong>
          </div>
        </div>
      </div>
    </div>
  </div>

  <div class="modal-backdrop" id="welcome-overlay">
    <div class="modal" style="width:460px">
      <h2>Welcome to Ferrum</h2>
      <p style="font-size:13px;color:var(--muted);line-height:1.45">Quickly customize your browser. These suggestions are only shown on your first launch.</p>
      <label>Appearance
        <select class="input" id="ob-theme">
          <option value="light">White Glass (Default)</option>
          <option value="dark">Dark Glass</option>
          <option value="system">Match System</option>
        </select>
      </label>
      <label>Search Engine
        <select class="input" id="ob-engine">
          <option value="duck_duck_go">DuckDuckGo</option>
          <option value="google">Google</option>
          <option value="brave">Brave Search</option>
          <option value="startpage">Startpage</option>
          <option value="ecosia">Ecosia</option>
          <option value="bing">Bing</option>
        </select>
      </label>
      <div style="display:flex;gap:14px;font-size:12.5px;color:var(--text)">
        <label style="flex-direction:row;align-items:center;gap:6px;cursor:pointer;color:var(--text)">
          <input type="checkbox" id="ob-trackers" checked /> Block trackers
        </label>
        <label style="flex-direction:row;align-items:center;gap:6px;cursor:pointer;color:var(--text)">
          <input type="checkbox" id="ob-https" /> HTTPS-Only mode
        </label>
      </div>
      <div style="font-size:12px;font-weight:600;color:var(--muted);margin-top:2px">Suggested Starter Sites</div>
      <div class="sugg-list" id="ob-suggestions"></div>
      <div class="modal-actions">
        <button type="button" class="btn" id="ob-skip">Skip</button>
        <button type="button" class="btn primary" id="ob-start">Get Started</button>
      </div>
    </div>
  </div>

  <div class="modal-backdrop" id="modal">
    <form class="modal" id="shortcut-form">
      <h2>Add Favorite</h2>
      <label>Name <input class="input" id="sc-title" required placeholder="e.g. Apple" /></label>
      <label>URL <input class="input" id="sc-url" required placeholder="https://example.com or ferrum://bookmarks" /></label>
      <div class="modal-actions">
        <button type="button" class="btn" id="sc-cancel">Cancel</button>
        <button type="submit" class="btn primary">Add</button>
      </div>
    </form>
  </div>

<script>
{TOAST_SCRIPT}
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  const nav = (url) => send({{ type: "page_navigate", url }});
  const GRADIENTS = [
    "linear-gradient(135deg,#007aff,#5ac8fa)",
    "linear-gradient(135deg,#5856d6,#af52de)",
    "linear-gradient(135deg,#ff2d55,#ff6b6b)",
    "linear-gradient(135deg,#ff9500,#ffcc00)",
    "linear-gradient(135deg,#34c759,#14b8a6)",
    "linear-gradient(135deg,#0ea5e9,#6366f1)",
    "linear-gradient(135deg,#ec4899,#f97316)",
    "linear-gradient(135deg,#1e293b,#475569)"
  ];
  const colorFor = (s) => {{
    let h = 0; for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) | 0;
    return GRADIENTS[Math.abs(h) % GRADIENTS.length];
  }};

  const shortcutsEl = document.getElementById("shortcuts");
  const modal = document.getElementById("modal");
  const q = document.getElementById("q");

  document.getElementById("home-search").addEventListener("submit", (e) => {{
    e.preventDefault();
    if (!q.value.trim()) return;
    nav(q.value.trim());
  }});

  document.getElementById("sc-cancel").addEventListener("click", () => modal.classList.remove("open"));
  document.getElementById("shortcut-form").addEventListener("submit", (e) => {{
    e.preventDefault();
    send({{
      type: "add_shortcut",
      title: document.getElementById("sc-title").value,
      url: document.getElementById("sc-url").value
    }});
    document.getElementById("sc-title").value = "";
    document.getElementById("sc-url").value = "";
    modal.classList.remove("open");
  }});

  window.__updatePageState = (state) => {{
    window.__applyVisualTheme(state);
    const s = state.settings || {{}};
    const topLinks = document.querySelector(".top-links");
    if (topLinks) {{
      topLinks.style.display = s.show_quick_links === false ? "none" : "inline-flex";
    }}
    const bgMap = {{
      clean: "",
      aurora: "",
      ocean: "linear-gradient(145deg, #0ea5e9 0%, #2563eb 55%, #0f172a 100%)",
      sunset: "linear-gradient(145deg, #fb7185 0%, #f97316 60%, #7c2d12 100%)",
      forest: "linear-gradient(145deg, #10b981 0%, #0d9488 55%, #0f172a 100%)",
      graphite: "linear-gradient(145deg, #334155 0%, #1e293b 55%, #0f172a 100%)"
    }};
    if (s.start_page_bg === "custom" && s.custom_bg_url) {{
      document.body.style.backgroundImage = 'url("' + s.custom_bg_url.replace(/"/g, '\\"') + '")';
    }} else if (bgMap[s.start_page_bg]) {{
      document.body.style.backgroundImage = bgMap[s.start_page_bg];
    }} else {{
      document.body.style.backgroundImage = "";
    }}
    const engine = s.search_engine || "duck_duck_go";
    const labels = {{
      duck_duck_go: "DuckDuckGo", google: "Google", bing: "Bing",
      brave: "Brave Search", startpage: "Startpage", ecosia: "Ecosia"
    }};
    q.placeholder = "Search " + (labels[engine] || "the web") + " or enter website name";

    shortcutsEl.innerHTML = "";
    (state.shortcuts || []).forEach((sc) => {{
      const tile = document.createElement("div");
      tile.className = "tile";
      tile.onclick = () => nav(sc.url);

      const rm = document.createElement("button");
      rm.type = "button";
      rm.className = "tile-remove";
      rm.textContent = "×";
      rm.title = "Remove favorite";
      rm.onclick = (ev) => {{ ev.stopPropagation(); send({{ type: "delete_shortcut", id: sc.id }}); }};

      const circle = document.createElement("div");
      circle.className = "tile-circle";
      circle.style.background = colorFor(sc.title || sc.url);
      circle.textContent = (sc.title || "W").trim().slice(0, 2).toUpperCase();

      const label = document.createElement("span");
      label.className = "tile-label";
      label.textContent = sc.title;

      tile.appendChild(rm);
      tile.appendChild(circle);
      tile.appendChild(label);
      shortcutsEl.appendChild(tile);
    }});

    const add = document.createElement("div");
    add.className = "tile";
    add.onclick = () => {{ modal.classList.add("open"); document.getElementById("sc-title").focus(); }};
    add.innerHTML = '<div class="tile-circle add">+</div><span class="tile-label">Add Favorite</span>';
    shortcutsEl.appendChild(add);

    const rlEl = document.getElementById("reading-list");
    rlEl.innerHTML = "";
    const rlItems = (state.bookmarks || []).slice(0, 6);
    if (!rlItems.length) {{
      rlEl.innerHTML = '<div class="rl-card" onclick="nav(\'ferrum://bookmarks\')"><div class="rl-icon" style="background:#007aff">+</div><div class="rl-meta"><div class="rl-title">Your Reading List is empty</div><div class="rl-domain">Add bookmarks to see them here</div></div></div>';
    }} else {{
      rlItems.forEach((bm) => {{
        const card = document.createElement("button");
        card.type = "button";
        card.className = "rl-card";
        card.onclick = () => nav(bm.url);
        const icon = document.createElement("div");
        icon.className = "rl-icon";
        icon.style.background = colorFor(bm.title || bm.url);
        icon.textContent = (bm.title || "W").trim().slice(0, 2).toUpperCase();
        const meta = document.createElement("div");
        meta.className = "rl-meta";
        const t = document.createElement("div");
        t.className = "rl-title";
        t.textContent = bm.title;
        const d = document.createElement("div");
        d.className = "rl-domain";
        d.textContent = bm.url.replace(/^https?:\/\//, "").replace(/^www\./, "").split("/")[0];
        meta.append(t, d);
        card.append(icon, meta);
        rlEl.appendChild(card);
      }});
    }}

    const pr = state.privacy || {{}};
    document.getElementById("pr-total").textContent = String(pr.total_blocked || 0);
    document.getElementById("pr-pct").textContent = String(pr.sites_with_trackers_pct || 0) + "%";
    document.getElementById("pr-top").textContent = pr.most_contacted_tracker
      ? pr.most_contacted_tracker + " was prevented from profiling you across " + (pr.most_contacted_sites || 1) + " website(s)."
      : "No cross-site trackers detected yet.";

    const welcome = document.getElementById("welcome-overlay");
    if (s.onboarding_completed === false && !welcome.dataset.dismissed) {{
      const list = document.getElementById("ob-suggestions");
      if (!list.dataset.filled) {{
        const defaults = [
          {{ title: "Wikipedia", url: "https://www.wikipedia.org" }},
          {{ title: "GitHub", url: "https://github.com" }},
          {{ title: "YouTube", url: "https://www.youtube.com" }},
          {{ title: "MDN Web Docs", url: "https://developer.mozilla.org" }},
          {{ title: "Hacker News", url: "https://news.ycombinator.com" }}
        ];
        defaults.forEach((item) => {{
          const row = document.createElement("label");
          row.className = "sugg-item";
          row.style.flexDirection = "row";
          row.innerHTML = '<span><strong>' + item.title + '</strong> <span style="color:var(--muted)">' + item.url.replace("https://", "") + '</span></span><input type="checkbox" checked data-title="' + item.title + '" data-url="' + item.url + '" />';
          list.appendChild(row);
        }});
        list.dataset.filled = "1";
      }}
      welcome.classList.add("open");
      document.getElementById("ob-skip").onclick = () => {{
        welcome.dataset.dismissed = "1";
        welcome.classList.remove("open");
        send({{ type: "complete_onboarding", suggestions: [], theme: document.getElementById("ob-theme").value, search_engine: document.getElementById("ob-engine").value, block_trackers: document.getElementById("ob-trackers").checked, https_only: document.getElementById("ob-https").checked }});
      }};
      document.getElementById("ob-start").onclick = () => {{
        const chosen = [];
        list.querySelectorAll("input[type=checkbox]:checked").forEach((chk) => {{
          chosen.push({{ title: chk.dataset.title, url: chk.dataset.url }});
        }});
        welcome.dataset.dismissed = "1";
        welcome.classList.remove("open");
        send({{ type: "complete_onboarding", suggestions: chosen, theme: document.getElementById("ob-theme").value, search_engine: document.getElementById("ob-engine").value, block_trackers: document.getElementById("ob-trackers").checked, https_only: document.getElementById("ob-https").checked }});
      }};
    }} else {{
      welcome.classList.remove("open");
    }}
  }};

  send({{ type: "page_ready" }});
</script>
</body>
</html>
"##
    )
}

/// Liquid Glass Bookmark Manager (`ferrum://bookmarks`).
pub fn bookmarks_page_html() -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="system">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Bookmarks</title>
<style>
{SHARED_CSS}
  .layout {{
    display: grid;
    grid-template-columns: 256px 1fr;
    min-height: calc(100vh - 62px);
  }}
  aside {{
    border-right: 1px solid var(--divider);
    padding: 18px 12px;
    background: var(--card);
    backdrop-filter: blur(26px) saturate(190%);
    -webkit-backdrop-filter: blur(26px) saturate(190%);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }}
  .folder-item {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 9px 14px;
    border-radius: 999px;
    cursor: pointer;
    font-size: 13.5px;
    color: var(--text);
    transition: background 0.18s ease, color 0.18s ease;
  }}
  .folder-item:hover {{ background: var(--hover); }}
  .folder-item.active {{ background: var(--accent-soft); color: var(--accent); font-weight: 600; }}
  .folder-del {{
    border: none; background: transparent; color: var(--muted); cursor: pointer;
    font-size: 15px; padding: 0 4px; border-radius: 6px;
  }}
  .folder-del:hover {{ color: var(--danger); }}
  .folder-add {{ display: flex; gap: 6px; margin-top: 12px; padding: 0 4px; }}
  .folder-add input {{ flex: 1; min-width: 0; border-radius: 999px; }}
  main {{ padding: 24px 32px; max-width: 980px; width: 100%; }}
  .actions-bar {{ display: flex; gap: 8px; flex-wrap: wrap; margin-bottom: 16px; }}
  .bm-card {{
    background: var(--card);
    backdrop-filter: blur(26px) saturate(190%);
    -webkit-backdrop-filter: blur(26px) saturate(190%);
    border: 1px solid var(--border);
    border-radius: 20px;
    box-shadow: var(--shadow), inset 0 1px 0 var(--spec-top);
    overflow: hidden;
  }}
  .bm-row {{
    display: flex; align-items: center; gap: 12px; padding: 12px 16px;
    border-bottom: 1px solid var(--divider);
    transition: background 0.16s ease;
  }}
  .bm-row:last-child {{ border-bottom: none; }}
  .bm-row:hover {{ background: var(--hover); }}
  .bm-meta {{ flex: 1; min-width: 0; cursor: pointer; }}
  .bm-title {{ font-size: 14px; font-weight: 560; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .bm-url {{ font-size: 12px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .bm-badge {{
    font-size: 11px; color: var(--accent); background: var(--accent-soft);
    padding: 3px 10px; border-radius: 999px; font-weight: 550;
  }}
  .row-btns {{ display: flex; gap: 4px; }}
  .row-btns .btn {{ padding: 5px 10px; font-size: 12px; }}
  .modal-backdrop {{
    position: fixed; inset: 0; background: rgba(15, 23, 42, 0.35); backdrop-filter: blur(10px);
    display: none; align-items: center; justify-content: center; z-index: 50;
  }}
  .modal-backdrop.open {{ display: flex; }}
  .modal {{
    width: 430px; max-width: 92vw; background: var(--card-strong);
    backdrop-filter: blur(32px) saturate(200%);
    border: 1px solid var(--border); border-radius: 22px; padding: 24px;
    display: flex; flex-direction: column; gap: 14px;
    box-shadow: var(--shadow), inset 0 1px 0 var(--spec-top);
  }}
  .modal h2 {{ font-size: 17px; font-weight: 650; }}
  .modal label {{ font-size: 12px; color: var(--muted); display: flex; flex-direction: column; gap: 5px; }}
  .modal-actions {{ display: flex; justify-content: flex-end; gap: 8px; }}
</style>
</head>
<body>
  <div class="topbar">
    <h1>Bookmarks</h1>
    <div class="search-pill"><input id="search" type="text" placeholder="Search bookmarks..." /></div>
    <button class="btn primary" id="btn-add">+ Add Bookmark</button>
  </div>

  <div class="layout">
    <aside>
      <div id="folders"></div>
      <form class="folder-add" id="folder-form">
        <input class="input" id="new-folder" placeholder="New folder..." />
        <button class="btn" type="submit">+</button>
      </form>
    </aside>

    <main>
      <div class="actions-bar">
        <button class="btn" id="btn-export">Export JSON</button>
        <button class="btn" id="btn-import">Import JSON</button>
      </div>
      <div class="bm-card" id="bm-list"></div>
    </main>
  </div>

  <div class="modal-backdrop" id="bm-modal">
    <form class="modal" id="bm-form">
      <h2 id="bm-modal-title">Add bookmark</h2>
      <input type="hidden" id="bm-id" />
      <label>Title <input class="input" id="bm-title" required placeholder="Page title" /></label>
      <label>URL <input class="input" id="bm-url" required placeholder="https://example.com" /></label>
      <label>Folder <select id="bm-folder"></select></label>
      <div class="modal-actions">
        <button type="button" class="btn" id="bm-cancel">Cancel</button>
        <button type="submit" class="btn primary">Save</button>
      </div>
    </form>
  </div>

  <div class="modal-backdrop" id="io-modal">
    <div class="modal">
      <h2 id="io-title">Bookmarks JSON</h2>
      <textarea id="io-text" rows="10" placeholder="Paste exported bookmarks JSON here..."></textarea>
      <div class="modal-actions">
        <button type="button" class="btn" id="io-close">Close</button>
        <button type="button" class="btn primary" id="io-apply">Import</button>
      </div>
    </div>
  </div>

<script>
{TOAST_SCRIPT}
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  let appState = {{ bookmarks: [], folders: ["Bookmarks Bar"], settings: {{ theme: "system" }} }};
  let activeFolder = "ALL";

  const foldersEl = document.getElementById("folders");
  const listEl = document.getElementById("bm-list");
  const searchEl = document.getElementById("search");
  const modal = document.getElementById("bm-modal");
  const ioModal = document.getElementById("io-modal");
  const ioText = document.getElementById("io-text");
  const ioApply = document.getElementById("io-apply");

  searchEl.addEventListener("input", render);
  document.getElementById("btn-add").onclick = () => openModal(null);
  document.getElementById("bm-cancel").onclick = () => modal.classList.remove("open");
  document.getElementById("io-close").onclick = () => ioModal.classList.remove("open");

  document.getElementById("folder-form").addEventListener("submit", (e) => {{
    e.preventDefault();
    const name = document.getElementById("new-folder").value.trim();
    if (!name) return;
    send({{ type: "add_folder", name }});
    document.getElementById("new-folder").value = "";
  }});

  document.getElementById("bm-form").addEventListener("submit", (e) => {{
    e.preventDefault();
    const id = document.getElementById("bm-id").value;
    const payload = {{
      title: document.getElementById("bm-title").value,
      url: document.getElementById("bm-url").value,
      folder: document.getElementById("bm-folder").value
    }};
    if (id) {{
      send({{ type: "update_bookmark", id: Number(id), ...payload }});
    }} else {{
      send({{ type: "add_bookmark", ...payload }});
    }}
    modal.classList.remove("open");
  }});

  document.getElementById("btn-export").onclick = () => {{
    document.getElementById("io-title").textContent = "Export Bookmarks (JSON)";
    ioText.value = JSON.stringify(appState.bookmarks || [], null, 2);
    ioApply.style.display = "none";
    ioModal.classList.add("open");
    ioText.select();
  }};

  document.getElementById("btn-import").onclick = () => {{
    document.getElementById("io-title").textContent = "Import Bookmarks (JSON)";
    ioText.value = "";
    ioApply.style.display = "inline-block";
    ioModal.classList.add("open");
    ioText.focus();
  }};

  ioApply.onclick = () => {{
    send({{ type: "import_bookmarks", json: ioText.value }});
    ioModal.classList.remove("open");
  }};

  function openModal(bm) {{
    document.getElementById("bm-modal-title").textContent = bm ? "Edit bookmark" : "Add bookmark";
    document.getElementById("bm-id").value = bm ? bm.id : "";
    document.getElementById("bm-title").value = bm ? bm.title : "";
    document.getElementById("bm-url").value = bm ? bm.url : "";
    const sel = document.getElementById("bm-folder");
    sel.innerHTML = "";
    (appState.folders || ["Bookmarks Bar"]).forEach((f) => {{
      const opt = document.createElement("option");
      opt.value = f; opt.textContent = f;
      if ((bm && bm.folder === f) || (!bm && f === (activeFolder === "ALL" ? "Bookmarks Bar" : activeFolder))) {{
        opt.selected = true;
      }}
      sel.appendChild(opt);
    }});
    modal.classList.add("open");
    document.getElementById("bm-title").focus();
  }}

  function render() {{
    window.__applyVisualTheme(appState);

    foldersEl.innerHTML = "";
    const allItem = document.createElement("div");
    allItem.className = "folder-item" + (activeFolder === "ALL" ? " active" : "");
    allItem.textContent = "All Bookmarks (" + (appState.bookmarks || []).length + ")";
    allItem.onclick = () => {{ activeFolder = "ALL"; render(); }};
    foldersEl.appendChild(allItem);

    (appState.folders || []).forEach((f) => {{
      const count = (appState.bookmarks || []).filter((b) => b.folder === f).length;
      const item = document.createElement("div");
      item.className = "folder-item" + (activeFolder === f ? " active" : "");
      const label = document.createElement("span");
      label.textContent = f + " (" + count + ")";
      item.appendChild(label);
      item.onclick = () => {{ activeFolder = f; render(); }};
      if (f !== "Bookmarks Bar") {{
        const del = document.createElement("button");
        del.className = "folder-del";
        del.textContent = "×";
        del.title = "Delete folder (moves items to Bookmarks Bar)";
        del.onclick = (ev) => {{
          ev.stopPropagation();
          send({{ type: "delete_folder", name: f }});
          if (activeFolder === f) activeFolder = "ALL";
        }};
        item.appendChild(del);
      }}
      foldersEl.appendChild(item);
    }});

    const q = searchEl.value.trim().toLowerCase();
    const filtered = (appState.bookmarks || []).filter((b) => {{
      if (activeFolder !== "ALL" && b.folder !== activeFolder) return false;
      if (!q) return true;
      return b.title.toLowerCase().includes(q) || b.url.toLowerCase().includes(q) || b.folder.toLowerCase().includes(q);
    }});

    listEl.innerHTML = "";
    if (!filtered.length) {{
      listEl.innerHTML = '<div class="empty">No bookmarks found.</div>';
      return;
    }}
    filtered.forEach((bm) => {{
      const row = document.createElement("div");
      row.className = "bm-row";

      const meta = document.createElement("div");
      meta.className = "bm-meta";
      meta.onclick = () => send({{ type: "page_navigate", url: bm.url }});
      meta.innerHTML = '<div class="bm-title"></div><div class="bm-url"></div>';
      meta.querySelector(".bm-title").textContent = bm.title;
      meta.querySelector(".bm-url").textContent = bm.url;

      const badge = document.createElement("span");
      badge.className = "bm-badge";
      badge.textContent = bm.folder;

      const btns = document.createElement("div");
      btns.className = "row-btns";
      const up = document.createElement("button"); up.className = "btn"; up.textContent = "↑"; up.title = "Move up";
      up.onclick = () => send({{ type: "move_bookmark", id: bm.id, delta: -1, folder: activeFolder === "ALL" ? null : activeFolder }});
      const dn = document.createElement("button"); dn.className = "btn"; dn.textContent = "↓"; dn.title = "Move down";
      dn.onclick = () => send({{ type: "move_bookmark", id: bm.id, delta: 1, folder: activeFolder === "ALL" ? null : activeFolder }});
      const edit = document.createElement("button"); edit.className = "btn"; edit.textContent = "Edit";
      edit.onclick = () => openModal(bm);
      const del = document.createElement("button"); del.className = "btn danger"; del.textContent = "Delete";
      del.onclick = () => send({{ type: "delete_bookmark", id: bm.id }});

      btns.append(up, dn, edit, del);
      row.append(meta, badge, btns);
      listEl.appendChild(row);
    }});
  }}

  window.__updatePageState = (state) => {{ appState = state; render(); }};
  send({{ type: "page_ready" }});
</script>
</body>
</html>
"##
    )
}

/// Liquid Glass History page (`ferrum://history`).
pub fn history_page_html() -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="system">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>History</title>
<style>
{SHARED_CSS}
  main {{ max-width: 860px; margin: 26px auto; padding: 0 22px; }}
  .card {{
    background: var(--card);
    backdrop-filter: blur(26px) saturate(190%);
    -webkit-backdrop-filter: blur(26px) saturate(190%);
    border: 1px solid var(--border);
    border-radius: 20px;
    box-shadow: var(--shadow), inset 0 1px 0 var(--spec-top);
    overflow: hidden;
  }}
  .row {{ display: flex; align-items: center; gap: 14px; padding: 12px 16px; border-bottom: 1px solid var(--divider); }}
  .row:last-child {{ border-bottom: none; }}
  .row:hover {{ background: var(--hover); }}
  .time {{ font-size: 12px; color: var(--muted); min-width: 70px; font-variant-numeric: tabular-nums; }}
  .meta {{ flex: 1; min-width: 0; cursor: pointer; }}
  .title {{ font-size: 14px; font-weight: 560; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .url {{ font-size: 12px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
</style>
</head>
<body>
  <div class="topbar">
    <h1>History</h1>
    <div class="search-pill"><input id="search" placeholder="Search history..." /></div>
    <button class="btn danger" id="btn-clear">Clear history</button>
  </div>
  <main><div class="card" id="list"></div></main>
<script>
{TOAST_SCRIPT}
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  let appState = {{ history: [], settings: {{ theme: "system" }} }};
  const search = document.getElementById("search");
  const list = document.getElementById("list");
  const btnClear = document.getElementById("btn-clear");
  let clearArmed = false;
  let clearTimer = null;

  search.addEventListener("input", render);
  btnClear.onclick = () => {{
    if (!clearArmed) {{
      clearArmed = true;
      btnClear.classList.add("confirm");
      btnClear.textContent = "Click again to confirm";
      clearTimeout(clearTimer);
      clearTimer = setTimeout(() => {{
        clearArmed = false;
        btnClear.classList.remove("confirm");
        btnClear.textContent = "Clear history";
      }}, 3500);
      return;
    }}
    clearArmed = false;
    clearTimeout(clearTimer);
    btnClear.classList.remove("confirm");
    btnClear.textContent = "Clear history";
    send({{ type: "clear_history" }});
    window.__showToast("Browsing history cleared", false);
  }};

  function fmt(ts) {{
    if (!ts) return "";
    const d = new Date(ts * 1000);
    return d.toLocaleTimeString([], {{ hour: "2-digit", minute: "2-digit" }});
  }}

  function render() {{
    window.__applyVisualTheme(appState);
    const q = search.value.trim().toLowerCase();
    const items = (appState.history || []).filter((h) => !q || h.title.toLowerCase().includes(q) || h.url.toLowerCase().includes(q));
    list.innerHTML = "";
    if (!items.length) {{
      list.innerHTML = '<div class="empty">Your browsing history appears here.</div>';
      return;
    }}
    items.forEach((h) => {{
      const row = document.createElement("div");
      row.className = "row";
      const time = document.createElement("span");
      time.className = "time"; time.textContent = fmt(h.visited_at);
      const meta = document.createElement("div");
      meta.className = "meta";
      meta.onclick = () => send({{ type: "page_navigate", url: h.url }});
      meta.innerHTML = '<div class="title"></div><div class="url"></div>';
      meta.querySelector(".title").textContent = h.title;
      meta.querySelector(".url").textContent = h.url;
      const del = document.createElement("button");
      del.className = "btn"; del.textContent = "Remove";
      del.onclick = () => send({{ type: "delete_history", id: h.id }});
      row.append(time, meta, del);
      list.appendChild(row);
    }});
  }}
  window.__updatePageState = (state) => {{ appState = state; render(); }};
  send({{ type: "page_ready" }});
</script>
</body>
</html>
"##
    )
}

/// Liquid Glass Downloads page (`ferrum://downloads`).
pub fn downloads_page_html() -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="system">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Downloads</title>
<style>
{SHARED_CSS}
  main {{ max-width: 820px; margin: 26px auto; padding: 0 22px; display: flex; flex-direction: column; gap: 12px; }}
  .dl-card {{
    background: var(--card);
    backdrop-filter: blur(26px) saturate(190%);
    -webkit-backdrop-filter: blur(26px) saturate(190%);
    border: 1px solid var(--border);
    border-radius: 20px;
    padding: 16px 20px;
    box-shadow: var(--shadow-sm), inset 0 1px 0 var(--spec-top);
    display: flex; flex-direction: column; gap: 5px;
  }}
  .dl-head {{ display: flex; align-items: center; justify-content: space-between; gap: 12px; }}
  .dl-name {{ font-size: 15px; font-weight: 600; }}
  .dl-url {{ font-size: 12px; color: var(--muted); word-break: break-all; }}
  .dl-status {{ font-size: 11px; font-weight: 650; padding: 3px 10px; border-radius: 999px; background: var(--surface); }}
  .dl-status.completed {{ color: var(--success); }}
  .dl-status.failed {{ color: var(--danger); }}
  .dl-status.downloading {{ color: var(--accent); }}
</style>
</head>
<body>
  <div class="topbar">
    <h1>Downloads</h1>
    <div style="flex:1"></div>
    <button class="btn" id="btn-clear">Clear all</button>
  </div>
  <main id="list"></main>
<script>
{TOAST_SCRIPT}
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  const list = document.getElementById("list");
  document.getElementById("btn-clear").onclick = () => send({{ type: "clear_downloads" }});

  window.__updatePageState = (state) => {{
    window.__applyVisualTheme(state);
    const items = state.downloads || [];
    list.innerHTML = "";
    if (!items.length) {{
      list.innerHTML = '<div class="empty">Files you download appear here.</div>';
      return;
    }}
    items.forEach((d) => {{
      const card = document.createElement("div");
      card.className = "dl-card";
      const head = document.createElement("div");
      head.className = "dl-head";
      const name = document.createElement("div");
      name.className = "dl-name"; name.textContent = d.filename;
      const status = document.createElement("span");
      status.className = "dl-status " + d.status; status.textContent = d.status.toUpperCase();
      head.append(name, status);
      const url = document.createElement("div");
      url.className = "dl-url"; url.textContent = d.url;
      const path = document.createElement("div");
      path.className = "dl-url"; path.textContent = d.path;
      card.append(head, url, path);
      list.appendChild(card);
    }});
  }};
  send({{ type: "page_ready" }});
</script>
</body>
</html>
"##
    )
}

/// Apple Settings-inspired Liquid Glass Settings page (`ferrum://settings`).
pub fn settings_page_html() -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="system">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Settings</title>
<style>
{SHARED_CSS}
  main {{ max-width: 740px; margin: 28px auto; padding: 0 22px; display: flex; flex-direction: column; gap: 22px; }}
  h2 {{ font-size: 12.5px; font-weight: 650; text-transform: uppercase; letter-spacing: 0.04em; color: var(--muted); margin-bottom: 8px; padding-left: 8px; }}
  .card {{
    background: var(--card);
    backdrop-filter: blur(26px) saturate(190%);
    -webkit-backdrop-filter: blur(26px) saturate(190%);
    border: 1px solid var(--border);
    border-radius: 20px;
    box-shadow: var(--shadow), inset 0 1px 0 var(--spec-top);
    overflow: hidden;
  }}
  .row {{ display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 15px 20px; border-bottom: 1px solid var(--divider); }}
  .row:last-child {{ border-bottom: none; }}
  .row .label {{ display: flex; flex-direction: column; gap: 2px; }}
  .row strong {{ font-size: 14px; font-weight: 560; }}
  .row span {{ font-size: 12px; color: var(--muted); }}
  .home-input {{ width: 220px; border-radius: 999px; }}
</style>
</head>
<body>
  <div class="topbar"><h1>Settings</h1></div>
  <main>
    <section>
      <h2>Appearance &amp; Liquid Glass</h2>
      <div class="card">
        <div class="row">
          <div class="label"><strong>Theme</strong><span>Choose Light, Dark, or follow system</span></div>
          <select id="theme">
            <option value="system">System default</option>
            <option value="light">Light Glass</option>
            <option value="dark">Dark Glass</option>
          </select>
        </div>
        <div class="row">
          <div class="label"><strong>Adapt to Windows wallpaper</strong><span>Match Liquid Glass tint to your desktop theme</span></div>
          <div style="display:flex;align-items:center;gap:8px;">
            <span id="palette-swatch" style="width:18px;height:18px;border-radius:50%;border:1px solid var(--border);display:inline-block;"></span>
            <button type="button" class="btn" id="sync-palette">Sync</button>
            <input type="checkbox" id="adaptive-theme" />
          </div>
        </div>
        <div class="row">
          <div class="label"><strong>Custom accent color</strong><span>Used when wallpaper auto-adapt is turned off</span></div>
          <input type="color" id="accent-color" value="#007aff" style="width:42px;height:30px;border:none;background:transparent;cursor:pointer;" />
        </div>
        <div class="row">
          <div class="label"><strong>Glass blur</strong><span id="blur-label">32 px</span></div>
          <input type="range" id="glass-blur" min="8" max="56" step="2" style="width:180px;" />
        </div>
        <div class="row">
          <div class="label"><strong>Glass frost opacity</strong><span id="opacity-label">72%</span></div>
          <input type="range" id="glass-opacity" min="16" max="85" step="1" style="width:180px;" />
        </div>
        <div class="row">
          <div class="label"><strong>Font family</strong><span>Uses SF Pro if installed on Windows</span></div>
          <select id="font-family">
            <option value="sf_pro">SF Pro (Apple)</option>
            <option value="inter">Inter</option>
            <option value="system">System Default</option>
          </select>
        </div>
        <div class="row">
          <div class="label"><strong>Toolbar density</strong><span>Adjust tab and button spacing</span></div>
          <select id="density">
            <option value="comfortable">Comfortable</option>
            <option value="compact">Compact</option>
          </select>
        </div>
        <div class="row">
          <div class="label"><strong>Show Favorites bar</strong><span>Display bookmarks beneath the tab strip</span></div>
          <input type="checkbox" id="bm-bar" />
        </div>
      </div>
    </section>

    <section>
      <h2>Start Page</h2>
      <div class="card">
        <div class="row">
          <div class="label"><strong>Background style</strong><span>Gradient preset or custom wallpaper image URL</span></div>
          <select id="start-bg">
            <option value="clean">White Glass (Default)</option>
            <option value="aurora">Aurora</option>
            <option value="ocean">Ocean</option>
            <option value="sunset">Sunset</option>
            <option value="forest">Forest</option>
            <option value="graphite">Graphite</option>
            <option value="custom">Custom Image URL</option>
          </select>
        </div>
        <div class="row">
          <div class="label"><strong>Custom background URL</strong><span>Direct HTTPS image URL for Start Page</span></div>
          <input class="input home-input" id="custom-bg-url" placeholder="https://..." />
        </div>
        <div class="row">
          <div class="label"><strong>Show quick links</strong><span>Show top-right shortcuts on Start Page</span></div>
          <input type="checkbox" id="show-quick-links" />
        </div>
      </div>
    </section>

    <section>
      <h2>Privacy &amp; Security</h2>
      <div class="card">
        <div class="row">
          <div class="label"><strong>Prevent cross-site tracking</strong><span>Blocks known ad and analytics tracker domains</span></div>
          <input type="checkbox" id="block-trackers" />
        </div>
        <div class="row">
          <div class="label"><strong>Strip URL tracking parameters</strong><span>Removes utm_*, fbclid, gclid, and similar tags</span></div>
          <input type="checkbox" id="strip-params" />
        </div>
        <div class="row">
          <div class="label"><strong>HTTPS-Only mode</strong><span>Automatically upgrades external HTTP links to HTTPS</span></div>
          <input type="checkbox" id="https-only" />
        </div>
        <div class="row">
          <div class="label"><strong>Do Not Track &amp; Global Privacy Control</strong><span>Signals websites not to sell or share your data</span></div>
          <input type="checkbox" id="send-dnt" />
        </div>
        <div class="row">
          <div class="label"><strong>Privacy Report</strong><span>Inspect blocked trackers and websites</span></div>
          <button type="button" class="btn" id="open-privacy">Open Report</button>
        </div>
      </div>
    </section>

    <section>
      <h2>General</h2>
      <div class="card">
        <div class="row">
          <div class="label"><strong>Search engine</strong><span>Used when typing queries in the Smart Search Field</span></div>
          <select id="engine">
            <option value="duck_duck_go">DuckDuckGo</option>
            <option value="google">Google</option>
            <option value="bing">Bing</option>
            <option value="brave">Brave Search</option>
            <option value="startpage">Startpage</option>
            <option value="ecosia">Ecosia</option>
          </select>
        </div>
        <div class="row">
          <div class="label"><strong>Home page</strong><span>Opened when clicking the Home button</span></div>
          <input class="input home-input" id="home-url" placeholder="about:home" />
        </div>
        <div class="row">
          <div class="label"><strong>Default zoom</strong><span id="zoom-label">100%</span></div>
          <input type="range" id="default-zoom" min="50" max="200" step="10" style="width:180px;" />
        </div>
      </div>
    </section>

    <section>
      <h2>Privacy &amp; Data</h2>
      <div class="card">
        <div class="row">
          <div class="label"><strong>Clear browsing history</strong><span>Remove all saved visited URLs</span></div>
          <button class="btn danger" id="clear-history">Clear history</button>
        </div>
        <div class="row">
          <div class="label"><strong>Reset bookmarks</strong><span>Restore default Favorites</span></div>
          <button class="btn danger" id="reset-bm">Reset</button>
        </div>
      </div>
    </section>
  </main>

<script>
{TOAST_SCRIPT}
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  const themeSel = document.getElementById("theme");
  const engineSel = document.getElementById("engine");
  const bmBarChk = document.getElementById("bm-bar");
  const homeUrl = document.getElementById("home-url");
  const adaptiveChk = document.getElementById("adaptive-theme");
  const accentInput = document.getElementById("accent-color");
  const paletteSwatch = document.getElementById("palette-swatch");
  const blurRange = document.getElementById("glass-blur");
  const blurLabel = document.getElementById("blur-label");
  const opacityRange = document.getElementById("glass-opacity");
  const opacityLabel = document.getElementById("opacity-label");
  const fontSel = document.getElementById("font-family");
  const densitySel = document.getElementById("density");
  const startBgSel = document.getElementById("start-bg");
  const customBgUrl = document.getElementById("custom-bg-url");
  const quickLinksChk = document.getElementById("show-quick-links");
  const blockTrackersChk = document.getElementById("block-trackers");
  const stripParamsChk = document.getElementById("strip-params");
  const httpsOnlyChk = document.getElementById("https-only");
  const sendDntChk = document.getElementById("send-dnt");
  document.getElementById("open-privacy").onclick = () => send({{ type: "page_navigate", url: "ferrum://privacy" }});
  const zoomRange = document.getElementById("default-zoom");
  const zoomLabel = document.getElementById("zoom-label");

  const save = () => {{
    blurLabel.textContent = blurRange.value + " px";
    opacityLabel.textContent = opacityRange.value + "%";
    zoomLabel.textContent = zoomRange.value + "%";
    send({{
      type: "update_settings",
      theme: themeSel.value,
      search_engine: engineSel.value,
      show_bookmarks_bar: bmBarChk.checked,
      home_url: homeUrl.value.trim() || "about:home",
      default_zoom: Number(zoomRange.value) / 100,
      adaptive_theme: adaptiveChk.checked,
      accent_color: accentInput.value,
      glass_blur: Number(blurRange.value),
      glass_opacity: Number(opacityRange.value),
      density: densitySel.value,
      font_family: fontSel.value,
      start_page_bg: startBgSel.value,
      custom_bg_url: customBgUrl.value.trim(),
      show_quick_links: quickLinksChk.checked,
      block_trackers: blockTrackersChk.checked,
      strip_tracking_params: stripParamsChk.checked,
      https_only: httpsOnlyChk.checked,
      send_dnt: sendDntChk.checked
    }});
    window.__showToast("Settings saved", false);
  }};

  [themeSel, engineSel, bmBarChk, homeUrl, adaptiveChk, accentInput, blurRange, opacityRange, fontSel, densitySel, startBgSel, customBgUrl, quickLinksChk, zoomRange, blockTrackersChk, stripParamsChk, httpsOnlyChk, sendDntChk].forEach((el) => {{
    el.onchange = save;
  }});
  document.getElementById("sync-palette").onclick = () => send({{ type: "refresh_palette" }});

  function armConfirm(btn, label, onConfirm) {{
    let armed = false;
    let timer = null;
    btn.onclick = () => {{
      if (!armed) {{
        armed = true;
        btn.classList.add("confirm");
        btn.textContent = "Confirm";
        clearTimeout(timer);
        timer = setTimeout(() => {{
          armed = false;
          btn.classList.remove("confirm");
          btn.textContent = label;
        }}, 3500);
        return;
      }}
      armed = false;
      clearTimeout(timer);
      btn.classList.remove("confirm");
      btn.textContent = label;
      onConfirm();
    }};
  }}

  armConfirm(document.getElementById("clear-history"), "Clear history", () => {{
    send({{ type: "clear_history" }});
    window.__showToast("History cleared", false);
  }});
  armConfirm(document.getElementById("reset-bm"), "Reset", () => {{
    send({{ type: "reset_bookmarks" }});
    window.__showToast("Bookmarks reset to defaults", false);
  }});

  window.__updatePageState = (state) => {{
    window.__applyVisualTheme(state);
    const s = state.settings || {{}};
    themeSel.value = s.theme || "light";
    engineSel.value = s.search_engine || "duck_duck_go";
    bmBarChk.checked = !!s.show_bookmarks_bar;
    adaptiveChk.checked = !!s.adaptive_theme;
    accentInput.value = (s.accent_color || "#007aff");
    accentInput.disabled = adaptiveChk.checked;
    paletteSwatch.style.background = (state.palette && state.palette.accent) || "#007aff";
    blurRange.value = String(s.glass_blur || 32);
    blurLabel.textContent = blurRange.value + " px";
    opacityRange.value = String(s.glass_opacity || 72);
    opacityLabel.textContent = opacityRange.value + "%";
    fontSel.value = s.font_family || "sf_pro";
    densitySel.value = s.density || "comfortable";
    startBgSel.value = s.start_page_bg || "clean";
    quickLinksChk.checked = s.show_quick_links !== false;
    blockTrackersChk.checked = s.block_trackers !== false;
    stripParamsChk.checked = s.strip_tracking_params !== false;
    httpsOnlyChk.checked = !!s.https_only;
    sendDntChk.checked = s.send_dnt !== false;
    const zPct = Math.round((s.default_zoom || 1.0) * 100);
    zoomRange.value = String(zPct);
    zoomLabel.textContent = zPct + "%";
    if (document.activeElement !== homeUrl) {{
      homeUrl.value = s.home_url || "about:home";
    }}
    if (document.activeElement !== customBgUrl) {{
      customBgUrl.value = s.custom_bg_url || "";
    }}
  }};
  send({{ type: "page_ready" }});
</script>
</body>
</html>
"##
    )
}

/// Safari-inspired Privacy Report (`ferrum://privacy`).
pub fn privacy_page_html() -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="light">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Privacy Report</title>
<style>
{SHARED_CSS}
  .page {{ max-width: 820px; margin: 0 auto; padding: 34px 26px 60px; }}
  .header {{ display: flex; align-items: center; justify-content: space-between; gap: 12px; margin-bottom: 18px; }}
  .header h1 {{ font-size: 26px; font-weight: 700; letter-spacing: -0.02em; }}
  .subtitle {{ color: var(--muted); font-size: 13.5px; margin-bottom: 20px; }}
  .stats {{ display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin-bottom: 16px; }}
  .stat-card {{
    background: var(--card);
    backdrop-filter: blur(var(--glass-blur)) saturate(180%);
    -webkit-backdrop-filter: blur(var(--glass-blur)) saturate(180%);
    border: 1px solid var(--border);
    border-radius: 16px;
    padding: 16px 18px;
    box-shadow: var(--shadow-sm), inset 0 1px 0 var(--spec-top);
  }}
  .stat-card.wide {{ grid-column: 1 / -1; }}
  .stat-card span {{ display: block; font-size: 12px; color: var(--muted); margin-bottom: 6px; }}
  .stat-card strong {{ font-size: 28px; font-weight: 700; }}
  .stat-card.wide strong {{ font-size: 15px; font-weight: 600; }}
  .seg {{
    display: inline-flex;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 999px;
    padding: 3px;
    margin-bottom: 14px;
  }}
  .seg button {{
    border: none; background: transparent; color: var(--muted);
    font-size: 12.5px; font-weight: 600; padding: 6px 18px;
    border-radius: 999px; cursor: pointer;
  }}
  .seg button.active {{ background: var(--card-strong); color: var(--text); box-shadow: var(--shadow-sm); }}
  .list-card {{
    background: var(--card);
    backdrop-filter: blur(var(--glass-blur)) saturate(180%);
    border: 1px solid var(--border);
    border-radius: 18px;
    overflow: hidden;
    box-shadow: var(--shadow-sm), inset 0 1px 0 var(--spec-top);
  }}
  .item {{ padding: 12px 16px; border-bottom: 1px solid var(--divider); }}
  .item:last-child {{ border-bottom: none; }}
  .item-top {{ display: flex; justify-content: space-between; font-size: 13px; font-weight: 600; margin-bottom: 6px; }}
  .bar {{ height: 6px; border-radius: 999px; background: var(--hover); overflow: hidden; }}
  .bar > div {{ height: 100%; background: #34c759; border-radius: 999px; }}
  .empty {{ padding: 28px; text-align: center; color: var(--muted); font-size: 13px; }}
</style>
</head>
<body>
  <div class="page">
    <div class="header">
      <h1>Privacy Report</h1>
      <div style="display:flex;gap:8px">
        <button type="button" class="btn" onclick="send({{ type: 'page_navigate', url: 'about:home' }})">Done</button>
        <button type="button" class="btn danger" id="clear-priv">Clear Report</button>
      </div>
    </div>
    <p class="subtitle">Ferrum prevents cross-site trackers from following you across websites.</p>

    <div class="stats">
      <div class="stat-card">
        <span>Trackers prevented from profiling you</span>
        <strong id="p-total">0</strong>
      </div>
      <div class="stat-card">
        <span>Websites that contacted trackers</span>
        <strong id="p-pct">0%</strong>
      </div>
      <div class="stat-card wide">
        <span>Most contacted tracker</span>
        <strong id="p-top">No cross-site trackers detected yet.</strong>
      </div>
    </div>

    <div class="seg">
      <button type="button" id="tab-sites" class="active">Websites</button>
      <button type="button" id="tab-trackers">Trackers</button>
    </div>

    <div class="list-card" id="priv-list"></div>
  </div>
<script>
{TOAST_SCRIPT}
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  let mode = "sites";
  let lastData = {{}};
  const listEl = document.getElementById("priv-list");
  const tabSites = document.getElementById("tab-sites");
  const tabTrackers = document.getElementById("tab-trackers");

  function render() {{
    listEl.innerHTML = "";
    const rows = mode === "sites" ? (lastData.top_websites || []) : (lastData.top_trackers || []);
    if (!rows.length) {{
      listEl.innerHTML = '<div class="empty">No blocked trackers recorded yet. Browse the web and Ferrum will report prevented trackers here.</div>';
      return;
    }}
    const maxVal = Math.max(1, ...rows.map((r) => r.count || 0));
    rows.forEach((r) => {{
      const item = document.createElement("div");
      item.className = "item";
      const label = mode === "sites" ? (r.host || "") : (r.tracker || "");
      const pct = Math.max(4, Math.round(((r.count || 0) / maxVal) * 100));
      const top = document.createElement("div");
      top.className = "item-top";
      const nameSpan = document.createElement("span");
      nameSpan.textContent = String(label);
      const countSpan = document.createElement("span");
      countSpan.textContent = String(r.count || 0);
      top.append(nameSpan, countSpan);
      const bar = document.createElement("div");
      bar.className = "bar";
      const fill = document.createElement("div");
      fill.style.width = pct + "%";
      bar.appendChild(fill);
      item.append(top, bar);
      listEl.appendChild(item);
    }});
  }}

  tabSites.onclick = () => {{ mode = "sites"; tabSites.classList.add("active"); tabTrackers.classList.remove("active"); render(); }};
  tabTrackers.onclick = () => {{ mode = "trackers"; tabTrackers.classList.add("active"); tabSites.classList.remove("active"); render(); }};
  document.getElementById("clear-priv").onclick = () => {{
    send({{ type: "clear_privacy_data" }});
    window.__showToast("Privacy Report cleared", false);
  }};

  window.__updatePageState = (state) => {{
    window.__applyVisualTheme(state);
    lastData = state.privacy || {{}};
    document.getElementById("p-total").textContent = String(lastData.total_blocked || 0);
    document.getElementById("p-pct").textContent = String(lastData.sites_with_trackers_pct || 0) + "%";
    document.getElementById("p-top").textContent = lastData.most_contacted_tracker
      ? lastData.most_contacted_tracker + " was prevented from profiling you across " + (lastData.most_contacted_sites || 1) + " website(s)."
      : "No cross-site trackers detected yet.";
    render();
  }};
  send({{ type: "page_ready" }});
</script>
</body>
</html>
"##
    )
}
