use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::Variant;
use crate::ui::input_button::InputButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "input-button",
    group: BUTTONS_SECTION,
    title: "Input Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A button that turns into a one-line field when pressed, for a quick email or a new tag without opening a form.",
    intro: "Pressing the button swaps it for a small field with a send button, already focused, so the next thing you do is type. Enter or the send button submits and brings the button back; Escape cancels, and so does clicking away with nothing typed. Use it when one short value is all you need and a dialog would be too much: subscribe with an email, add a tag, invite a teammate, rename something. `input_type` lets the browser check the value, so an email field refuses text that isn't an address. The field slides in with one short animation, not with reduced motion.",
    file: "src/ui/input_button.rs",
    source: include_str!("../ui/input_button.rs"),
    depends: &["button"],
    extra_files: &[
        ("src/icons.rs", include_str!("../icons.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::input_button::InputButton;

view! {
    <InputButton input_type="email" label="Email address" on_submit=move |email: String| subscribe(email) placeholder="you@example.com">
        "Subscribe"
    </InputButton>
}"#,
    a11y: "Focus moves into the field when it opens and back to the button when it closes, so a keyboard user never loses their place. The field has no visible label, so `label` is required and names it for screen readers; the send button is named by `submit_label`. Say what happened after a submit in your own text, as the demos do.",
    keys: &[
        ("Enter", "On the button, opens the field. In the field, submits it."),
        ("Space", "On the button, opens the field."),
        ("Escape", "Cancels and returns to the button."),
        ("Tab", "Moves from the field to the send button."),
    ],
    demos: &[
        ("tags", "Adding to a List", "A text field that adds what you type to a list. The button comes back after each one, ready for the next."),
    ],
    demo_source: include_str!("input_button.rs"),
    render,
    api: &[(
        "InputButton",
        &[
            ("on_submit", "Callback<String>", "required", "Called with the trimmed text."),
            ("label", "String", "required", "The field's name for screen readers."),
            ("placeholder", "String", "\"\"", "The field's placeholder."),
            ("input_type", "String", "\"text\"", "text, email, url: the browser checks it."),
            ("submit_label", "String", "\"Submit\"", "The send button's name."),
            ("open", "Option<RwSignal<bool>>", "None", "Whether the field shows, when you hold that."),
            ("variant", "Variant", "Default", "The resting Button's variant."),
            ("children", "ChildrenFn", "required", "The button's label."),
        ],
    )],
};

demos!(hero, tags);

// <hero>
fn hero() -> impl IntoView {
    let subscribed = RwSignal::new(None::<String>);
    view! {
        <div class="flex flex-col items-center gap-3">
            <InputButton input_type="email" label="Email address" on_submit=move |email: String| subscribed.set(Some(email)) placeholder="you@example.com" submit_label="Subscribe">
                "Subscribe"
            </InputButton>
            <p aria-live="polite" class="h-5 text-sm text-muted-foreground">
                {move || subscribed.get().map(|email| format!("Subscribed {email}."))}
            </p>
        </div>
    }
}
// </hero>

// <tags>
fn tags() -> impl IntoView {
    let tags = RwSignal::new(vec!["design".to_string(), "rust".to_string()]);
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <For each=move || tags.get() key=|tag| tag.clone() let:tag>
                <span class="rounded-full border px-2.5 py-1 text-xs font-medium">{tag}</span>
            </For>
            <InputButton label="New tag" on_submit=move |tag: String| tags.update(|list| if !list.contains(&tag) { list.push(tag) }) placeholder="New tag" submit_label="Add tag" variant=Variant::Outline>
                "Add tag"
            </InputButton>
        </div>
    }
}
// </tags>
