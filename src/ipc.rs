// WebView → Rust 메시지 처리. "cmd:arg" 단순 포맷.
use crate::{AppState, UserEvent};
use std::sync::{Arc, Mutex};
use tao::event_loop::EventLoopProxy;

pub fn handle(body: &str, state: &Arc<Mutex<AppState>>, proxy: &EventLoopProxy<UserEvent>) {
    let (cmd, arg) = match body.split_once(':') {
        Some((c, a)) => (c, a),
        None => (body, ""),
    };

    match cmd {
        "open" => {
            let _ = proxy.send_event(UserEvent::OpenDialog);
        }
        "theme" => {
            let mut s = state.lock().unwrap();
            s.config.theme = arg.to_string();
            s.config.save();
        }
        "fontsize" => {
            if let Ok(v) = arg.parse::<u32>() {
                let mut s = state.lock().unwrap();
                s.config.font.size = v;
                s.config.save();
            }
        }
        "lineheight" => {
            if let Ok(v) = arg.parse::<f32>() {
                let mut s = state.lock().unwrap();
                s.config.font.line_height = v;
                s.config.save();
            }
        }
        "bodyfont" => {
            let mut s = state.lock().unwrap();
            s.config.font.body_family = arg.to_string();
            s.config.save();
        }
        "codefont" => {
            let mut s = state.lock().unwrap();
            s.config.font.code_family = arg.to_string();
            s.config.save();
        }
        _ => {}
    }
}
