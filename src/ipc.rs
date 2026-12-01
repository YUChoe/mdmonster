use crate::{AppState, UserEvent};
use std::sync::{Arc, Mutex};
use tao::event_loop::EventLoopProxy;
use wry::http::{Request, Uri};

const BODY_FONTS: &[&str] = &[
    "",
    "system-ui, sans-serif",
    "Georgia, 'Nanum Myeongjo', serif",
    "'Malgun Gothic', sans-serif",
];
const CODE_FONTS: &[&str] = &[
    "",
    "Consolas, monospace",
    "'D2Coding', Consolas, monospace",
    "'Courier New', monospace",
];

#[derive(Debug, PartialEq)]
enum Command<'a> {
    Open,
    UpdateUiReady,
    DismissUpdate(&'a str),
    OpenReleases,
    Theme(&'a str),
    FontSize(u32),
    LineHeight(f32),
    BodyFont(&'a str),
    CodeFont(&'a str),
}

fn command(message: &str) -> Option<Command<'_>> {
    match message {
        "open" => return Some(Command::Open),
        "update-ready" => return Some(Command::UpdateUiReady),
        "open-releases" => return Some(Command::OpenReleases),
        _ => {}
    }
    let (name, arg) = message.split_once(':')?;
    Some(match name {
        "dismiss-update" => Command::DismissUpdate(arg),
        "theme" if matches!(arg, "auto" | "light" | "dark") => Command::Theme(arg),
        "fontsize" => Command::FontSize(arg.parse().ok().filter(|v| (10..=32).contains(v))?),
        "lineheight" => Command::LineHeight(arg.parse().ok().filter(|v| (1.0..=2.4).contains(v))?),
        "bodyfont" if BODY_FONTS.contains(&arg) => Command::BodyFont(arg),
        "codefont" if CODE_FONTS.contains(&arg) => Command::CodeFont(arg),
        _ => return None,
    })
}

pub fn allows_navigation(url: &str) -> bool {
    url.split('#')
        .next()
        .and_then(|url| url.parse().ok())
        .is_some_and(|uri: Uri| {
            app_origin(&uri) && uri.query().is_none() && matches!(uri.path(), "/" | "/mermaid.html")
        })
}

fn trusted_page(uri: &Uri) -> bool {
    app_origin(uri) && uri.path() == "/" && uri.query().is_none()
}

fn app_origin(uri: &Uri) -> bool {
    let origin = (uri.scheme_str(), uri.authority().map(|a| a.as_str()));
    let expected = if cfg!(windows) {
        (Some("http"), Some("app.localhost"))
    } else {
        (Some("app"), Some("localhost"))
    };
    origin == expected
}

fn authorized_command<'a>(request: &'a Request<String>, token: &str) -> Option<Command<'a>> {
    if !trusted_page(request.uri()) {
        return None;
    }
    let (provided, message) = request.body().split_once(':')?;
    (provided == token).then(|| command(message)).flatten()
}

pub fn handle(
    request: &Request<String>,
    state: &Arc<Mutex<AppState>>,
    proxy: &EventLoopProxy<UserEvent>,
) {
    let mut state = state.lock().unwrap();
    let Some(command) = authorized_command(request, &state.ipc_token) else {
        return;
    };
    let config = &mut state.config;
    match command {
        Command::Open => {
            let _ = proxy.send_event(UserEvent::OpenDialog);
            return;
        }
        Command::UpdateUiReady => {
            let _ = proxy.send_event(UserEvent::UpdateUiReady);
            return;
        }
        Command::DismissUpdate(tag) => {
            let _ = proxy.send_event(UserEvent::DismissUpdate(tag.to_owned()));
            return;
        }
        Command::OpenReleases => {
            let _ = proxy.send_event(UserEvent::OpenReleases);
            return;
        }
        Command::Theme(value) => config.theme = value.to_owned(),
        Command::FontSize(value) => config.font.size = value,
        Command::LineHeight(value) => config.font.line_height = value,
        Command::BodyFont(value) => config.font.body_family = value.to_owned(),
        Command::CodeFont(value) => config.font.code_family = value.to_owned(),
    }
    config.save();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_app_page_and_current_token_for_settings_messages() {
        let root = if cfg!(windows) {
            "http://app.localhost/"
        } else {
            "app://localhost/"
        };
        let request =
            |url: &str, body: &str| Request::builder().uri(url).body(body.to_owned()).unwrap();
        let allowed = request(root, "test-token:theme:dark");
        assert_eq!(
            authorized_command(&allowed, "test-token"),
            Some(Command::Theme("dark"))
        );
        assert_eq!(authorized_command(&allowed, "other-token"), None);
        let frame = request(&format!("{root}mermaid.html"), "test-token:theme:dark");
        assert_eq!(authorized_command(&frame, "test-token"), None);
        assert!(allows_navigation(&format!("{root}#md-heading-intro")));
        assert!(!allows_navigation("https://example.org/"));
        assert!(!allows_navigation(&format!("{root}style.css")));
    }

    #[test]
    fn accepts_ui_values_and_rejects_out_of_range_settings() {
        assert_eq!(command("open"), Some(Command::Open));
        assert_eq!(command("fontsize:18"), Some(Command::FontSize(18)));
        assert_eq!(command("lineheight:1.7"), Some(Command::LineHeight(1.7)));
        assert_eq!(command("bodyfont:"), Some(Command::BodyFont("")));
        assert_eq!(
            command("codefont:Consolas, monospace"),
            Some(Command::CodeFont("Consolas, monospace"))
        );
        for message in [
            "open:file.md",
            "theme:sepia",
            "fontsize:9",
            "fontsize:33",
            "lineheight:0.9",
            "lineheight:NaN",
            "lineheight:inf",
            "codefont:Arial",
        ] {
            assert_eq!(command(message), None, "{message}");
        }
    }

    #[test]
    fn release_commands_are_available_only_to_the_trusted_shell() {
        let root = if cfg!(windows) {
            "http://app.localhost/"
        } else {
            "app://localhost/"
        };
        let request = |url: &str, message: &str| {
            Request::builder()
                .uri(url)
                .body(message.to_owned())
                .unwrap()
        };

        for (message, expected) in [
            ("update-ready", Command::UpdateUiReady),
            ("dismiss-update:v1.2.3", Command::DismissUpdate("v1.2.3")),
            ("open-releases", Command::OpenReleases),
        ] {
            assert_eq!(
                authorized_command(
                    &request(root, &format!("test-token:{message}")),
                    "test-token"
                ),
                Some(expected)
            );
            assert!(authorized_command(&request(root, message), "test-token").is_none());
            for frame in ["mermaid.html", "image/1/0"] {
                let from_frame =
                    request(&format!("{root}{frame}"), &format!("test-token:{message}"));
                assert!(authorized_command(&from_frame, "test-token").is_none());
            }
        }
        assert_eq!(command("open-releases:https://example.com"), None);
    }
}
