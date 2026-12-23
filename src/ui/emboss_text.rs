//! Text drawn with light alone. The letters are the surface's own color;
//! two text shadows, a highlight toward the light and a shadow away from
//! it, give them relief. Both are placed by CSS sin() and cos() from one
//! registered angle, so animating that angle sends the light round the
//! text. With reduced motion the light stays put.

use leptos::prelude::*;

const STYLE: &str = "@property --emboss-text-angle{syntax:'<angle>';inherits:true;initial-value:135deg}\
@keyframes emboss-text{to{--emboss-text-angle:calc(var(--emboss-text-from,135deg) + 360deg)}}\
[data-slot=emboss-text]{--d:calc(var(--emboss-text-depth,.04em) * var(--emboss-text-side,1));--lx:calc(cos(var(--emboss-text-angle)) * var(--d));--ly:calc(sin(var(--emboss-text-angle)) * var(--d) * -1);--hi:rgb(255 255 255 / .9);--lo:rgb(0 0 0 / .28);display:inline-block;color:var(--emboss-text-color,var(--background));text-shadow:var(--lx) var(--ly) .02em var(--hi),calc(var(--lx) * -1) calc(var(--ly) * -1) .03em var(--lo)}\
.dark [data-slot=emboss-text]{--hi:rgb(255 255 255 / .2);--lo:rgb(0 0 0 / .85)}\
[data-slot=emboss-text][data-animate]{animation:emboss-text 8s linear infinite}\
@media (prefers-reduced-motion:reduce){[data-slot=emboss-text]{animation:none!important}}\
@media (forced-colors:active){[data-slot=emboss-text]{color:CanvasText;text-shadow:none}}";

#[component]
pub fn EmbossText(
    /// The text.
    #[prop(into)]
    text: String,
    /// Presses the letters into the surface instead of raising them.
    #[prop(optional)]
    sunken: bool,
    /// Where the light comes from, in degrees counterclockwise from the right.
    #[prop(default = 135.0)]
    angle: f64,
    /// The relief's height, in ems.
    #[prop(default = 0.04)]
    depth: f64,
    /// Sends the light slowly round the text.
    #[prop(optional)]
    animate: bool,
    /// The surface color the letters are made of. The theme's background by default.
    #[prop(optional, into)]
    color: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!(
        "--emboss-text-angle:{angle}deg;--emboss-text-from:{angle}deg;--emboss-text-depth:{depth}em;--emboss-text-side:{}{}",
        if sunken { -1 } else { 1 },
        color.map(|c| format!(";--emboss-text-color:{c}")).unwrap_or_default(),
    );
    view! {
        <span class=class data-animate=animate.then_some("") data-slot="emboss-text" style=vars>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
