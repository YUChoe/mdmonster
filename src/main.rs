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
    OpenPath(PathBuf),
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

// 드롭된 파일 중 마크다운 확장자 여부 판별.
fn is_markdown(p: &Path) -> bool {
    matches!(
        p.extension()
            .and_then(|e| e.to_str())
            .map(str::to_lowercase)
            .as_deref(),
        Some("md" | "markdown" | "mdown" | "mkd")
    )
}

fn title_for(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "mdmonster".to_string())
}

// 현재 경로의 마크다운을 렌더해 상태에 저장한다.
// reset_scroll: 새 문서면 true(스크롤 초기화), 라이브 리로드면 false(위치 유지).
fn render_into(state: &Arc<Mutex<AppState>>, reset_scroll: bool) {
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
    let html = render::page(&md, &md_dir, &config, &title_for(&path), reset_scroll);
    state.lock().unwrap().html = html;
}

fn main() -> wry::Result<()> {
    // Windows: tao 드롭 타겟을 끄면 tao가 OLE 초기화를 건너뛰므로 직접 초기화한다.
    // 초기화하지 않으면 WebView2가 드롭 타겟을 등록하지 못해 드래그앤드롭이 거부된다.
    #[cfg(target_os = "windows")]
    unsafe {
        use windows::Win32::System::Ole::OleInitialize;
        let _ = OleInitialize(None);
    }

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

    let win_cfg = config.window.clone(); // 창 생성용(config는 아래에서 state로 이동)

    let state = Arc::new(Mutex::new(AppState {
        path: path.clone(),
        html: String::new(),
        config,
    }));
    render_into(&state, true);

    let mut window_builder = WindowBuilder::new()
        .with_title(title_for(&path))
        .with_min_inner_size(tao::dpi::LogicalSize::new(
            win_cfg.min_width as f64,
            win_cfg.min_height as f64,
        ));
    // 저장된 창 크기/위치가 있으면 복원하고, 없으면 기본 크기로 표시한다.
    match (win_cfg.width, win_cfg.height) {
        (Some(w), Some(h)) => {
            window_builder =
                window_builder.with_inner_size(tao::dpi::PhysicalSize::new(w, h));
        }
        _ => {
            window_builder =
                window_builder.with_inner_size(tao::dpi::LogicalSize::new(1000.0, 800.0));
        }
    }
    if let (Some(x), Some(y)) = (win_cfg.x, win_cfg.y) {
        window_builder = window_builder.with_position(tao::dpi::PhysicalPosition::new(x, y));
    }
    // Windows: tao의 OLE 드롭 타겟을 끄지 않으면 WebView2 드롭 핸들러가 이벤트를 받지 못한다.
    #[cfg(target_os = "windows")]
    {
        use tao::platform::windows::WindowBuilderExtWindows;
        window_builder = window_builder.with_drag_and_drop(false);
    }
    let window = window_builder.build(&event_loop).unwrap();

    let state_proto = state.clone();
    let state_ipc = state.clone();
    let proxy_ipc = proxy.clone();
    let proxy_dd = proxy.clone();

    let webview = WebViewBuilder::new()
        .with_custom_protocol("app".into(), move |_id, req| assets::handle(&state_proto, req))
        .with_ipc_handler(move |req| ipc::handle(req.body(), &state_ipc, &proxy_ipc))
        .with_drag_drop_handler(move |event| {
            // 드롭된 마크다운 파일을 현재 창에서 연다.
            if let wry::DragDropEvent::Drop { paths, .. } = event {
                if let Some(p) = paths.into_iter().find(|p| is_markdown(p)) {
                    let _ = proxy_dd.send_event(UserEvent::OpenPath(p));
                }
                return true; // 기본 동작(웹 파일 입력) 차단
            }
            false
        })
        .with_navigation_handler(|uri: String| {
            // 앱 내부 origin(내부 앵커 이동 포함)만 허용하고 외부 링크는 무시한다.
            // origin: 다른 OS는 app://localhost, Windows(WebView2)는 http://app.localhost 로 매핑됨
            uri.starts_with("app://")
                || uri.starts_with("http://app.localhost")
                || uri.starts_with("https://app.localhost")
        })
        .with_url("app://localhost/")
        .build(&window)?;

    let mut _watcher = watch::start(&path, proxy.clone());

    event_loop.run(move |event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;

        // 새 파일로 전환: 상태·타이틀·감시자 갱신 후 재로드(스크롤은 새 문서 플래그로 초기화).
        macro_rules! open_path {
            ($p:expr) => {{
                let p: PathBuf = $p;
                state.lock().unwrap().path = p.clone();
                render_into(&state, true);
                window.set_title(&title_for(&p));
                _watcher = watch::start(&p, proxy.clone());
                let _ = webview.reload();
            }};
        }

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                // 종료 직전 창 위치/크기를 저장한다. 최소화 상태는 좌표가 비정상이므로 건너뛴다.
                if !window.is_minimized() {
                    if let Ok(pos) = window.outer_position() {
                        let size = window.inner_size();
                        let mut s = state.lock().unwrap();
                        // 위치/크기만 갱신하고 min_width/min_height 등 사용자 설정은 유지한다.
                        s.config.window.x = Some(pos.x);
                        s.config.window.y = Some(pos.y);
                        s.config.window.width = Some(size.width);
                        s.config.window.height = Some(size.height);
                        s.config.save();
                    }
                }
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::Reload) => {
                render_into(&state, false);
                let _ = webview.reload();
            }
            Event::UserEvent(UserEvent::OpenDialog) => {
                if let Some(p) = open_dialog() {
                    open_path!(p);
                }
            }
            Event::UserEvent(UserEvent::OpenPath(p)) => {
                open_path!(p);
            }
            _ => {}
        }
    });
}
