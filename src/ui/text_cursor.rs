//! A trail of text the pointer leaves behind as it crosses an area. Every
//! so many pixels of travel a copy of the text is placed where the pointer
//! is; a keyframe animation pops it in, floats it up and fades it, and
//! when that ends the copy removes itself. Only a few exist at once. With
//! reduced motion no trail is left.

use super::text_fx::{random_below, reduced_motion};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

const STYLE: &str = "@keyframes text-cursor{0%{opacity:0;scale:.3}18%{opacity:1;scale:1}100%{opacity:0;translate:-50% calc(-50% - 1.4em)}}\
[data-slot=text-cursor-item]{position:absolute;pointer-events:none;user-select:none;white-space:nowrap;translate:-50% -50%;rotate:var(--r);animation:text-cursor 900ms ease-out both}";

/// A copy on the trail: its id, where it is in the area, and its tilt.
#[derive(Clone, Copy, PartialEq)]
struct Item {
    id: u32,
    x: f64,
    y: f64,
    tilt: f64,
}

#[component]
pub fn TextCursor(
    /// What the pointer leaves behind: a word, a symbol, an emoji.
    #[prop(into)]
    text: String,
    /// How far the pointer travels between copies, in pixels.
    #[prop(default = 60.0)]
    spacing: f64,
    /// How many copies can be on screen at once.
    #[prop(default = 12)]
    max: usize,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let items = RwSignal::new(Vec::<Item>::new());
    // Where the last copy was left, and the next copy's id.
    let last = StoredValue::new((f64::MIN, f64::MIN, 0_u32));
    let still = reduced_motion();
    let trail = move |ev: web_sys::PointerEvent| {
        let Some(area) = ev.current_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()) else { return };
        if still {
            return;
        }
        let rect = area.get_bounding_client_rect();
        let (x, y) = (f64::from(ev.client_x()) - rect.left(), f64::from(ev.client_y()) - rect.top());
        let (px, py, id) = last.get_value();
        if (x - px).hypot(y - py) < spacing {
            return;
        }
        last.set_value((x, y, id + 1));
        items.update(|items| {
            items.push(Item { id, x, y, tilt: random_below(31) as f64 - 15.0 });
            if items.len() > max {
                items.remove(0);
            }
        });
    };
    view! {
        <div class=format!("relative overflow-hidden {class}") data-slot="text-cursor" on:pointermove=trail>
            <style>{STYLE}</style>
            {children()}
            <span aria-hidden="true">
                <For
                    each=move || items.get()
                    key=|item| item.id
                    children=move |item| {
                        let copy = text.clone();
                        view! {
                            <span
                                data-slot="text-cursor-item"
                                style=format!("left:{:.0}px;top:{:.0}px;--r:{:.0}deg", item.x, item.y, item.tilt)
                                on:animationend=move |_| items.update(|items| items.retain(|other| other.id != item.id))
                            >
                                {copy}
                            </span>
                        }
                    }
                />
            </span>
        </div>
    }
}
