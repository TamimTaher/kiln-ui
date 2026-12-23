use super::button::{Button, Size, Variant};
use super::icon::Icon;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use wasm_bindgen_futures::JsFuture;

const COPY: &str = "M9 3.5h6v3H9zM9 5H7a1 1 0 0 0-1 1v13a1 1 0 0 0 1 1h10a1 1 0 0 0 1-1V6a1 1 0 0 0-1-1h-2";
const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// The state behind every clipboard control: `(copied, copy)`.
///
/// Call `copy()` to write `value` to the clipboard. `copied` turns true only
/// once the browser confirms the write, and back to false after `timeout_ms`.
/// Browsers allow clipboard writes on HTTPS and localhost only.
pub fn use_clipboard(
    value: Signal<String>,
    timeout_ms: u64,
    on_copy: Option<Callback<()>>,
) -> (ReadSignal<bool>, impl Fn() + Copy + 'static) {
    let (copied, set_copied) = signal(false);
    let timer = StoredValue::new(None::<TimeoutHandle>);

    let copy = move || {
        let clipboard = window().navigator().clipboard();
        if clipboard.is_undefined() {
            return; // plain http page: the browser exposes no clipboard
        }
        let write = clipboard.write_text(&value.get_untracked());
        spawn_local(async move {
            if JsFuture::from(write).await.is_err() {
                return;
            }
            if let Some(on_copy) = on_copy {
                on_copy.run(());
            }
            // `try_` because the control may be gone by the time this runs.
            let _ = set_copied.try_set(true);
            let reset = set_timeout_with_handle(
                move || {
                    let _ = set_copied.try_set(false);
                },
                Duration::from_millis(timeout_ms),
            );
            // A second copy restarts the countdown instead of ending early.
            let _ = timer.try_update_value(|timer| {
                if let Some(previous) = std::mem::replace(timer, reset.ok()) {
                    previous.clear();
                }
            });
        });
    };

    (copied, copy)
}

/// An icon button that copies `value` and swaps its icon while `copied`.
/// It names itself for screen readers, in both states.
#[component]
pub fn CopyButton(
    #[prop(into)] value: Signal<String>,
    /// How long the copied icon stays, in milliseconds.
    #[prop(default = 3000)]
    timeout_ms: u64,
    #[prop(optional)] variant: Variant,
    #[prop(default = Size::Icon)] size: Size,
    /// Icon at rest, as an SVG path on a 24x24 grid. A clipboard by default.
    #[prop(default = COPY)]
    icon: &'static str,
    /// Icon after a copy. A check by default.
    #[prop(default = CHECK)]
    copied_icon: &'static str,
    /// Runs after each successful copy.
    #[prop(optional, into)]
    on_copy: Option<Callback<()>>,
) -> impl IntoView {
    let (copied, copy) = use_clipboard(value, timeout_ms, on_copy);
    view! {
        <Button
            variant=variant
            size=size
            attr:aria-label=move || {
                if copied.get() { "Copied to clipboard" } else { "Copy to clipboard" }
            }
            on:click=move |_| copy()
        >
            {move || view! { <Icon d=if copied.get() { copied_icon } else { icon } /> }}
        </Button>
    }
}

/// The value as plain text in a field-shaped box, for use beside a
/// `CopyButton`. It takes no focus, unlike the input in `Clipboard`.
#[component]
pub fn ClipboardValue(#[prop(into)] value: Signal<String>) -> impl IntoView {
    view! {
        <span class="inline-flex h-8 items-center whitespace-nowrap rounded-control border border-border px-2.5 text-sm dark:border-input dark:bg-input/30">
            {move || value.get()}
        </span>
    }
}

fn select_all(ev: leptos::ev::FocusEvent) {
    event_target::<web_sys::HtmlInputElement>(&ev).select();
}

/// A read-only field showing `value`, with a copy button inside its border.
#[component]
pub fn Clipboard(
    #[prop(into)] value: Signal<String>,
    /// Visible label, tied to the field. Without one the field is named
    /// "Text to copy" for screen readers.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(default = 3000)] timeout_ms: u64,
    #[prop(optional, into)] on_copy: Option<Callback<()>>,
) -> impl IntoView {
    let id = format!("clipboard-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let fallback_name = label.is_none().then_some("Text to copy");
    let label_for = id.clone();
    let on_copy = move |_| {
        if let Some(on_copy) = on_copy {
            on_copy.run(());
        }
    };
    view! {
        <div class="grid w-full gap-1.5">
            {label
                .map(|text| {
                    view! {
                        <label for=label_for class="text-sm font-medium">
                            {text}
                        </label>
                    }
                })}
            <div class="flex h-8 w-full items-center rounded-control border border-border pe-px focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50 dark:border-input dark:bg-input/30">
                <input
                    id=id
                    readonly=true
                    prop:value=move || value.get()
                    aria-label=fallback_name
                    class="h-full min-w-0 flex-1 bg-transparent px-2.5 text-sm outline-none"
                    on:focus=select_all
                />
                <CopyButton
                    value=value
                    timeout_ms=timeout_ms
                    on_copy=on_copy
                    variant=Variant::Ghost
                    size=Size::IconSm
                />
            </div>
        </div>
    }
}
