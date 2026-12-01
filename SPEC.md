# mdmonster 스펙

단독 실행파일로 동작하는 Markdown 뷰어. 파일을 읽어 GitHub 수준으로 렌더링하여 표시한다.

## 1. 목표와 범위

### 1.1 목표
- Markdown 파일을 열어 GitHub와 동등한 수준으로 렌더링하여 보여준다.
- 표(table), Mermaid 다이어그램, 코드 하이라이트 등 부가 기능을 포함한다.
- 단일 실행파일(single executable)로 배포한다.
- Windows에서 상용 컴파일러 없이 컴파일 및 빌드가 가능하다.

### 1.2 비목표 (Non-goals)
- Markdown 편집 기능 (뷰어 전용).
- WYSIWYG 에디터, 파일 트리 탐색기, 탭 다중 문서.
- 클라우드 동기화, 협업, 플러그인 시스템.
- 외부 링크 열기: 외부 링크(http/https/mailto) 클릭은 무시한다. 내부 앵커 이동만 지원한다.

## 2. 기술 스택

| 구분 | 선택 | 근거 |
|------|------|------|
| 언어 | Rust (stable) | `cargo`만으로 빌드, 무료 툴체인, 단일 정적 바이너리 |
| 윈도잉 | `tao` | wry와 짝을 이루는 크로스플랫폼 윈도우 라이브러리 |
| WebView | `wry` | Windows=WebView2, macOS=WKWebView, Linux=WebKitGTK. Mermaid 등 JS 런타임 요구 기능을 시스템 WebView로 처리 |
| Markdown 파싱 | `comrak` | GFM(표, 태스크리스트, 취소선, 자동링크, 각주) 표준 지원 |
| 파일 감시 | `notify` | 파일 변경 시 자동 재렌더링(라이브 리로드) |
| 파일 다이얼로그 | `rfd` | 네이티브 열기 다이얼로그 |
| 자산 임베드 | `rust-embed` | JS/CSS 자산을 바이너리에 내장하여 단일 실행파일 유지 |
| 설정 저장 | `serde` + `toml` | `mdmonster.toml` 직렬화/역직렬화 |
| 설정 경로 | `directories` | OS 표준 설정 경로 폴백 확보 |

클라이언트(WebView) 측 내장 자산:
- `mermaid.min.js` — 다이어그램 렌더링
- `highlight.min.js` + `github.css` — 코드 구문 강조
- `github-markdown.css` — GitHub 문서 스타일 (라이트/다크)
- `katex` (선택) — 수식 렌더링

### 2.1 렌더링 아키텍처
파싱은 Rust(`comrak`)에서 수행하여 견고한 GFM HTML을 생성하고, JS 런타임이 필요한 부분만 WebView에서 처리한다.

```
[MD 파일] → (Rust: comrak) → GFM HTML → HTML 템플릿에 주입
                                              ↓ (WebView 로드)
        mermaid.js (```mermaid 블록) + highlight.js (코드) + katex(수식)
```

- `comrak`은 ` ```mermaid ` 블록을 코드로 그대로 출력하고, 클라이언트에서 `mermaid.run()`이 이를 SVG로 변환한다.
- 코드 블록은 `highlight.js`가 클라이언트에서 강조한다.
- 내장 자산은 wry 커스텀 프로토콜(`app://`)로 서빙한다.

## 3. 기능 명세

### 3.1 MVP (1차 릴리스)
1. CLI 인자로 파일 열기: `mdmonster README.md`
2. 인자 없이 실행 시 빈 창 표시. 툴바의 열기 버튼이나 Ctrl+O로 열기 다이얼로그 표시
3. GFM 렌더링: 문단, 제목, 목록, 표, 태스크리스트, 취소선, 자동링크, 각주, 인용, 수평선
4. 펜스 코드 블록 구문 강조 (highlight.js, GitHub 테마)
5. Mermaid 다이어그램 렌더링 (flowchart, sequence, gantt, class 등)
6. 라이트/다크 테마 (OS 설정 추종, 토글 가능)
7. 이미지: Markdown 파일의 디렉터리와 하위 디렉터리에 있는 로컬 이미지를 상대 경로로 로드
8. 링크 동작: 내부 앵커(`#heading`)는 스크롤 이동 (외부 링크는 열지 않음, 아래 비목표 참조)
9. 파일 변경 자동 감지 후 재렌더링 (라이브 리로드)

### 3.2 확장 (2차 이후)
- 폰트 설정: 본문/코드 글꼴(family), 글자 크기, 행간(line-height) 조절 및 설정 영구 저장
- 수식 렌더링 (KaTeX, `$...$` / `$$...$$`)
- 이모지 shortcode (`:smile:`)
- 제목 앵커 자동 생성 및 hover 링크 아이콘
- 목차(TOC) 사이드 패널 토글
- 확대/축소 (Ctrl +/-/0)
- 창에 파일 드래그 앤 드롭으로 열기
- HTML로 내보내기(export)
- 인쇄

## 4. 렌더링 세부 요구사항 (GitHub 동등성)

| 요소 | 요구사항 |
|------|----------|
| 표 | 정렬(좌/중/우), zebra 스타일 |
| 태스크리스트 | `- [ ]` / `- [x]` 체크박스(비활성) |
| 코드 블록 | 언어별 색상, 배경/테두리, 가로 스크롤 |
| Mermaid | 테마가 라이트/다크에 연동 |
| 인라인 코드 | 배경 강조 |
| 인용문 | 좌측 바 스타일 |
| 이미지 | `max-width: 100%` 반응형 |
| 링크 | 방문/hover 색상 (외부 링크는 열지 않음) |
| 앵커 | 제목에서 자동 slug 생성 |

