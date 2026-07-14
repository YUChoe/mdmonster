// Markdown → GitHub 수준 HTML 렌더링 및 전체 페이지 조립.
use crate::config::Config;
use comrak::nodes::NodeValue;
use comrak::{format_html, parse_document, Arena, Options};
use std::path::Path;

const TEMPLATE: &str = include_str!("../assets/index.html");

// 이미지 상대/절대 로컬 경로를 커스텀 프로토콜 URL로 재작성한다.
fn rewrite_image_url(url: &str, md_dir: &Path) -> String {
    if url.starts_with("http://")
        || url.starts_with("https://")
        || url.starts_with("data:")
        || url.starts_with("app://")
    {
        return url.to_string();
    }
    let p = if Path::new(url).is_absolute() {
        Path::new(url).to_path_buf()
    } else {
        md_dir.join(url)
    };
    let lossy = p.to_string_lossy();
    let enc = urlencoding::encode(&lossy);
    // 상대 경로: 문서 origin(app://localhost/) 기준으로 해석되어 opaque-origin 차단을 피한다.
    format!("local?p={}", enc)
}

// GFM 옵션으로 마크다운을 HTML 문자열로 변환한다.
fn markdown_to_html(markdown: &str, md_dir: &Path) -> String {
    let mut options = Options::default();
    options.extension.table = true;
    options.extension.strikethrough = true;
    options.extension.tasklist = true;
    options.extension.autolink = true;
    options.extension.footnotes = true;
    options.extension.math_dollars = true; // $...$ / $$...$$ 수식
    options.extension.math_code = true; // ```math 블록
    options.extension.header_id_prefix = Some(String::new()); // 제목 앵커 id 생성
    options.render.r#unsafe = true; // 로컬 뷰어: 마크다운 내 raw HTML 허용

    let arena = Arena::new();
    let root = parse_document(&arena, markdown, &options);

    for node in root.descendants() {
        let mut data = node.data.borrow_mut();
        if let NodeValue::Image(ref mut link) = data.value {
            link.url = rewrite_image_url(&link.url, md_dir);
        }
    }

    let mut html = String::new();
    let _ = format_html(root, &options, &mut html);
    html
}

// 설정값을 CSS 변수로 조립한다. 폰트 패밀리도 변수로 내보내 JS 런타임 변경과 일치시킨다.
fn build_style(config: &Config) -> String {
    let mut s = format!(
        ":root{{--md-font-size:{}px;--md-line-height:{};",
        config.font.size, config.font.line_height
    );
    if !config.font.body_family.trim().is_empty() {
        s.push_str(&format!("--md-body-font:{};", config.font.body_family));
    }
    if !config.font.code_family.trim().is_empty() {
        s.push_str(&format!("--md-code-font:{};", config.font.code_family));
    }
    s.push('}');
    s
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

// 전체 HTML 페이지를 생성한다.
pub fn page(
    markdown: &str,
    md_dir: &Path,
    config: &Config,
    title: &str,
    reset_scroll: bool,
) -> String {
    let content = markdown_to_html(markdown, md_dir);
    TEMPLATE
        .replace("__THEME__", &config.theme)
        .replace("__SCROLLRESET__", if reset_scroll { "1" } else { "0" })
        .replace("__TITLE__", &escape_html(title))
        .replace("__STYLE__", &build_style(config))
        .replace("__CONTENT__", &content)
}
