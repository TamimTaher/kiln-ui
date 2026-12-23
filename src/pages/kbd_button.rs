use crate::icons::{INBOX, PLUS, SEARCH, SETTINGS, USER};
use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::Variant;
use crate::ui::icon::Icon;
use crate::ui::kbd_button::KbdButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "kbd-button",
    group: BUTTONS_SECTION,
    title: "Kbd Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Shows its keyboard shortcut in key caps beside the label, so the faster way is in sight, when power users should learn it.",
    intro: "The label comes first and the shortcut follows in key caps, such as Search docs ⌘K, so the faster way is visible every time someone reaches for the button. The button only shows the shortcut: your app binds the keys, as the Hotkey demo does. Use it for actions people repeat: a command palette, Save, New issue, Send. Skip the caps on buttons without a shortcut, and on touch-first screens. It wraps the Button, and the caps are the Kbd, tinted to read on every variant.",
    file: "src/ui/kbd_button.rs",
    source: include_str!("../ui/kbd_button.rs"),
    depends: &["button", "kbd"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::kbd_button::KbdButton;

view! { <KbdButton shortcut=vec!["⌘", "S"]>"Save"</KbdButton> }"#,
    a11y: "The caps are part of the button's text, so the shortcut is read with the label. The button also gets aria-keyshortcuts from `shortcut`, such as Meta+K for ⌘ K, the standard way to tell assistive tech about a shortcut. Hover-only caps also appear on keyboard focus.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("hotkey", "Hotkey", "`shortcut` takes the keys as they should read, one cap each. Binding them is your app's job: here the page listens for N, skips it while someone types in a field, and runs the same action as a press."),
        ("hover", "Show on Hover", "`show_on_hover` hides the caps until the button is hovered or focused from the keyboard, then slides them in, for dense menus where shortcuts are worth finding but shouldn't compete with the labels. The space is kept, so nothing shifts."),
    ],
    demo_source: include_str!("kbd_button.rs"),
    render,
    api: &[(
        "KbdButton",
        &[
            ("shortcut", "Vec<&str>", "[]", "The keys, one cap each."),
            ("show_on_hover", "bool", "false", "Caps only on hover and keyboard focus."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("class", "String", "\"\"", "Extra classes, such as w-full."),
            ("children", "Children", "—", "The label."),
        ],
    )],
};

demos!(hero, hotkey, hover);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <KbdButton shortcut=vec!["⌘", "K"] variant=Variant::Outline>
            <Icon d=SEARCH />
            "Search docs"
        </KbdButton>
    }
}
// </hero>

// <hotkey>
fn hotkey() -> impl IntoView {
    use leptos::wasm_bindgen::JsCast;
    let issues = RwSignal::new(0);
    // The button only shows N: binding the key is the page's job. A plain
    // key shouldn't fire while someone types in a field.
    let listener = window_event_listener(leptos::ev::keydown, move |ev| {
        let typing = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
            .is_some_and(|el| el.is_content_editable() || el.matches("input, textarea, select").unwrap_or(false));
        let plain = !(ev.meta_key() || ev.ctrl_key() || ev.alt_key());
        if ev.key() == "n" && plain && !ev.repeat() && !typing {
            ev.prevent_default();
            issues.update(|n| *n += 1);
        }
    });
    on_cleanup(move || listener.remove());
    view! {
        <div class="flex flex-col items-center gap-3">
            <KbdButton on:click=move |_| issues.update(|n| *n += 1) shortcut=vec!["N"] variant=Variant::Outline>
                <Icon d=PLUS />
                "New issue"
            </KbdButton>
            <p aria-live="polite" class="text-sm text-muted-foreground">
                {move || match issues.get() {
                    0 => "Press N anywhere on the page.".to_string(),
                    1 => "1 new issue.".to_string(),
                    n => format!("{n} new issues."),
                }}
            </p>
        </div>
    }
}
// </hotkey>

// <hover>
fn hover() -> impl IntoView {
    let rows = [(INBOX, "Inbox", "1"), (USER, "Profile", "2"), (SETTINGS, "Settings", ",")];
    view! {
        <div class="flex w-full max-w-56 flex-col gap-1">
            {rows
                .map(|(icon, label, key)| view! {
                    <KbdButton class="w-full" shortcut=vec!["⌘", key] show_on_hover=true variant=Variant::Ghost>
                        <Icon d=icon />
                        {label}
                    </KbdButton>
                })
                .collect_view()}
        </div>
    }
}
// </hover>
