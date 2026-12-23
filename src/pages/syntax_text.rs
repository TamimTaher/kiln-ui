use crate::site::Doc;
use crate::ui::highlight::Lang;
use crate::ui::syntax_text::SyntaxText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "syntax-text",
    group: "Entrance",
    title: "Syntax Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A snippet of code that writes itself in, token by token, already in its syntax colors.",
    intro: "Syntax Text shows a few lines of code arriving the way they're read: keyword, name, punctuation, each token fading in after the last, colored from the start. It's for the snippet in a hero or a feature card, where the code is an illustration more than a reference. For code people will copy, with line numbers and a copy button, use Code Block. The tokens come from the library's own lexer, for Rust, JavaScript and TypeScript, HTML, CSS, JSON and Python; the motion is one CSS keyframe animation per token. With reduced motion the code is simply there.",
    file: "src/ui/syntax_text.rs",
    source: include_str!("../ui/syntax_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs")), ("src/ui/highlight.rs", include_str!("../ui/highlight.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::syntax_text::SyntaxText;

view! { <SyntaxText code=\"let answer = 42;\" /> }",
    a11y: "The code is real text in reading order, never hidden from screen readers, and can be selected and copied while it is still arriving. Whitespace and line breaks are kept.",
    keys: &[],
    demos: &[
        ("lang", "Another Language", "`lang` picks the lexer; Rust is the default. `stagger` is the time between one token and the next, 35 ms by default: raise it for a slower hand."),
    ],
    demo_source: include_str!("syntax_text.rs"),
    render,
    api: &[
        (
            "SyntaxText",
            &[
                ("code", "String", "required", "The code. Its line breaks and indentation are kept."),
                ("lang", "Lang", "Rust", "The language it is colored as."),
                ("stagger", "Option<u32>", "35", "The time between one token and the next, in milliseconds."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, lang);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <SyntaxText code="#[component]\nfn Hello(name: String) -> impl IntoView {\n    view! { <p>\"Hello, \" {name}</p> }\n}" />
    }
}
// </hero>

// <lang>
fn lang() -> impl IntoView {
    view! {
        <SyntaxText code="const greet = (name) => {\n  return `Hello, ${name}`;\n};" lang=Lang::Script stagger=90u32 />
    }
}
// </lang>
