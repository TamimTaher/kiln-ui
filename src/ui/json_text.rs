//! A JSON value printed in the theme's syntax colors, its lines arriving
//! one after another. Compact JSON is re-indented with the browser's own
//! JSON.stringify; the colors come from `highlight.rs`. The text is real
//! and in order. With reduced motion the whole value is there.

use super::highlight::{lines_for, Lang};
use super::text_fx::{entrance, Trigger};
use leptos::prelude::*;
use web_sys::js_sys::JSON;

const STYLE: &str = "@keyframes json-text{from{opacity:0;translate:-.5em 0}}\
[data-slot=json-text] [data-line]{display:block;min-height:1lh;animation:json-text 450ms ease-out calc(var(--i) * var(--json-text-stagger,70ms)) both}\
[data-slot=json-text][data-view=out] [data-line]{animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=json-text] [data-line]{animation:none}}";

/// `json` indented by two spaces, or as it is when it doesn't parse.
fn indented(json: &str) -> String {
    JSON::parse(json)
        .and_then(|value| JSON::stringify_with_replacer_and_space(&value, &leptos::wasm_bindgen::JsValue::NULL, &2.into()))
        .ok()
        .and_then(|text| text.as_string())
        .unwrap_or_else(|| json.to_string())
}

#[component]
pub fn JsonText(
    /// The JSON to print.
    #[prop(into)]
    json: String,
    /// Re-indents the value by two spaces; `false` keeps it as written.
    #[prop(default = true)]
    pretty: bool,
    /// The time between one line and the next, in milliseconds (70).
    #[prop(optional, into)]
    stagger: Option<u32>,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (root, view) = entrance(trigger);
    let json = if pretty { indented(&json) } else { json };
    view! {
        <span
            class=format!("block whitespace-pre text-start font-mono text-sm {class}")
            data-slot="json-text"
            data-view=view
            dir="ltr"
            node_ref=root
            style=stagger.map(|s| format!("--json-text-stagger:{s}ms"))
        >
            <style>{STYLE}</style>
            {lines_for(Lang::Json, &json)
                .into_iter()
                .enumerate()
                .map(|(index, line)| view! {
                    <span data-line="" style=format!("--i:{index}")>
                        {line.into_iter().map(|(kind, text)| view! { <span class=kind.class()>{text.to_string()}</span> }).collect_view()}
                    </span>
                })
                .collect_view()}
        </span>
    }
}
