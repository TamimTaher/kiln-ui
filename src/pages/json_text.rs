use crate::site::Doc;
use crate::ui::json_text::JsonText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "json-text",
    group: "Entrance",
    title: "JSON Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A JSON value printed in color, its lines arriving one after another like a response coming in.",
    intro: "JSON Text prints a JSON value with its keys, strings and numbers in the theme's syntax colors, and brings the lines in one at a time, top to bottom. Pass it compact JSON and it indents it for you. Use it for an API example in a hero, a webhook payload in docs, or a config that should read as data. The colors come from the library's own lexer and the motion is one CSS keyframe animation delayed per line. With reduced motion the whole value is there.",
    file: "src/ui/json_text.rs",
    source: include_str!("../ui/json_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs")), ("src/ui/highlight.rs", include_str!("../ui/highlight.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::json_text::JsonText;

view! { <JsonText json=r#\"{\"ok\":true,\"items\":3}\"# /> }",
    a11y: "The JSON is real text in reading order, never hidden: screen readers read it as written, and it can be selected and copied. Whitespace is kept.",
    keys: &[],
    demos: &[
        ("raw", "As Written", "`pretty` false keeps your own line breaks and spacing, for a value you have already laid out. `stagger` is the time between one line and the next, 70 ms by default."),
    ],
    demo_source: include_str!("json_text.rs"),
    render,
    api: &[
        (
            "JsonText",
            &[
                ("json", "String", "required", "The JSON to print."),
                ("pretty", "bool", "true", "Re-indents the value by two spaces; false keeps it as written."),
                ("stagger", "Option<u32>", "70", "The time between one line and the next, in milliseconds."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, raw);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <JsonText json=r#"{"id":"evt_2041","type":"invoice.paid","amount":4900,"currency":"usd","livemode":true,"customer":null}"# />
    }
}
// </hero>

// <raw>
fn raw() -> impl IntoView {
    view! {
        <JsonText json="{ \"name\": \"kiln\", \"version\": \"0.1.0\" }\n{ \"name\": \"leptos\", \"version\": \"0.8.0\" }" pretty=false stagger=300u32 />
    }
}
// </raw>
