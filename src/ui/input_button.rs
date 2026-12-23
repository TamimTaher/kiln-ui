//! A Button that turns into a one-line field when pressed: "Subscribe"
//! becomes an email field with a send button, "Add tag" a text field.
//! Enter or the send button submits and brings the button back; Escape,
//! or leaving the field empty, cancels. Focus moves into the field when
//! it opens and back to the button when it closes. The field slides in
//! with one keyframe animation, not with reduced motion.

use super::button::{Button, Size, Variant};
use super::icon::Icon;
use crate::icons::ARROW_RIGHT;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::time::Duration;

const STYLE: &str = "@keyframes input-button{from{opacity:0;clip-path:inset(0 60% 0 0 round 0.5rem)}to{opacity:1;clip-path:inset(0 0 0 0 round 0.5rem)}}";

#[component]
pub fn InputButton(
    /// Called with the trimmed text when it's submitted. Empty text isn't.
    #[prop(into)]
    on_submit: Callback<String>,
    /// The field's name for screen readers: Email address, New tag.
    #[prop(into)]
    label: String,
    #[prop(optional, into)] placeholder: String,
    /// The field's type: text, email, url. The browser checks the value against it.
    #[prop(default = "text".to_string(), into)]
    input_type: String,
    /// The send button's name.
    #[prop(default = "Submit".to_string(), into)]
    submit_label: String,
    /// Whether the field shows, when you hold that.
    #[prop(optional)]
    open: Option<RwSignal<bool>>,
    #[prop(optional)] variant: Variant,
    #[prop(optional, into)] class: String,
    /// The button's label.
    children: ChildrenFn,
) -> impl IntoView {
    let open = open.unwrap_or_else(|| RwSignal::new(false));
    let root = NodeRef::<leptos::html::Div>::new();
    let form = NodeRef::<leptos::html::Form>::new();
    let input = NodeRef::<leptos::html::Input>::new();
    // The field takes focus as soon as it's on the page.
    Effect::new(move |_| {
        if let Some(input) = input.get() {
            let _ = input.focus();
        }
    });
    // Back to the button, with focus, once it's on the page again.
    let close = move || {
        open.set(false);
        set_timeout(
            move || {
                let button = root.get_untracked().and_then(|r| r.query_selector("button").ok().flatten());
                if let Some(button) = button.and_then(|b| b.dyn_into::<web_sys::HtmlElement>().ok()) {
                    let _ = button.focus();
                }
            },
            Duration::ZERO,
        );
    };
    let submit = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        let text = input.get_untracked().map(|i| i.value().trim().to_string()).unwrap_or_default();
        if !text.is_empty() {
            on_submit.run(text);
            close();
        }
    };
    let key = move |ev: ev::KeyboardEvent| {
        if ev.key() == "Escape" {
            close();
        }
    };
    // Focus left the field for somewhere else with nothing typed: cancel.
    let left = move |ev: ev::FocusEvent| {
        let inside = match (form.get_untracked(), ev.related_target().and_then(|t| t.dyn_into::<web_sys::Node>().ok())) {
            (Some(form), Some(next)) => form.contains(Some(&next)),
            _ => false,
        };
        if !inside && input.get_untracked().is_some_and(|i| i.value().trim().is_empty()) {
            open.set(false);
        }
    };
    let class = StoredValue::new(class);
    let children = StoredValue::new(children);
    let texts = StoredValue::new((label, placeholder, input_type, submit_label));
    view! {
        <div class="inline-flex" data-slot="input-button" data-state=move || if open.get() { "open" } else { "closed" } node_ref=root>
            <Show
                when=move || open.get()
                fallback=move || view! {
                    <Button class=class.get_value() on:click=move |_| open.set(true) variant=variant>
                        {children.with_value(|children| children())}
                    </Button>
                }
            >
                {move || {
                    let (label, placeholder, input_type, submit_label) = texts.get_value();
                    view! {
                        <form
                            class="inline-flex h-8 items-center gap-1 rounded-control border border-input bg-background pe-0.5 ps-2.5 focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50 motion-safe:animate-[input-button_200ms_ease-out] dark:bg-input/30"
                            node_ref=form
                            on:focusout=left
                            on:keydown=key
                            on:submit=submit
                        >
                            <style>{STYLE}</style>
                            <input
                                aria-label=label
                                class="h-full w-44 bg-transparent text-sm outline-none placeholder:text-muted-foreground"
                                node_ref=input
                                placeholder=placeholder
                                type=input_type
                            />
                            // Our Button is never a submit button, so it asks the form itself.
                            <Button
                                attr:aria-label=submit_label
                                on:click=move |_| {
                                    if let Some(form) = form.get_untracked() {
                                        let _ = form.request_submit();
                                    }
                                }
                                size=Size::IconSm
                            >
                                <Icon d=ARROW_RIGHT />
                            </Button>
                        </form>
                    }
                }}
            </Show>
        </div>
    }
}
