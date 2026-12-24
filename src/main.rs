mod browser;
mod ui;

use browser::{normalize_input, BookmarkStore, History, ToolbarState, HOME_URL};
use serde::Deserialize;
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};
use ui::{HOME_PAGE_HTML, TOOLBAR_HEIGHT, TOOLBAR_HTML};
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
    Home,
    ToggleBookmark,
}

#[derive(Debug)]
enum BrowserEvent {
    Ipc(IpcCommand),
    PageStarted(String),
    PageFinished(String),
    TitleChanged(String),
}

fn toolbar_rect(width: f64) -> Rect {
    Rect {
        position: LogicalPosition::new(0.0, 0.0).into(),
        size: WryLogicalSize::new(width.max(1.0), TOOLBAR_HEIGHT).into(),
    }
}

fn content_rect(width: f64, height: f64) -> Rect {
    Rect {
        position: LogicalPosition::new(0.0, TOOLBAR_HEIGHT).into(),
        size: WryLogicalSize::new(width.max(1.0), (height - TOOLBAR_HEIGHT).max(1.0)).into(),
    }
}

fn load_target(content: &WebView, url: &str) {
    if url == HOME_URL {
        let _ = content.load_html(HOME_PAGE_HTML);
    } else {
        let _ = content.load_url(url);
    }
}

fn push_toolbar_state(
    toolbar: &WebView,
    history: &History,
    bookmarks: &BookmarkStore,
    loading: bool,
) {
    let current = history.current().to_string();
    let display_url = if current == HOME_URL {
        String::new()
    } else {
        current.clone()
    };
    let state = ToolbarState {
        is_bookmarked: bookmarks.is_bookmarked(&current),
        url: current,
        display_url,
        can_go_back: history.can_go_back(),
        can_go_forward: history.can_go_forward(),
        loading,
        bookmarks: bookmarks.list().to_vec(),
    };
    if let Ok(json) = serde_json::to_string(&state) {
        let script = format!("window.__updateToolbarState && window.__updateToolbarState({json});");
        let _ = toolbar.evaluate_script(&script);
    }
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<BrowserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let initial_width = 1200.0;
    let initial_height = 780.0;

    let window = WindowBuilder::new()
        .with_title("Ferrum Browser")
        .with_inner_size(LogicalSize::new(initial_width, initial_height))
        .with_min_inner_size(LogicalSize::new(560.0, 420.0))
        .build(&event_loop)
        .expect("failed to create application window");

    let ipc_proxy = proxy.clone();
    let toolbar = WebViewBuilder::new()
        .with_html(TOOLBAR_HTML)
        .with_bounds(toolbar_rect(initial_width))
        .with_ipc_handler(move |request| {
            if let Ok(cmd) = serde_json::from_str::<IpcCommand>(request.body()) {
                let _ = ipc_proxy.send_event(BrowserEvent::Ipc(cmd));
            }
        })
        .build_as_child(&window)?;

    let load_proxy = proxy.clone();
    let title_proxy = proxy;
    let content = WebViewBuilder::new()
        .with_html(HOME_PAGE_HTML)
        .with_bounds(content_rect(initial_width, initial_height))
        .with_on_page_load_handler(move |event, url| {
            if url.starts_with("http://") || url.starts_with("https://") {
                match event {
                    PageLoadEvent::Started => {
                        let _ = load_proxy.send_event(BrowserEvent::PageStarted(url));
                    }
                    PageLoadEvent::Finished => {
                        let _ = load_proxy.send_event(BrowserEvent::PageFinished(url));
                    }
                }
            }
        })
        .with_document_title_changed_handler(move |title| {
            let _ = title_proxy.send_event(BrowserEvent::TitleChanged(title));
        })
        .build_as_child(&window)?;

    let mut history = History::new(HOME_URL);
    let mut bookmarks = BookmarkStore::default();
    let mut current_title = String::from("New Tab");
    let mut loading = false;
    let mut ignore_next_load_event = false;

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
                let _ = toolbar.set_bounds(toolbar_rect(logical.width));
                let _ = content.set_bounds(content_rect(logical.width, logical.height));
            }
            Event::WindowEvent {
                event: WindowEvent::ScaleFactorChanged { new_inner_size, .. },
                ..
            } => {
                let logical = new_inner_size.to_logical::<f64>(window.scale_factor());
                let _ = toolbar.set_bounds(toolbar_rect(logical.width));
                let _ = content.set_bounds(content_rect(logical.width, logical.height));
            }
            Event::UserEvent(browser_event) => match browser_event {
                BrowserEvent::Ipc(cmd) => match cmd {
                    IpcCommand::Ready => {
                        push_toolbar_state(&toolbar, &history, &bookmarks, loading);
                    }
                    IpcCommand::Navigate { url } => {
                        let target = normalize_input(&url);
                        history.push(target.clone());
                        loading = target != HOME_URL;
                        ignore_next_load_event = true;
                        load_target(&content, &target);
                        if target == HOME_URL {
                            current_title = String::from("New Tab");
                            window.set_title("Ferrum Browser");
                        }
                        push_toolbar_state(&toolbar, &history, &bookmarks, loading);
                    }
                    IpcCommand::Back => {
                        if let Some(target) = history.go_back().map(str::to_string) {
                            loading = target != HOME_URL;
                            ignore_next_load_event = true;
                            load_target(&content, &target);
                            if target == HOME_URL {
                                current_title = String::from("New Tab");
                                window.set_title("Ferrum Browser");
                            }
                            push_toolbar_state(&toolbar, &history, &bookmarks, loading);
                        }
                    }
                    IpcCommand::Forward => {
                        if let Some(target) = history.go_forward().map(str::to_string) {
                            loading = target != HOME_URL;
                            ignore_next_load_event = true;
                            load_target(&content, &target);
                            if target == HOME_URL {
                                current_title = String::from("New Tab");
                                window.set_title("Ferrum Browser");
                            }
                            push_toolbar_state(&toolbar, &history, &bookmarks, loading);
                        }
                    }
                    IpcCommand::Reload => {
                        let target = history.current().to_string();
                        loading = target != HOME_URL;
                        ignore_next_load_event = true;
                        load_target(&content, &target);
                        push_toolbar_state(&toolbar, &history, &bookmarks, loading);
                    }
                    IpcCommand::Home => {
                        history.push(HOME_URL);
                        loading = false;
                        ignore_next_load_event = true;
                        load_target(&content, HOME_URL);
                        current_title = String::from("New Tab");
                        window.set_title("Ferrum Browser");
                        push_toolbar_state(&toolbar, &history, &bookmarks, loading);
                    }
                    IpcCommand::ToggleBookmark => {
                        bookmarks.toggle(&current_title, history.current());
                        push_toolbar_state(&toolbar, &history, &bookmarks, loading);
                    }
                },
                BrowserEvent::PageStarted(url) => {
                    if ignore_next_load_event {
                        ignore_next_load_event = false;
                        history.replace_current(url);
                    } else {
                        history.push(url);
                    }
                    loading = true;
                    push_toolbar_state(&toolbar, &history, &bookmarks, loading);
                }
                BrowserEvent::PageFinished(url) => {
                    history.replace_current(url);
                    loading = false;
                    push_toolbar_state(&toolbar, &history, &bookmarks, loading);
                }
                BrowserEvent::TitleChanged(title) => {
                    current_title = title.clone();
                    if title.trim().is_empty() {
                        window.set_title("Ferrum Browser");
                    } else {
                        window.set_title(&format!("{title} — Ferrum Browser"));
                    }
                }
            },
            _ => {}
        }
    });
}
