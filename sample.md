# mdmonster 샘플 문서

GitHub 수준 렌더링 확인용 문서입니다. **굵게**, *기울임*, ~~취소선~~, `인라인 코드`.

## 표 (Table)

| 기능 | 상태 | 비고 |
|:-----|:----:|-----:|
| 표 | 지원 | 정렬 |
| 코드 하이라이트 | 지원 | highlight.js |
| Mermaid | 지원 | 다이어그램 |

## 태스크리스트

- [x] 프로젝트 스캐폴딩
- [x] 렌더링 파이프라인
- [ ] 확장 기능 (KaTeX, TOC)

## 코드 블록

```rust
fn main() {
    println!("Hello, mdmonster!");
}
```

```python
def greet(name: str) -> str:
    return f"Hello, {name}"
```

## Mermaid 다이어그램

```mermaid
flowchart LR
    A[Markdown] --> B{comrak}
    B --> C[GFM HTML]
    C --> D[WebView]
    D --> E[mermaid.js]
    D --> F[highlight.js]
```

## 인용 및 각주

> 인용문 블록입니다.

각주 예시입니다.[^1]

[^1]: 각주 내용.

## 링크

[외부 링크](https://github.com) 는 기본 브라우저로 열립니다.
