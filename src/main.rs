#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod browser;
mod pages;
mod ui;

use browser::{
    clamp_zoom, data_dir, detect_system_palette, downloads_dir, icon_label_for_url,
    internal_page_title, is_internal_url, is_secure_url, load_json, normalize_input_with_engine,
    now_unix_secs, save_json, strip_url_tracking_params, upgrade_http_to_https, BookmarkStore,
    BrowserSettings, DownloadStore, FontFamily, History, HistoryLog, InternalPageState,
    PrivacyStore, SearchEngine, ShortcutStore, SystemPalette, TabInfo, ThemeMode, ToolbarState,
    UiDensity, WallpaperPreset, BOOKMARKS_URL, DOWNLOADS_URL, HISTORY_URL, HOME_URL, PRIVACY_URL,
    SETTINGS_URL, TRACKER_DOMAINS,
};
use serde::Deserialize;
use std::sync::atomic::{AtomicU64, Ordering};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Icon, Window, WindowBuilder},
};

const APP_ICON_RGBA: &[u8] = include_bytes!("../assets/app-icon.rgba");
use ui::{toolbar_height, TOOLBAR_HTML};
use wry::{
    dpi::{LogicalPosition, LogicalSize as WryLogicalSize},
    PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder,
};

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ToolbarCommand {
    Ready,
    Navigate { url: String },
    Back,
    Forward,
    Reload,
    Stop,
    Home,
    ToggleBookmark,
    ToggleBookmarksBar,
    ToggleMenu,
    SetTheme { theme: ThemeMode },
    NewTab,
    DuplicateTab,
    ReopenClosedTab,
    CloseOtherTabs,
    SelectTab { id: u64 },
    SelectTabIndex { index: usize },
    CloseTab { id: u64 },
    CloseActiveTab,
    NextTab,
    PrevTab,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    OpenDevtools,
    DragWindow,
    MinimizeWindow,
    ToggleMaximize,
    CloseWindow,
}

