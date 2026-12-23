//! A grid of small dots, squares or crosses behind its content, drawn in
//! CSS: no canvas and no WebGL. The marks are a mask on the pixel grid, so
//! they stay sharp at any size and screen ratio, with one centered in the
//! box. A few soft lights take turns under them, each turning a handful of
//! marks to the glow color with a halo, and the marks near the pointer
//! light up the same way. It follows the theme through `--muted-foreground`
//! and `--foreground`. With reduced motion the lights hold still; touch
//! never moves the pointer's light.

use leptos::html::Div;
use leptos::prelude::*;

// `--step` is one mark and the gap after it; `--half` is half a mark. The layer is a size
// container, so `cqw` and `cqh` below are its own width and height.
const STYLE: &str = r#"
@keyframes dot-pattern-light {
  0%, 28%, 100% { opacity: 0; translate: 0 0; }
  8%, 17%, 41.33%, 50.33%, 74.67%, 83.67% { opacity: calc(0.55 + mod(var(--dot-pattern-u, 0.5) * 7.3, 1) * 0.45); }
  33.33%, 61.33% { opacity: 0; translate: calc(var(--step) * 4) calc(var(--step) * -3); }
  66.67%, 94.67% { opacity: 0; translate: calc(var(--step) * -3) calc(var(--step) * 4); }
}
[data-slot=dot-pattern-layer] {
  --step: calc(var(--dot-pattern-size, 2px) + var(--dot-pattern-gap, 22px));
  --half: calc(var(--dot-pattern-size, 2px) / 2);
  --light: var(--dot-pattern-glow, var(--foreground));
  --halo: radial-gradient(circle at calc(var(--dot-pattern-pad) + var(--half)) calc(var(--dot-pattern-pad) + var(--half)), rgb(0 0 0 / 0.32), transparent min(var(--dot-pattern-size, 2px) * 2.2 + 2px, var(--step) / 2));
  --dot-pattern-art: radial-gradient(circle at calc(var(--dot-pattern-pad) + var(--half)) calc(var(--dot-pattern-pad) + var(--half)), #000 calc(var(--half) - 0.25px), transparent calc(var(--half) + 0.25px));
  --dot-pattern-at: calc(var(--dot-pattern-ox) - var(--dot-pattern-pad)) calc(var(--dot-pattern-oy) - var(--dot-pattern-pad));
  --dot-pattern-lit: radial-gradient(circle at calc(var(--dot-pattern-pad) + var(--half)) calc(var(--dot-pattern-pad) + var(--half)), #000 calc(var(--half) * 1.4), rgb(0 0 0 / 0.32) calc(var(--half) * 1.4 + 0.5px), transparent min(var(--dot-pattern-size, 2px) * 2.2 + 2px, var(--step) / 2));
  --dot-pattern-lit-at: calc(var(--dot-pattern-ox) - var(--dot-pattern-pad)) calc(var(--dot-pattern-oy) - var(--dot-pattern-pad));
  --dot-pattern-ox: mod(round(down, 50cqw - var(--half), 1px), var(--step));
  --dot-pattern-oy: mod(round(down, 50cqh - var(--half), 1px), var(--step));
  --dot-pattern-pad: round(down, var(--dot-pattern-gap, 22px) / 2, 1px);
  container-type: size;
  &[data-fade=bottom] { mask-image: linear-gradient(to bottom, #000 45%, transparent); }
  &[data-fade=left] { mask-image: linear-gradient(to left, #000 45%, transparent); }
  &[data-fade=radial] { mask-image: radial-gradient(farthest-side, #000 45%, transparent); }
  &[data-fade=right] { mask-image: linear-gradient(to right, #000 45%, transparent); }
  &[data-fade=top] { mask-image: linear-gradient(to top, #000 45%, transparent); }
  &[data-shape=cross] {
    --thin: round(up, var(--dot-pattern-size, 2px) / 14, 1px);
    --in: round(down, (var(--dot-pattern-size, 2px) - var(--thin)) / 2, 1px);
    --dot-pattern-art: conic-gradient(from 270deg at var(--dot-pattern-size, 2px) var(--thin), #000 90deg, transparent 0), conic-gradient(from 270deg at var(--thin) var(--dot-pattern-size, 2px), #000 90deg, transparent 0);
    --dot-pattern-at: var(--dot-pattern-ox) calc(var(--dot-pattern-oy) + var(--in)), calc(var(--dot-pattern-ox) + var(--in)) var(--dot-pattern-oy);
    --dot-pattern-lit: var(--dot-pattern-art), var(--halo);
    --dot-pattern-lit-at: var(--dot-pattern-at), calc(var(--dot-pattern-ox) - var(--dot-pattern-pad)) calc(var(--dot-pattern-oy) - var(--dot-pattern-pad));
  }
  &[data-shape=square] {
    --dot-pattern-art: conic-gradient(from 270deg at var(--dot-pattern-size, 2px) var(--dot-pattern-size, 2px), #000 90deg, transparent 0);
    --dot-pattern-at: var(--dot-pattern-ox) var(--dot-pattern-oy);
    --dot-pattern-lit: var(--dot-pattern-art), var(--halo);
    --dot-pattern-lit-at: var(--dot-pattern-at), calc(var(--dot-pattern-ox) - var(--dot-pattern-pad)) calc(var(--dot-pattern-oy) - var(--dot-pattern-pad));
  }
}
[data-slot=dot-pattern-dots] {
  background-color: var(--dot-pattern-color, color-mix(in oklab, var(--muted-foreground) 50%, transparent));
  mask-image: var(--dot-pattern-art);
  mask-position: var(--dot-pattern-at);
  mask-size: var(--step) var(--step);
}
[data-slot=dot-pattern-lit] {
  mask-image: var(--dot-pattern-lit);
  mask-position: var(--dot-pattern-lit-at);
  mask-size: var(--step) var(--step);
}
[data-slot=dot-pattern-light] {
  position: absolute;
  left: calc(var(--dot-pattern-ox) + round(down, var(--dot-pattern-u, 0.5) * 100cqw - var(--dot-pattern-ox), var(--step)) + var(--half) - var(--step) * 2.2);
  top: calc(var(--dot-pattern-oy) + round(down, var(--dot-pattern-v, 0.5) * 100cqh - var(--dot-pattern-oy), var(--step)) + var(--half) - var(--step) * 2.2);
  width: calc(var(--step) * 4.4);
  height: calc(var(--step) * 4.4);
  opacity: 0;
  background-image: radial-gradient(closest-side, var(--light), color-mix(in oklab, var(--light) 38%, transparent) 45%, transparent);
  animation: dot-pattern-light calc(36s / max(var(--dot-pattern-speed, 1), 0.001)) ease-in-out calc(var(--dot-pattern-phase, 0.5) * -36s / max(var(--dot-pattern-speed, 1), 0.001)) infinite;
  @supports not (left: round(down, 1px, 1px)) { display: none; }
  @media (prefers-reduced-motion: reduce) { animation-play-state: paused; }
}
[data-slot=dot-pattern-glow] {
  position: absolute;
  left: 0;
  top: 0;
  width: calc(var(--dot-pattern-radius, 140px) * 2);
  height: calc(var(--dot-pattern-radius, 140px) * 2);
  opacity: 0;
  background-image: radial-gradient(closest-side, var(--light), color-mix(in oklab, var(--light) 45%, transparent) 45%, transparent);
  translate: calc(var(--dot-pattern-x, 0px) - var(--dot-pattern-radius, 140px)) calc(var(--dot-pattern-y, 0px) - var(--dot-pattern-radius, 140px));
  transition: opacity 300ms ease-out, translate var(--dot-pattern-follow, 0s) cubic-bezier(0.22, 1, 0.36, 1);
  will-change: translate;
  &[data-pointer] { opacity: 1; }
  @media (prefers-reduced-motion: no-preference) { &[data-pointer=move] { --dot-pattern-follow: 150ms; } }
}
"#;

/// Which edges fade out to the surface: `Radial` keeps the middle, the
/// others name the side that fades.
// The docs site doesn't use every variant.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Default)]
pub enum DotFade {
    #[default]
    None,
    Radial,
    Top,
    Bottom,
    Left,
    Right,
}

/// What each mark is: a round dot, a square, or a small cross.
// The docs site doesn't use every variant.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Default)]
pub enum DotShape {
    #[default]
    Dot,
    Square,
    Cross,
}

/// The lights: where each sits across the box (the R2 sequence, snapped to
/// a mark in CSS) and where it starts in the cycle, as `(phase, u, v)`.
/// They start in turn, a third of a cycle and one step apart, so the ones
/// lit together are neighbors in the sequence, which keeps them spread
/// over the box.
pub fn lights(count: u32, seed: u32) -> Vec<(f64, f64, f64)> {
    let total = count.min(16);
    let spread = |index: u32, step: f64| (0.5 + f64::from(index + 1) * step).fract();
    (0..total)
        .map(|key| {
            let phase = (0.04 + f64::from(key * (total + 1)) / f64::from(3 * total)).fract();
            (phase, spread(key + seed * 16, 0.754_877_666_2), spread(key + seed * 16, 0.569_840_291))
        })
        .collect()
}

#[component]
pub fn DotPatternBackground(
    /// The marks' color, any CSS color. Half the theme's muted foreground by default.
    #[prop(optional, into)]
    color: Option<String>,
    #[prop(optional)] fade: DotFade,
    /// The space between two marks, in pixels (22).
    #[prop(optional, into)]
    gap: Option<f64>,
    /// How many soft lights take turns under the marks, from 0 to 16.
    #[prop(default = 6)]
    glow: u32,
    /// The color of the lit marks and of the light under the pointer. The theme's foreground by default.
    #[prop(optional, into)]
    glow_color: Option<String>,
    /// Whether the marks near the pointer light up. Touch never lights them.
    #[prop(default = true)]
    interactive: bool,
    /// How far the light under the pointer reaches, in pixels (140).
    #[prop(optional, into)]
    radius: Option<f64>,
    /// Another layout of the lights, a whole number.
    #[prop(optional)]
    seed: u32,
    #[prop(optional)] shape: DotShape,
    /// The size of one mark, in pixels (2): a dot's diameter, a square's side, a cross's span.
    #[prop(optional, into)]
    size: Option<f64>,
    /// How fast the lights come and go: 1 is normal, 0 holds them.
    #[prop(optional, into)]
    speed: Option<f64>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let spot = NodeRef::<Div>::new();
    let pointer_move = move |ev: web_sys::PointerEvent| {
        use leptos::wasm_bindgen::JsCast;
        let (Some(spot), Some(root)) = (spot.get_untracked(), ev.current_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok())) else { return };
        if ev.pointer_type() == "touch" {
            return;
        }
        let rect = root.get_bounding_client_rect();
        let style = web_sys::HtmlElement::style(&spot);
        let _ = style.set_property("--dot-pattern-x", &format!("{}px", f64::from(ev.client_x()) - rect.left()));
        let _ = style.set_property("--dot-pattern-y", &format!("{}px", f64::from(ev.client_y()) - rect.top()));
        // The light lands where the pointer comes in, and glides from the next move on.
        let _ = spot.set_attribute("data-pointer", if spot.has_attribute("data-pointer") { "move" } else { "enter" });
    };
    // The position stays, so the light fades out where it was.
    let pointer_leave = move |_| {
        if let Some(spot) = spot.get_untracked() {
            let _ = spot.remove_attribute("data-pointer");
        }
    };
    let vars = [
        color.map(|c| format!("--dot-pattern-color:{c}")),
        gap.map(|g| format!("--dot-pattern-gap:{g}px")),
        glow_color.map(|c| format!("--dot-pattern-glow:{c}")),
        radius.map(|r| format!("--dot-pattern-radius:{r}px")),
        size.map(|s| format!("--dot-pattern-size:{s}px")),
        speed.map(|s| format!("--dot-pattern-speed:{s}")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(";");
    let fade = match fade {
        DotFade::None => "none",
        DotFade::Radial => "radial",
        DotFade::Top => "top",
        DotFade::Bottom => "bottom",
        DotFade::Left => "left",
        DotFade::Right => "right",
    };
    let shape = match shape {
        DotShape::Dot => "dot",
        DotShape::Square => "square",
        DotShape::Cross => "cross",
    };
    view! {
        <div class=format!("relative isolate overflow-hidden {class}") data-slot="dot-pattern" on:pointermove=pointer_move on:pointerleave=pointer_leave>
            <style>{STYLE}</style>
            <div
                aria-hidden="true"
                class="pointer-events-none absolute inset-0 -z-10 [content-visibility:auto]"
                data-fade=fade
                data-shape=shape
                data-slot="dot-pattern-layer"
                style=vars
            >
                <div class="absolute inset-0" data-slot="dot-pattern-dots"></div>
                <div class="absolute inset-0" data-slot="dot-pattern-lit">
                    {lights(glow, seed)
                        .into_iter()
                        .map(|(phase, u, v)| view! {
                            <div data-slot="dot-pattern-light" style=format!("--dot-pattern-phase:{phase:.4};--dot-pattern-u:{u:.4};--dot-pattern-v:{v:.4}")></div>
                        })
                        .collect_view()}
                    {interactive.then(|| view! { <div data-slot="dot-pattern-glow" node_ref=spot></div> })}
                </div>
            </div>
            {children.map(|children| children())}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::lights;

    #[test]
    fn lights_are_spread_and_start_in_turn() {
        let six = lights(6, 0);
        assert_eq!(six.len(), 6);
        assert!(six.iter().all(|&(phase, u, v)| (0.0..1.0).contains(&phase) && (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v)));
        // The first starts just into the cycle; the next a third of a cycle and a step on.
        assert!((six[0].0 - 0.04).abs() < 1e-9);
        assert!((six[1].0 - (0.04 + 7.0 / 18.0)).abs() < 1e-9);
        assert_eq!(lights(40, 0).len(), 16);
        assert!(lights(0, 3).is_empty());
    }
}