## 5. UI/UX

- 단일 창, 단일 문서. 메뉴는 최소화(우클릭 또는 상단 얇은 툴바).
- 툴바 항목: 파일 열기, 테마 토글, (확장) 폰트 설정, TOC 토글, 확대/축소.
- 콘텐츠는 GitHub 문서 폭(약 980px 중앙 정렬, 좌우 여백)을 따른다.
- 창 제목 = 파일명. 파일 변경 시 자동 반영.

### 5.1 설정 저장 (mdmonster.toml)

테마(라이트/다크)와 폰트 설정을 `mdmonster.toml`에 영구 저장한다.

실행파일 옆의 유효한 `mdmonster.toml`은 읽기 전용이어도 읽을 수 있다.
1. 휴대용 설정을 사용 중이면 쓰기가 가능한 경우 실행파일 옆에 저장한다.
2. 휴대용 경로에 저장할 수 없으면 현재 설정을 사용자 경로에 저장한다. 같은 설치에서는 재시작 후에도 저장한 사용자 설정을 사용한다. 유효한 휴대용 파일이 없을 때도 기존 사용자 설정을 읽는다.
   - Windows: `%APPDATA%\mdmonster\config\mdmonster.toml`
   - macOS: `~/Library/Application Support/mdmonster/mdmonster.toml`
   - Linux: `~/.config/mdmonster/mdmonster.toml`

이 정책으로 단일 폴더(휴대용) 배포에서는 실행파일 옆에 저장하고, `C:\Program Files` 하위나 macOS `.app` 번들처럼 쓰기가 제한된 설치 환경에서는 설정 유실 없이 사용자 경로에 저장한다.

파일 스키마:
```toml
theme = "auto"          # "auto" | "light" | "dark"

[font]
body_family = "system-ui"
code_family = "monospace"
size = 16               # px
line_height = 1.6
```

- 파일이 없으면 위 기본값으로 동작하며, 사용자가 값을 변경한 시점에 파일을 생성/저장한다.
- 잘못된/손상된 파일은 기본값으로 폴백하고 경고 로그를 남긴다.

## 6. 빌드 및 배포

### 6.1 요구 사항
- Rust stable 툴체인 (`rustup`), 무료.
- Windows: WebView2 런타임은 Windows 11 기본 내장(Windows 10 최신도 기본 내장). 별도 상용 컴파일러 불필요.
- macOS: WKWebView(OS 기본), Xcode Command Line Tools.
- Linux: WebKitGTK 개발 패키지(`libwebkit2gtk`).

### 6.2 빌드
```bash
cargo build --release
# 산출물: target/release/mdmonster(.exe) — 단일 실행파일
```

### 6.3 단일 실행파일 보장
- 모든 JS/CSS 자산은 `rust-embed`로 바이너리에 내장.
- WebView2는 시스템 런타임을 사용(바이너리에 미포함)하며 Windows에 기본 설치되어 있으므로 실질적 단일 파일 배포가 성립한다. (오프라인 설치 대상이 구형 Windows인 경우 WebView2 Evergreen 부트스트래퍼 동봉을 옵션으로 문서화)

## 7. 프로젝트 구조(안)

```
mdmonster/
├── Cargo.toml
├── src/
│   ├── main.rs          # 진입점, 창/WebView 초기화, CLI 인자
│   ├── render.rs        # comrak → HTML, 템플릿 주입
│   ├── assets.rs        # rust-embed 정의, 커스텀 프로토콜 핸들러
│   ├── watch.rs         # notify 기반 파일 감시
│   ├── config.rs        # mdmonster.toml 로드/저장, 경로 우선순위 결정
│   └── ipc.rs           # WebView ↔ Rust 메시지(테마 토글, 재로드 등)
└── assets/
    ├── index.html       # 렌더 템플릿
    ├── github-markdown.css
    ├── highlight.min.js
    ├── github-hljs.css
    ├── mermaid.min.js
    └── app.js           # 클라이언트 초기화(mermaid.run, hljs, 링크 처리)
```

각 소스 파일은 500라인을 넘지 않도록 분리한다.

## 8. 성공 기준 (검증 항목)

1. `mdmonster sample.md` 실행 시 창이 뜨고 문서가 렌더링된다.
2. 표/태스크리스트/취소선/각주가 GitHub와 동일하게 표시된다. → 샘플 문서로 육안 확인.
3. ` ```mermaid ` flowchart가 SVG로 렌더링된다.
4. 코드 블록이 언어별로 강조된다.
5. 파일을 저장하면 1초 내 자동 재렌더링된다.
6. 상대 경로 이미지가 로드된다.
7. `cargo build --release`가 Windows에서 상용 도구 없이 성공하고 단일 exe를 생성한다.

## 9. 리스크 및 결정 사항

- WebView2 시스템 의존: 배포 단순성과 바이너리 크기를 위해 시스템 WebView를 사용한다. 완전 오프라인/구형 Windows 대응이 필요하면 런타임 부트스트래퍼 동봉을 별도 검토한다.
- Mermaid/highlight.js를 CDN이 아닌 내장으로 사용하여 오프라인 동작과 단일 파일 조건을 보장한다.
- GFM 파싱을 Rust(comrak)에서 수행하여 성능과 견고성을 확보하고, JS는 다이어그램/하이라이트/수식 등 런타임 필수 기능에 한정한다.
