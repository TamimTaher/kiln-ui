//! Text filled with a gradient that keeps flowing through its letters, for
//! a word or a headline that should catch the eye. The gradient is twice
//! the text's width and the `gradient-text` keyframes slide it one width,
//! so the loop is seamless; an optional glow is a blurred copy behind. CSS
//! only; with reduced motion the gradient holds still.

use super::text_fx::motion_visible;
use leptos::html::Span;
use leptos::prelude::*;

const STYLE: &str = "@keyframes gradient-text{from{background-position:200% 0}to{background-position:0% 0}}";

const DEFAULT_COLORS: [&str; 3] = ["oklch(0.62 0.21 259)", "oklch(0.6 0.24 300)", "oklch(0.66 0.24 354)"];

/// The gradient over twice the text's width, clipped to its letters.
const FILL: &str = "bg-(image:--gradient-text-gradient) bg-clip-text bg-size-[200%_100%] text-transparent motion-reduce:animate-none [&:dir(rtl)]:[animation-direction:reverse] forced-colors:bg-none forced-colors:text-[CanvasText]";
const FLOW: &str = "animate-[gradient-text_var(--gradient-text-duration,3s)_linear_infinite]";

/// The colors, then back again: the gradient's end meets its start.
pub fn gradient_of(colors: &[&str]) -> String {
    let back = colors.iter().rev().skip(1);
    format!("linear-gradient(90deg, {})", colors.iter().chain(back).copied().collect::<Vec<_>>().join(", "))
}

#[component]
pub fn GradientText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The colors the text runs through, any CSS colors, start to end. Blue, purple and pink by default.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// One pass of the gradient through the text, in milliseconds (3000).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// Whether the gradient keeps flowing; `false` holds it still.
    #[prop(default = true)]
    animate: bool,
    /// A soft glow of the same colors behind the text.
    #[prop(optional)]
    glow: bool,
    /// Pauses the sweep offscreen and in a hidden tab.
    #[prop(optional)] pause_offscreen: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let colors = if colors.is_empty() { DEFAULT_COLORS.to_vec() } else { colors };
    let vars = format!(
        "{}--gradient-text-gradient:{}",
        duration.map(|d| format!("--gradient-text-duration:{d}ms;")).unwrap_or_default(),
        gradient_of(&colors)
    );
    let flow = if animate { FLOW } else { "" };
    let root = NodeRef::<Span>::new();
    let visible = (animate && pause_offscreen).then(|| motion_visible(root));
    view! {
        <span class=format!("group/gradient-text relative inline-block {class}") data-slot="gradient-text" node_ref=root
            data-paused=move || visible.filter(|visible| !visible.get()).map(|_| "")>
            <style>{STYLE}</style>
            {glow.then(|| view! {
                <span
                    aria-hidden="true"
                    class=format!("{FILL} {flow} group-data-paused/gradient-text:[animation-play-state:paused] pointer-events-none absolute inset-0 select-none opacity-60 blur-[0.35em]")
                    data-slot="gradient-text-glow"
                    dir="auto"
                    style=vars.clone()
                >
                    {text.clone()}
                </span>
            })}
            <span class=format!("{FILL} {flow} group-data-paused/gradient-text:[animation-play-state:paused] relative") dir="auto" style=vars.clone()>
                {text.clone()}
            </span>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::gradient_of;

    #[test]
    fn the_gradient_mirrors_its_colors() {
        assert_eq!(gradient_of(&["red", "green", "blue"]), "linear-gradient(90deg, red, green, blue, green, red)");
        assert_eq!(gradient_of(&["red"]), "linear-gradient(90deg, red)");
    }
}
