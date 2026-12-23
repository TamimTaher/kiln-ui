//! Keeps an element mounted until its exit animation ends, then removes it,
//! so a popover, panel or toast animates out instead of vanishing. The
//! element inside takes `data-state="open"` or `"closed"`; key your enter
//! and exit animations on that.

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

#[component]
pub fn Presence(
    /// Whether it's shown.
    #[prop(into)]
    present: Signal<bool>,
    /// Not mounted until first shown.
    #[prop(default = true)]
    lazy_mount: bool,
    /// Unmounted once the exit ends; otherwise hidden with `hidden`.
    #[prop(default = true)]
    unmount_on_exit: bool,
    /// Called when the exit animation ends.
    #[prop(optional, into)]
    on_exit_complete: Option<Callback<()>>,
    children: ChildrenFn,
) -> impl IntoView {
    let start = present.get_untracked();
    let mounted = RwSignal::new(start || !lazy_mount);
    let slot = NodeRef::<leptos::html::Span>::new();
    let element = move || slot.get_untracked().and_then(|s| s.first_element_child()).and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
    // Once the exit animation ends, or at once when there is none.
    let finish = move || {
        if present.get_untracked() {
            return;
        }
        if unmount_on_exit {
            mounted.set(false);
        } else if let Some(el) = element() {
            el.set_hidden(true);
        }
        if let Some(cb) = on_exit_complete {
            cb.run(());
        }
    };
    Effect::new(move |previous: Option<bool>| {
        let shown = present.get();
        if shown {
            mounted.set(true);
        }
        // After the children mount (or stay), mark their state.
        set_timeout(move || {
            let Some(el) = element() else { return };
            let _ = el.set_attribute("data-state", if shown { "open" } else { "closed" });
            if shown {
                el.set_hidden(false);
                return;
            }
            // Mounted but not shown at first: nothing to animate out of.
            if previous.is_none() {
                el.set_hidden(true);
                return;
            }
            let animated = window()
                .get_computed_style(&el)
                .ok()
                .flatten()
                .and_then(|s| s.get_property_value("animation-name").ok())
                .is_some_and(|name| name != "none" && !name.is_empty());
            if !animated {
                finish();
                return;
            }
            let handle = window_event_listener(ev::animationend, {
                let el = el.clone();
                move |e| {
                    if e.target().is_some_and(|t| t == el.clone().into()) {
                        finish();
                    }
                }
            });
            // The listener goes once the exit is over, whichever way.
            let handle = StoredValue::new_local(Some(handle));
            set_timeout(
                move || {
                    if let Some(Some(h)) = handle.try_update_value(|h| h.take()) {
                        h.remove();
                    }
                },
                std::time::Duration::from_secs(5),
            );
        }, std::time::Duration::ZERO);
        shown
    });
    view! {
        <span class="contents" data-slot="presence" node_ref=slot>
            <Show when=move || mounted.get()>{children()}</Show>
        </span>
    }
}
