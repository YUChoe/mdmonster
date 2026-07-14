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

## 수식 (KaTeX)

인라인 수식 $E = mc^2$ 과 $a^2 + b^2 = c^2$ 을 문장 안에 표시합니다.

디스플레이 수식:

$$\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}$$

```math
\sum_{k=1}^{n} k = \frac{n(n+1)}{2}
```

## 링크

[외부 링크](https://github.com) 는 열리지 않습니다. 내부 앵커 이동만 지원합니다.
