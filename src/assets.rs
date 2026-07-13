// 내장 자산 + 렌더된 페이지 + 로컬 이미지를 커스텀 프로토콜로 서빙.
use crate::AppState;
use rust_embed::RustEmbed;
use std::borrow::Cow;
use std::fs;
use std::sync::{Arc, Mutex};
use wry::http::{header::CONTENT_TYPE, Request, Response};

#[derive(RustEmbed)]
#[folder = "assets/"]
struct Asset;

fn mime_for(path: &str) -> &'static str {
    let p = path.to_lowercase();
    if p.ends_with(".js") {
        "text/javascript"
    } else if p.ends_with(".css") {
        "text/css"
    } else if p.ends_with(".html") {
        "text/html"
    } else if p.ends_with(".svg") {
        "image/svg+xml"
    } else if p.ends_with(".png") {
        "image/png"
    } else if p.ends_with(".jpg") || p.ends_with(".jpeg") {
        "image/jpeg"
    } else if p.ends_with(".gif") {
        "image/gif"
    } else if p.ends_with(".webp") {
        "image/webp"
    } else if p.ends_with(".woff2") {
        "font/woff2"
    } else if p.ends_with(".woff") {
        "font/woff"
    } else if p.ends_with(".ttf") {
        "font/ttf"
    } else {
        "application/octet-stream"
    }
}

fn resp(body: Cow<'static, [u8]>, mime: &str) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .header(CONTENT_TYPE, mime)
        .body(body)
        .unwrap()
}

fn not_found() -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .status(404)
        .body(Cow::Owned(Vec::new()))
        .unwrap()
}

// 쿼리 문자열에서 p=<urlencoded 경로>를 추출해 디코딩한다.
fn decode_path_query(query: &str) -> Option<String> {
    for kv in query.split('&') {
        if let Some(v) = kv.strip_prefix("p=") {
            return urlencoding::decode(v).ok().map(|c| c.into_owned());
        }
    }
    None
}

pub fn handle(
    state: &Arc<Mutex<AppState>>,
    request: Request<Vec<u8>>,
) -> Response<Cow<'static, [u8]>> {
    let uri = request.uri();
    let path = uri.path();

    match path {
        "/" | "/index.html" => {
            let html = state.lock().unwrap().html.clone();
            resp(Cow::Owned(html.into_bytes()), "text/html")
        }
        "/local" => {
            let query = uri.query().unwrap_or("");
            let Some(file) = decode_path_query(query) else {
                return not_found();
            };
            match fs::read(&file) {
                Ok(bytes) => resp(Cow::Owned(bytes), mime_for(&file)),
                Err(_) => not_found(),
            }
        }
        _ => {
            let rel = path.trim_start_matches('/');
            match Asset::get(rel) {
                Some(f) => resp(f.data, mime_for(rel)),
                None => not_found(),
            }
        }
    }
}