#[derive(Debug, Deserialize)]
struct OnboardingSuggestion {
    title: String,
    url: String,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum PageCommand {
    PageReady,
    PageNavigate { url: String },
    TrackerBlocked { host: String },
    ClearPrivacyData,
    CompleteOnboarding {
        #[serde(default)]
        suggestions: Vec<OnboardingSuggestion>,
        theme: ThemeMode,
        search_engine: SearchEngine,
        block_trackers: bool,
        https_only: bool,
    },
    AddBookmark { title: String, url: String, folder: String },
    UpdateBookmark { id: u64, title: String, url: String, folder: String },
    DeleteBookmark { id: u64 },
    MoveBookmark {
        id: u64,
        delta: i32,
        #[serde(default)]
        folder: Option<String>,
    },
    AddFolder { name: String },
    DeleteFolder { name: String },
    ImportBookmarks { json: String },
    ResetBookmarks,
    AddShortcut { title: String, url: String },
    DeleteShortcut { id: u64 },
    DeleteHistory { id: u64 },
    ClearHistory,
    ClearDownloads,
    RefreshPalette,
    UpdateSettings {
        theme: ThemeMode,
        search_engine: SearchEngine,
        show_bookmarks_bar: bool,
        #[serde(default)]
        home_url: Option<String>,
        #[serde(default)]
        default_zoom: Option<f64>,
        #[serde(default)]
        adaptive_theme: Option<bool>,
        #[serde(default)]
        accent_color: Option<String>,
        #[serde(default)]
        glass_blur: Option<u32>,
        #[serde(default)]
        glass_opacity: Option<u32>,
        #[serde(default)]
        density: Option<UiDensity>,
        #[serde(default)]
        font_family: Option<FontFamily>,
        #[serde(default)]
        start_page_bg: Option<WallpaperPreset>,
        #[serde(default)]
        custom_bg_url: Option<String>,
        #[serde(default)]
        show_quick_links: Option<bool>,
        #[serde(default)]
        block_trackers: Option<bool>,
        #[serde(default)]
        strip_tracking_params: Option<bool>,
        #[serde(default)]
        https_only: Option<bool>,
        #[serde(default)]
        send_dnt: Option<bool>,
    },
}

#[derive(Debug)]
enum BrowserEvent {
    Toolbar(ToolbarCommand),
    Page(u64, PageCommand),
    PageStarted(u64, String),
    PageFinished(u64, String),
    TitleChanged(u64, String),
    DownloadStarted(String, String),
    DownloadFinished(String, Option<String>, bool),
}

struct TabEntry {
    id: u64,
    history: History,
    title: String,
    loading: bool,
    ignore_next_load_event: bool,
    zoom: f64,
    webview: WebView,
}

fn toolbar_rect(width: f64, height: f64) -> Rect {
    Rect {
        position: LogicalPosition::new(0.0, 0.0).into(),
        size: WryLogicalSize::new(width.max(1.0), height.max(1.0)).into(),
    }
}

fn content_rect(width: f64, total_height: f64, top_offset: f64) -> Rect {
    Rect {
        position: LogicalPosition::new(0.0, top_offset).into(),
        size: WryLogicalSize::new(width.max(1.0), (total_height - top_offset).max(1.0)).into(),
    }
}

static DOWNLOAD_SEQ: AtomicU64 = AtomicU64::new(1);

fn unique_fallback_download_path() -> std::path::PathBuf {
    let seq = DOWNLOAD_SEQ.fetch_add(1, Ordering::Relaxed);
    downloads_dir().join(format!("download-{}-{seq}", now_unix_secs()))
}

fn push_toast(tab: &TabEntry, message: &str, is_error: bool) {
    if !is_internal_url(tab.history.current()) {
        return;
    }
    if let Ok(msg_json) = serde_json::to_string(message) {
        let script = format!("window.__showToast && window.__showToast({msg_json}, {is_error});");
        let _ = tab.webview.evaluate_script(&script);
    }
}

fn load_target(webview: &WebView, url: &str) {
    match url {
        HOME_URL => {
            let _ = webview.load_html(&pages::home_page_html());
        }
        BOOKMARKS_URL => {
            let _ = webview.load_html(&pages::bookmarks_page_html());
        }
        HISTORY_URL => {
            let _ = webview.load_html(&pages::history_page_html());
        }
        DOWNLOADS_URL => {
            let _ = webview.load_html(&pages::downloads_page_html());
        }
        SETTINGS_URL => {
            let _ = webview.load_html(&pages::settings_page_html());
        }
        PRIVACY_URL => {
            let _ = webview.load_html(&pages::privacy_page_html());
        }
        _ => {
            let _ = webview.load_url(url);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn create_tab(
    id: u64,
    initial_url: &str,
    window: &Window,
    web_context: &mut WebContext,
    proxy: &EventLoopProxy<BrowserEvent>,
    settings: &BrowserSettings,
    width: f64,
    height: f64,
    top_offset: f64,
) -> wry::Result<TabEntry> {
    let load_proxy = proxy.clone();
    let title_proxy = proxy.clone();
    let ipc_proxy = proxy.clone();
    let dl_start_proxy = proxy.clone();
    let dl_done_proxy = proxy.clone();

    let domains_json = serde_json::to_string(TRACKER_DOMAINS).unwrap_or_else(|_| "[]".to_string());
    let block_trackers = settings.block_trackers;
    let send_dnt = settings.send_dnt;
    let privacy_script = format!(
        r#"(() => {{
  try {{
    const p = location.protocol;
    if (p !== 'http:' && p !== 'https:') return;
    const cfg = window.__ferrumPrivacyConfig || (window.__ferrumPrivacyConfig = {{
      blockTrackers: {block_trackers},
      sendDnt: {send_dnt}
    }});
    Object.defineProperty(navigator, 'doNotTrack', {{ get: () => cfg.sendDnt ? '1' : 'unspecified', configurable: true }});
    Object.defineProperty(navigator, 'globalPrivacyControl', {{ get: () => !!cfg.sendDnt, configurable: true }});
    const trackers = {domains_json};
    const isTracker = (u) => {{
      try {{
        const h = new URL(String(u), location.href).hostname.toLowerCase();
        if (h === location.hostname.toLowerCase()) return null;
        return trackers.find((d) => h === d || h.endsWith('.' + d)) || null;
      }} catch (_) {{ return null; }}
    }};
    const report = (host) => {{
      try {{ window.ipc && window.ipc.postMessage(JSON.stringify({{ type: 'tracker_blocked', host }})); }} catch (_) {{}}
    }};
    const origFetch = window.fetch;
    if (typeof origFetch === 'function') {{
      window.fetch = function(input, init) {{
        if (!cfg.blockTrackers) return origFetch.call(this, input, init);
        const u = (typeof input === 'string') ? input : (input && input.url);
        const hit = isTracker(u);
        if (hit) {{ report(hit); return Promise.reject(new TypeError('Blocked by Ferrum Privacy')); }}
        return origFetch.call(this, input, init);
      }};
    }}
    const origOpen = XMLHttpRequest.prototype.open;
    XMLHttpRequest.prototype.open = function(method, url) {{
      this.__ferrumBlocked = false;
      if (!cfg.blockTrackers) return origOpen.apply(this, arguments);
      const hit = isTracker(url);
      if (hit) {{ report(hit); this.__ferrumBlocked = true; return; }}
      return origOpen.apply(this, arguments);
    }};
    const origSend = XMLHttpRequest.prototype.send;
    XMLHttpRequest.prototype.send = function() {{
      if (this.__ferrumBlocked) return;
      return origSend.apply(this, arguments);
    }};
  }} catch (_) {{}}
}})();"#
    );

    let mut builder = WebViewBuilder::new_with_web_context(web_context)
        .with_bounds(content_rect(width, height, top_offset))
        .with_devtools(true)
        .with_hotkeys_zoom(true)
        .with_initialization_script(&privacy_script)
        .with_ipc_handler(move |request| {
            if let Ok(cmd) = serde_json::from_str::<PageCommand>(request.body()) {
                let _ = ipc_proxy.send_event(BrowserEvent::Page(id, cmd));
            }
        })
        .with_on_page_load_handler(move |event, url| {
            if url.starts_with("http://") || url.starts_with("https://") {
                match event {
                    PageLoadEvent::Started => {
                        let _ = load_proxy.send_event(BrowserEvent::PageStarted(id, url));
                    }
                    PageLoadEvent::Finished => {
                        let _ = load_proxy.send_event(BrowserEvent::PageFinished(id, url));
                    }
                }
            }
        })
        .with_document_title_changed_handler(move |title| {
            let _ = title_proxy.send_event(BrowserEvent::TitleChanged(id, title));
        })
        .with_download_started_handler(move |url, path| {
            if path.as_os_str().is_empty() {
                *path = unique_fallback_download_path();
            }
            let p = path.to_string_lossy().to_string();
            let _ = dl_start_proxy.send_event(BrowserEvent::DownloadStarted(url, p));
            true
        })
        .with_download_completed_handler(move |url, path, success| {
            let p = path.map(|pb| pb.to_string_lossy().to_string());
            let _ = dl_done_proxy.send_event(BrowserEvent::DownloadFinished(url, p, success));
        });

    builder = match initial_url {
        HOME_URL => builder.with_html(pages::home_page_html()),
        BOOKMARKS_URL => builder.with_html(pages::bookmarks_page_html()),
        HISTORY_URL => builder.with_html(pages::history_page_html()),
        DOWNLOADS_URL => builder.with_html(pages::downloads_page_html()),
        SETTINGS_URL => builder.with_html(pages::settings_page_html()),
        PRIVACY_URL => builder.with_html(pages::privacy_page_html()),
        other => builder.with_url(other),
    };

    let initial_zoom = clamp_zoom(settings.default_zoom);
    let webview = builder.build_as_child(window)?;
    if (initial_zoom - 1.0).abs() > f64::EPSILON {
        let _ = webview.zoom(initial_zoom);
    }
    let initial_title = internal_page_title(initial_url)
        .unwrap_or("New Tab")
        .to_string();

    Ok(TabEntry {
        id,
        history: History::new(initial_url),
        title: initial_title,
        loading: !is_internal_url(initial_url),
        ignore_next_load_event: false,
        zoom: initial_zoom,
        webview,
    })
}

fn layout_views(
    toolbar: &WebView,
    tabs: &[TabEntry],
    active_tab_id: u64,
    top_offset: f64,
    logical_width: f64,
    logical_height: f64,
) {
    let _ = toolbar.set_bounds(toolbar_rect(logical_width, top_offset));
    let rect = content_rect(logical_width, logical_height, top_offset);
    for tab in tabs {
        let _ = tab.webview.set_bounds(rect);
        let _ = tab.webview.set_visible(tab.id == active_tab_id);
    }
}

fn update_window_title(window: &Window, title: &str) {
    let clean = title.trim();
    if clean.is_empty() || clean == "New Tab" {
        window.set_title("Ferrum Browser");
    } else {
        window.set_title(&format!("{clean} — Ferrum Browser"));
    }
}

fn current_logical_size(window: &Window) -> (f64, f64) {
    let size = window.inner_size().to_logical::<f64>(window.scale_factor());
    (size.width.max(1.0), size.height.max(1.0))
}

#[allow(clippy::too_many_arguments)]
fn push_toolbar_state(
    toolbar: &WebView,
    tabs: &[TabEntry],
    active_tab_id: u64,
    bookmarks: &BookmarkStore,
    settings: &BrowserSettings,
    system_palette: &SystemPalette,
    menu_open: bool,
    closed_tabs: &[String],
    privacy: &PrivacyStore,
) {
    let Some(active) = tabs.iter().find(|t| t.id == active_tab_id) else {
        return;
    };

    let current = active.history.current().to_string();
    let is_home = current == HOME_URL;
    let internal = is_internal_url(&current);
    let display_url = if is_home {
        String::new()
    } else {
        current.clone()
    };

    let tab_infos: Vec<TabInfo> = tabs
        .iter()
        .map(|t| {
            let url = t.history.current().to_string();
            let home = url == HOME_URL;
            let t_internal = is_internal_url(&url);
            let title = if t.title.trim().is_empty() {
                internal_page_title(&url).unwrap_or("New Tab").to_string()
            } else {
                t.title.clone()
            };
            TabInfo {
                id: t.id,
                title,
                initial: icon_label_for_url(&url),
                url,
                is_home: home,
                is_internal: t_internal,
                loading: t.loading,
                active: t.id == active_tab_id,
            }
        })
        .collect();

    let state = ToolbarState {
        active_tab_id,
        is_bookmarked: bookmarks.is_bookmarked(&current),
        is_secure: is_secure_url(&current),
        is_home,
        is_internal: internal,
        url: current,
        display_url,
        can_go_back: active.history.can_go_back(),
        can_go_forward: active.history.can_go_forward(),
        loading: active.loading,
        show_bookmarks_bar: settings.show_bookmarks_bar,
        menu_open,
        theme: settings.theme,
        palette: settings.effective_palette(system_palette),
        glass_blur: settings.clamped_blur(),
        glass_opacity: settings.clamped_opacity(),
        density: settings.density,
        font_stack: settings.font_family.css_stack().to_string(),
        search_engine_name: settings.search_engine.name().to_string(),
        zoom_percent: (active.zoom * 100.0).round() as u32,
        can_reopen_tab: !closed_tabs.is_empty(),
        tabs: tab_infos,
        bar_bookmarks: bookmarks.bar_items(),
        folders: bookmarks.folders().to_vec(),
        privacy_blocked_current: privacy.blocked_for_site(active.history.current()),
        privacy_total_blocked: privacy.total_blocked,
    };

    if let Ok(json) = serde_json::to_string(&state) {
        let script = format!("window.__updateToolbarState && window.__updateToolbarState({json});");
        let _ = toolbar.evaluate_script(&script);
    }
}

#[allow(clippy::too_many_arguments)]
fn push_internal_state_to_tab(
    tab: &TabEntry,
    settings: &BrowserSettings,
    system_palette: &SystemPalette,
    bookmarks: &BookmarkStore,
    shortcuts: &ShortcutStore,
    history_log: &HistoryLog,
    downloads: &DownloadStore,
    privacy: &PrivacyStore,
) {
    if !is_internal_url(tab.history.current()) {
        return;
    }
    let state = InternalPageState {
        settings: settings.clone(),
        palette: settings.effective_palette(system_palette),
        font_stack: settings.font_family.css_stack().to_string(),
        bookmarks: bookmarks.list().to_vec(),
        folders: bookmarks.folders().to_vec(),
        shortcuts: shortcuts.items.clone(),
        history: history_log.entries.clone(),
        downloads: downloads.items.clone(),
        privacy: privacy.summary(tab.history.current()),
    };
    if let Ok(json) = serde_json::to_string(&state) {
        let script = format!("window.__updatePageState && window.__updatePageState({json});");
        let _ = tab.webview.evaluate_script(&script);
    }
}

#[allow(clippy::too_many_arguments)]
fn push_internal_state_all(
    tabs: &[TabEntry],
    settings: &BrowserSettings,
    system_palette: &SystemPalette,
    bookmarks: &BookmarkStore,
    shortcuts: &ShortcutStore,
    history_log: &HistoryLog,
    downloads: &DownloadStore,
    privacy: &PrivacyStore,
) {
    for tab in tabs {
        push_internal_state_to_tab(
            tab,
            settings,
            system_palette,
            bookmarks,
            shortcuts,
            history_log,
            downloads,
            privacy,
        );
    }
}

fn navigate_active_tab(
    tab: &mut TabEntry,
    raw: &str,
    settings: &BrowserSettings,
    window: &Window,
) {
    let mut target = normalize_input_with_engine(raw, settings.search_engine);
    if !is_internal_url(&target) {
        if settings.strip_tracking_params {
            let (cleaned, _) = strip_url_tracking_params(&target);
            target = cleaned;
        }
        if settings.https_only {
            target = upgrade_http_to_https(&target);
        }
    }
    tab.history.push(target.clone());
    let internal = is_internal_url(&target);
    tab.loading = !internal;
    tab.ignore_next_load_event = !internal;
    if let Some(title) = internal_page_title(&target) {
        tab.title = title.to_string();
        update_window_title(window, &tab.title);
    } else {
        tab.title = String::new();
    }
    load_target(&tab.webview, &target);
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<BrowserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut settings: BrowserSettings = load_json("settings.json");
    let mut system_palette: SystemPalette = detect_system_palette();
    let mut bookmarks: BookmarkStore = load_json("bookmarks.json");
    bookmarks.ensure_ids();
    let mut shortcuts: ShortcutStore = load_json("shortcuts.json");
    let mut history_log: HistoryLog = load_json("history.json");
    let mut privacy: PrivacyStore = load_json("privacy.json");
    let mut downloads = DownloadStore::default();
    let mut closed_tabs: Vec<String> = Vec::new();
    let mut menu_open = false;

    let initial_width = 1280.0;
    let initial_height = 820.0;
    let initial_toolbar_height = toolbar_height(settings.show_bookmarks_bar, menu_open);

    let window_icon = Icon::from_rgba(APP_ICON_RGBA.to_vec(), 64, 64).ok();
    let window = WindowBuilder::new()
        .with_title("Ferrum Browser")
        .with_decorations(false)
        .with_window_icon(window_icon)
        .with_inner_size(LogicalSize::new(initial_width, initial_height))
        .with_min_inner_size(LogicalSize::new(560.0, 420.0))
        .build(&event_loop)
        .expect("failed to create application window");

    let mut web_context = WebContext::new(Some(data_dir().join("webview_profile")));

    let ipc_proxy = proxy.clone();
    let toolbar = WebViewBuilder::new()
        .with_html(TOOLBAR_HTML)
        .with_bounds(toolbar_rect(initial_width, initial_toolbar_height))
        .with_ipc_handler(move |request| {
            if let Ok(cmd) = serde_json::from_str::<ToolbarCommand>(request.body()) {
                let _ = ipc_proxy.send_event(BrowserEvent::Toolbar(cmd));
            }
        })
        .build_as_child(&window)?;

    let mut next_tab_id: u64 = 1;
    let first_tab = create_tab(
        next_tab_id,
        HOME_URL,
        &window,
        &mut web_context,
        &proxy,
        &settings,
        initial_width,
        initial_height,
        initial_toolbar_height,
    )?;
    let mut active_tab_id = first_tab.id;
    next_tab_id += 1;
    let mut tabs = vec![first_tab];

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(physical_size),
                ..
            } => {
                let logical = physical_size.to_logical::<f64>(window.scale_factor());
                let top = toolbar_height(settings.show_bookmarks_bar, menu_open);
                layout_views(&toolbar, &tabs, active_tab_id, top, logical.width, logical.height);
            }
            Event::WindowEvent {
                event: WindowEvent::ScaleFactorChanged { new_inner_size, .. },
                ..
            } => {
                let logical = new_inner_size.to_logical::<f64>(window.scale_factor());
                let top = toolbar_height(settings.show_bookmarks_bar, menu_open);
                layout_views(&toolbar, &tabs, active_tab_id, top, logical.width, logical.height);
            }
            Event::UserEvent(browser_event) => match browser_event {
                BrowserEvent::Toolbar(cmd) => {
                    match cmd {
                        ToolbarCommand::Ready => {}
                        ToolbarCommand::Navigate { url } => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                                navigate_active_tab(tab, &url, &settings, &window);
                            }
                        }
                        ToolbarCommand::Back => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                                if let Some(target) = tab.history.go_back().map(str::to_string) {
                                    let internal = is_internal_url(&target);
                                    tab.loading = !internal;
                                    tab.ignore_next_load_event = !internal;
                                    load_target(&tab.webview, &target);
                                    if let Some(title) = internal_page_title(&target) {
                                        tab.title = title.to_string();
                                        update_window_title(&window, &tab.title);
                                    }
                                }
                            }
                        }
                        ToolbarCommand::Forward => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                                if let Some(target) = tab.history.go_forward().map(str::to_string) {
                                    let internal = is_internal_url(&target);
                                    tab.loading = !internal;
                                    tab.ignore_next_load_event = !internal;
                                    load_target(&tab.webview, &target);
                                    if let Some(title) = internal_page_title(&target) {
                                        tab.title = title.to_string();
                                        update_window_title(&window, &tab.title);
                                    }
                                }
                            }
                        }
                        ToolbarCommand::Reload => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                                let target = tab.history.current().to_string();
                                let internal = is_internal_url(&target);
                                tab.loading = !internal;
                                tab.ignore_next_load_event = !internal;
                                load_target(&tab.webview, &target);
                            }
                        }
                        ToolbarCommand::Stop => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                                let _ = tab.webview.evaluate_script("window.stop();");
                                tab.loading = false;
                            }
                        }
                        ToolbarCommand::Home => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                                let home = settings.home_url.clone();
                                navigate_active_tab(tab, &home, &settings, &window);
                            }
                        }
                        ToolbarCommand::ToggleBookmark => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_tab_id) {
                                bookmarks.toggle(&tab.title, tab.history.current());
                                save_json("bookmarks.json", &bookmarks);
                                push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                            }
                        }
                        ToolbarCommand::ToggleBookmarksBar => {
                            settings.show_bookmarks_bar = !settings.show_bookmarks_bar;
                            save_json("settings.json", &settings);
                            let privacy_sync = format!(
                                "window.__ferrumPrivacyConfig = {{ blockTrackers: {}, sendDnt: {} }};",
                                settings.block_trackers, settings.send_dnt
                            );
                            for tab in &tabs {
                                if !is_internal_url(tab.history.current()) {
                                    let _ = tab.webview.evaluate_script(&privacy_sync);
                                }
                            }
                            let (w, h) = current_logical_size(&window);
                            let top = toolbar_height(settings.show_bookmarks_bar, menu_open);
                            layout_views(&toolbar, &tabs, active_tab_id, top, w, h);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        ToolbarCommand::ToggleMenu => {
                            menu_open = !menu_open;
                            let (w, h) = current_logical_size(&window);
                            let top = toolbar_height(settings.show_bookmarks_bar, menu_open);
                            layout_views(&toolbar, &tabs, active_tab_id, top, w, h);
                        }
                        ToolbarCommand::SetTheme { theme } => {
                            settings.theme = theme;
                            save_json("settings.json", &settings);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        ToolbarCommand::NewTab => {
                            let (w, h) = current_logical_size(&window);
                            let top = toolbar_height(settings.show_bookmarks_bar, menu_open);
                            let new_id = next_tab_id;
                            if let Ok(tab) = create_tab(new_id, HOME_URL, &window, &mut web_context, &proxy, &settings, w, h, top) {
                                next_tab_id += 1;
                                tabs.push(tab);
                                active_tab_id = new_id;
                                layout_views(&toolbar, &tabs, active_tab_id, top, w, h);
                                update_window_title(&window, "New Tab");
                            }
                        }
                        ToolbarCommand::DuplicateTab => {
                            let url = tabs
                                .iter()
                                .find(|t| t.id == active_tab_id)
                                .map(|t| t.history.current().to_string())
                                .unwrap_or_else(|| HOME_URL.to_string());
                            let (w, h) = current_logical_size(&window);
                            let top = toolbar_height(settings.show_bookmarks_bar, menu_open);
                            let new_id = next_tab_id;
                            if let Ok(tab) = create_tab(new_id, &url, &window, &mut web_context, &proxy, &settings, w, h, top) {
                                next_tab_id += 1;
                                tabs.push(tab);
                                active_tab_id = new_id;
                                layout_views(&toolbar, &tabs, active_tab_id, top, w, h);
                            }
                        }
                        ToolbarCommand::ReopenClosedTab => {
                            if let Some(url) = closed_tabs.pop() {
                                let (w, h) = current_logical_size(&window);
                                let top = toolbar_height(settings.show_bookmarks_bar, menu_open);
                                let new_id = next_tab_id;
                                if let Ok(tab) = create_tab(new_id, &url, &window, &mut web_context, &proxy, &settings, w, h, top) {
                                    next_tab_id += 1;
                                    tabs.push(tab);
                                    active_tab_id = new_id;
                                    layout_views(&toolbar, &tabs, active_tab_id, top, w, h);
                                }
                            }
                        }
                        ToolbarCommand::CloseOtherTabs => {
                            for t in tabs.iter() {
                                if t.id != active_tab_id {
                                    let url = t.history.current().to_string();
                                    if url != HOME_URL {
                                        closed_tabs.push(url);
                                    }
                                }
                            }
                            while closed_tabs.len() > 25 {
                                closed_tabs.remove(0);
                            }
                            tabs.retain(|t| t.id == active_tab_id);
                            let (w, h) = current_logical_size(&window);
                            let top = toolbar_height(settings.show_bookmarks_bar, menu_open);
                            layout_views(&toolbar, &tabs, active_tab_id, top, w, h);
                        }
                        ToolbarCommand::SelectTab { id } => {
                            if tabs.iter().any(|t| t.id == id) {
                                active_tab_id = id;
                                let (w, h) = current_logical_size(&window);
                                let top = toolbar_height(settings.show_bookmarks_bar, menu_open);
                                layout_views(&toolbar, &tabs, active_tab_id, top, w, h);
                                if let Some(tab) = tabs.iter().find(|t| t.id == active_tab_id) {
                                    update_window_title(&window, &tab.title);
                                }
                            }
                        }
                        ToolbarCommand::SelectTabIndex { index } => {
                            if !tabs.is_empty() && index >= 1 {
                                let target_idx = if index == 9 {
                                    tabs.len() - 1
                                } else {
                                    (index - 1).min(tabs.len() - 1)
                                };
                                active_tab_id = tabs[target_idx].id;
                                let (w, h) = current_logical_size(&window);
                                let top = toolbar_height(settings.show_bookmarks_bar, menu_open);
                                layout_views(&toolbar, &tabs, active_tab_id, top, w, h);
                                update_window_title(&window, &tabs[target_idx].title);
                            }
                        }
                        ToolbarCommand::CloseTab { id } => {
                            close_tab(id, &mut tabs, &mut active_tab_id, &mut closed_tabs, &window, &toolbar, settings.show_bookmarks_bar, menu_open);
                        }
                        ToolbarCommand::CloseActiveTab => {
                            close_tab(active_tab_id, &mut tabs, &mut active_tab_id, &mut closed_tabs, &window, &toolbar, settings.show_bookmarks_bar, menu_open);
                        }
                        ToolbarCommand::NextTab | ToolbarCommand::PrevTab => {
                            if tabs.len() > 1 {
                                if let Some(idx) = tabs.iter().position(|t| t.id == active_tab_id) {
                                    let next_idx = if matches!(cmd, ToolbarCommand::NextTab) {
                                        (idx + 1) % tabs.len()
                                    } else {
                                        (idx + tabs.len() - 1) % tabs.len()
                                    };
                                    active_tab_id = tabs[next_idx].id;
                                    let (w, h) = current_logical_size(&window);
                                    let top = toolbar_height(settings.show_bookmarks_bar, menu_open);
                                    layout_views(&toolbar, &tabs, active_tab_id, top, w, h);
                                    update_window_title(&window, &tabs[next_idx].title);
                                }
                            }
                        }
                        ToolbarCommand::ZoomIn => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                                tab.zoom = clamp_zoom(((tab.zoom + 0.1) * 10.0).round() / 10.0);
                                let _ = tab.webview.zoom(tab.zoom);
                            }
                        }
                        ToolbarCommand::ZoomOut => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                                tab.zoom = clamp_zoom(((tab.zoom - 0.1) * 10.0).round() / 10.0);
                                let _ = tab.webview.zoom(tab.zoom);
                            }
                        }
                        ToolbarCommand::ZoomReset => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                                tab.zoom = 1.0;
                                let _ = tab.webview.zoom(1.0);
                            }
                        }
                        ToolbarCommand::OpenDevtools => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_tab_id) {
                                tab.webview.open_devtools();
                            }
                        }
                        ToolbarCommand::DragWindow => {
                            let _ = window.drag_window();
                        }
                        ToolbarCommand::MinimizeWindow => {
                            window.set_minimized(true);
                        }
                        ToolbarCommand::ToggleMaximize => {
                            window.set_maximized(!window.is_maximized());
                        }
                        ToolbarCommand::CloseWindow => {
                            *control_flow = ControlFlow::Exit;
                        }
                    }
                    push_toolbar_state(&toolbar, &tabs, active_tab_id, &bookmarks, &settings, &system_palette, menu_open, &closed_tabs, &privacy);
                }
                BrowserEvent::Page(tab_id, cmd) => {
                    // Allow tracker_blocked reports from external websites before guarding privileged commands.
                    if let PageCommand::TrackerBlocked { host } = cmd {
                        if settings.block_trackers {
                            if let Some(tab) = tabs.iter().find(|t| t.id == tab_id) {
                                let site = tab.history.current().to_string();
                                privacy.record_tracker(&site, &host);
                                save_json("privacy.json", &privacy);
                            }
                            push_toolbar_state(&toolbar, &tabs, active_tab_id, &bookmarks, &settings, &system_palette, menu_open, &closed_tabs, &privacy);
                        }
                        return;
                    }

                    // Only honor privileged internal page IPC when the tab is actually on an internal page.
                    let is_allowed = tabs
                        .iter()
                        .find(|t| t.id == tab_id)
                        .map(|t| is_internal_url(t.history.current()))
                        .unwrap_or(false);
                    if !is_allowed {
                        return;
                    }

                    match cmd {
                        PageCommand::PageReady => {
                            if let Some(tab) = tabs.iter().find(|t| t.id == tab_id) {
                                push_internal_state_to_tab(tab, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                            }
                        }
                        PageCommand::TrackerBlocked { .. } => {}
                        PageCommand::ClearPrivacyData => {
                            privacy.clear();
                            save_json("privacy.json", &privacy);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::CompleteOnboarding {
                            suggestions,
                            theme,
                            search_engine,
                            block_trackers,
                            https_only,
                        } => {
                            settings.onboarding_completed = true;
                            settings.theme = theme;
                            settings.search_engine = search_engine;
                            settings.block_trackers = block_trackers;
                            settings.https_only = https_only;
                            save_json("settings.json", &settings);
                            for item in suggestions {
                                shortcuts.add(&item.title, &item.url);
                            }
                            save_json("shortcuts.json", &shortcuts);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::PageNavigate { url } => {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == tab_id) {
                                navigate_active_tab(tab, &url, &settings, &window);
                            }
                        }
                        PageCommand::AddBookmark { title, url, folder } => {
                            bookmarks.add(&title, &url, &folder);
                            save_json("bookmarks.json", &bookmarks);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::UpdateBookmark { id, title, url, folder } => {
                            bookmarks.update(id, &title, &url, &folder);
                            save_json("bookmarks.json", &bookmarks);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::DeleteBookmark { id } => {
                            bookmarks.delete(id);
                            save_json("bookmarks.json", &bookmarks);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::MoveBookmark { id, delta, folder } => {
                            bookmarks.move_item_in_folder(id, delta, folder.as_deref());
                            save_json("bookmarks.json", &bookmarks);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::AddFolder { name } => {
                            bookmarks.add_folder(&name);
                            save_json("bookmarks.json", &bookmarks);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::DeleteFolder { name } => {
                            bookmarks.delete_folder(&name);
                            save_json("bookmarks.json", &bookmarks);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::ImportBookmarks { json } => {
                            match bookmarks.import_json(&json) {
                                Ok(count) => {
                                    save_json("bookmarks.json", &bookmarks);
                                    push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                                    if let Some(tab) = tabs.iter().find(|t| t.id == tab_id) {
                                        push_toast(tab, &format!("Imported {count} bookmark(s)"), false);
                                    }
                                }
                                Err(err) => {
                                    if let Some(tab) = tabs.iter().find(|t| t.id == tab_id) {
                                        push_toast(tab, &err, true);
                                    }
                                }
                            }
                        }
                        PageCommand::ResetBookmarks => {
                            bookmarks = BookmarkStore::default();
                            save_json("bookmarks.json", &bookmarks);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::AddShortcut { title, url } => {
                            shortcuts.add(&title, &url);
                            save_json("shortcuts.json", &shortcuts);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::DeleteShortcut { id } => {
                            shortcuts.delete(id);
                            save_json("shortcuts.json", &shortcuts);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::DeleteHistory { id } => {
                            history_log.delete(id);
                            save_json("history.json", &history_log);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::ClearHistory => {
                            history_log.clear();
                            save_json("history.json", &history_log);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::ClearDownloads => {
                            downloads.clear();
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                        PageCommand::RefreshPalette => {
                            system_palette = detect_system_palette();
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                            if let Some(tab) = tabs.iter().find(|t| t.id == tab_id) {
                                push_toast(tab, &format!("Synced theme ({})", system_palette.accent), false);
                            }
                        }
                        PageCommand::UpdateSettings {
                            theme,
                            search_engine,
                            show_bookmarks_bar,
                            home_url,
                            default_zoom,
                            adaptive_theme,
                            accent_color,
                            glass_blur,
                            glass_opacity,
                            density,
                            font_family,
                            start_page_bg,
                            custom_bg_url,
                            show_quick_links,
                            block_trackers,
                            strip_tracking_params,
                            https_only,
                            send_dnt,
                        } => {
                            settings.theme = theme;
                            settings.search_engine = search_engine;
                            settings.show_bookmarks_bar = show_bookmarks_bar;
                            if let Some(home) = home_url {
                                let trimmed = home.trim();
                                if !trimmed.is_empty() {
                                    settings.home_url = normalize_input_with_engine(trimmed, settings.search_engine);
                                }
                            }
                            if let Some(z) = default_zoom {
                                settings.default_zoom = clamp_zoom(z);
                            }
                            if let Some(a) = adaptive_theme {
                                settings.adaptive_theme = a;
                                if a {
                                    system_palette = detect_system_palette();
                                }
                            }
                            if let Some(c) = accent_color {
                                if browser::parse_hex_rgb(&c).is_some() {
                                    settings.accent_color = c.trim().to_string();
                                }
                            }
                            if let Some(b) = glass_blur {
                                settings.glass_blur = b.clamp(8, 56);
                            }
                            if let Some(o) = glass_opacity {
                                settings.glass_opacity = o.clamp(16, 85);
                            }
                            if let Some(d) = density {
                                settings.density = d;
                            }
                            if let Some(f) = font_family {
                                settings.font_family = f;
                            }
                            if let Some(bg) = start_page_bg {
                                settings.start_page_bg = bg;
                            }
                            if let Some(url) = custom_bg_url {
                                settings.custom_bg_url = url.trim().to_string();
                            }
                            if let Some(ql) = show_quick_links {
                                settings.show_quick_links = ql;
                            }
                            if let Some(v) = block_trackers {
                                settings.block_trackers = v;
                            }
                            if let Some(v) = strip_tracking_params {
                                settings.strip_tracking_params = v;
                            }
                            if let Some(v) = https_only {
                                settings.https_only = v;
                            }
                            if let Some(v) = send_dnt {
                                settings.send_dnt = v;
                            }
                            save_json("settings.json", &settings);
                            let privacy_sync = format!(
                                "window.__ferrumPrivacyConfig = {{ blockTrackers: {}, sendDnt: {} }};",
                                settings.block_trackers, settings.send_dnt
                            );
                            for tab in &tabs {
                                if !is_internal_url(tab.history.current()) {
                                    let _ = tab.webview.evaluate_script(&privacy_sync);
                                }
                            }
                            let (w, h) = current_logical_size(&window);
                            let top = toolbar_height(settings.show_bookmarks_bar, menu_open);
                            layout_views(&toolbar, &tabs, active_tab_id, top, w, h);
                            push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                        }
                    }
                    push_toolbar_state(&toolbar, &tabs, active_tab_id, &bookmarks, &settings, &system_palette, menu_open, &closed_tabs, &privacy);
                }
                BrowserEvent::PageStarted(tab_id, url) => {
                    if let Some(tab) = tabs.iter_mut().find(|t| t.id == tab_id) {
                        let prev_url = tab.history.current().to_string();
                        if !is_internal_url(&url) {
                            privacy.record_visit(&url);
                            save_json("privacy.json", &privacy);
                        }
                        if tab.ignore_next_load_event {
                            tab.ignore_next_load_event = false;
                            tab.history.replace_current(url.clone());
                        } else {
                            tab.history.push(url.clone());
                        }
                        if prev_url != url {
                            tab.title = String::new();
                        }
                        tab.loading = true;
                        history_log.record(&tab.title, &url);
                        save_json("history.json", &history_log);
                    }
                    push_toolbar_state(&toolbar, &tabs, active_tab_id, &bookmarks, &settings, &system_palette, menu_open, &closed_tabs, &privacy);
                }
                BrowserEvent::PageFinished(tab_id, url) => {
                    if let Some(tab) = tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.history.replace_current(url.clone());
                        tab.loading = false;
                        history_log.record(&tab.title, &url);
                        save_json("history.json", &history_log);
                    }
                    push_toolbar_state(&toolbar, &tabs, active_tab_id, &bookmarks, &settings, &system_palette, menu_open, &closed_tabs, &privacy);
                }
                BrowserEvent::TitleChanged(tab_id, title) => {
                    let mut history_updated = false;
                    if let Some(tab) = tabs.iter_mut().find(|t| t.id == tab_id) {
                        let clean = title.trim();
                        tab.title = if clean.is_empty() {
                            internal_page_title(tab.history.current()).unwrap_or("New Tab").to_string()
                        } else {
                            clean.to_string()
                        };
                        history_updated = history_log.update_title_for_url(tab.history.current(), &tab.title);
                        if tab.id == active_tab_id {
                            update_window_title(&window, &tab.title);
                        }
                    }
                    if history_updated {
                        save_json("history.json", &history_log);
                        push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                    }
                    push_toolbar_state(&toolbar, &tabs, active_tab_id, &bookmarks, &settings, &system_palette, menu_open, &closed_tabs, &privacy);
                }
                BrowserEvent::DownloadStarted(url, path) => {
                    downloads.start(&url, &path);
                    push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                }
                BrowserEvent::DownloadFinished(url, path, success) => {
                    downloads.finish(&url, path.as_deref(), success);
                    push_internal_state_all(&tabs, &settings, &system_palette, &bookmarks, &shortcuts, &history_log, &downloads, &privacy);
                }
            },
            _ => {}
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn close_tab(
    id: u64,
    tabs: &mut Vec<TabEntry>,
    active_tab_id: &mut u64,
    closed_tabs: &mut Vec<String>,
    window: &Window,
    toolbar: &WebView,
    show_bookmarks_bar: bool,
    menu_open: bool,
) {
    let Some(idx) = tabs.iter().position(|t| t.id == id) else {
        return;
    };

    if tabs.len() == 1 {
        let tab = &mut tabs[0];
        tab.history = History::new(HOME_URL);
        tab.title = String::from("New Tab");
        tab.loading = false;
        tab.ignore_next_load_event = true;
        tab.zoom = 1.0;
        let _ = tab.webview.zoom(1.0);
        load_target(&tab.webview, HOME_URL);
        update_window_title(window, "New Tab");
        return;
    }

    let removed = tabs.remove(idx);
    let url = removed.history.current().to_string();
    if url != HOME_URL {
        closed_tabs.push(url);
        if closed_tabs.len() > 25 {
            closed_tabs.remove(0);
        }
    }

    if *active_tab_id == id {
        let next_idx = idx.min(tabs.len() - 1);
        *active_tab_id = tabs[next_idx].id;
        update_window_title(window, &tabs[next_idx].title);
    }

    let (w, h) = current_logical_size(window);
    let top = toolbar_height(show_bookmarks_bar, menu_open);
    layout_views(toolbar, tabs, *active_tab_id, top, w, h);
}
