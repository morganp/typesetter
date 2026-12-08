# Code Blocks

Inline code such as `render(markdown, options)` sits inside prose.

## Python

```python
from dataclasses import dataclass


@dataclass
class Options:
    page_size: str = "A4"
    margin_mm: float = 20.0

    def validate(self) -> None:
        if self.margin_mm < 0:
            raise ValueError(f"negative margin: {self.margin_mm}")
```

## Rust

```rust
#[derive(Debug, Clone)]
pub struct Job<'a> {
    pub markdown: &'a str,
    pub template: Option<String>,
}

impl<'a> Job<'a> {
    pub fn render(&self) -> Result<Vec<u8>, RenderError> {
        let doc = parse(self.markdown)?; // comment
        Ok(compile(&doc, self.template.as_deref())?)
    }
}
```

## Shell

```bash
typesetter render input.md --template report --out out.pdf && echo "done: $?"
```

## JSON

```json
{"template": "report", "page": {"size": "A4", "margin": "20mm"}, "toc": true}
```

## Verilog

```verilog
always_ff @(posedge clk or negedge rst_n) begin
  if (!rst_n) state <= IDLE;
  else        state <= next_state;
end
```

## Long line (must wrap or clip visibly, not run off the page)

```text
0123456789 abcdefghijklmnopqrstuvwxyz ABCDEFGHIJKLMNOPQRSTUVWXYZ 0123456789 abcdefghijklmnopqrstuvwxyz ABCDEFGHIJKLMNOPQRSTUVWXYZ 0123456789 abcdefghijklmnopqrstuvwxyz END
```

## No language tag

```
plain fenced block
    with indentation preserved
```

## Special characters

```html
<div class="a & b">&lt;escaped&gt; "quotes" 'single' \backslash $dollar #hash %percent _under ^caret ~tilde {brace}</div>
```
