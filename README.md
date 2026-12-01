[English](#mdmonster-english) · [한국어](#mdmonster-한국어)

# mdmonster (English)

A single-file Markdown viewer that reads a file and renders it to a GitHub-quality view. Parsing is done in Rust (`comrak`), while only the runtime-dependent parts — diagrams, code highlighting, math — are handled by the system WebView.

See [SPEC.md](SPEC.md) for the full design.

## Features

- GFM rendering: paragraphs, headings, lists, tables, task lists, strikethrough, autolinks, footnotes, blockquotes, horizontal rules
- Code block syntax highlighting (highlight.js, GitHub theme)
- Mermaid diagrams (flowchart, sequence, gantt, class, etc.)
- KaTeX math (`$...$`, `$$...$$`, ` ```math ` blocks)
- Light/dark theme (follows OS setting, togglable, Mermaid theme synced)
- Table of contents (TOC) side panel
- Font settings: body/code font, size, line-height (persisted)
- Local images from the Markdown file’s directory and its subdirectories. Use `%25` for a literal percent sign in an encoded image path.
- Live reload on file change
- Open by drag-and-drop
- Remembers window position/size, configurable minimum size
- Internal anchor (`#heading`) scrolling (external links are not opened)

All client assets (mermaid, highlight.js, KaTeX, styles) are embedded in the binary and work offline.

## Build

Only the Rust stable toolchain (`rustup`) is required. No commercial compiler is needed.

```bash
cargo build --release
# Output: target/release/mdmonster(.exe) — a single executable
```

Prebuilt binaries (Windows/macOS/Linux) are available as GitHub Actions artifacts.

## Usage

```bash
# Open a file passed as an argument
mdmonster README.md

# Run without arguments to open an empty window
mdmonster
```

You can also drag and drop a `.md` (`.markdown`, `.mdown`, `.mkd`) file onto the window.

mdmonster checks GitHub for a newer stable release in the background on startup and about every six hours. The in-app notice links to the release page. Dismissing it hides that version until you restart the app.

For a new stable release, set `version` in `Cargo.toml` on the release commit and tag the same commit `vMAJOR.MINOR.PATCH` with the matching version. Build the distributed executable from that commit. The short tags `v1` and `v2` correspond to Cargo `0.1.0` and `2.0.0`, respectively.

### Toolbar

| Button | Action |
|--------|--------|
| 📂 | Open file |
| 📑 | Toggle table of contents (TOC) panel |
| 🌓 | Switch theme (light → dark → auto) |
| A− / A+ | Decrease / increase font size |
| 🔤 | Toggle font settings (body/code font, line-height) panel |

### Keyboard shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl` `O` | Open file |
| `Ctrl` `+` | Increase font size |
| `Ctrl` `-` | Decrease font size |
| `Ctrl` `0` | Reset font size to default (16px) |

## Configuration (mdmonster.toml)

Theme, font, and window state are saved to `mdmonster.toml`. The app can load an existing portable file next to the executable, including a read-only file.

1. When using portable settings, the app saves them next to the executable if the location is writable.
2. If the portable save fails, the app saves the current settings to the user path. That installation continues to use the saved user settings on restart. The app also uses an existing user file when there is no valid portable file.
   - Windows: `%APPDATA%\mdmonster\config\mdmonster.toml`
   - macOS: `~/Library/Application Support/mdmonster/mdmonster.toml`
   - Linux: `~/.config/mdmonster/mdmonster.toml`

```toml
theme = "auto"           # "auto" | "light" | "dark"

[font]
body_family = ""         # empty uses the default font stack
code_family = ""
size = 16                # px
line_height = 1.6

[window]
# x, y, width, height are saved/restored automatically on exit (physical pixels)
min_width = 960          # minimum window size (logical pixels)
min_height = 520
```

The app uses defaults when neither file can be loaded.

## Platform requirements

Using the system WebView keeps the binary small and distribution simple.

- Windows: WebView2 runtime (built into Windows 11; recent Windows 10 as well)
- macOS: WKWebView (OS built-in)
- Linux: WebKitGTK (`libwebkit2gtk-4.1`)

## Tech stack

Rust · [tao](https://crates.io/crates/tao) (windowing) · [wry](https://crates.io/crates/wry) (WebView) · [comrak](https://crates.io/crates/comrak) (GFM parsing) · [notify](https://crates.io/crates/notify) (file watching) · [rfd](https://crates.io/crates/rfd) (dialogs) · [rust-embed](https://crates.io/crates/rust-embed) (asset embedding)

## License

[MIT](LICENSE)

---

# mdmonster (한국어)

단일 실행파일로 동작하는 Markdown 뷰어. 파일을 읽어 GitHub 수준으로 렌더링하여 표시한다. 파싱은 Rust(`comrak`)에서 수행하고, 다이어그램·코드 강조·수식 등 런타임이 필요한 부분만 시스템 WebView에서 처리한다.

자세한 설계는 [SPEC.md](SPEC.md)를 참고한다.

## 주요 기능

- GFM 렌더링: 문단·제목·목록·표·태스크리스트·취소선·자동링크·각주·인용·수평선
- 코드 블록 구문 강조 (highlight.js, GitHub 테마)
- Mermaid 다이어그램 (flowchart, sequence, gantt, class 등)
- KaTeX 수식 (`$...$`, `$$...$$`, ` ```math ` 블록)
- 라이트/다크 테마 (OS 설정 추종, 토글 가능, Mermaid 테마 연동)
- 목차(TOC) 사이드 패널
- 폰트 설정: 본문/코드 글꼴, 글자 크기, 행간 (설정 영구 저장)
- Markdown 파일과 같은 디렉터리 및 하위 디렉터리의 로컬 이미지 로드. URI로 인코딩한 경로의 실제 퍼센트 기호는 `%25`로 표기한다.
- 파일 변경 자동 감지 후 재렌더링 (라이브 리로드)
- 파일 드래그 앤 드롭으로 열기
- 창 위치/크기 기억 및 최소 크기 설정
- 내부 앵커(`#heading`) 스크롤 이동 (외부 링크는 열지 않음)

모든 클라이언트 자산(mermaid, highlight.js, KaTeX, 스타일)은 바이너리에 내장되어 오프라인에서 동작한다.

## 빌드

Rust stable 툴체인(`rustup`)만 있으면 된다. 상용 컴파일러는 불필요하다.

```bash
cargo build --release
# 산출물: target/release/mdmonster(.exe) — 단일 실행파일
```

미리 빌드된 바이너리는 GitHub Actions의 아티팩트(Windows/macOS/Linux)에서 받을 수 있다.

## 사용법

```bash
# 파일을 인자로 열기
mdmonster README.md

# 인자 없이 실행하면 빈 창 표시
mdmonster
```

창에 `.md`(`.markdown`, `.mdown`, `.mkd`) 파일을 드래그 앤 드롭해도 열린다.

앱은 시작 시와 약 6시간마다 백그라운드에서 GitHub의 새 정식 릴리스를 확인한다. 앱 내 알림에서 릴리스 페이지를 열 수 있다. 알림을 닫으면 앱을 다시 시작할 때까지 해당 버전의 알림이 숨겨진다.

새 정식 릴리스를 배포할 때는 릴리스 커밋의 `Cargo.toml`에서 `version`을 올리고 같은 버전의 `vMAJOR.MINOR.PATCH` 태그를 그 커밋에 붙인다. 배포할 실행 파일도 그 커밋에서 빌드한다. 짧은 태그 `v1`과 `v2`는 각각 Cargo `0.1.0`과 `2.0.0`에 해당한다.

### 툴바

| 버튼 | 기능 |
|------|------|
| 📂 | 파일 열기 |
| 📑 | 목차(TOC) 패널 토글 |
| 🌓 | 테마 전환 (light → dark → auto) |
| A− / A+ | 글자 크기 줄이기 / 키우기 |
| 🔤 | 폰트 설정(본문/코드 글꼴, 행간) 패널 토글 |

### 키보드 단축키

| 단축키 | 기능 |
|--------|------|
| `Ctrl` `O` | 파일 열기 |
| `Ctrl` `+` | 글자 크게 |
| `Ctrl` `-` | 글자 작게 |
| `Ctrl` `0` | 글자 크기 기본값(16px)으로 복원 |

## 설정 (mdmonster.toml)

테마·폰트·창 상태는 `mdmonster.toml`에 저장된다. 실행파일 옆에 유효한 휴대용 설정이 있으면 읽기 전용 파일도 읽을 수 있다.

1. 휴대용 설정을 사용 중이면 쓰기가 가능한 경우 실행파일 옆에 저장한다.
2. 휴대용 경로에 저장할 수 없으면 현재 설정을 사용자 경로에 저장한다. 같은 설치에서는 재시작 후에도 저장한 사용자 설정을 사용한다. 유효한 휴대용 파일이 없을 때도 기존 사용자 설정을 읽는다.
   - Windows: `%APPDATA%\mdmonster\config\mdmonster.toml`
   - macOS: `~/Library/Application Support/mdmonster/mdmonster.toml`
   - Linux: `~/.config/mdmonster/mdmonster.toml`

```toml
theme = "auto"           # "auto" | "light" | "dark"

[font]
body_family = ""         # 비어 있으면 기본 폰트 스택 사용
code_family = ""
size = 16                # px
line_height = 1.6

[window]
# x, y, width, height 는 종료 시 자동 저장/복원 (물리 픽셀)
min_width = 960          # 최소 창 크기 (논리 픽셀)
min_height = 520
```

두 파일을 모두 읽을 수 없으면 기본값을 사용한다.

## 플랫폼 요구사항

시스템 WebView를 사용하므로 바이너리 크기가 작고 배포가 단순하다.

- Windows: WebView2 런타임 (Windows 11 기본 내장, Windows 10 최신도 기본 내장)
- macOS: WKWebView (OS 기본)
- Linux: WebKitGTK (`libwebkit2gtk-4.1`)

## 기술 스택

Rust · [tao](https://crates.io/crates/tao)(윈도우) · [wry](https://crates.io/crates/wry)(WebView) · [comrak](https://crates.io/crates/comrak)(GFM 파싱) · [notify](https://crates.io/crates/notify)(파일 감시) · [rfd](https://crates.io/crates/rfd)(다이얼로그) · [rust-embed](https://crates.io/crates/rust-embed)(자산 내장)

## 라이선스

[MIT](LICENSE)
