#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod browser;
mod ui;

use browser::{
    clamp_zoom, icon_label_for_url, is_secure_url, normalize_input, BookmarkStore, History,
    TabInfo, ToolbarState, HOME_URL,
};
use serde::Deserialize;
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Window, WindowBuilder},
};
use ui::{toolbar_height, HOME_PAGE_HTML, TOOLBAR_HTML};
use wry::{
    dpi::{LogicalPosition, LogicalSize as WryLogicalSize},
    PageLoadEvent, Rect, WebView, WebViewBuilder,
};

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcCommand {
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
    NewTab,
    SelectTab { id: u64 },
    CloseTab { id: u64 },
    CloseActiveTab,
    NextTab,
    PrevTab,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    OpenDevtools,
}

#[derive(Debug)]
enum BrowserEvent {
    Ipc(IpcCommand),
    PageStarted(u64, String),
    PageFinished(u64, String),
    TitleChanged(u64, String),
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

fn load_target(webview: &WebView, url: &str) {
    if url == HOME_URL {
        let _ = webview.load_html(HOME_PAGE_HTML);
    } else {
        let _ = webview.load_url(url);
    }
}

fn create_tab(
    id: u64,
    window: &Window,
    proxy: &EventLoopProxy<BrowserEvent>,
    width: f64,
    height: f64,
    top_offset: f64,
) -> wry::Result<TabEntry> {
    let load_proxy = proxy.clone();
    let title_proxy = proxy.clone();
    let webview = WebViewBuilder::new()
        .with_html(HOME_PAGE_HTML)
        .with_bounds(content_rect(width, height, top_offset))
        .with_devtools(true)
        .with_hotkeys_zoom(true)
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
        .build_as_child(window)?;

    Ok(TabEntry {
        id,
        history: History::new(HOME_URL),
        title: String::from("New Tab"),
        loading: false,
        ignore_next_load_event: false,
        zoom: 1.0,
        webview,
    })
}

fn layout_views(
    window: &Window,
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
    let _ = window;
}

fn update_window_title(window: &Window, title: &str) {
    let clean = title.trim();
    if clean.is_empty() || clean == "New Tab" {
        window.set_title("Ferrum Browser");
    } else {
        window.set_title(&format!("{clean} — Ferrum Browser"));
    }
}

fn push_toolbar_state(
    toolbar: &WebView,
    tabs: &[TabEntry],
    active_tab_id: u64,
    bookmarks: &BookmarkStore,
    show_bookmarks_bar: bool,
    menu_open: bool,
) {
    let Some(active) = tabs.iter().find(|t| t.id == active_tab_id) else {
        return;
    };

    let current = active.history.current().to_string();
    let is_home = current == HOME_URL;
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
            let title = if t.title.trim().is_empty() {
                String::from("New Tab")
            } else {
                t.title.clone()
            };
            TabInfo {
                id: t.id,
                title,
                initial: icon_label_for_url(&url),
                url,
                is_home: home,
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
        url: current,
        display_url,
        can_go_back: active.history.can_go_back(),
        can_go_forward: active.history.can_go_forward(),
        loading: active.loading,
        show_bookmarks_bar,
        menu_open,
        zoom_percent: (active.zoom * 100.0).round() as u32,
        tabs: tab_infos,
        bookmarks: bookmarks.list().to_vec(),
    };

    if let Ok(json) = serde_json::to_string(&state) {
        let script = format!("window.__updateToolbarState && window.__updateToolbarState({json});");
        let _ = toolbar.evaluate_script(&script);
    }
}

fn current_logical_size(window: &Window) -> (f64, f64) {
    let size = window.inner_size().to_logical::<f64>(window.scale_factor());
    (size.width.max(1.0), size.height.max(1.0))
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<BrowserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let initial_width = 1280.0;
    let initial_height = 820.0;
    let mut show_bookmarks_bar = true;
    let mut menu_open = false;
    let initial_toolbar_height = toolbar_height(show_bookmarks_bar, menu_open);

    let window = WindowBuilder::new()
        .with_title("Ferrum Browser")
        .with_inner_size(LogicalSize::new(initial_width, initial_height))
        .with_min_inner_size(LogicalSize::new(560.0, 420.0))
        .build(&event_loop)
        .expect("failed to create application window");

    let ipc_proxy = proxy.clone();
    let toolbar = WebViewBuilder::new()
        .with_html(TOOLBAR_HTML)
        .with_bounds(toolbar_rect(initial_width, initial_toolbar_height))
        .with_ipc_handler(move |request| {
            if let Ok(cmd) = serde_json::from_str::<IpcCommand>(request.body()) {
                let _ = ipc_proxy.send_event(BrowserEvent::Ipc(cmd));
            }
        })
        .build_as_child(&window)?;

    let mut next_tab_id: u64 = 1;
    let first_tab = create_tab(
        next_tab_id,
        &window,
        &proxy,
        initial_width,
        initial_height,
        initial_toolbar_height,
    )?;
    let mut active_tab_id = first_tab.id;
    next_tab_id += 1;

    let mut tabs = vec![first_tab];
    let mut bookmarks = BookmarkStore::default();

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
                let top = toolbar_height(show_bookmarks_bar, menu_open);
                layout_views(
                    &window,
                    &toolbar,
                    &tabs,
                    active_tab_id,
                    top,
                    logical.width,
                    logical.height,
                );
            }
            Event::WindowEvent {
                event: WindowEvent::ScaleFactorChanged { new_inner_size, .. },
                ..
            } => {
                let logical = new_inner_size.to_logical::<f64>(window.scale_factor());
                let top = toolbar_height(show_bookmarks_bar, menu_open);
                layout_views(
                    &window,
                    &toolbar,
                    &tabs,
                    active_tab_id,
                    top,
                    logical.width,
                    logical.height,
                );
            }
            Event::UserEvent(browser_event) => match browser_event {
                BrowserEvent::Ipc(cmd) => match cmd {
                    IpcCommand::Ready => {
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::Navigate { url } => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            let target = normalize_input(&url);
                            tab.history.push(target.clone());
                            tab.loading = target != HOME_URL;
                            tab.ignore_next_load_event = true;
                            load_target(&tab.webview, &target);
                            if target == HOME_URL {
                                tab.title = String::from("New Tab");
                                update_window_title(&window, &tab.title);
                            }
                        }
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::Back => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            if let Some(target) = tab.history.go_back().map(str::to_string) {
                                tab.loading = target != HOME_URL;
                                tab.ignore_next_load_event = true;
                                load_target(&tab.webview, &target);
                                if target == HOME_URL {
                                    tab.title = String::from("New Tab");
                                    update_window_title(&window, &tab.title);
                                }
                            }
                        }
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::Forward => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            if let Some(target) = tab.history.go_forward().map(str::to_string) {
                                tab.loading = target != HOME_URL;
                                tab.ignore_next_load_event = true;
                                load_target(&tab.webview, &target);
                                if target == HOME_URL {
                                    tab.title = String::from("New Tab");
                                    update_window_title(&window, &tab.title);
                                }
                            }
                        }
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::Reload => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            let target = tab.history.current().to_string();
                            tab.loading = target != HOME_URL;
                            tab.ignore_next_load_event = true;
                            load_target(&tab.webview, &target);
                        }
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::Stop => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            let _ = tab.webview.evaluate_script("window.stop();");
                            tab.loading = false;
                        }
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::Home => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            tab.history.push(HOME_URL);
                            tab.loading = false;
                            tab.ignore_next_load_event = true;
                            load_target(&tab.webview, HOME_URL);
                            tab.title = String::from("New Tab");
                            update_window_title(&window, &tab.title);
                        }
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::ToggleBookmark => {
                        if let Some(tab) = tabs.iter().find(|t| t.id == active_tab_id) {
                            bookmarks.toggle(&tab.title, tab.history.current());
                        }
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::ToggleBookmarksBar => {
                        show_bookmarks_bar = !show_bookmarks_bar;
                        let (w, h) = current_logical_size(&window);
                        let top = toolbar_height(show_bookmarks_bar, menu_open);
                        layout_views(&window, &toolbar, &tabs, active_tab_id, top, w, h);
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::ToggleMenu => {
                        menu_open = !menu_open;
                        let (w, h) = current_logical_size(&window);
                        let top = toolbar_height(show_bookmarks_bar, menu_open);
                        layout_views(&window, &toolbar, &tabs, active_tab_id, top, w, h);
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::NewTab => {
                        let (w, h) = current_logical_size(&window);
                        let top = toolbar_height(show_bookmarks_bar, menu_open);
                        let new_id = next_tab_id;
                        if let Ok(tab) = create_tab(new_id, &window, &proxy, w, h, top) {
                            next_tab_id += 1;
                            tabs.push(tab);
                            active_tab_id = new_id;
                            layout_views(&window, &toolbar, &tabs, active_tab_id, top, w, h);
                            update_window_title(&window, "New Tab");
                        }
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::SelectTab { id } => {
                        if tabs.iter().any(|t| t.id == id) {
                            active_tab_id = id;
                            let (w, h) = current_logical_size(&window);
                            let top = toolbar_height(show_bookmarks_bar, menu_open);
                            layout_views(&window, &toolbar, &tabs, active_tab_id, top, w, h);
                            if let Some(tab) = tabs.iter().find(|t| t.id == active_tab_id) {
                                update_window_title(&window, &tab.title);
                            }
                            push_toolbar_state(
                                &toolbar,
                                &tabs,
                                active_tab_id,
                                &bookmarks,
                                show_bookmarks_bar,
                                menu_open,
                            );
                        }
                    }
                    IpcCommand::CloseTab { id } => {
                        close_tab(
                            id,
                            &mut tabs,
                            &mut active_tab_id,
                            &window,
                            &toolbar,
                            show_bookmarks_bar,
                            menu_open,
                        );
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::CloseActiveTab => {
                        close_tab(
                            active_tab_id,
                            &mut tabs,
                            &mut active_tab_id,
                            &window,
                            &toolbar,
                            show_bookmarks_bar,
                            menu_open,
                        );
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::NextTab | IpcCommand::PrevTab => {
                        if tabs.len() > 1 {
                            if let Some(idx) = tabs.iter().position(|t| t.id == active_tab_id) {
                                let next_idx = if matches!(cmd, IpcCommand::NextTab) {
                                    (idx + 1) % tabs.len()
                                } else {
                                    (idx + tabs.len() - 1) % tabs.len()
                                };
                                active_tab_id = tabs[next_idx].id;
                                let (w, h) = current_logical_size(&window);
                                let top = toolbar_height(show_bookmarks_bar, menu_open);
                                layout_views(&window, &toolbar, &tabs, active_tab_id, top, w, h);
                                update_window_title(&window, &tabs[next_idx].title);
                            }
                        }
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::ZoomIn => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            tab.zoom = clamp_zoom(((tab.zoom + 0.1) * 10.0).round() / 10.0);
                            let _ = tab.webview.zoom(tab.zoom);
                        }
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::ZoomOut => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            tab.zoom = clamp_zoom(((tab.zoom - 0.1) * 10.0).round() / 10.0);
                            let _ = tab.webview.zoom(tab.zoom);
                        }
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::ZoomReset => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            tab.zoom = 1.0;
                            let _ = tab.webview.zoom(1.0);
                        }
                        push_toolbar_state(
                            &toolbar,
                            &tabs,
                            active_tab_id,
                            &bookmarks,
                            show_bookmarks_bar,
                            menu_open,
                        );
                    }
                    IpcCommand::OpenDevtools => {
                        if let Some(tab) = tabs.iter().find(|t| t.id == active_tab_id) {
                            tab.webview.open_devtools();
                        }
                    }
                },
                BrowserEvent::PageStarted(tab_id, url) => {
                    if let Some(tab) = tabs.iter_mut().find(|t| t.id == tab_id) {
                        if tab.ignore_next_load_event {
                            tab.ignore_next_load_event = false;
                            tab.history.replace_current(url);
                        } else {
                            tab.history.push(url);
                        }
                        tab.loading = true;
                    }
                    push_toolbar_state(
                        &toolbar,
                        &tabs,
                        active_tab_id,
                        &bookmarks,
                        show_bookmarks_bar,
                        menu_open,
                    );
                }
                BrowserEvent::PageFinished(tab_id, url) => {
                    if let Some(tab) = tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.history.replace_current(url);
                        tab.loading = false;
                    }
                    push_toolbar_state(
                        &toolbar,
                        &tabs,
                        active_tab_id,
                        &bookmarks,
                        show_bookmarks_bar,
                        menu_open,
                    );
                }
                BrowserEvent::TitleChanged(tab_id, title) => {
                    if let Some(tab) = tabs.iter_mut().find(|t| t.id == tab_id) {
                        let clean = title.trim();
                        tab.title = if clean.is_empty() {
                            String::from("New Tab")
                        } else {
                            clean.to_string()
                        };
                        if tab.id == active_tab_id {
                            update_window_title(&window, &tab.title);
                        }
                    }
                    push_toolbar_state(
                        &toolbar,
                        &tabs,
                        active_tab_id,
                        &bookmarks,
                        show_bookmarks_bar,
                        menu_open,
                    );
                }
            },
            _ => {}
        }
    });
}

fn close_tab(
    id: u64,
    tabs: &mut Vec<TabEntry>,
    active_tab_id: &mut u64,
    window: &Window,
    toolbar: &WebView,
    show_bookmarks_bar: bool,
    menu_open: bool,
) {
    let Some(idx) = tabs.iter().position(|t| t.id == id) else {
        return;
    };

    // Keep at least one tab open: reset the last tab to the New Tab page.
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

    tabs.remove(idx);

    if *active_tab_id == id {
        let next_idx = idx.min(tabs.len() - 1);
        *active_tab_id = tabs[next_idx].id;
        update_window_title(window, &tabs[next_idx].title);
    }

    let (w, h) = current_logical_size(window);
    let top = toolbar_height(show_bookmarks_bar, menu_open);
    layout_views(window, toolbar, tabs, *active_tab_id, top, w, h);
}
