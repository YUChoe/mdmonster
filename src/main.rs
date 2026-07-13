// mdmonster: 단독 실행 Markdown 뷰어 (Rust + wry/tao).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod config;
mod ipc;
mod render;
mod watch;

use config::Config;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

pub enum UserEvent {
    Reload,
    OpenDialog,
}

pub struct AppState {
    pub path: PathBuf,
    pub html: String,
    pub config: Config,
}

fn open_dialog() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Markdown", &["md", "markdown", "mdown", "mkd"])
        .pick_file()
}

fn title_for(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "mdmonster".to_string())
}

// 현재 경로의 마크다운을 렌더해 상태에 저장한다.
fn render_into(state: &Arc<Mutex<AppState>>) {
    let (path, config) = {
        let s = state.lock().unwrap();
        (s.path.clone(), s.config.clone())
    };
    let md = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        format!(
            "# 파일을 읽을 수 없습니다\n\n`{}`\n\n```\n{}\n```",
            path.display(),
            e
        )
    });
    let md_dir = path.parent().unwrap_or(Path::new(".")).to_path_buf();
    let html = render::page(&md, &md_dir, &config, &title_for(&path));
    state.lock().unwrap().html = html;
}

fn main() -> wry::Result<()> {
    let config = Config::load();
    let cli = std::env::args().nth(1).map(PathBuf::from);
    let path = match cli {
        Some(p) => p,
        None => match open_dialog() {
            Some(p) => p,
            None => return Ok(()),
        },
    };

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let state = Arc::new(Mutex::new(AppState {
        path: path.clone(),
        html: String::new(),
        config,
    }));
    render_into(&state);

    let window = WindowBuilder::new()
        .with_title(title_for(&path))
        .with_inner_size(tao::dpi::LogicalSize::new(1000.0, 800.0))
        .build(&event_loop)
        .unwrap();

    let state_proto = state.clone();
    let state_ipc = state.clone();
    let proxy_ipc = proxy.clone();

    let webview = WebViewBuilder::new()
        .with_custom_protocol("app".into(), move |_id, req| assets::handle(&state_proto, req))
        .with_ipc_handler(move |req| ipc::handle(req.body(), &state_ipc, &proxy_ipc))
        .with_navigation_handler(|uri: String| {
            // 앱 origin: 다른 OS는 app://localhost, Windows(WebView2)는 http://app.localhost 로 매핑됨
            let internal = uri.starts_with("app://")
                || uri.starts_with("http://app.localhost")
                || uri.starts_with("https://app.localhost");
            if internal {
                true
            } else if uri.starts_with("http://")
                || uri.starts_with("https://")
                || uri.starts_with("mailto:")
            {
                let _ = open::that(&uri); // 외부 링크는 기본 브라우저로
                false
            } else {
                true
            }
        })
        .with_url("app://localhost/")
        .build(&window)?;

    let mut _watcher = watch::start(&path, proxy.clone());

    event_loop.run(move |event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::Reload) => {
                render_into(&state);
                let _ = webview.load_url("app://localhost/");
            }
            Event::UserEvent(UserEvent::OpenDialog) => {
                if let Some(p) = open_dialog() {
                    state.lock().unwrap().path = p.clone();
                    render_into(&state);
                    window.set_title(&title_for(&p));
                    _watcher = watch::start(&p, proxy.clone());
                    let _ = webview.load_url("app://localhost/");
                }
            }
            _ => {}
        }
    });
}
