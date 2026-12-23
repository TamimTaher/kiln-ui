//! A Button that sends a ripple out from where it was pressed (from its
//! center for Enter and Space), as feedback that the press landed. A press
//! writes where it landed into two CSS variables and swaps the ripple
//! between two names of the same keyframes, which restarts it: no state
//! and no re-render. No ripple with reduced motion.

use super::button::{Button, Size, Variant};
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

const STYLE: &str = "@keyframes ripple-button{from{opacity:.35;scale:0}to{opacity:0;scale:1}}@keyframes ripple-button-again{from{opacity:.35;scale:0}to{opacity:0;scale:1}}@keyframes ripple-button-fade{from{opacity:.35}to{opacity:0}}";

#[derive(Clone)]
struct Wave {
    id: u64,
    x: String,
    y: String,
}

#[component]
pub fn RippleButton(
    /// The ripple's color, any CSS color, at a third of its strength. The
    /// label's color by default.
    #[prop(optional, into)]
    ripple_color: Option<String>,
    /// How long one ripple takes to spread and fade, in milliseconds (600).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Each press has its own ripple and can finish alongside newer ones.
    #[prop(optional)] overlapping: bool,
    #[prop(optional, into)] class: String,
    /// The label; the ripple spreads under it.
    children: Children,
) -> impl IntoView {
    let ripple = NodeRef::<leptos::html::Span>::new();
    let waves = RwSignal::new(Vec::<Wave>::new());
    let next = StoredValue::new(0_u64);
    let start = move |x: String, y: String| {
        if overlapping {
            let id = next.get_value();
            next.set_value(id.wrapping_add(1));
            waves.update(|waves| {
                if waves.len() >= 24 { waves.remove(0); }
                waves.push(Wave { id, x, y });
            });
            return;
        }
        let Some(node) = ripple.get_untracked() else { return };
        let style = web_sys::HtmlElement::style(&node);
        let _ = style.set_property("--ripple-button-x", &x);
        let _ = style.set_property("--ripple-button-y", &y);
        let next = if node.get_attribute("data-wave").as_deref() == Some("a") { "b" } else { "a" };
        let _ = node.set_attribute("data-wave", next);
    };
    let pointer_down = move |ev: ev::PointerEvent| {
        let Some(button) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let rect = button.get_bounding_client_rect();
        start(format!("{}px", ev.client_x() as f64 - rect.left()), format!("{}px", ev.client_y() as f64 - rect.top()));
    };
    let key_down = move |ev: ev::KeyboardEvent| {
        if matches!(ev.key().as_str(), "Enter" | " ") && !ev.repeat() {
            start("50%".into(), "50%".into());
        }
    };
    let vars = [ripple_color.map(|c| format!("--ripple-button-color:{c}")), duration.map(|d| format!("--ripple-button-duration:{d}ms"))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(";");
    view! {
        // The wrapper passes the button's corners down to the ripple's clip.
        <Button class=format!("[&>span]:rounded-[inherit] {class}") disabled=disabled on:keydown=key_down on:pointerdown=pointer_down size=size variant=variant press_motion=overlapping>
            <span
                aria-hidden="true"
                class=format!("group/ripple pointer-events-none absolute inset-0 overflow-hidden rounded-[inherit] {}", if overlapping { "" } else { "motion-reduce:hidden" })
                data-slot="ripple-button-ripple"
                node_ref=ripple
                style=vars
            >
                <style>{STYLE}</style>
                {if overlapping {
                    view! {
                        <For each=move || waves.get() key=|wave| wave.id children=move |wave| {
                            let id = wave.id;
                            view! {
                                <span data-slot="ripple-button-wave" style:left=wave.x style:top=wave.y
                                    class="absolute aspect-square w-5 -translate-1/2 rounded-full bg-[var(--ripple-button-color,currentColor)] opacity-0 motion-safe:w-[300%] motion-safe:animate-[ripple-button_var(--ripple-button-duration,600ms)_ease-out] motion-reduce:animate-[ripple-button-fade_160ms_ease-out]"
                                    on:animationend=move |_| waves.update(|waves| waves.retain(|wave| wave.id != id)) />
                            }
                        } />
                    }.into_any()
                } else {
                    view! { <span class="absolute left-[var(--ripple-button-x,50%)] top-[var(--ripple-button-y,50%)] aspect-square w-[300%] -translate-1/2 scale-0 rounded-full bg-[var(--ripple-button-color,currentColor)] opacity-0 group-data-[wave=a]/ripple:animate-[ripple-button_var(--ripple-button-duration,600ms)_ease-out] group-data-[wave=b]/ripple:animate-[ripple-button-again_var(--ripple-button-duration,600ms)_ease-out]"></span> }.into_any()
                }}
            </span>
            <span class="relative inline-flex items-center gap-[inherit]">{children()}</span>
        </Button>
    }
}
