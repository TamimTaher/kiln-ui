//! A piece of text that copies itself when pressed. It is a button with a
//! small copy icon after the text; a press writes the text (or another
//! value) to the clipboard, and once the browser confirms it the icon
//! turns to a check and a polite status says so, for a moment. Built on
//! `use_clipboard`.

use super::clipboard::use_clipboard;
use super::icon::Icon;
use crate::icons::{CHECK, COPY};
use leptos::prelude::*;

#[component]
pub fn CopyText(
    /// The text on show.
    #[prop(into)]
    text: String,
    /// What is copied, when it differs from what is shown.
    #[prop(optional, into)]
    value: Option<String>,
    /// What screen readers hear once it's copied.
    #[prop(default = "Copied".to_string(), into)]
    copied_label: String,
    /// How long the check stays, in milliseconds.
    #[prop(default = 2000)]
    timeout_ms: u64,
    /// Called once the browser confirms the copy.
    #[prop(optional, into)]
    on_copy: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let copies = value.unwrap_or_else(|| text.clone());
    let (copied, copy) = use_clipboard(Signal::stored(copies), timeout_ms, on_copy);
    let name = format!("Copy {text}");
    view! {
        <button
            type="button"
            aria-label=name
            class=format!("group/copy-text inline-flex cursor-pointer items-baseline gap-[0.4em] rounded-sm text-start underline decoration-dotted decoration-1 underline-offset-[0.25em] outline-none transition-colors hover:decoration-solid focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background {class}")
            data-copied=move || copied.get().then_some("")
            data-slot="copy-text"
            on:click=move |_| copy()
        >
            <span>{text}</span>
            // Both icons share one cell: the check scales in over the copy icon.
            <span aria-hidden="true" class="inline-grid size-[0.85em] translate-y-[0.1em] [&_svg]:size-full [&_svg]:transition-[scale,opacity] [&_svg]:duration-200 [&_svg]:[grid-area:1/1] motion-reduce:[&_svg]:transition-none">
                <span class="contents group-data-[copied]/copy-text:[&_svg]:scale-50 group-data-[copied]/copy-text:[&_svg]:opacity-0">
                    <Icon d=COPY />
                </span>
                <span class="contents text-success [&_svg]:scale-50 [&_svg]:opacity-0 group-data-[copied]/copy-text:[&_svg]:scale-100 group-data-[copied]/copy-text:[&_svg]:opacity-100">
                    <Icon d=CHECK />
                </span>
            </span>
            <span class="sr-only" role="status">{move || copied.get().then(|| copied_label.clone())}</span>
        </button>
    }
}
