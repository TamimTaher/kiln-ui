use crate::icons::{SPARKLE, SPARKLES};
use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::clipboard::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "clipboard",
    group: "Buttons",
    title: "Clipboard",
    icon: crate::icons::NAV_CLIPBOARD,
    summary: "Copy-to-clipboard controls: a read-only field or plain text, a copy button, and a check that shows for three seconds.",
    intro: "Use it for a fixed string people need elsewhere: a share link, an API key, an install command. `Clipboard` shows the value in a read-only field so people see what they are about to copy, and the button swaps its icon for a check once the browser confirms the copy. If people should edit the text first, use an ordinary input and call `use_clipboard` with its current value.",
    file: "src/ui/clipboard.rs",
    source: include_str!("../ui/clipboard.rs"),
    depends: &["button"],
    extra_files: &[("src/ui/icon.rs", include_str!("../ui/icon.rs"))],
    crates: &["cargo add leptos --features csr", "cargo add wasm-bindgen-futures", crate::site::UI_WEB],
    usage: r#"use crate::ui::clipboard::{Clipboard, ClipboardValue, CopyButton, use_clipboard};

view! {
    // A field with the button inside it.
    <Clipboard value="https://example.com" label="Copy this link" />

    // Just the button.
    <CopyButton value="https://example.com" />
}"#,
    a11y: "The copy button names itself: Copy to clipboard at rest, and Copied to clipboard while the check shows, so an icon-only button needs no extra work. The field is read-only and selects its whole value on focus. Give it a `label`, which is tied to the field. Without one it is announced as Text to copy. Browsers only allow clipboard writes on HTTPS pages and on localhost. Elsewhere the button does nothing and never shows the check.",
    keys: &[
        ("Enter", "On the button, copies the value."),
        ("Space", "On the button, copies the value."),
        ("Ctrl + C", "In the field, copies the selected text, which is the whole value unless the selection was changed."),
    ],
    demos: &[
        ("text_button", "Text button", "A single outline button that reads Copy and turns into Copied, built from `use_clipboard` instead of `CopyButton`. The hook hands you the `copied` signal and a `copy` function, so the words carry the feedback when an icon swap would be too quiet."),
        ("controlled", "Controlled", "The value is a signal, and the Change URL button below switches it to the docs path. The field and the next copy both follow. Hold the value yourself like this when something else decides what gets copied, such as a selected environment or a freshly made token."),
        ("copy_status", "Copy status", "A copy button with the URL beside it in `ClipboardValue`, and a counter underneath that goes up on every copy through `on_copy`. The callback is where a toast, an analytics event or a usage count belongs."),
        ("timeout", "Custom timeout", "The same field with `timeout_ms` set to 5000, so the check stays for five seconds instead of three. Lengthen it when the check is a small icon people glance away from. Shorten it when people copy several values in a row."),
        ("different_icon", "Different icon", "A filled icon button that shows one sparkle at rest and a cluster after the copy, through `icon` and `copied_icon`. Swap both when a clipboard and a check clash with the icons in the rest of your product."),
        ("icon_only", "Icon only", "A filled icon button with no field and no visible text. It still has a name, Copy to clipboard, which changes while the check shows. Use it where the value is already on screen."),
        ("value_text", "Value text", "The URL as text in `ClipboardValue`, a span shaped like a field, followed by an icon button. Only the button takes focus, so this suits a token or an id repeated down a list, where a read-only field per row would add a tab stop each."),
        ("with_label", "With label", "`label` puts Copy this link above the field and ties it to the input, so clicking the label focuses the field and selects the URL. Add one whenever the value alone does not explain what it is."),
    ],
    demo_source: include_str!("clipboard.rs"),
    render,
    api: &[
        (
            "Clipboard",
            &[
                ("value", "Signal<String>", "required", "The text to show and copy. Takes a string or a signal."),
                ("label", "Option<String>", "None", "Visible label tied to the field."),
                ("timeout_ms", "u64", "3000", "How long the check stays, in milliseconds."),
                ("on_copy", "Option<Callback<()>>", "None", "Runs after each successful copy."),
            ],
        ),
        (
            "CopyButton",
            &[
                ("value", "Signal<String>", "required", "The text to copy."),
                ("timeout_ms", "u64", "3000", "How long the copied icon stays, in milliseconds."),
                ("variant", "Variant", "Variant::Default", "Any `Button` variant."),
                ("size", "Size", "Size::Icon", "Any square `Button` size."),
                ("icon", "&'static str", "clipboard", "Icon at rest, as an SVG path on a 24x24 grid."),
                ("copied_icon", "&'static str", "check", "Icon after a copy, as an SVG path."),
                ("on_copy", "Option<Callback<()>>", "None", "Runs after each successful copy."),
            ],
        ),
        ("ClipboardValue", &[("value", "Signal<String>", "required", "The text to show in a field-shaped box.")]),
        (
            "use_clipboard(value, timeout_ms, on_copy)",
            &[
                ("copied", "ReadSignal<bool>", "false", "First return value. True from a confirmed copy until the timeout ends."),
                ("copy", "impl Fn()", "", "Second return value. Call it to copy the current `value`."),
            ],
        ),
    ],
};

demos!(
    hero, text_button, controlled, copy_status, timeout, different_icon, icon_only, value_text,
    with_label,
);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <Clipboard value="https://example.com" />
        </div>
    }
}
// </hero>

// <text_button>
fn text_button() -> impl IntoView {
    let value = Signal::stored("https://example.com".to_string());
    let (copied, copy) = use_clipboard(value, 3000, None);
    view! {
        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| copy()>
            {move || if copied.get() { "Copied" } else { "Copy" }}
        </Button>
    }
}
// </text_button>

// <controlled>
fn controlled() -> impl IntoView {
    let (value, set_value) = signal("https://example.com".to_string());
    let change_url = move |_| set_value.set("https://example.com/docs".to_string());
    view! {
        <div class="flex w-full max-w-sm flex-col gap-2">
            <Clipboard value=value />
            <Button variant=Variant::Secondary on:click=change_url>"Change URL"</Button>
        </div>
    }
}
// </controlled>

// <copy_status>
fn copy_status() -> impl IntoView {
    let (copies, set_copies) = signal(0);
    view! {
        <div class="flex flex-col items-center gap-3">
            <div class="flex items-center gap-2">
                <CopyButton
                    value="https://example.com"
                    on_copy=move |_| set_copies.update(|n| *n += 1)
                />
                <ClipboardValue value="https://example.com" />
            </div>
            <p class="text-sm text-muted-foreground">"Copied " {copies} " times"</p>
        </div>
    }
}
// </copy_status>

// <timeout>
fn timeout() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <Clipboard value="https://example.com" timeout_ms=5000 />
        </div>
    }
}
// </timeout>

// <different_icon>
fn different_icon() -> impl IntoView {
    view! { <CopyButton value="https://example.com" icon=SPARKLE copied_icon=SPARKLES /> }
}
// </different_icon>

// <icon_only>
fn icon_only() -> impl IntoView {
    view! { <CopyButton value="https://example.com" /> }
}
// </icon_only>

// <value_text>
fn value_text() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <ClipboardValue value="https://example.com" />
            <CopyButton value="https://example.com" />
        </div>
    }
}
// </value_text>

// <with_label>
fn with_label() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <Clipboard value="https://example.com" label="Copy this link" />
        </div>
    }
}
// </with_label>
