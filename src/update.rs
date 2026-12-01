use semver::Version;
use serde::Deserialize;
use std::time::Duration;
use ureq::{Agent, Proxy};

const LATEST_RELEASE_API: &str = "https://api.github.com/repos/YUChoe/mdmonster/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/YUChoe/mdmonster/releases";
const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(4);

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

pub struct Notice {
    tag: String,
    version: Version,
}

impl Release {
    fn newer_than(self, local: &Version) -> Option<Notice> {
        if self.draft || self.prerelease {
            return None;
        }
        let version = match self.tag_name.as_str() {
            "v1" => Version::new(0, 1, 0),
            "v2" => Version::new(2, 0, 0),
            tag => Version::parse(tag.strip_prefix('v')?).ok()?,
        };
        (version.pre.is_empty() && version.cmp_precedence(local).is_gt()).then_some(Notice {
            tag: self.tag_name,
            version,
        })
    }
}

fn agent(timeout: Duration, proxy: Option<Proxy>) -> Agent {
    Agent::config_builder()
        .timeout_global(Some(timeout))
        .max_redirects(0)
        .proxy(proxy)
        .user_agent(concat!("mdmonster/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

fn check(agent: &Agent, api: &str, local: &Version) -> Option<Notice> {
    let mut response = agent
        .get(api)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .call()
        .ok()?;
    if response.status() != 200 {
        return None;
    }
    let body = response.body_mut().with_config().limit(256 * 1024).reader();
    let release: Release = serde_json::from_reader(body).ok()?;
    release.newer_than(local)
}

pub fn start(proxy: tao::event_loop::EventLoopProxy<crate::UserEvent>) {
    let _ = std::thread::Builder::new()
        .name("release-check".into())
        .spawn(move || {
            let local = Version::parse(env!("CARGO_PKG_VERSION")).expect("valid Cargo version");
            let agent = agent(REQUEST_TIMEOUT, Proxy::try_from_env());
            loop {
                if let Some(notice) = check(&agent, LATEST_RELEASE_API, &local)
                    && proxy
                        .send_event(crate::UserEvent::UpdateFound(notice))
                        .is_err()
                {
                    break;
                }
                std::thread::sleep(CHECK_INTERVAL);
            }
        });
}

#[derive(Default)]
pub struct Session {
    latest: Option<Notice>,
    dismissed: bool,
}

impl Session {
    pub fn offer(&mut self, notice: Notice) -> bool {
        if self
            .latest
            .as_ref()
            .is_some_and(|latest| !notice.version.cmp_precedence(&latest.version).is_gt())
        {
            return false;
        }
        self.latest = Some(notice);
        self.dismissed = false;
        true
    }

    pub fn visible_tag(&self) -> Option<&str> {
        self.latest
            .as_ref()
            .filter(|_| !self.dismissed)
            .map(|notice| notice.tag.as_str())
    }

    pub fn dismiss(&mut self, tag: &str) {
        if self.visible_tag() == Some(tag) {
            self.dismissed = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread;

    fn response(
        status: u16,
        body: &str,
        delay: Duration,
        timeout: Duration,
        local: &str,
    ) -> Option<Notice> {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/releases/latest", listener.local_addr().unwrap());
        let body = body.to_owned();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut lines = BufReader::new(&stream).lines();
            assert_eq!(
                lines.next().unwrap().unwrap(),
                "GET /releases/latest HTTP/1.1"
            );
            let headers: Vec<_> = lines
                .map(Result::unwrap)
                .take_while(|line| !line.is_empty())
                .collect();
            assert!(
                headers
                    .iter()
                    .any(|line| line.eq_ignore_ascii_case("Accept: application/vnd.github+json"))
            );
            thread::sleep(delay);
            let _ = write!(
                stream,
                "HTTP/1.1 {status} Fixture\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        });
        let result = check(&agent(timeout, None), &url, &Version::parse(local).unwrap());
        server.join().unwrap();
        result
    }

    fn release(tag: &str, draft: bool, prerelease: bool) -> String {
        serde_json::json!({
            "tag_name": tag,
            "draft": draft,
            "prerelease": prerelease,
            "html_url": "https://example.invalid/untrusted",
            "assets": [],
        })
        .to_string()
    }

    #[test]
    fn accepts_only_newer_stable_releases() {
        for (remote, draft, prerelease, expected) in [
            ("v1.10.0", false, false, Some("v1.10.0")),
            ("v1.2.3", false, false, None),
            ("v1.2.3+rebuild", false, false, None),
            ("v1.2.2", false, false, None),
            ("v2.0.0", true, false, None),
            ("v2.0.0", false, true, None),
            ("v2.0.0-rc.1", false, false, None),
            ("v2.0.0<script>", false, false, None),
        ] {
            let result = response(
                200,
                &release(remote, draft, prerelease),
                Duration::ZERO,
                REQUEST_TIMEOUT,
                "1.2.3",
            );
            assert_eq!(result.as_ref().map(|notice| notice.tag.as_str()), expected);
        }
    }

    #[test]
    fn historical_v1_matches_its_cargo_version() {
        for (local, expected) in [
            ("0.0.9", true),
            ("0.1.0", false),
            ("0.1.1", false),
            (env!("CARGO_PKG_VERSION"), false),
        ] {
            let result = response(
                200,
                &release("v1", false, false),
                Duration::ZERO,
                REQUEST_TIMEOUT,
                local,
            );
            assert_eq!(result.is_some(), expected, "local {local}");
        }
    }

    #[test]
    fn v2_matches_the_published_build() {
        for (remote, local, expected) in [
            ("v2", "0.1.0", true),
            ("v2", env!("CARGO_PKG_VERSION"), false),
            ("v2.0.0", env!("CARGO_PKG_VERSION"), false),
            ("v2.0.1", env!("CARGO_PKG_VERSION"), true),
        ] {
            let result = response(
                200,
                &release(remote, false, false),
                Duration::ZERO,
                REQUEST_TIMEOUT,
                local,
            );
            assert_eq!(result.is_some(), expected, "remote {remote}, local {local}");
        }
    }

    #[test]
    fn ignores_bad_status_bad_body_and_timeout() {
        let valid = release("v2.0.0", false, false);
        for (status, body) in [
            (302, valid.as_str()),
            (403, valid.as_str()),
            (404, valid.as_str()),
            (429, valid.as_str()),
            (500, valid.as_str()),
            (200, "not JSON"),
            (200, r#"{"tag_name":"v2.0.0"}"#),
        ] {
            assert!(response(status, body, Duration::ZERO, REQUEST_TIMEOUT, "0.1.0").is_none());
        }
        assert!(
            response(
                200,
                &valid,
                Duration::from_millis(400),
                Duration::from_millis(150),
                "0.1.0"
            )
            .is_none()
        );
    }

    #[test]
    fn dismissed_releases_stay_dismissed_until_a_newer_release_arrives() {
        let mut session = Session::default();
        let notice = |tag: &str| {
            Release {
                tag_name: tag.to_owned(),
                draft: false,
                prerelease: false,
            }
            .newer_than(&Version::new(0, 1, 0))
            .unwrap()
        };
        assert!(session.offer(notice("v1.2.3")));
        assert_eq!(session.visible_tag(), Some("v1.2.3"));
        assert!(!session.offer(notice("v1.2.3")));
        session.dismiss("v1.2.3");
        assert!(!session.offer(notice("v1.2.3+rebuild")));
        assert!(!session.offer(notice("v1.2.2")));
        assert_eq!(session.visible_tag(), None);
        assert!(session.offer(notice("v1.2.4")));
        session.dismiss("v1.2.3");
        assert_eq!(session.visible_tag(), Some("v1.2.4"));
    }
}
