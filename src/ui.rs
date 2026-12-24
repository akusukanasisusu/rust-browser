/// Logical height (in pixels) of the browser toolbar WebView.
pub const TOOLBAR_HEIGHT: f64 = 84.0;

/// HTML/CSS/JS for the browser toolbar chrome (navigation controls, omnibox, bookmark bar).
pub const TOOLBAR_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Ferrum Toolbar</title>
<style>
  :root {
    --bg: #111318;
    --surface: #1b1f27;
    --surface-hover: #252b36;
    --border: #2a313d;
    --text: #eef1f6;
    --muted: #8b95a7;
    --accent: #f97316;
    --accent-soft: rgba(249, 115, 22, 0.16);
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: var(--bg);
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    user-select: none;
  }
  .toolbar {
    display: flex;
    flex-direction: column;
    height: 100%;
    border-bottom: 1px solid var(--border);
    position: relative;
  }
  .nav-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 12px 6px;
    height: 48px;
  }
  .icon-btn {
    width: 32px;
    height: 32px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text);
    font-size: 16px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: background 0.15s, color 0.15s, opacity 0.15s;
    flex-shrink: 0;
  }
  .icon-btn:hover:not(:disabled) { background: var(--surface-hover); }
  .icon-btn:disabled { opacity: 0.35; cursor: default; }
  .icon-btn.bookmarked { color: #fbbf24; }
  .omnibox {
    flex: 1;
    display: flex;
    align-items: center;
    height: 34px;
    padding: 0 12px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 10px;
    transition: border-color 0.15s, box-shadow 0.15s;
  }
  .omnibox:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-soft);
  }
  .omnibox input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text);
    font-size: 13.5px;
    width: 100%;
  }
  .omnibox input::placeholder { color: var(--muted); }
  .go-btn {
    border: none;
    background: var(--accent);
    color: #fff;
    font-size: 12px;
    font-weight: 600;
    padding: 5px 11px;
    border-radius: 7px;
    cursor: pointer;
    flex-shrink: 0;
    transition: opacity 0.15s;
  }
  .go-btn:hover { opacity: 0.9; }
  .bookmarks-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 12px 6px;
    height: 35px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .bookmarks-row::-webkit-scrollbar { display: none; }
  .bm-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 4px 10px;
    border-radius: 7px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--muted);
    font-size: 12px;
    cursor: pointer;
    white-space: nowrap;
    transition: background 0.15s, color 0.15s, border-color 0.15s;
  }
  .bm-chip:hover {
    background: var(--surface);
    color: var(--text);
    border-color: var(--border);
  }
  .brand {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.04em;
    color: var(--accent);
    padding-right: 8px;
    margin-right: 4px;
    border-right: 1px solid var(--border);
    white-space: nowrap;
  }
  .progress {
    position: absolute;
    left: 0;
    bottom: 0;
    height: 2px;
    width: 0%;
    background: var(--accent);
    opacity: 0;
    transition: opacity 0.2s;
  }
  .progress.active {
    opacity: 1;
    animation: loadbar 1.2s ease-in-out infinite;
  }
  @keyframes loadbar {
    0% { width: 10%; margin-left: 0; }
    50% { width: 45%; margin-left: 35%; }
    100% { width: 10%; margin-left: 90%; }
  }
</style>
</head>
<body>
  <div class="toolbar">
    <form class="nav-row" id="nav-form">
      <button type="button" class="icon-btn" id="btn-back" title="Back" disabled>&#8592;</button>
      <button type="button" class="icon-btn" id="btn-forward" title="Forward" disabled>&#8594;</button>
      <button type="button" class="icon-btn" id="btn-reload" title="Reload">&#8635;</button>
      <button type="button" class="icon-btn" id="btn-home" title="Home">&#8962;</button>
      <div class="omnibox">
        <input id="url-input" type="text" placeholder="Search or enter website address..." autocomplete="off" spellcheck="false" />
      </div>
      <button type="submit" class="go-btn">Go</button>
      <button type="button" class="icon-btn" id="btn-bookmark" title="Toggle Bookmark">&#9734;</button>
    </form>
    <div class="bookmarks-row" id="bookmarks-row">
      <span class="brand">FERRUM</span>
    </div>
    <div class="progress" id="progress"></div>
  </div>

