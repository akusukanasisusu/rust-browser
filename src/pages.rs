/// Shared CSS variables and base styling for Chrome-like internal `ferrum://` pages.
const SHARED_CSS: &str = r##"
  :root {
    --bg: #f8f9fa;
    --page-bg: #ffffff;
    --card: #ffffff;
    --surface: #f1f3f4;
    --hover: rgba(60, 64, 67, 0.08);
    --border: #dadce0;
    --text: #202124;
    --muted: #5f6368;
    --accent: #1a73e8;
    --accent-soft: rgba(26, 115, 232, 0.12);
    --danger: #d93025;
    --success: #188038;
    --shadow: 0 1px 6px rgba(32, 33, 36, 0.14);
  }
  @media (prefers-color-scheme: dark) {
    :root[data-theme="system"], :root:not([data-theme]) {
      --bg: #202124;
      --page-bg: #202124;
      --card: #292a2d;
      --surface: #303134;
      --hover: rgba(232, 234, 237, 0.08);
      --border: #3c4043;
      --text: #e8eaed;
      --muted: #9aa0a6;
      --accent: #8ab4f8;
      --accent-soft: rgba(138, 180, 248, 0.16);
      --danger: #f28b82;
      --success: #81c995;
      --shadow: 0 2px 10px rgba(0, 0, 0, 0.45);
    }
  }
  :root[data-theme="dark"] {
    --bg: #202124;
    --page-bg: #202124;
    --card: #292a2d;
    --surface: #303134;
    --hover: rgba(232, 234, 237, 0.08);
    --border: #3c4043;
    --text: #e8eaed;
    --muted: #9aa0a6;
    --accent: #8ab4f8;
    --accent-soft: rgba(138, 180, 248, 0.16);
    --danger: #f28b82;
    --success: #81c995;
    --shadow: 0 2px 10px rgba(0, 0, 0, 0.45);
  }
  :root[data-theme="light"] {
    --bg: #f8f9fa;
    --page-bg: #ffffff;
    --card: #ffffff;
    --surface: #f1f3f4;
    --hover: rgba(60, 64, 67, 0.08);
    --border: #dadce0;
    --text: #202124;
    --muted: #5f6368;
    --accent: #1a73e8;
    --accent-soft: rgba(26, 115, 232, 0.12);
    --danger: #d93025;
    --success: #188038;
    --shadow: 0 1px 6px rgba(32, 33, 36, 0.14);
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    background: var(--bg);
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
    min-height: 100vh;
  }
  .btn {
    border: 1px solid var(--border);
    background: var(--card);
    color: var(--text);
    border-radius: 6px;
    padding: 6px 12px;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.12s;
  }
  .btn:hover { background: var(--hover); }
  .btn.primary {
    background: var(--accent);
    border-color: var(--accent);
    color: #fff;
  }
  :root[data-theme="dark"] .btn.primary { color: #202124; }
  .btn.danger { color: var(--danger); border-color: var(--border); }
  .btn.danger:hover { background: rgba(217, 48, 37, 0.1); }
  .input, select, textarea {
    background: var(--surface);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 7px 10px;
    font-size: 13px;
    outline: none;
    font-family: inherit;
  }
  .input:focus, select:focus, textarea:focus {
    border-color: var(--accent);
  }
  .topbar {
    position: sticky;
    top: 0;
    z-index: 10;
    height: 56px;
    background: var(--card);
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 0 24px;
  }
  .topbar h1 {
    font-size: 18px;
    font-weight: 500;
    white-space: nowrap;
  }
  .search-pill {
    flex: 1;
    max-width: 560px;
    height: 36px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 14px;
    border-radius: 999px;
    background: var(--surface);
    border: 1px solid transparent;
  }
  .search-pill:focus-within {
    background: var(--card);
    border-color: var(--accent);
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
    padding: 48px 16px;
    color: var(--muted);
    font-size: 14px;
  }
"##;

/// Chrome New Tab Page (`about:home`) with customizable shortcuts & search engine.
pub fn home_page_html() -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="system">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>New Tab</title>
<style>
{SHARED_CSS}
  body {{
    background: var(--page-bg);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 40px 20px 72px;
    position: relative;
  }}
  .top-links {{
    position: fixed;
    top: 14px;
    right: 20px;
    display: flex;
    gap: 14px;
    font-size: 12.5px;
  }}
  .top-links button {{
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    padding: 5px 8px;
    border-radius: 6px;
    font-size: 12.5px;
  }}
  .top-links button:hover {{ background: var(--hover); color: var(--text); }}
  .wrap {{
    width: 100%;
    max-width: 600px;
    display: flex;
    flex-direction: column;
    align-items: center;
  }}
  .logo {{
    font-size: 56px;
    font-weight: 700;
    letter-spacing: -0.04em;
    margin-bottom: 28px;
    user-select: none;
    display: flex;
    align-items: baseline;
    gap: 3px;
  }}
  .logo .g1 {{ color: #4285f4; }}
  .logo .g2 {{ color: #ea4335; }}
  .logo .g3 {{ color: #fbbc05; }}
  .logo .g4 {{ color: #34a853; }}
  .search-box {{
    width: 100%;
    display: flex;
    align-items: center;
    gap: 12px;
    height: 46px;
    padding: 0 18px;
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 999px;
    box-shadow: var(--shadow);
    margin-bottom: 34px;
  }}
  .search-box:focus-within {{
    border-color: var(--accent);
  }}
  .search-box input {{
    flex: 1;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font-size: 15px;
  }}
  .shortcuts {{
    width: 100%;
    max-width: 520px;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
  }}
  .tile {{
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 9px;
    padding: 14px 6px;
    border-radius: 10px;
    text-decoration: none;
    color: var(--text);
    cursor: pointer;
    border: none;
    background: transparent;
  }}
  .tile:hover {{ background: var(--hover); }}
  .tile-remove {{
    position: absolute;
    top: 4px;
    right: 6px;
    width: 20px;
    height: 20px;
    border: none;
    border-radius: 50%;
    background: var(--card);
    color: var(--muted);
    font-size: 13px;
    display: none;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    box-shadow: var(--shadow);
  }}
  .tile:hover .tile-remove {{ display: inline-flex; }}
  .tile-circle {{
    width: 48px;
    height: 48px;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 18px;
    font-weight: 700;
    color: #fff;
  }}
  .tile-circle.add {{
    background: var(--surface);
    color: var(--text);
    font-size: 24px;
    font-weight: 400;
  }}
  .tile-label {{
    font-size: 12.5px;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .modal-backdrop {{
    position: fixed;
    inset: 0;
    background: rgba(0,0,0,0.45);
    display: none;
    align-items: center;
    justify-content: center;
    z-index: 50;
  }}
  .modal-backdrop.open {{ display: flex; }}
  .modal {{
    width: 360px;
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 20px;
    box-shadow: var(--shadow);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }}
  .modal h2 {{ font-size: 16px; font-weight: 500; }}
  .modal label {{ font-size: 12px; color: var(--muted); display: flex; flex-direction: column; gap: 4px; }}
  .modal-actions {{ display: flex; justify-content: flex-end; gap: 8px; margin-top: 6px; }}
  @media (max-width: 480px) {{
    .shortcuts {{ grid-template-columns: repeat(2, 1fr); }}
  }}
</style>
</head>
<body>
  <div class="top-links">
    <button type="button" onclick="nav('ferrum://bookmarks')">Bookmarks</button>
    <button type="button" onclick="nav('ferrum://history')">History</button>
    <button type="button" onclick="nav('ferrum://downloads')">Downloads</button>
    <button type="button" onclick="nav('ferrum://settings')">Settings</button>
  </div>

  <div class="wrap">
    <div class="logo">
      <span class="g1">F</span><span class="g2">e</span><span class="g3">r</span><span class="g1">r</span><span class="g4">u</span><span class="g2">m</span>
    </div>

    <form class="search-box" id="home-search">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="var(--muted)" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>
      <input id="q" type="text" placeholder="Search the web or type a URL" autocomplete="off" autofocus />
    </form>

    <div class="shortcuts" id="shortcuts"></div>
  </div>

  <div class="modal-backdrop" id="modal">
    <form class="modal" id="shortcut-form">
      <h2>Add shortcut</h2>
      <label>Name <input class="input" id="sc-title" required placeholder="e.g. YouTube" /></label>
      <label>URL <input class="input" id="sc-url" required placeholder="https://example.com" /></label>
      <div class="modal-actions">
        <button type="button" class="btn" id="sc-cancel">Cancel</button>
        <button type="submit" class="btn primary">Done</button>
      </div>
    </form>
  </div>

<script>
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  const nav = (url) => send({{ type: "page_navigate", url }});
  const COLORS = ["#1a73e8","#e52d27","#24292e","#5f6368","#ff4500","#de5833","#00897b","#9334e6","#b7410e"];
  const colorFor = (s) => {{
    let h = 0; for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) | 0;
    return COLORS[Math.abs(h) % COLORS.length];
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
    document.documentElement.dataset.theme = state.settings.theme || "system";
    const engine = state.settings.search_engine || "duck_duck_go";
    const labels = {{
      duck_duck_go: "DuckDuckGo", google: "Google", bing: "Bing",
      brave: "Brave Search", startpage: "Startpage", ecosia: "Ecosia"
    }};
    q.placeholder = "Search " + (labels[engine] || "the web") + " or type a URL";

    shortcutsEl.innerHTML = "";
    (state.shortcuts || []).forEach((sc) => {{
      const tile = document.createElement("div");
      tile.className = "tile";
      tile.onclick = () => nav(sc.url);

      const rm = document.createElement("button");
      rm.type = "button";
      rm.className = "tile-remove";
      rm.textContent = "×";
      rm.title = "Remove shortcut";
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
    add.innerHTML = '<div class="tile-circle add">+</div><span class="tile-label">Add shortcut</span>';
    shortcutsEl.appendChild(add);
  }};

  send({{ type: "page_ready" }});
</script>
</body>
</html>
"##
    )
}

/// Full Chrome Bookmark Manager (`ferrum://bookmarks`).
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
    grid-template-columns: 240px 1fr;
    min-height: calc(100vh - 56px);
  }}
  aside {{
    border-right: 1px solid var(--border);
    padding: 16px 10px;
    background: var(--card);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }}
  .folder-item {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 12px;
    border-radius: 999px;
    cursor: pointer;
    font-size: 13.5px;
    color: var(--text);
  }}
  .folder-item:hover {{ background: var(--hover); }}
  .folder-item.active {{ background: var(--accent-soft); color: var(--accent); font-weight: 500; }}
  .folder-del {{
    border: none; background: transparent; color: var(--muted); cursor: pointer;
    font-size: 14px; padding: 0 4px; border-radius: 4px;
  }}
  .folder-del:hover {{ color: var(--danger); }}
  .folder-add {{
    display: flex; gap: 6px; margin-top: 10px; padding: 0 4px;
  }}
  .folder-add input {{ flex: 1; min-width: 0; }}
  main {{
    padding: 20px 28px;
    max-width: 960px;
    width: 100%;
  }}
  .actions-bar {{
    display: flex; gap: 8px; flex-wrap: wrap; margin-bottom: 16px;
  }}
  .bm-card {{
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 10px;
    overflow: hidden;
  }}
  .bm-row {{
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 14px;
    border-bottom: 1px solid var(--border);
  }}
  .bm-row:last-child {{ border-bottom: none; }}
  .bm-row:hover {{ background: var(--hover); }}
  .bm-meta {{ flex: 1; min-width: 0; cursor: pointer; }}
  .bm-title {{ font-size: 14px; font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .bm-url {{ font-size: 12px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .bm-badge {{ font-size: 11px; color: var(--muted); background: var(--surface); padding: 2px 8px; border-radius: 999px; }}
  .row-btns {{ display: flex; gap: 4px; }}
  .modal-backdrop {{
    position: fixed; inset: 0; background: rgba(0,0,0,0.45);
    display: none; align-items: center; justify-content: center; z-index: 50;
  }}
  .modal-backdrop.open {{ display: flex; }}
  .modal {{
    width: 420px; max-width: 92vw; background: var(--card); border: 1px solid var(--border);
    border-radius: 12px; padding: 20px; display: flex; flex-direction: column; gap: 12px; box-shadow: var(--shadow);
  }}
  .modal h2 {{ font-size: 16px; font-weight: 500; }}
  .modal label {{ font-size: 12px; color: var(--muted); display: flex; flex-direction: column; gap: 4px; }}
  .modal-actions {{ display: flex; justify-content: flex-end; gap: 8px; }}
</style>
</head>
<body>
  <div class="topbar">
    <h1>Bookmarks</h1>
    <div class="search-pill">
      <input id="search" type="text" placeholder="Search bookmarks..." />
    </div>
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
    document.documentElement.dataset.theme = (appState.settings && appState.settings.theme) || "system";

    // Sidebar folders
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

    // Filtered bookmarks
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
      up.onclick = () => send({{ type: "move_bookmark", id: bm.id, delta: -1 }});
      const dn = document.createElement("button"); dn.className = "btn"; dn.textContent = "↓"; dn.title = "Move down";
      dn.onclick = () => send({{ type: "move_bookmark", id: bm.id, delta: 1 }});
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

/// Full Chrome History page (`ferrum://history`).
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
  main {{ max-width: 820px; margin: 24px auto; padding: 0 20px; }}
  .card {{ background: var(--card); border: 1px solid var(--border); border-radius: 10px; overflow: hidden; }}
  .row {{ display: flex; align-items: center; gap: 12px; padding: 10px 14px; border-bottom: 1px solid var(--border); }}
  .row:last-child {{ border-bottom: none; }}
  .row:hover {{ background: var(--hover); }}
  .time {{ font-size: 12px; color: var(--muted); min-width: 68px; }}
  .meta {{ flex: 1; min-width: 0; cursor: pointer; }}
  .title {{ font-size: 14px; font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .url {{ font-size: 12px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
</style>
</head>
<body>
  <div class="topbar">
    <h1>History</h1>
    <div class="search-pill"><input id="search" placeholder="Search history..." /></div>
    <button class="btn danger" id="btn-clear">Clear browsing data</button>
  </div>
  <main><div class="card" id="list"></div></main>
<script>
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  let appState = {{ history: [], settings: {{ theme: "system" }} }};
  const search = document.getElementById("search");
  const list = document.getElementById("list");
  search.addEventListener("input", render);
  document.getElementById("btn-clear").onclick = () => send({{ type: "clear_history" }});

  function fmt(ts) {{
    if (!ts) return "";
    const d = new Date(ts * 1000);
    return d.toLocaleTimeString([], {{ hour: "2-digit", minute: "2-digit" }});
  }}

  function render() {{
    document.documentElement.dataset.theme = (appState.settings && appState.settings.theme) || "system";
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

/// Chrome Downloads page (`ferrum://downloads`).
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
  main {{ max-width: 780px; margin: 24px auto; padding: 0 20px; display: flex; flex-direction: column; gap: 12px; }}
  .dl-card {{ background: var(--card); border: 1px solid var(--border); border-radius: 10px; padding: 14px 16px; display: flex; flex-direction: column; gap: 4px; }}
  .dl-name {{ font-size: 14.5px; font-weight: 500; }}
  .dl-url {{ font-size: 12px; color: var(--muted); word-break: break-all; }}
  .dl-status {{ font-size: 12px; font-weight: 600; }}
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
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  const list = document.getElementById("list");
  document.getElementById("btn-clear").onclick = () => send({{ type: "clear_downloads" }});

  window.__updatePageState = (state) => {{
    document.documentElement.dataset.theme = (state.settings && state.settings.theme) || "system";
    const items = state.downloads || [];
    list.innerHTML = "";
    if (!items.length) {{
      list.innerHTML = '<div class="empty">Files you download appear here.</div>';
      return;
    }}
    items.forEach((d) => {{
      const card = document.createElement("div");
      card.className = "dl-card";
      card.innerHTML = '<div class="dl-name"></div><div class="dl-url"></div><div class="dl-status"></div><div class="dl-url"></div>';
      const nodes = card.children;
      nodes[0].textContent = d.filename;
      nodes[1].textContent = d.url;
      nodes[2].textContent = d.status.toUpperCase();
      nodes[2].classList.add(d.status);
      nodes[3].textContent = d.path;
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

/// Chrome Settings page (`ferrum://settings`).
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
  main {{ max-width: 720px; margin: 24px auto; padding: 0 20px; display: flex; flex-direction: column; gap: 20px; }}
  h2 {{ font-size: 14px; font-weight: 500; color: var(--muted); margin-bottom: 8px; padding-left: 4px; }}
  .card {{ background: var(--card); border: 1px solid var(--border); border-radius: 10px; overflow: hidden; }}
  .row {{ display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 14px 18px; border-bottom: 1px solid var(--border); }}
  .row:last-child {{ border-bottom: none; }}
  .row .label {{ display: flex; flex-direction: column; gap: 2px; }}
  .row strong {{ font-size: 14px; font-weight: 500; }}
  .row span {{ font-size: 12px; color: var(--muted); }}
</style>
</head>
<body>
  <div class="topbar"><h1>Settings</h1></div>
  <main>
    <section>
      <h2>Appearance</h2>
      <div class="card">
        <div class="row">
          <div class="label"><strong>Theme</strong><span>Choose Light, Dark, or follow Windows</span></div>
          <select id="theme">
            <option value="system">System default</option>
            <option value="light">Light</option>
            <option value="dark">Dark</option>
          </select>
        </div>
        <div class="row">
          <div class="label"><strong>Show bookmarks bar</strong><span>Display bookmarks beneath the address bar</span></div>
          <input type="checkbox" id="bm-bar" />
        </div>
      </div>
    </section>

    <section>
      <h2>Search engine</h2>
      <div class="card">
        <div class="row">
          <div class="label"><strong>Address bar search engine</strong><span>Used when typing search queries</span></div>
          <select id="engine">
            <option value="duck_duck_go">DuckDuckGo</option>
            <option value="google">Google</option>
            <option value="bing">Bing</option>
            <option value="brave">Brave Search</option>
            <option value="startpage">Startpage</option>
            <option value="ecosia">Ecosia</option>
          </select>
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
          <div class="label"><strong>Reset bookmarks</strong><span>Restore default Chrome-style bookmarks</span></div>
          <button class="btn" id="reset-bm">Reset</button>
        </div>
      </div>
    </section>
  </main>

<script>
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  const themeSel = document.getElementById("theme");
  const engineSel = document.getElementById("engine");
  const bmBarChk = document.getElementById("bm-bar");

  const save = () => send({{
    type: "update_settings",
    theme: themeSel.value,
    search_engine: engineSel.value,
    show_bookmarks_bar: bmBarChk.checked
  }});

  themeSel.onchange = save;
  engineSel.onchange = save;
  bmBarChk.onchange = save;
  document.getElementById("clear-history").onclick = () => send({{ type: "clear_history" }});
  document.getElementById("reset-bm").onclick = () => send({{ type: "reset_bookmarks" }});

  window.__updatePageState = (state) => {{
    const s = state.settings || {{}};
    document.documentElement.dataset.theme = s.theme || "system";
    themeSel.value = s.theme || "system";
    engineSel.value = s.search_engine || "duck_duck_go";
    bmBarChk.checked = !!s.show_bookmarks_bar;
  }};
  send({{ type: "page_ready" }});
</script>
</body>
</html>
"##
    )
}
