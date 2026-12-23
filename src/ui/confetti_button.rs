//! A Button that throws a handful of confetti when pressed, for the moment
//! something is worth celebrating: an order placed, a goal reached. Each
//! piece is a span with its own landing point in CSS variables; a press
//! swaps the group between two names of the same keyframes, which restarts
//! them. No confetti with reduced motion.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

const STYLE: &str = "@keyframes confetti-button{0%{opacity:1;translate:0 0;rotate:0deg;scale:.4}35%{opacity:1;translate:var(--confetti-button-x) var(--confetti-button-y);scale:1}100%{opacity:0;translate:calc(var(--confetti-button-x)*1.2) calc(var(--confetti-button-y) + 44px);rotate:var(--confetti-button-turn);scale:.8}}@keyframes confetti-button-again{0%{opacity:1;translate:0 0;rotate:0deg;scale:.4}35%{opacity:1;translate:var(--confetti-button-x) var(--confetti-button-y);scale:1}100%{opacity:0;translate:calc(var(--confetti-button-x)*1.2) calc(var(--confetti-button-y) + 44px);rotate:var(--confetti-button-turn);scale:.8}}";

/// Where piece `i` of `count` peaks, in px from the button's center, and
/// how far it turns: a fan over the top, near and far pieces alternating.
fn piece(i: usize, count: usize) -> (f64, f64, usize) {
    let angle = std::f64::consts::PI * (i as f64 + 0.5) / count.max(1) as f64;
    let reach = 34.0 + 26.0 * ((i * 7) % 5) as f64 / 4.0;
    (-angle.cos() * reach, -angle.sin() * reach - 8.0, 120 + (i * 97) % 360)
}

#[component]
pub fn ConfettiButton(
    /// How many pieces one press throws.
    #[prop(default = 14)]
    count: usize,
    /// The pieces' colors, any CSS colors, used in turn.
    #[prop(default = vec!["#f43f5e", "#f59e0b", "#10b981", "#3b82f6", "#a855f7"])]
    colors: Vec<&'static str>,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let burst = RwSignal::new(None::<&'static str>);
    let press = move |_| burst.update(|b| *b = Some(if *b == Some("a") { "b" } else { "a" }));
    let pieces = (0..count)
        .map(|i| {
            let (x, y, turn) = piece(i, count);
            let color = colors.get(i % colors.len().max(1)).copied().unwrap_or("currentColor");
            // Every third piece is a dot, the rest are strips.
            let shape = if i % 3 == 0 { "size-1.5 rounded-full" } else { "h-2 w-1 rounded-[1px]" };
            view! {
                <span
                    class=format!("absolute left-1/2 top-1/2 opacity-0 group-data-[burst=a]/confetti:animate-[confetti-button_900ms_cubic-bezier(0.2,0.7,0.3,1)] group-data-[burst=b]/confetti:animate-[confetti-button-again_900ms_cubic-bezier(0.2,0.7,0.3,1)] {shape}")
                    style=format!("background:{color};--confetti-button-x:{x:.0}px;--confetti-button-y:{y:.0}px;--confetti-button-turn:{turn}deg")
                ></span>
            }
        })
        .collect_view();
    view! {
        <Button class=class disabled=disabled on:click=press size=size variant=variant>
            <span
                aria-hidden="true"
                class="group/confetti pointer-events-none absolute inset-0 motion-reduce:hidden"
                data-burst=move || burst.get()
                data-slot="confetti-button-pieces"
            >
                <style>{STYLE}</style>
                {pieces}
            </span>
            {children()}
        </Button>
    }
}

#[cfg(test)]
mod tests {
    use super::piece;

    #[test]
    fn pieces_fan_out_over_the_top() {
        let all: Vec<_> = (0..14).map(|i| piece(i, 14)).collect();
        assert!(all.iter().all(|p| p.1 < 0.0), "every piece peaks above the center");
        assert!(all.first().unwrap().0 < 0.0 && all.last().unwrap().0 > 0.0, "left to right");
    }
}
