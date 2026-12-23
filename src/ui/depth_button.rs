//! A Button with a solid edge under it that goes down when pressed, like
//! a key. The face sits `depth` pixels above its place on a hard shadow;
//! a press takes both to zero. Two CSS transitions, no state. With
//! reduced motion the press is instant.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

/// The edge under each variant's face: the face's color, a step toward the page.
fn edge(variant: Variant) -> &'static str {
    match variant {
        Variant::Default => "[--depth-button-edge:color-mix(in_oklch,var(--primary),var(--background)_40%)]",
        Variant::Secondary => "[--depth-button-edge:color-mix(in_oklch,var(--secondary),var(--foreground)_18%)]",
        Variant::Destructive => "[--depth-button-edge:color-mix(in_oklch,var(--destructive)_45%,transparent)]",
        _ => "[--depth-button-edge:color-mix(in_oklch,var(--border),var(--foreground)_12%)]",
    }
}

#[component]
pub fn DepthButton(
    /// How far the face sits above its edge, in pixels.
    #[prop(default = 4)]
    depth: u32,
    /// The edge's color, any CSS color. Follows the variant by default.
    #[prop(optional, into)]
    edge_color: Option<String>,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let vars = format!("--depth-button-depth:{depth}px{}", edge_color.map(|c| format!(";--depth-button-edge:{c}")).unwrap_or_default());
    view! {
        <Button
            attr:style=vars
            // The top margin keeps the lifted face inside the button's own box.
            class=format!(
                "mt-[var(--depth-button-depth)] translate-y-[calc(var(--depth-button-depth)*-1)] shadow-[0_var(--depth-button-depth)_0_0_var(--depth-button-edge)] transition-[translate,box-shadow]! duration-100 ease-out active:translate-y-0! active:scale-100! active:shadow-[0_0_0_0_var(--depth-button-edge)] disabled:translate-y-0 disabled:shadow-none motion-reduce:transition-none! {} {class}",
                edge(variant)
            )
            disabled=disabled
            size=size
            variant=variant
        >
            {children()}
        </Button>
    }
}
