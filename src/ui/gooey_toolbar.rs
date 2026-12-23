//! A disclosure for three closely related actions. Only the shapes are
//! filtered, so the icons, focus rings and hit targets stay sharp.

use super::icon::Icon;
use crate::icons::{PLUS, X};
use leptos::{html, prelude::*};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy)]
pub struct GooeyAction {
    pub label: &'static str,
    pub icon: &'static str,
}

const POSITIONS: [&str; 3] = ["start", "above", "end"];

#[component]
pub fn GooeyToolbar(
    actions: [GooeyAction; 3],
    open: RwSignal<bool>,
    #[prop(into)] on_select: Callback<usize>,
    #[prop(default = "More actions")] label: &'static str,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let actions_id = format!("gooey-actions-{id}");
    let filter_id = format!("gooey-filter-{id}");
    let filter = format!("url(#{filter_id})");
    let trigger = NodeRef::<html::Button>::new();
    let close = move || {
        if let Some(trigger) = trigger.get_untracked() {
            let _ = trigger.focus();
        }
        open.set(false);
    };

    view! {
        <div data-slot="gooey-toolbar" data-open=move || open.get().to_string()
            class=format!("relative aspect-[244/146] w-full max-w-[244px] {class}")
            on:keydown=move |event| {
                if event.key() == "Escape" && open.get_untracked() {
                    event.prevent_default();
                    event.stop_propagation();
                    close();
                }
            }>
            <svg width="0" height="0" aria-hidden="true" class="absolute">
                <defs>
                    <filter id=filter_id x="-20%" y="-20%" width="140%" height="140%" color-interpolation-filters="sRGB">
                        <feGaussianBlur in="SourceGraphic" stdDeviation=move || "6" />
                        <feColorMatrix type="matrix" values=move || "1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  0 0 0 20 -8" />
                    </filter>
                </defs>
            </svg>
            <div data-slot="gooey-shapes" aria-hidden="true" class="pointer-events-none absolute inset-0" style:filter=filter>
                <span data-gooey-disc="center"></span>
                {POSITIONS.into_iter().map(|position| view! { <span data-gooey-disc=position></span> }).collect_view()}
            </div>
            <button type="button" node_ref=trigger data-gooey-disc="center" aria-label=label
                aria-expanded=move || open.get().to_string() aria-controls=actions_id.clone()
                on:click=move |_| open.update(|value| *value = !*value)>
                {move || view! { <Icon d=if open.get() { X } else { PLUS } /> }}
            </button>
            <div id=actions_id role="group" aria-label=label inert=move || !open.get()>
                {actions.into_iter().zip(POSITIONS).enumerate().map(|(index, (action, position))| view! {
                    <button type="button" data-gooey-disc=position aria-label=action.label title=action.label
                        on:click=move |_| { close(); on_select.run(index); }>
                        <Icon d=action.icon />
                    </button>
                }).collect_view()}
            </div>
        </div>
    }
}
