//! Text whose edges shiver like a badly tuned picture. An SVG filter
//! pushes its pixels sideways along a noise pattern stretched into rows; a
//! timer reseeds the noise, and the push grows while the pointer is on the
//! text. The text itself stays real. With reduced motion the noise holds
//! one frame still.

use super::text_fx::{every, reduced_motion};
use leptos::html::Span;
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

#[component]
pub fn FuzzyText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How far the pixels are pushed at rest.
    #[prop(default = 5.0)]
    intensity: f64,
    /// How far while the pointer is on the text.
    #[prop(default = 14.0)]
    hover_intensity: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    // Each text needs a filter of its own: they push by different amounts.
    let id = format!("fuzzy-text-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let root = NodeRef::<Span>::new();
    let hovered = RwSignal::new(false);
    let set = move |element: &str, attribute: &str, value: String| {
        if let Some(node) = root.get_untracked().and_then(|root| root.query_selector(element).ok().flatten()) {
            let _ = node.set_attribute(attribute, &value);
        }
    };
    if !reduced_motion() {
        let seed = StoredValue::new(0_u32);
        every(70, move || {
            seed.update_value(|seed| *seed = (*seed + 1) % 1000);
            set("feTurbulence", "seed", seed.get_value().to_string());
        });
    }
    Effect::new(move |_| set("feDisplacementMap", "scale", if hovered.get() { hover_intensity } else { intensity }.to_string()));
    // Low frequency across, high down: the noise comes out as thin rows, so the push reads as lines slipping sideways.
    let filter = format!(
        r#"<filter id="{id}" x="-20%" y="-20%" width="140%" height="140%"><feTurbulence type="fractalNoise" baseFrequency="0.012 0.9" numOctaves="1" seed="0" result="noise"/><feDisplacementMap in="SourceGraphic" in2="noise" scale="{intensity}" xChannelSelector="R" yChannelSelector="B"/></filter>"#
    );
    view! {
        <span
            class=format!("relative inline-block {class}")
            data-slot="fuzzy-text"
            node_ref=root
            on:pointerenter=move |_| hovered.set(true)
            on:pointerleave=move |_| hovered.set(false)
        >
            <svg aria-hidden="true" class="pointer-events-none absolute size-0" inner_html=filter></svg>
            <span style=format!("filter:url(#{id})")>{text}</span>
        </span>
    }
}
