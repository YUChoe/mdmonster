// Comrak produces inert document markup for the trusted app shell.
use crate::assets::image_mime;
use crate::config::Config;
use comrak::nodes::NodeValue;
use comrak::{Arena, Options, format_html, parse_document};
use std::path::{Component, Path, PathBuf};

const TEMPLATE: &str = include_str!("../assets/index.html");

#[derive(Default)]
pub struct Page {
    pub html: String,
    pub revision: u64,
    image_root: Option<PathBuf>,
    images: Vec<PathBuf>,
}

impl Page {
    fn image_url(&mut self, url: &str) -> Option<String> {
        let scheme = url.split_once(':').map(|(scheme, _)| scheme);
        if scheme.is_some_and(|s| {
            ["http", "https", "data"]
                .iter()
                .any(|v| s.eq_ignore_ascii_case(v))
        }) {
            return Some(url.to_owned());
        }

        // Parse URI separators before decoding the path. Encoded separators within a
        // filename (such as %23) are part of the filename after this single decode.
        let path = url.split(['?', '#']).next()?;
        let decoded = urlencoding::decode(path).ok()?;
        if decoded.contains(':') || decoded.starts_with(['/', '\\']) {
            return None;
        }
        let path = Path::new(decoded.as_ref());
        if !path
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return None;
        }
        image_mime(path)?;
        let root = self.image_root.as_ref()?;
        let file = root.join(path).canonicalize().ok()?;
        if !file.starts_with(root) || !file.is_file() {
            return None;
        }
        image_mime(&file)?;
        let index = self.images.len();
        self.images.push(file);
        Some(format!("/image/{}/{index}", self.revision))
    }

    pub fn image(&self, revision: u64, index: usize) -> Option<PathBuf> {
        if revision != self.revision {
            return None;
        }
        let root = self.image_root.as_ref()?;
        let file = self.images.get(index)?;
        // A registered file might have been replaced by a link since rendering.
        let resolved = file.canonicalize().ok()?;
        if !resolved.starts_with(root) || !resolved.is_file() {
            return None;
        }
        Some(resolved)
    }
}

fn markdown_to_html(markdown: &str, page: &mut Page) -> String {
    let mut options = Options::default();
    options.extension.table = true;
    options.extension.strikethrough = true;
    options.extension.tasklist = true;
    options.extension.autolink = true;
    options.extension.footnotes = true;
    options.extension.math_dollars = true;
    options.extension.math_code = true;
    options.extension.header_id_prefix = Some("md-heading-".to_owned());
    options.extension.header_id_prefix_in_href = true;
    options.render.r#unsafe = false;

    let arena = Arena::new();
    let root = parse_document(&arena, markdown, &options);

    for node in root.descendants() {
        let mut data = node.data.borrow_mut();
        if let NodeValue::Image(link) = &mut data.value {
            link.url = page.image_url(&link.url).unwrap_or_default();
        }
    }

    let mut html = String::new();
    format_html(root, &options, &mut html).expect("rendering into a String is infallible");
    html
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn page(
    markdown: Option<&str>,
    md_dir: &Path,
    config: &Config,
    title: &str,
    reset_scroll: bool,
    revision: u64,
    ipc_token: &str,
) -> Page {
    let mut page = Page {
        image_root: md_dir.canonicalize().ok(),
        revision,
        ..Page::default()
    };
    let content = match markdown {
        Some(markdown) => markdown_to_html(markdown, &mut page),
        None => "<p>Markdown 파일을 열거나 이 창에 끌어 놓으세요.</p>".to_owned(),
    };
    let theme = match config.theme.as_str() {
        "light" => "light",
        "dark" => "dark",
        _ => "auto",
    };
    let font_size = config.font.size.to_string();
    let line_height = config.font.line_height.to_string();
    let title = escape_html(title);
    let body_font = escape_html(&config.font.body_family);
    let code_font = escape_html(&config.font.code_family);
    page.html.reserve(TEMPLATE.len() + content.len());
    for (index, section) in TEMPLATE.split("__").enumerate() {
        let value = if index % 2 == 0 {
            section
        } else {
            match section {
                "THEME" => theme,
                "SCROLLRESET" => {
                    if reset_scroll {
                        "1"
                    } else {
                        "0"
                    }
                }
                "TITLE" => &title,
                "FONT_SIZE" => &font_size,
                "LINE_HEIGHT" => &line_height,
                "BODY_FONT" => &body_font,
                "CODE_FONT" => &code_font,
                "IPC_TOKEN" => ipc_token,
                "CONTENT" => &content,
                _ => unreachable!("unexpected page template placeholder"),
            }
        };
        page.html.push_str(value);
    }
    page
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn markdown_only_renders_generated_markup_with_separate_heading_ids() {
        let source = concat!(
            "# Toolbar\n\nA paragraph with **bold** and <em>raw</em>.\n\n",
            "<div>Raw block</div>\n\n",
            "| Left | Right |\n| :--- | ---: |\n| a | b |\n\n",
            "~~~rust\nfn main() {}\n~~~\n\n~~~mermaid\nflowchart LR\n    A --> B\n~~~"
        );
        let page = page(
            Some(source),
            Path::new("."),
            &Config::default(),
            "__CONTENT__",
            true,
            1,
            "test-token",
        );
        let html = page.html;
        assert!(html.contains("<title>__CONTENT__</title>"));
        assert!(html.contains("id=\"md-heading-toolbar\""));
        assert!(html.contains("<strong>bold</strong>"));
        assert!(html.contains("<table>"));
        assert!(html.contains("class=\"language-rust\""));
        assert!(html.contains("class=\"language-mermaid\">flowchart LR"));
        assert!(!html.contains("<em>"));
        assert!(!html.contains("<div>Raw block</div>"));
    }

    #[test]
    fn registers_relative_images_and_decodes_paths_once() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("docs");
        let nested = dir.join("sub dir");
        fs::create_dir_all(&nested).unwrap();
        let files = ["한글 50%20.svg", "문서 image.svg", "rate%.png", "hash#.png"];
        for file in files {
            fs::write(nested.join(file), "").unwrap();
        }
        fs::write(temp.path().join("outside.png"), "").unwrap();
        fs::write(dir.join("notes.txt"), "").unwrap();
        let document = concat!(
            "![Encoded](sub%20dir/%ED%95%9C%EA%B8%80%2050%2520.svg)\n\n",
            "![Literal](<sub dir/문서 image.svg>)\n\n",
            "![Percent](sub%20dir/rate%.png)\n\n",
            "![Hash](sub%20dir/hash%23.png#sample)\n\n",
            "![Outside](../outside.png)\n\n",
            "![Other type](notes.txt)\n\n",
            "![Remote](https://example.com/image.png)"
        );
        let page = page(
            Some(document),
            &dir,
            &Config::default(),
            "Images",
            true,
            8,
            "test-token",
        );
        for (index, file) in files.into_iter().enumerate() {
            assert!(page.html.contains(&format!("src=\"/image/8/{index}\"")));
            assert_eq!(
                page.image(8, index),
                Some(nested.join(file).canonicalize().unwrap())
            );
        }
        assert!(page.html.contains("src=\"https://example.com/image.png\""));
        assert!(page.image(7, 0).is_none());
        assert!(page.image(8, 4).is_none());
    }
}
