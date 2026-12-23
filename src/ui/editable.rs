use super::button::{Button, Size, Variant};
use super::icon::Icon;
use leptos::html::{Input, Span, Textarea};
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const PENCIL: &str = "M4 20l1-4L16.5 4.5a2.1 2.1 0 0 1 3 3L8 19zM14.5 6.5l3 3";
const X: &str = "M6 6l12 12M18 6L6 18";
const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";

/// What opens the field.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Activation {
    /// Focusing the text, by Tab or by a click.
    #[default]
    Focus,
    /// A click on the text. Tabbing past it doesn't open it.
    Click,
    /// A double click, the way renaming a file works on a desktop.
    DblClick,
    /// Only the edit button.
    None,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum EditableSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl EditableSize {
    fn class(self) -> &'static str {
        match self {
            EditableSize::Sm => "min-h-7 px-2 text-xs",
            EditableSize::Md => "min-h-8 px-2.5 text-sm",
            EditableSize::Lg => "min-h-9 px-3 text-base",
        }
    }
}

/// A value shown as text that turns into a field when activated, then saves
/// or puts the old text back.
///
/// Enter, Space or F2 on the text opens it from the keyboard in every mode
/// but `Activation::None`. In the field, Enter saves (Ctrl + Enter in a
/// multi-line one), Escape cancels, and moving focus away saves, unless the
/// page holds `editing`, in which case the page decides when it closes.
#[component]
pub fn Editable(
    /// The value, when you hold it. Pair it with `on_change`.
    #[prop(optional, into)]
    value: Option<Signal<String>>,
    #[prop(optional, into)] default_value: String,
    /// Runs with the new value when a change is saved.
    #[prop(optional, into)]
    on_change: Option<Callback<String>>,
    /// Whether the field is open, when you hold it.
    #[prop(optional, into)]
    editing: Option<Signal<bool>>,
    /// Runs when the field opens or closes.
    #[prop(optional, into)]
    on_editing_change: Option<Callback<bool>>,
    #[prop(optional)] activation: Activation,
    /// A textarea that stacks above its buttons, for longer text.
    #[prop(optional)]
    multiline: bool,
    /// Show the edit, cancel and save buttons.
    #[prop(default = true)]
    controls: bool,
    /// Shown while the value is empty.
    #[prop(into, default = "Click to edit".to_string())]
    placeholder: String,
    /// The id of a visible label that names it.
    #[prop(optional, into)]
    label_id: Option<String>,
    #[prop(optional)] size: EditableSize,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let text_id = format!("editable-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    // When the page holds `editing`, several fields may open together, so
    // none grabs focus and leaving one doesn't close it.
    let held = editing.is_some();
    let saved = RwSignal::new(value.map_or(default_value, |value| value.get_untracked()));
    if let Some(value) = value {
        Effect::new(move |_| saved.set(value.get()));
    }
    let open = RwSignal::new(editing.is_some_and(|editing| editing.get_untracked()));
    let draft = RwSignal::new(String::new());
    let text = NodeRef::<Span>::new();
    let input = NodeRef::<Input>::new();
    let area = NodeRef::<Textarea>::new();
    // Set while focus is handed back to the text, so Focus mode doesn't reopen.
    let returning = StoredValue::new(false);

    let save = move || {
        let next = draft.get_untracked();
        if saved.get_untracked() != next {
            saved.set(next.clone());
            if let Some(on_change) = on_change {
                on_change.run(next);
            }
        }
    };
    let set_open = move |next: bool| {
        if open.get_untracked() == next {
            return;
        }
        if next {
            draft.set(saved.get_untracked());
        }
        open.set(next);
        if let Some(on_editing_change) = on_editing_change {
            on_editing_change.run(next);
        }
    };
    if let Some(editing) = editing {
        // Closed from outside, such as a card's Save button: keep the draft.
        Effect::new(move |_| {
            let want = editing.get();
            if !want && open.get_untracked() {
                save();
            }
            set_open(want);
        });
    }
    let close = move |keep: bool, refocus: bool| {
        if keep {
            save();
        }
        set_open(false);
        if refocus {
            returning.set_value(true);
            request_animation_frame(move || {
                if let Some(text) = text.get() {
                    let _ = text.focus();
                }
                returning.set_value(false);
            });
        }
    };
    // Focus the field and select its text when it opens.
    Effect::new(move |_| {
        if open.get() && !held {
            request_animation_frame(move || {
                if let Some(field) = input.get() {
                    let _ = field.focus();
                    field.select();
                } else if let Some(field) = area.get() {
                    let _ = field.focus();
                    field.select();
                }
            });
        }
    });

    let on_text_key = move |ev: leptos::ev::KeyboardEvent| {
        if activation != Activation::None && matches!(ev.key().as_str(), "Enter" | " " | "F2") {
            ev.prevent_default();
            set_open(true);
        }
    };
    let on_field_key = move |ev: leptos::ev::KeyboardEvent| {
        let enter = ev.key() == "Enter" && (!multiline || ev.ctrl_key() || ev.meta_key());
        if enter {
            ev.prevent_default();
            close(true, true);
        } else if ev.key() == "Escape" {
            ev.prevent_default();
            ev.stop_propagation();
            close(false, true);
        }
    };
    let on_field_blur = move |_| {
        if open.get_untracked() && !held {
            close(true, false);
        }
    };
    // Buttons keep focus in the field, so blur doesn't save before Cancel.
    let keep_focus = |ev: leptos::ev::MouseEvent| ev.prevent_default();
    let box_class = size.class();
    let field_class = format!(
        "w-full min-w-0 flex-1 rounded-control border border-ring bg-transparent py-1 outline-none ring-3 ring-ring/50 dark:bg-input/30 {box_class}"
    );
    let text_label = label_id.clone();
    let field_class_area = format!("{field_class} field-sizing-content min-h-20 resize-none py-2");

    view! {
        <div
            data-slot="editable"
            class=format!(
                "flex w-full min-w-0 gap-1 {} {class}",
                if multiline { "flex-col items-stretch" } else { "items-center" },
            )
        >
            <Show
                when=move || open.get()
                fallback=move || {
                    let placeholder = placeholder.clone();
                    let text_id = text_id.clone();
                    let text_label = text_label.clone();
                    view! {
                        <span
                            node_ref=text
                            id=text_id.clone()
                            role="button"
                            tabindex=if activation == Activation::None { "-1" } else { "0" }
                            aria-labelledby=text_label.map(|id| format!("{id} {text_id}"))
                            class=format!(
                                "flex min-w-0 flex-1 cursor-text items-center whitespace-pre-wrap break-words rounded-control border border-transparent py-1 outline-none hover:bg-muted/50 focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 {box_class}",
                            )
                            class:text-muted-foreground=move || saved.with(String::is_empty)
                            on:click=move |_| {
                                if activation == Activation::Click {
                                    set_open(true);
                                }
                            }
                            on:dblclick=move |_| {
                                if activation == Activation::DblClick {
                                    set_open(true);
                                }
                            }
                            on:focus=move |_| {
                                if activation == Activation::Focus && !returning.get_value() {
                                    set_open(true);
                                }
                            }
                            on:keydown=on_text_key
                        >
                            {move || {
                                let value = saved.get();
                                if value.is_empty() { placeholder.clone() } else { value }
                            }}
                        </span>
                    }
                }
            >
                {if multiline {
                    view! {
                        <textarea
                            node_ref=area
                            aria-labelledby=label_id.clone()
                            prop:value=move || draft.get()
                            class=field_class_area.clone()
                            on:input=move |ev| draft.set(event_target_value(&ev))
                            on:keydown=on_field_key
                            on:blur=on_field_blur
                        ></textarea>
                    }
                        .into_any()
                } else {
                    view! {
                        <input
                            node_ref=input
                            aria-labelledby=label_id.clone()
                            aria-label=label_id.is_none().then_some("editable input")
                            prop:value=move || draft.get()
                            class=field_class.clone()
                            on:input=move |ev| draft.set(event_target_value(&ev))
                            on:keydown=on_field_key
                            on:blur=on_field_blur
                        />
                    }
                        .into_any()
                }}
            </Show>
            {controls
                .then(|| {
                    view! {
                        <div class=if multiline {
                            "flex justify-end gap-1"
                        } else {
                            "flex shrink-0 gap-1"
                        }>
                            <Show
                                when=move || open.get()
                                fallback=move || {
                                    view! {
                                        <Button
                                            variant=Variant::Ghost
                                            size=Size::IconSm
                                            attr:aria-label="Edit"
                                            on:click=move |_| set_open(true)
                                        >
                                            <Icon d=PENCIL />
                                        </Button>
                                    }
                                }
                            >
                                <Button
                                    variant=Variant::Ghost
                                    size=Size::IconSm
                                    attr:aria-label="Cancel"
                                    on:mousedown=keep_focus
                                    on:click=move |_| close(false, true)
                                >
                                    <Icon d=X />
                                </Button>
                                <Button
                                    variant=Variant::Ghost
                                    size=Size::IconSm
                                    attr:aria-label="Save"
                                    on:mousedown=keep_focus
                                    on:click=move |_| close(true, true)
                                >
                                    <Icon d=CHECK />
                                </Button>
                            </Show>
                        </div>
                    }
                })}
        </div>
    }
}
