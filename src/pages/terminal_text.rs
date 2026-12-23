use crate::site::Doc;
use crate::ui::terminal_text::TerminalText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "terminal-text",
    group: "Entrance",
    title: "Terminal Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A terminal session that plays itself: commands are typed out, their output prints below, line after line.",
    intro: "Terminal Text replays a short terminal session inside a small window. Lines that begin with a dollar sign are commands, typed a character at a time behind a block cursor; every other line is output and prints whole after a beat. Use it to show an install, a deploy or a CLI's happy path where a screenshot would go stale. A timer steps through the session once it scrolls into view. With reduced motion the whole session is printed at once.",
    file: "src/ui/terminal_text.rs",
    source: include_str!("../ui/terminal_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::terminal_text::TerminalText;

view! { <TerminalText lines=vec![\"$ cargo add leptos\", \"Adding leptos v0.8 to dependencies\"] /> }",
    a11y: "Screen readers get the session as plain lines from a visually hidden copy, all at once, so they never hear it a character at a time; the animated window is hidden from them. The cursor is decoration.",
    keys: &[],
    demos: &[
        ("speed", "Speed", "`speed` is the time per typed character, 45 ms by default, and `pause` the wait after each line, 450 ms. A slow hand and long pauses suit a demo people should follow step by step."),
    ],
    demo_source: include_str!("terminal_text.rs"),
    render,
    api: &[
        (
            "TerminalText",
            &[
                ("lines", "Vec<&'static str>", "required", "The session. Lines that start with `$ ` are typed; the others print whole."),
                ("title", "String", "\"\"", "The window's title."),
                ("speed", "u32", "45", "The time per typed character, in milliseconds."),
                ("pause", "u32", "450", "The wait after each line, in milliseconds."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "shown_at",
            &[
                ("lines, step, pause", "&[&str], usize, usize", "required", "How many characters of each line show at a step."),
            ],
        ),
    ],
};

demos!(hero, speed);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <TerminalText
            class="w-full max-w-md"
            lines=vec!["$ trunk build --release", "Compiling kiln-ui v0.1.0", "Finished release in 41.2s", "$ trunk serve", "Serving on http://127.0.0.1:8080"]
            title="kiln"
        />
    }
}
// </hero>

// <speed>
fn speed() -> impl IntoView {
    view! {
        <TerminalText class="w-full max-w-sm" lines=vec!["$ git push", "Everything up-to-date"] pause=900 speed=110 />
    }
}
// </speed>
