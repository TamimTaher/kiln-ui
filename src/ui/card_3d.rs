//! A card that tilts toward the pointer while each layer inside it rises to
//! a depth you set, and lies flat under reduced motion.

use super::class::merge;
use leptos::either::Either;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// The stage: it holds the perspective and follows the pointer. The
/// pointer's place, from -1 to 1 across and down, goes into `--card-3d-x`
/// and `--card-3d-y`, which Card3DBody turns into a tilt; leaving removes
/// them, and the card eases back flat.
#[component]
pub fn Card3D(
    /// How far the card turns toward the pointer at its edges, in degrees.
    #[prop(default = 10.0)]
    tilt: f64,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let target = |ev: &ev::PointerEvent| ev.current_target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok());
    view! {
        <div
            class=merge("group/card-3d flex items-center justify-center perspective-[1000px]", &class)
            data-slot="card-3d"
            style=format!("--card-3d-tilt:{tilt}deg")
            on:pointermove=move |ev| {
                let Some(el) = target(&ev) else { return };
                let b = el.get_bounding_client_rect();
                if b.width() == 0.0 || b.height() == 0.0 {
                    return;
                }
                let x = (ev.client_x() as f64 - b.left()) / b.width() * 2.0 - 1.0;
                let y = (ev.client_y() as f64 - b.top()) / b.height() * 2.0 - 1.0;
                let _ = el.style().set_property("--card-3d-x", &format!("{x:.3}"));
                let _ = el.style().set_property("--card-3d-y", &format!("{y:.3}"));
            }
            on:pointerleave=move |ev| {
                if let Some(el) = target(&ev) {
                    let _ = el.style().remove_property("--card-3d-x");
                    let _ = el.style().remove_property("--card-3d-y");
                }
            }
        >
            {children()}
        </div>
    }
}

/// The card that tilts, keeping its children in 3D so each Card3DItem can
/// rise off it.
#[component]
pub fn Card3DBody(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            class=merge(
                "relative transition-transform duration-200 ease-out transform-3d *:transform-3d motion-safe:[transform:rotateY(calc(var(--card-3d-x,0)*var(--card-3d-tilt)))_rotateX(calc(var(--card-3d-y,0)*var(--card-3d-tilt)*-1))]",
                &class,
            )
            data-slot="card-3d-body"
        >
            {children()}
        </div>
    }
}

/// A layer of the card. While the card is hovered, or something in it has
/// keyboard focus, it moves to its own depth and angle, so layers at
/// different depths part like a pop-up book. With `href` it's a link.
#[component]
pub fn Card3DItem(
    /// How far it rises toward the viewer while hovered, in pixels: 40 to 100 reads well.
    #[prop(optional)]
    translate_z: f64,
    /// How far it moves across while hovered, in pixels.
    #[prop(optional)]
    translate_x: f64,
    /// How far it moves down while hovered, in pixels.
    #[prop(optional)]
    translate_y: f64,
    /// Its turns while hovered, in degrees.
    #[prop(optional)]
    rotate_x: f64,
    #[prop(optional)] rotate_y: f64,
    #[prop(optional)] rotate_z: f64,
    /// Renders the layer as a link to this address.
    #[prop(optional, into)]
    href: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let class = merge(
        "w-fit transition-transform duration-200 ease-out motion-safe:group-hover/card-3d:[transform:var(--card-3d-item)] motion-safe:group-has-focus-visible/card-3d:[transform:var(--card-3d-item)]",
        &class,
    );
    let style = format!(
        "--card-3d-item:translate3d({translate_x}px, {translate_y}px, {translate_z}px) rotateX({rotate_x}deg) rotateY({rotate_y}deg) rotateZ({rotate_z}deg)"
    );
    match href {
        Some(href) => Either::Left(view! { <a class=class data-slot="card-3d-item" href=href style=style>{children()}</a> }),
        None => Either::Right(view! { <div class=class data-slot="card-3d-item" style=style>{children()}</div> }),
    }
}
