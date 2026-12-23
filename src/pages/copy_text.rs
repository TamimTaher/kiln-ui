use crate::site::Doc;
use crate::ui::copy_text::CopyText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "copy-text",
    group: "Interactive",
    title: "Copy Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A piece of text that copies itself when pressed, and says so: an icon turns to a check and back.",
    intro: "Copy Text is for the bit of text people will want on their clipboard: an install command, a coupon code, an address, a hex color. It looks like text with a small copy icon after it; press it and the text is copied, the icon becomes a check and a quiet status says Copied, then it goes back to waiting. It can copy something other than what it shows, a full URL behind a short label, say. For a standalone icon button, use Copy Button. It builds on the same clipboard helper. Browsers only allow copying on HTTPS and localhost.",
    file: "src/ui/copy_text.rs",
    source: include_str!("../ui/copy_text.rs"),
    depends: &["clipboard"],
    extra_files: &[
        ("src/icons.rs", include_str!("../icons.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::copy_text::CopyText;

view! { <CopyText text=\"npm create kiln@latest\" /> }",
    a11y: "It is a button, named by its text and the word copy, so it works with Enter and Space. A polite status announces Copied once the browser confirms; nothing is announced if the clipboard refuses. The check is decoration.",
    keys: &[("Enter", "Copies the text."), ("Space", "Copies the text.")],
    demos: &[
        ("value", "Copy Something Else", "`value` is what goes to the clipboard when it isn't the text on show: a full link behind its short form, or a raw number behind a formatted one. `copied_label` is what screen readers hear."),
    ],
    demo_source: include_str!("copy_text.rs"),
    render,
    api: &[
        (
            "CopyText",
            &[
                ("text", "String", "required", "The text on show."),
                ("value", "Option<String>", "the text", "What is copied, when it differs from what is shown."),
                ("copied_label", "String", "\"Copied\"", "What screen readers hear once it's copied."),
                ("timeout_ms", "u64", "2000", "How long the check stays, in milliseconds."),
                ("on_copy", "Option<Callback<()>>", "None", "Called once the browser confirms the copy."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, value);

// <hero>
fn hero() -> impl IntoView {
    view! { <CopyText class="font-mono text-xl" text="cargo add leptos --features csr" /> }
}
// </hero>

// <value>
fn value() -> impl IntoView {
    view! {
        <p class="text-sm text-muted-foreground">
            "Share this page: "
            <CopyText class="font-medium text-foreground" copied_label="Link copied" text="kiln.dev/s/9fK2" value="https://kiln.dev/s/9fK2?utm_source=share" />
        </p>
    }
}
// </value>
