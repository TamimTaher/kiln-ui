//! A Button that copies text to the clipboard and swaps its copy icon for a
//! check, or for a cross when the clipboard refuses, so nobody leaves
//! thinking they copied something they didn't. The state is one
//! `data-state` on the icon slot; CSS transitions cross-fade and scale the
//! icons (only a fade with reduced motion), and a polite status inside the
//! button says what happened.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen_futures::JsFuture;

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Idle,
    Copied,
    Failed,
}

/// Each icon fades and grows in when the slot's state is its own.
const ICON: &str = "col-start-1 row-start-1 scale-50 opacity-0 transition-[opacity,scale] duration-150 ease-out motion-reduce:scale-100 motion-reduce:transition-opacity";

/// Icon-only without children, so give it an `attr:aria-label` that says
/// what it copies; with a label beside the icon it's a regular button.
#[component]
pub fn CopyButton(
    /// The text to copy. Empty, a press does nothing.
    #[prop(into)]
    content: Signal<String>,
    /// Whether the check shows, when you hold that. The button sets it true
    /// when the copy lands and false when the check goes.
    #[prop(optional)]
    copied: Option<RwSignal<bool>>,
    /// Called when the check shows (true) and when it goes (false).
    #[prop(optional, into)]
    on_copied_change: Option<Callback<bool>>,
    /// Called when the clipboard refuses: no permission, or a plain http page.
    #[prop(optional, into)]
    on_copy_error: Option<Callback<()>>,
    /// What screen readers hear once the text is on the clipboard.
    #[prop(default = "Copied".to_string(), into)]
    copied_label: String,
    /// What they hear when the clipboard refuses it.
    #[prop(default = "Couldn't copy".to_string(), into)]
    failed_label: String,
    /// How long the check, or the cross, stays, in milliseconds.
    #[prop(default = 3000)]
    reset_delay: u64,
    #[prop(optional)] variant: Variant,
    /// Adds a blur to the icon swap and a spring-like press.
    #[prop(optional)] animated: bool,
    /// Md with a label, Icon without, unless you set it.
    #[prop(optional)]
    size: Option<Size>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let status = RwSignal::new(Status::Idle);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let tell = move |on: bool| {
        if let Some(copied) = copied {
            let _ = copied.try_set(on);
        }
        if let Some(cb) = on_copied_change {
            cb.run(on);
        }
    };
    // Show what happened, then come back to the copy icon.
    let settle = move |next: Status| {
        if let Some(t) = timer.try_get_value().flatten() {
            t.clear();
        }
        let was = status.try_get_untracked() == Some(Status::Copied);
        if (next == Status::Copied) != was {
            tell(next == Status::Copied);
        }
        let _ = status.try_set(next);
        let reset = set_timeout_with_handle(
            move || {
                let _ = status.try_set(Status::Idle);
                if next == Status::Copied {
                    tell(false);
                }
            },
            std::time::Duration::from_millis(reset_delay),
        );
        let _ = timer.try_set_value(reset.ok());
    };
    let press = move |_| {
        let text = content.get_untracked();
        if text.is_empty() {
            return;
        }
        let clipboard = window().navigator().clipboard();
        if clipboard.is_undefined() {
            settle(Status::Failed);
            if let Some(cb) = on_copy_error {
                cb.run(());
            }
            return;
        }
        let write = clipboard.write_text(&text);
        spawn_local(async move {
            if JsFuture::from(write).await.is_ok() {
                settle(Status::Copied);
            } else {
                settle(Status::Failed);
                if let Some(cb) = on_copy_error {
                    cb.run(());
                }
            }
        });
    };
    // A failed copy shows its cross even when you hold the check yourself.
    let shown = move || match (status.get(), copied) {
        (Status::Failed, _) => "failed",
        (_, Some(copied)) => if copied.get() { "copied" } else { "idle" },
        (Status::Copied, None) => "copied",
        (Status::Idle, None) => "idle",
    };
    let size = size.unwrap_or(if children.is_some() { Size::Md } else { Size::Icon });
    let icon = move |d: &'static str, on: &'static str, blur_off: &'static str| {
        let motion = if animated {
            format!("motion-safe:blur-[2px] {blur_off} motion-safe:transition-[opacity,scale,filter]! motion-safe:ease-[cubic-bezier(.23,1,.32,1)]")
        } else {
            String::new()
        };
        view! {
            <svg class=format!("{ICON} {on} {motion}") viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d=d />
            </svg>
        }
    };
    view! {
        <Button class=class on:click=press size=size variant=variant press_motion=animated>
            <span aria-hidden="true" class="group/copy grid place-items-center" data-slot="copy-button-icon" data-state=shown>
                {icon(crate::icons::COPY, "group-data-[state=idle]/copy:scale-100 group-data-[state=idle]/copy:opacity-100", "motion-safe:group-data-[state=idle]/copy:blur-none")}
                {icon(crate::icons::CHECK, "group-data-[state=copied]/copy:scale-100 group-data-[state=copied]/copy:opacity-100", "motion-safe:group-data-[state=copied]/copy:blur-none")}
                {icon(crate::icons::X, "group-data-[state=failed]/copy:scale-100 group-data-[state=failed]/copy:opacity-100", "motion-safe:group-data-[state=failed]/copy:blur-none")}
            </span>
            {children.map(|c| c())}
            <span class="sr-only" data-slot="copy-button-status" role="status">
                {move || match shown() {
                    "copied" => copied_label.clone(),
                    "failed" => failed_label.clone(),
                    _ => String::new(),
                }}
            </span>
        </Button>
    }
}