<script>
  const send = (payload) => window.ipc.postMessage(JSON.stringify(payload));
  const form = document.getElementById("nav-form");
  const input = document.getElementById("url-input");
  const btnBack = document.getElementById("btn-back");
  const btnForward = document.getElementById("btn-forward");
  const btnReload = document.getElementById("btn-reload");
  const btnHome = document.getElementById("btn-home");
  const btnBookmark = document.getElementById("btn-bookmark");
  const bookmarksRow = document.getElementById("bookmarks-row");
  const progress = document.getElementById("progress");

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    send({ type: "navigate", url: input.value });
    input.blur();
  });

  btnBack.addEventListener("click", () => send({ type: "back" }));
  btnForward.addEventListener("click", () => send({ type: "forward" }));
  btnReload.addEventListener("click", () => send({ type: "reload" }));
  btnHome.addEventListener("click", () => send({ type: "home" }));
  btnBookmark.addEventListener("click", () => send({ type: "toggle_bookmark" }));

  window.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "l") {
      e.preventDefault();
      input.focus();
      input.select();
    }
  });

  window.__updateToolbarState = (state) => {
    if (document.activeElement !== input) {
      input.value = state.display_url || "";
    }
    btnBack.disabled = !state.can_go_back;
    btnForward.disabled = !state.can_go_forward;
    btnBookmark.innerHTML = state.is_bookmarked ? "&#9733;" : "&#9734;";
    btnBookmark.classList.toggle("bookmarked", state.is_bookmarked);
    progress.classList.toggle("active", state.loading);

    // Rebuild bookmark chips cleanly.
    bookmarksRow.innerHTML = '<span class="brand">FERRUM</span>';
    (state.bookmarks || []).forEach((bm) => {
      const chip = document.createElement("button");
      chip.type = "button";
      chip.className = "bm-chip";
      chip.textContent = bm.title;
      chip.title = bm.url;
      chip.addEventListener("click", () => send({ type: "navigate", url: bm.url }));
      bookmarksRow.appendChild(chip);
    });
  };

  send({ type: "ready" });
</script>
</body>
</html>
"##;

/// Built-in start page shown for `about:home`.
pub const HOME_PAGE_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>New Tab — Ferrum Browser</title>
<style>
  :root {
    --bg: #0c0e12;
    --card: #151922;
    --card-hover: #1d2330;
    --border: #252c3a;
    --text: #eef1f6;
    --muted: #8b95a7;
    --accent: #f97316;
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    min-height: 100vh;
    background: radial-gradient(circle at top, #1b1614 0%, var(--bg) 52%);
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 32px 20px;
  }
  .container {
    width: 100%;
    max-width: 720px;
    text-align: center;
  }
  .badge {
    display: inline-block;
    padding: 5px 12px;
    border-radius: 999px;
    border: 1px solid rgba(249, 115, 22, 0.35);
    background: rgba(249, 115, 22, 0.1);
    color: #fb923c;
    font-size: 12px;
    font-weight: 600;
    margin-bottom: 18px;
    letter-spacing: 0.03em;
  }
  h1 {
    font-size: 42px;
    font-weight: 800;
    letter-spacing: -0.03em;
    margin-bottom: 10px;
  }
  h1 span { color: var(--accent); }
  p.subtitle {
    color: var(--muted);
    font-size: 15px;
    margin-bottom: 30px;
  }
  .search-box {
    display: flex;
    gap: 8px;
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 6px;
    margin-bottom: 32px;
    box-shadow: 0 12px 36px rgba(0, 0, 0, 0.35);
  }
  .search-box:focus-within { border-color: var(--accent); }
  .search-box input {
    flex: 1;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font-size: 15px;
    padding: 10px 14px;
  }
  .search-box button {
    border: none;
    background: var(--accent);
    color: #fff;
    font-weight: 600;
    font-size: 14px;
    padding: 10px 20px;
    border-radius: 10px;
    cursor: pointer;
  }
  .search-box button:hover { opacity: 0.92; }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 12px;
  }
  .card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    padding: 16px;
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 12px;
    text-decoration: none;
    color: var(--text);
    transition: transform 0.15s, background 0.15s, border-color 0.15s;
  }
  .card:hover {
    transform: translateY(-2px);
    background: var(--card-hover);
    border-color: rgba(249, 115, 22, 0.45);
  }
  .card strong { font-size: 14px; }
  .card span { font-size: 12px; color: var(--muted); }
  footer {
    margin-top: 36px;
    font-size: 12px;
    color: var(--muted);
  }
</style>
</head>
<body>
  <div class="container">
    <div class="badge">Built with Rust &bull; tao &amp; wry</div>
    <h1><span>Ferrum</span> Browser</h1>
    <p class="subtitle">A fast, lightweight desktop web browser powered by Rust.</p>

    <form class="search-box" id="home-search">
      <input id="q" type="text" placeholder="Search with DuckDuckGo or enter a URL..." autofocus />
      <button type="submit">Explore</button>
    </form>

    <div class="grid">
      <a class="card" href="https://www.rust-lang.org/">
        <strong>Rust Lang</strong>
        <span>rust-lang.org</span>
      </a>
      <a class="card" href="https://docs.rs/">
        <strong>Docs.rs</strong>
        <span>Crate documentation</span>
      </a>
      <a class="card" href="https://github.com/">
        <strong>GitHub</strong>
        <span>Code &amp; repositories</span>
      </a>
      <a class="card" href="https://developer.mozilla.org/">
        <strong>MDN Web Docs</strong>
        <span>HTML, CSS &amp; JS</span>
      </a>
      <a class="card" href="https://duckduckgo.com/">
        <strong>DuckDuckGo</strong>
        <span>Private search</span>
      </a>
      <a class="card" href="https://en.wikipedia.org/">
        <strong>Wikipedia</strong>
        <span>Free encyclopedia</span>
      </a>
    </div>

    <footer>Press Ctrl+L / Cmd+L in the toolbar to focus the address bar.</footer>
  </div>

<script>
  document.getElementById("home-search").addEventListener("submit", (e) => {
    e.preventDefault();
    const raw = document.getElementById("q").value.trim();
    if (!raw) return;
    if (raw.startsWith("http://") || raw.startsWith("https://")) {
      window.location.href = raw;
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
