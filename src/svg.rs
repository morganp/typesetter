//! Points the fonts named inside an SVG at the bundled set.
//!
//! Diagram tools write `Helvetica`, `Arial`, `trebuchet ms` and the like.
//! With system fonts off, Typst finds none of those and sets every label in
//! the serif body font. This rewrites each `font-family` to the bundled
//! family of the same kind: sans, serif or monospace.

const SANS: &str = "Noto Sans";
const SERIF: &str = "Libertinus Serif";
const MONO: &str = "DejaVu Sans Mono";

/// Pick the bundled family that stands in for a CSS font-family list.
fn substitute(families: &str) -> &'static str {
    let f = families.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| f.contains(w));
    if has(&["mono", "courier", "consolas", "menlo"]) {
        MONO
    } else if has(&["sans", "helvetica", "arial", "verdana", "trebuchet", "tahoma", "segoe", "roboto"]) {
        SANS
    } else if has(&["serif", "times", "georgia", "libertinus"]) {
        SERIF
    } else {
        SANS
    }
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    /// Between tags. CSS inside a `<style>` element is here.
    Text,
    /// Inside `<...>`, outside any attribute value.
    Tag,
    /// Inside an attribute value opened with this quote.
    Attr(u8),
}

/// Rewrite every `font-family` attribute and CSS declaration in `svg`.
pub(crate) fn rewrite_fonts(svg: &str) -> String {
    const KEY: &str = "font-family";
    let b = svg.as_bytes();
    let mut out = String::with_capacity(svg.len());
    let mut state = State::Text;
    let mut i = 0;
    // Everything in [copied, i) has been read and not yet written out.
    let mut copied = 0;

    while i < b.len() {
        // Compare bytes: `i` can sit inside a multi-byte character.
        if b[i..].starts_with(KEY.as_bytes()) {
            // Skip spaces after the key to see what follows.
            let mut j = i + KEY.len();
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            let next = b.get(j).copied();
            // Value span [start, end), and what to write around the replacement.
            let span = match (state, next) {
                // font-family="..." as an attribute.
                (State::Tag, Some(b'=')) => {
                    let mut q = j + 1;
                    while q < b.len() && b[q].is_ascii_whitespace() {
                        q += 1;
                    }
                    match b.get(q) {
                        Some(&quote) if quote == b'"' || quote == b'\'' => svg[q + 1..]
                            .find(quote as char)
                            .map(|len| (q + 1, q + 1 + len)),
                        _ => None,
                    }
                }
                // font-family: ... inside a style attribute.
                (State::Attr(quote), Some(b':')) => {
                    let end = svg[j + 1..]
                        .find([';', quote as char])
                        .map_or(b.len(), |len| j + 1 + len);
                    Some((j + 1, end))
                }
                // font-family: ... inside a <style> element.
                (State::Text, Some(b':')) => {
                    let end = svg[j + 1..]
                        .find([';', '}', '<'])
                        .map_or(b.len(), |len| j + 1 + len);
                    Some((j + 1, end))
                }
                _ => None,
            };
            if let Some((start, end)) = span {
                out.push_str(&svg[copied..start]);
                out.push_str(substitute(&svg[start..end]));
                copied = end;
                // An attribute value ends at its closing quote. Step over it,
                // or it would be read as the start of a new value.
                i = if state == State::Tag { end + 1 } else { end };
                continue;
            }
        }

        match (state, b[i]) {
            (State::Text, b'<') => {
                // Comments and CDATA are not tags: quotes inside them mean nothing.
                if svg[i..].starts_with("<!--") {
                    i = svg[i..].find("-->").map_or(b.len(), |len| i + len + 3);
                    continue;
                }
                if svg[i..].starts_with("<![CDATA[") {
                    i += "<![CDATA[".len();
                    continue;
                }
                state = State::Tag;
            }
            (State::Tag, b'>') => state = State::Text,
            (State::Tag, q @ (b'"' | b'\'')) => state = State::Attr(q),
            (State::Attr(q), c) if c == q => state = State::Tag,
            _ => {}
        }
        i += 1;
    }
    out.push_str(&svg[copied..]);
    out
}

#[cfg(test)]
mod tests {
    use super::rewrite_fonts;

    #[test]
    fn attribute() {
        assert_eq!(
            rewrite_fonts(r#"<text font-family="Helvetica, Arial, sans-serif" x="1">a</text>"#),
            r#"<text font-family="Noto Sans" x="1">a</text>"#
        );
        assert_eq!(
            rewrite_fonts(r#"<text font-family='Times,serif'>a</text>"#),
            r#"<text font-family='Libertinus Serif'>a</text>"#
        );
    }

    #[test]
    fn several_elements() {
        assert_eq!(
            rewrite_fonts(r#"<text font-family="Arial" x="1">a</text><text font-family="Arial" y="2">b</text><g style="font-family:Times">"#),
            r#"<text font-family="Noto Sans" x="1">a</text><text font-family="Noto Sans" y="2">b</text><g style="font-family:Libertinus Serif">"#
        );
    }

    #[test]
    fn style_attribute() {
        assert_eq!(
            rewrite_fonts(r#"<g style="fill:red; font-family: 'Courier New', monospace; x:1">"#),
            r#"<g style="fill:red; font-family:DejaVu Sans Mono; x:1">"#
        );
        assert_eq!(rewrite_fonts(r#"<g style="font-family:Arial">"#), r#"<g style="font-family:Noto Sans">"#);
    }

    #[test]
    fn style_element() {
        assert_eq!(
            rewrite_fonts(r#"<style>#a{font-family:"trebuchet ms",verdana;fill:#333;}.b{font-family:Helvetica}</style>"#),
            r#"<style>#a{font-family:Noto Sans;fill:#333;}.b{font-family:Noto Sans}</style>"#
        );
        assert_eq!(
            rewrite_fonts("<style><![CDATA[ t{font-family:\"A b\", serif} ]]></style><text>x</text>"),
            "<style><![CDATA[ t{font-family:Libertinus Serif} ]]></style><text>x</text>"
        );
    }

    #[test]
    fn leaves_other_text_alone() {
        let s = r#"<text x="1">the font-family of "this" label</text><!-- font-family: x; -->"#;
        assert_eq!(rewrite_fonts(s), s);
        let s = "<svg><text>日本語 font-family</text></svg>";
        assert_eq!(rewrite_fonts(s), s);
    }
}
