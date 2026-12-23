//! Giant outlined lettering that lights up under the pointer. The word is
//! SVG text stretched to its box, three times over: a faint outline, a
//! copy that draws that outline in once by animating its dash, and a copy
//! stroked with a color gradient that shows only through a round mask.
//! Moving the pointer moves the mask's center. With reduced motion the
//! outline is there from the start.

use leptos::html::Span;
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const STYLE: &str = "@keyframes text-hover-effect{to{stroke-dashoffset:0}}\
[data-slot=text-hover-effect] svg{display:block;width:100%;height:auto;overflow:visible;user-select:none}\
[data-slot=text-hover-effect] text{fill:none;stroke-width:.7;font-weight:800;font-size:78px;font-family:inherit}\
[data-slot=text-hover-effect] [data-layer=base]{stroke:color-mix(in oklab,currentColor 14%,transparent)}\
[data-slot=text-hover-effect] [data-layer=draw]{stroke:color-mix(in oklab,currentColor 30%,transparent);stroke-dasharray:900;stroke-dashoffset:900;animation:text-hover-effect 3.5s ease-in-out forwards}\
[data-slot=text-hover-effect] [data-layer=glow]{stroke-width:1;opacity:0;transition:opacity 350ms}\
[data-slot=text-hover-effect]:hover [data-layer=glow]{opacity:1}\
@media (prefers-reduced-motion:reduce){[data-slot=text-hover-effect] [data-layer=draw]{animation:none;stroke-dashoffset:0}}";

/// `text` with the characters HTML would read as markup written as entities.
fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[component]
pub fn TextHoverEffect(
    /// The text.
    #[prop(into)]
    text: String,
    /// The gradient the glow is stroked with, any CSS colors. Amber to violet by default.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How much of the word the pointer lights, as a percentage of its width.
    #[prop(default = 22.0)]
    radius: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let colors = if colors.is_empty() { vec!["#f59e0b", "#ef4444", "#3b82f6", "#8b5cf6"] } else { colors };
    let last = (colors.len() - 1).max(1) as f64;
    let stops: String = colors.iter().enumerate().map(|(index, color)| format!(r#"<stop offset="{:.0}%" stop-color="{}"/>"#, index as f64 / last * 100.0, escaped(color))).collect();
    // About half an em per letter at this size: the text is then stretched to fit exactly.
    let width = text.chars().count().max(1) * 52 + 24;
    let word = escaped(&text);
    let layer = |name: &str, extra: &str| format!(r#"<text data-layer="{name}" x="12" y="50" dominant-baseline="central" textLength="{}" lengthAdjust="spacingAndGlyphs" {extra}>{word}</text>"#, width - 24);
    let svg = format!(
        r##"<svg viewBox="0 0 {width} 100" focusable="false"><defs><linearGradient id="the-fill-{id}">{stops}</linearGradient><radialGradient id="the-light-{id}" gradientUnits="userSpaceOnUse" cx="50%" cy="50%" r="{radius}%"><stop offset="0%" stop-color="#fff"/><stop offset="100%" stop-color="#000"/></radialGradient><mask id="the-mask-{id}"><rect width="100%" height="100%" fill="url(#the-light-{id})"/></mask></defs>{}{}{}</svg>"##,
        layer("base", ""),
        layer("draw", ""),
        layer("glow", &format!(r##"stroke="url(#the-fill-{id})" mask="url(#the-mask-{id})""##)),
    );
    let root = NodeRef::<Span>::new();
    // The mask's light goes where the pointer is, as percentages of the drawing.
    let aim = move |ev: web_sys::PointerEvent| {
        let Some(root) = root.get_untracked() else { return };
        let Ok(Some(light)) = root.query_selector("radialGradient") else { return };
        let rect = root.get_bounding_client_rect();
        let _ = light.set_attribute("cx", &format!("{:.1}%", (f64::from(ev.client_x()) - rect.left()) / rect.width().max(1.0) * 100.0));
        let _ = light.set_attribute("cy", &format!("{:.1}%", (f64::from(ev.client_y()) - rect.top()) / rect.height().max(1.0) * 100.0));
    };
    view! {
        <span class=format!("block {class}") data-slot="text-hover-effect" node_ref=root on:pointermove=aim>
            <style>{STYLE}</style>
            <span class="sr-only">{text}</span>
            <span aria-hidden="true" class="block" inner_html=svg></span>
        </span>
    }
}
