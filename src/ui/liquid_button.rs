//! A Button that fills with liquid from the bottom on hover and keyboard
//! focus, a wave rolling along its surface, and drains when the pointer
//! leaves. The liquid is a block that a CSS transition lifts; its surface
//! is a strip masked with a wave that a keyframe animation slides
//! sideways while the button is hovered. With reduced motion the level
//! just changes and the wave stays still.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

const STYLE: &str = r#"@keyframes liquid-button{to{translate:-40px 0}}[data-slot=liquid-button-wave]{mask:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 40 8' preserveAspectRatio='none'%3E%3Cpath d='M0 8V4Q10 0 20 4T40 4V8Z'/%3E%3C/svg%3E") 0 0/40px 100% repeat-x}"#;

#[component]
pub fn LiquidButton(
    /// The liquid's color, any CSS color. The primary color by default.
    #[prop(optional, into)]
    liquid_color: Option<String>,
    /// The label's color once it's under the liquid. The primary foreground by default.
    #[prop(optional, into)]
    text_color: Option<String>,
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Draws a line first, then lifts it to fill the button.
    #[prop(optional)] stepped: bool,
    #[prop(optional, into)] class: String,
    /// The label; the liquid rises behind it.
    children: Children,
) -> impl IntoView {
    let vars = [liquid_color.map(|c| format!("--liquid-button-color:{c}")), text_color.map(|c| format!("--liquid-button-text:{c}"))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(";");
    view! {
        <Button attr:style=vars class=format!("[&>span]:rounded-[inherit] {class}") disabled=disabled size=size variant=variant press_motion=stepped>
            <span aria-hidden="true" class="pointer-events-none absolute -inset-px overflow-hidden rounded-[inherit]" data-slot="liquid-button-tank">
                <style>{STYLE}</style>
                {if stepped {
                    view! {
                        <span data-slot="liquid-button-stepped" class="absolute start-0 bottom-0 h-0 w-0 bg-(--liquid-button-color,var(--primary)) \
                            motion-safe:[transition:height_160ms_ease-out,width_160ms_ease-out_160ms] \
                            group-hover/button:h-full group-hover/button:w-full group-focus-visible/button:h-full group-focus-visible/button:w-full \
                            motion-safe:group-hover/button:[transition:width_160ms_ease-out,height_200ms_ease-out_160ms] \
                            motion-safe:group-focus-visible/button:[transition:width_160ms_ease-out,height_200ms_ease-out_160ms]">
                            <span class="absolute inset-x-0 bottom-0 h-1 bg-inherit" />
                        </span>
                    }.into_any()
                } else { view! { <span class="absolute inset-x-0 top-full h-[calc(100%+8px)] transition-[translate] duration-700 ease-[cubic-bezier(0.3,0.7,0.2,1)] group-hover/button:-translate-y-full group-focus-visible/button:-translate-y-full motion-reduce:transition-none">
                    <span
                        class="absolute left-0 top-0 h-2 w-[calc(100%+40px)] animate-[liquid-button_1.2s_linear_infinite] bg-(--liquid-button-color,var(--primary)) [animation-play-state:paused] group-hover/button:[animation-play-state:running] motion-reduce:animate-none"
                        data-slot="liquid-button-wave"
                    ></span>
                    <span class="absolute inset-x-0 bottom-0 top-[7px] bg-(--liquid-button-color,var(--primary))"></span>
                </span> }.into_any() }}
            </span>
            <span class="relative inline-flex items-center gap-[inherit] transition-colors duration-500 group-hover/button:text-(--liquid-button-text,var(--primary-foreground)) group-focus-visible/button:text-(--liquid-button-text,var(--primary-foreground))">
                {children()}
            </span>
        </Button>
    }
}
