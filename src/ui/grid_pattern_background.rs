//! A square grid of thin lines behind its content, like graph paper, drawn
//! in CSS: no canvas and no WebGL. The lines are hard-edged gradients
//! placed on whole pixels, so they stay sharp at any size and screen
//! ratio, and a cell is centered in the box so the grid crops the same on
//! both sides. A few cells light up and fade in turn, every nth line can be
//! heavier, and the lines near the pointer take the accent color. With
//! reduced motion the lit cells hold still; touch never moves the
//! pointer's light.

use leptos::html::Div;
use leptos::prelude::*;

// `--s` is a cell, `--w` a line's width, `--m` how many cells to a heavy line. The layer is
// a size container, so `cqw` and `cqh` below are its own width and height.
const STYLE: &str = r#"
@keyframes grid-pattern-square {
  0%, 28%, 100% { opacity: 0; translate: 0 0; }
  8%, 17%, 41.33%, 50.33%, 74.67%, 83.67% { opacity: calc(0.5 + mod(var(--grid-pattern-u, 0.5) * 7.3, 1) * 0.5); }
  33.33%, 61.33% { opacity: 0; translate: calc(var(--s) * 3) calc(var(--s) * -2); }
  66.67%, 94.67% { opacity: 0; translate: calc(var(--s) * -2) calc(var(--s) * 3); }
}
[data-slot=grid-pattern-layer] {
  --s: var(--grid-pattern-size, 40px);
  --w: var(--grid-pattern-line-width, 1px);
  --m: var(--grid-pattern-major, 5);
  --accent: var(--grid-pattern-accent, var(--foreground));
  --line: var(--grid-pattern-color, var(--border));
  --tinted: color-mix(in oklab, var(--accent) 14%, var(--line));
  --grid-pattern-mx: mod(round(down, 50cqw - var(--s) / 2, 1px) - round(down, var(--m) / 2, 1) * var(--s), calc(var(--s) * var(--m)));
  --grid-pattern-my: mod(round(down, 50cqh - var(--s) / 2, 1px) - round(down, var(--m) / 2, 1) * var(--s), calc(var(--s) * var(--m)));
  --grid-pattern-nudge: round(down, calc(var(--s) / 8) / 2, 1px);
  --grid-pattern-ox: mod(round(down, 50cqw - var(--s) / 2, 1px), var(--s));
  --grid-pattern-oy: mod(round(down, 50cqh - var(--s) / 2, 1px), var(--s));
  container-type: size;
  &[data-fade=bottom] { mask-image: linear-gradient(to bottom, #000 45%, transparent); }
  &[data-fade=left] { mask-image: linear-gradient(to left, #000 45%, transparent); }
  &[data-fade=radial] { mask-image: radial-gradient(farthest-side, #000 45%, transparent); }
  &[data-fade=right] { mask-image: linear-gradient(to right, #000 45%, transparent); }
  &[data-fade=top] { mask-image: linear-gradient(to top, #000 45%, transparent); }
  &[data-major] { --grid-pattern-heavy: var(--tinted); }
}
[data-slot=grid-pattern-lines] {
  background-image: linear-gradient(to right, var(--grid-pattern-heavy, transparent) var(--w), transparent var(--w)), linear-gradient(to bottom, var(--grid-pattern-heavy, transparent) var(--w), transparent var(--w)), linear-gradient(to right, var(--line) var(--w), transparent var(--w)), linear-gradient(to bottom, var(--line) var(--w), transparent var(--w));
  background-position: var(--grid-pattern-mx) calc(var(--grid-pattern-oy) - var(--grid-pattern-nudge)), calc(var(--grid-pattern-ox) - var(--grid-pattern-nudge)) var(--grid-pattern-my), var(--grid-pattern-ox) calc(var(--grid-pattern-oy) - var(--grid-pattern-nudge)), calc(var(--grid-pattern-ox) - var(--grid-pattern-nudge)) var(--grid-pattern-oy);
  background-size: calc(var(--s) * var(--m)) calc(var(--s) / 4), calc(var(--s) / 4) calc(var(--s) * var(--m)), var(--s) calc(var(--s) / 4), calc(var(--s) / 4) var(--s);
  [data-dashed] > & {
    background-image: conic-gradient(from 270deg at var(--w) calc(var(--s) / 8), var(--grid-pattern-heavy, transparent) 90deg, transparent 0), conic-gradient(from 270deg at calc(var(--s) / 8) var(--w), var(--grid-pattern-heavy, transparent) 90deg, transparent 0), conic-gradient(from 270deg at var(--w) calc(var(--s) / 8), var(--tinted) 90deg, transparent 0), conic-gradient(from 270deg at calc(var(--s) / 8) var(--w), var(--tinted) 90deg, transparent 0);
  }
}
[data-slot=grid-pattern-lit] {
  mask-image: linear-gradient(to right, #000 var(--w), transparent var(--w)), linear-gradient(to bottom, #000 var(--w), transparent var(--w));
  mask-position: var(--grid-pattern-ox) calc(var(--grid-pattern-oy) - var(--grid-pattern-nudge)), calc(var(--grid-pattern-ox) - var(--grid-pattern-nudge)) var(--grid-pattern-oy);
  mask-size: var(--s) calc(var(--s) / 4), calc(var(--s) / 4) var(--s);
  [data-dashed] > & {
    mask-image: conic-gradient(from 270deg at var(--w) calc(var(--s) / 8), #000 90deg, transparent 0), conic-gradient(from 270deg at calc(var(--s) / 8) var(--w), #000 90deg, transparent 0);
  }
}
[data-slot=grid-pattern-square] {
  position: absolute;
  left: calc(var(--grid-pattern-ox) + round(down, var(--grid-pattern-u, 0.5) * 100cqw - var(--grid-pattern-ox), var(--s)) + var(--w));
  top: calc(var(--grid-pattern-oy) + round(down, var(--grid-pattern-v, 0.5) * 100cqh - var(--grid-pattern-oy), var(--s)) + var(--w));
  width: calc(var(--s) - var(--w));
  height: calc(var(--s) - var(--w));
  opacity: 0;
  background-color: color-mix(in oklab, var(--accent) 12%, transparent);
  animation: grid-pattern-square calc(36s / max(var(--grid-pattern-speed, 1), 0.001)) ease-in-out calc(var(--grid-pattern-phase, 0.5) * -36s / max(var(--grid-pattern-speed, 1), 0.001)) infinite;
  @supports not (left: round(down, 1px, 1px)) { display: none; }
  @media (prefers-reduced-motion: reduce) { animation-play-state: paused; }
}
[data-slot=grid-pattern-glow] {
  position: absolute;
  left: 0;
  top: 0;
  width: calc(var(--grid-pattern-radius, 180px) * 2);
  height: calc(var(--grid-pattern-radius, 180px) * 2);
  opacity: 0;
  background-image: radial-gradient(closest-side, color-mix(in oklab, var(--accent) 46%, transparent), color-mix(in oklab, var(--accent) 20%, transparent) 42%, transparent);
  translate: calc(var(--grid-pattern-x, 0px) - var(--grid-pattern-radius, 180px)) calc(var(--grid-pattern-y, 0px) - var(--grid-pattern-radius, 180px));
  transition: opacity 300ms ease-out, translate var(--grid-pattern-follow, 0s) cubic-bezier(0.22, 1, 0.36, 1);
  will-change: translate;
  &[data-pointer] { opacity: 1; }
  @media (prefers-reduced-motion: no-preference) { &[data-pointer=move] { --grid-pattern-follow: 150ms; } }
}
"#;

/// Which edges fade out to the surface: `Radial` keeps the middle, the
/// others name the side that fades.
// The docs site doesn't use every variant.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Default)]
pub enum GridFade {
    #[default]
    None,
    Radial,
    Top,
    Bottom,
    Left,
    Right,
}

/// The cells that light up: where each sits across the box (the R2
/// sequence, snapped to a cell in CSS) and where it starts in the cycle,
/// as `(phase, u, v)`.
pub fn squares(count: u32, seed: u32) -> Vec<(f64, f64, f64)> {
    let total = count.min(24);
    let spread = |index: u32, step: f64| (0.5 + f64::from(index + 1) * step).fract();
    (0..total)
        .map(|key| {
            let phase = (0.04 + f64::from(key * (total + 1)) / f64::from(3 * total)).fract();
            (phase, spread(key + seed * 24, 0.754_877_666_2), spread(key + seed * 24, 0.569_840_291))
        })
        .collect()
}

#[component]
pub fn GridPatternBackground(
    /// The color the lit cells and the lines near the pointer take. The theme's foreground by default.
    #[prop(optional, into)]
    accent_color: Option<String>,
    /// The lines' color, any CSS color. The theme's border by default.
    #[prop(optional, into)]
    color: Option<String>,
    /// Draws the lines as dashes.
    #[prop(optional)]
    dashed: bool,
    #[prop(optional)] fade: GridFade,
    /// Whether the lines near the pointer light up. Touch never lights them.
    #[prop(default = true)]
    interactive: bool,
    /// A line's width, in pixels (1).
    #[prop(optional, into)]
    line_width: Option<f64>,
    /// Makes every nth line heavier, from 2 up.
    #[prop(optional, into)]
    major_every: Option<u32>,
    /// How far the light under the pointer reaches, in pixels (180).
    #[prop(optional, into)]
    radius: Option<f64>,
    /// Another layout of the lit cells, a whole number.
    #[prop(optional)]
    seed: u32,
    /// A cell's size, in pixels (40).
    #[prop(optional, into)]
    size: Option<f64>,
    /// How fast the cells light up and fade: 1 is normal, 0 holds them.
    #[prop(optional, into)]
    speed: Option<f64>,
    /// How many cells take turns lighting up, from 0 to 24.
    #[prop(default = 8)]
    squares_count: u32,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let glow = NodeRef::<Div>::new();
    let pointer_move = move |ev: web_sys::PointerEvent| {
        use leptos::wasm_bindgen::JsCast;
        let (Some(glow), Some(root)) = (glow.get_untracked(), ev.current_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok())) else { return };
        if ev.pointer_type() == "touch" {
            return;
        }
        let rect = root.get_bounding_client_rect();
        let style = web_sys::HtmlElement::style(&glow);
        let _ = style.set_property("--grid-pattern-x", &format!("{}px", f64::from(ev.client_x()) - rect.left()));
        let _ = style.set_property("--grid-pattern-y", &format!("{}px", f64::from(ev.client_y()) - rect.top()));
        // The light lands where the pointer comes in, and glides from the next move on.
        let _ = glow.set_attribute("data-pointer", if glow.has_attribute("data-pointer") { "move" } else { "enter" });
    };
    // The position stays, so the light fades out where it was.
    let pointer_leave = move |_| {
        if let Some(glow) = glow.get_untracked() {
            let _ = glow.remove_attribute("data-pointer");
        }
    };
    let major = major_every.filter(|every| *every >= 2);
    let vars = [
        accent_color.map(|c| format!("--grid-pattern-accent:{c}")),
        color.map(|c| format!("--grid-pattern-color:{c}")),
        line_width.map(|w| format!("--grid-pattern-line-width:{w}px")),
        major.map(|m| format!("--grid-pattern-major:{m}")),
        radius.map(|r| format!("--grid-pattern-radius:{r}px")),
        size.map(|s| format!("--grid-pattern-size:{s}px")),
        speed.map(|s| format!("--grid-pattern-speed:{s}")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(";");
    let fade = match fade {
        GridFade::None => "none",
        GridFade::Radial => "radial",
        GridFade::Top => "top",
        GridFade::Bottom => "bottom",
        GridFade::Left => "left",
        GridFade::Right => "right",
    };
    view! {
        <div class=format!("relative isolate overflow-hidden {class}") data-slot="grid-pattern" on:pointermove=pointer_move on:pointerleave=pointer_leave>
            <style>{STYLE}</style>
            <div
                aria-hidden="true"
                class="pointer-events-none absolute inset-0 -z-10 [content-visibility:auto]"
                data-dashed=dashed.then_some("")
                data-fade=fade
                data-major=major.map(|m| m.to_string())
                data-slot="grid-pattern-layer"
                style=vars
            >
                <div class="absolute inset-0" data-slot="grid-pattern-lines"></div>
                {squares(squares_count, seed)
                    .into_iter()
                    .map(|(phase, u, v)| view! {
                        <div data-slot="grid-pattern-square" style=format!("--grid-pattern-phase:{phase:.4};--grid-pattern-u:{u:.4};--grid-pattern-v:{v:.4}")></div>
                    })
                    .collect_view()}
                {interactive.then(|| view! {
                    <div class="absolute inset-0" data-slot="grid-pattern-lit">
                        <div data-slot="grid-pattern-glow" node_ref=glow></div>
                    </div>
                })}
            </div>
            {children.map(|children| children())}
        </div>
    }
}
