use crate::AppState;
use rust_embed::RustEmbed;
use std::borrow::Cow;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use wry::http::{Method, Request, Response};

#[derive(RustEmbed)]
#[folder = "assets/"]
struct Asset;

pub fn image_mime(path: &Path) -> Option<&'static str> {
    Some(
        match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "svg" => "image/svg+xml",
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "bmp" => "image/bmp",
            "ico" => "image/x-icon",
            "avif" => "image/avif",
            _ => return None,
        },
    )
}

const APP_CSP: &str = concat!(
    "default-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; ",
    "script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; ",
    "img-src 'self' https: http: data:; frame-src 'self'"
);

const MERMAID_CSP: &str = concat!(
    "sandbox allow-scripts; default-src 'none'; base-uri 'none'; form-action 'none'; ",
    "script-src 'self'; style-src 'self' 'unsafe-inline'; img-src data:"
);

type Content = Response<Cow<'static, [u8]>>;

fn response(body: Cow<'static, [u8]>, mime: &str, csp: &str) -> Content {
    Response::builder()
        .header("Content-Type", mime)
        .header("Content-Security-Policy", csp)
        .header("X-Content-Type-Options", "nosniff")
        .header("Referrer-Policy", "no-referrer")
        .header("Cache-Control", "no-store")
        .body(body)
        .unwrap()
}

fn not_found() -> Content {
    Response::builder()
        .status(404)
        .body(Cow::Borrowed(&[][..]))
        .unwrap()
}

fn asset(path: &str) -> Option<Content> {
    let (mime, csp) = match path {
        "mermaid.html" => ("text/html; charset=utf-8", MERMAID_CSP),
        "app.js"
        | "mermaid-frame.js"
        | "vendor/mermaid.min.js"
        | "vendor/highlight.min.js"
        | "vendor/katex.min.js" => ("text/javascript", "default-src 'none'"),
        "style.css"
        | "vendor/github-markdown-light.css"
        | "vendor/github-markdown-dark.css"
        | "vendor/hljs-github.min.css"
        | "vendor/hljs-github-dark.min.css"
        | "vendor/katex.min.css" => ("text/css", "default-src 'none'"),
        p if p.starts_with("vendor/fonts/") && p.ends_with(".woff2") => {
            ("font/woff2", "default-src 'none'")
        }
        _ => return None,
    };
    Some(response(Asset::get(path)?.data, mime, csp))
}

pub fn handle(state: &Arc<Mutex<AppState>>, request: Request<Vec<u8>>) -> Content {
    let uri = request.uri();
    if request.method() != Method::GET
        || uri.scheme_str() != Some("app")
        || uri.authority().map(|a| a.as_str()) != Some("localhost")
        || uri.query().is_some()
    {
        return not_found();
    }
    let destination = request.headers().get("Sec-Fetch-Dest");
    match uri.path() {
        "/" => {
            let html = state.lock().unwrap().page.html.clone();
            response(
                Cow::Owned(html.into_bytes()),
                "text/html; charset=utf-8",
                APP_CSP,
            )
        }
        "/mermaid.html" if destination.is_some_and(|dest| dest != "iframe") => not_found(),
        path if path.starts_with("/image/") => {
            if destination.is_some_and(|dest| dest != "image") {
                return not_found();
            }
            let image = || {
                let (revision, index) = path.strip_prefix("/image/")?.split_once('/')?;
                let file = state
                    .lock()
                    .unwrap()
                    .page
                    .image(revision.parse().ok()?, index.parse().ok()?)?;
                let mime = image_mime(&file)?;
                let bytes = fs::read(file).ok()?;
                Some(response(
                    Cow::Owned(bytes),
                    mime,
                    "sandbox; default-src 'none'; frame-ancestors 'none'",
                ))
            };
            image().unwrap_or_else(not_found)
        }
        path => asset(path.trim_start_matches('/')).unwrap_or_else(not_found),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::Config, render};

    #[test]
    fn serves_only_registered_images_and_trusted_app_assets() {
        let dir = tempfile::tempdir().unwrap();
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>"#;
        fs::write(dir.path().join("document.svg"), svg).unwrap();
        fs::write(dir.path().join("unused.svg"), svg).unwrap();
        let config = Config::default();
        let page = render::page(
            Some("![Image](document.svg)"),
            dir.path(),
            &config,
            "Page",
            true,
            2,
            "test-token",
        );
        let state = Arc::new(Mutex::new(AppState {
            path: Some(dir.path().join("document.md")),
            page,
            config,
            ipc_token: "test-token".to_owned(),
        }));
        let get = |path: &str, destination: &str| {
            let request = Request::builder()
                .uri(format!("app://localhost{path}"))
                .header("Sec-Fetch-Dest", destination)
                .body(Vec::new())
                .unwrap();
            handle(&state, request)
        };
        let app = get("/", "document");
        assert_eq!(app.status(), 200);
        assert!(
            app.headers()["Content-Security-Policy"]
                .to_str()
                .unwrap()
                .contains("frame-ancestors 'none'")
        );
        let renderer = get("/mermaid.html", "iframe");
        assert_eq!(renderer.status(), 200);
        assert!(
            renderer.headers()["Content-Security-Policy"]
                .to_str()
                .unwrap()
                .starts_with("sandbox allow-scripts")
        );
        let image = get("/image/2/0", "image");
        assert_eq!(image.status(), 200);
        assert_eq!(image.headers()["Content-Type"], "image/svg+xml");
        assert_eq!(image.body().as_ref(), svg);
        assert_eq!(get("/image/2/1", "image").status(), 404);
        assert_eq!(get("/image/1/0", "image").status(), 404);
        assert_eq!(get("/image/2/0", "document").status(), 404);
        assert_eq!(get("/mermaid.html", "document").status(), 404);
        assert_eq!(get("/unused.svg", "image").status(), 404);
    }
}
