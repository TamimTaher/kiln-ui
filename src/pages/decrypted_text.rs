use crate::site::Doc;
use crate::ui::decrypted_text::{DecryptedText, DecryptOrder};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "decrypted-text",
    group: "Decode",
    title: "Decrypted Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text that starts as a jumble of symbols and solves itself, character by character, as if a cipher were being broken.",
    intro: "Decrypted Text shows a line as ciphertext first, every character a symbol that keeps changing, and then cracks it: characters settle on their real letters from the start, from the end, or in no order at all. It can play when it scrolls into view and again every time the pointer comes back. Use it for a reveal, a secret, a name on a credits screen. A timer redraws the symbols and settles the letters. With reduced motion the text is simply there.",
    file: "src/ui/decrypted_text.rs",
    source: include_str!("../ui/decrypted_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::decrypted_text::{DecryptedText, DecryptOrder};

view! { <DecryptedText text=\"The password is swordfish\" /> }",
    a11y: "Screen readers read the text once, from a visually hidden copy; the changing symbols are hidden from them. Replaying on hover changes nothing they hear.",
    keys: &[],
    demos: &[
        ("order", "Order", "`order` is which characters settle first: Start, the default, solves it in reading order; End works backward; Random settles them in no order, like a lock picked pin by pin."),
    ],
    demo_source: include_str!("decrypted_text.rs"),
    render,
    api: &[
        (
            "DecryptedText",
            &[
                ("text", "String", "required", "The text."),
                ("order", "DecryptOrder", "Start", "Which characters settle first: Start, End or Random."),
                ("speed", "u32", "40", "The time between redraws, one character settling on each, in milliseconds."),
                ("pool", "String", "symbols", "The characters the ciphertext is drawn from."),
                ("hover", "bool", "false", "Plays again each time the pointer enters."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, order);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="font-mono text-2xl font-medium">
            <DecryptedText hover=true text="Access granted. Welcome back." />
        </p>
    }
}
// </hero>

// <order>
fn order() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-2 font-mono text-lg">
            <DecryptedText order=DecryptOrder::End text="Solved from the end" />
            <DecryptedText order=DecryptOrder::Random speed=70 text="Solved in no order at all" />
        </div>
    }
}
// </order>
