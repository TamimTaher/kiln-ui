//! Text with every match of a regular expression marked. The browser's own
//! RegExp does the matching, so the syntax is JavaScript's; its indices
//! count UTF-16 units and are converted to byte offsets to cut the text.
//! Each match is a `<mark>` whose background draws across it, delayed by
//! its place. A pattern that doesn't compile marks nothing. With reduced
//! motion the marks are simply there.

use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{global, Array, Function, Reflect, RegExp};

const STYLE: &str = "@keyframes regex-text{from{background-size:0% 100%}}\
[data-slot=regex-text] mark{color:inherit;border-radius:.2em;padding-inline:.1em;margin-inline:-.1em;-webkit-box-decoration-break:clone;box-decoration-break:clone;--c:var(--regex-text-color,color-mix(in oklab,var(--primary) 25%,transparent));background:linear-gradient(var(--c),var(--c)) 0 0/100% 100% no-repeat;animation:regex-text 450ms cubic-bezier(.45,0,.2,1) calc(var(--i) * 90ms) both}\
[data-slot=regex-text] mark:dir(rtl){background-position:100% 0}\
@media (prefers-reduced-motion:reduce){[data-slot=regex-text] mark{animation:none}}";

/// The byte index in `text` of a UTF-16 index, the way JavaScript counts.
pub fn byte_at(text: &str, unit: usize) -> usize {
    let mut units = 0;
    for (byte, ch) in text.char_indices() {
        if units >= unit {
            return byte;
        }
        units += ch.len_utf16();
    }
    text.len()
}

/// Where `pattern` matches in `text`, as byte ranges in order; `None` when
/// the pattern doesn't compile.
fn matches(text: &str, pattern: &str, flags: &str) -> Option<Vec<(usize, usize)>> {
    // Built through Reflect, so a bad pattern comes back as an Err instead of a throw.
    let flags = format!("g{}", flags.replace('g', ""));
    let constructor: Function = Reflect::get(&global(), &"RegExp".into()).ok()?.unchecked_into();
    let regex: RegExp = Reflect::construct(&constructor, &Array::of2(&pattern.into(), &flags.into())).ok()?.unchecked_into();
    let mut found = Vec::new();
    while let Some(hit) = regex.exec(text) {
        let matched = hit.get(0).as_string().unwrap_or_default();
        let start = Reflect::get(&hit, &"index".into()).ok().and_then(|index: JsValue| index.as_f64()).unwrap_or(0.0) as usize;
        if matched.is_empty() {
            // An empty match would be found again forever: step past it.
            regex.set_last_index(regex.last_index() + 1);
            continue;
        }
        let from = byte_at(text, start);
        found.push((from, from + matched.len()));
    }
    Some(found)
}

#[component]
pub fn RegexText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The regular expression, in JavaScript syntax.
    #[prop(into)]
    pattern: Signal<String>,
    /// RegExp flags, such as `i`. Matching is always global.
    #[prop(optional, into)]
    flags: String,
    /// The marks' color, any CSS color. The theme's primary at a quarter strength by default.
    #[prop(optional, into)]
    highlight_color: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let text = StoredValue::new(text);
    let found = Memo::new(move |_| pattern.with(|pattern| if pattern.is_empty() { Some(Vec::new()) } else { text.with_value(|text| matches(text, pattern, &flags)) }));
    view! {
        <span
            class=class
            data-invalid=move || found.with(Option::is_none).then_some("")
            data-slot="regex-text"
            style=highlight_color.map(|c| format!("--regex-text-color:{c}"))
        >
            <style>{STYLE}</style>
            {move || {
                let ranges = found.get().unwrap_or_default();
                text.with_value(|text| {
                    let mut at = 0;
                    let mut pieces = Vec::new();
                    for (index, (from, to)) in ranges.into_iter().enumerate() {
                        pieces.push(text[at..from].to_string().into_any());
                        pieces.push(view! { <mark style=format!("--i:{index}")>{text[from..to].to_string()}</mark> }.into_any());
                        at = to;
                    }
                    pieces.push(text[at..].to_string().into_any());
                    pieces
                })
            }}
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::byte_at;

    #[test]
    fn utf16_indices_become_byte_indices() {
        assert_eq!(byte_at("abc", 2), 2);
        // é is one unit and two bytes; the emoji is two units and four bytes.
        assert_eq!(byte_at("é!", 1), 2);
        assert_eq!(byte_at("😀x", 2), 4);
        assert_eq!(byte_at("abc", 99), 3);
    }
}
