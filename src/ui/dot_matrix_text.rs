//! Text shown as a grid of lit dots. A CSS mask of small circles is laid
//! over heavy type, so only dots of each letter remain; the letters are
//! painted by a background clipped to them, dimmer with one brighter band
//! that a keyframe animation sweeps across. With reduced motion the sign
//! is evenly lit.

use leptos::prelude::*;

const STYLE: &str = "@keyframes dot-matrix-text{from{background-position:100% 0}to{background-position:-50% 0}}\
[data-slot=dot-matrix-text]{--lit:var(--dot-matrix-text-color,var(--foreground));display:inline-block;font-weight:900;letter-spacing:.06em;line-height:1.15;color:transparent;background:var(--lit);-webkit-background-clip:text;background-clip:text;-webkit-mask-image:radial-gradient(circle,#000 0 36%,transparent 44%);mask-image:radial-gradient(circle,#000 0 36%,transparent 44%);-webkit-mask-size:var(--dot-matrix-text-dot,.12em) var(--dot-matrix-text-dot,.12em);mask-size:var(--dot-matrix-text-dot,.12em) var(--dot-matrix-text-dot,.12em)}\
[data-slot=dot-matrix-text][data-sweep]{background:linear-gradient(90deg,color-mix(in oklab,var(--lit) 55%,transparent) 40%,var(--lit) 50%,color-mix(in oklab,var(--lit) 55%,transparent) 60%) 100% 0/300% 100%;-webkit-background-clip:text;background-clip:text;animation:dot-matrix-text var(--dot-matrix-text-duration,3200ms) linear infinite}\
@media (prefers-reduced-motion:reduce){[data-slot=dot-matrix-text][data-sweep]{animation:none;background:var(--lit);-webkit-background-clip:text;background-clip:text}}\
@media (forced-colors:active){[data-slot=dot-matrix-text]{background:none!important;color:CanvasText;-webkit-mask-image:none;mask-image:none}}";

#[component]
pub fn DotMatrixText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The lit dots' color, any CSS color. The theme's foreground by default.
    #[prop(optional, into)]
    color: Option<String>,
    /// The grid's pitch, in ems.
    #[prop(default = 0.12)]
    dot: f64,
    /// Whether a brighter band sweeps across.
    #[prop(default = true)]
    sweep: bool,
    /// One sweep, in milliseconds (3200).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!(
        "--dot-matrix-text-dot:{dot}em{}{}",
        color.map(|c| format!(";--dot-matrix-text-color:{c}")).unwrap_or_default(),
        duration.map(|d| format!(";--dot-matrix-text-duration:{d}ms")).unwrap_or_default(),
    );
    view! {
        <span class=class data-slot="dot-matrix-text" data-sweep=sweep.then_some("") style=vars>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
