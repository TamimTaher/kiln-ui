//! Lettering like molded plastic. The body is a vertical gradient mixed
//! from one color: a pale tint above, a hard line at the middle where the
//! reflection ends, the full color below. A band of shine waits off the
//! start edge as a second background; hovering turns on a transition that
//! carries it across, and leaving puts it back at once, so it never wipes
//! backward. With reduced motion the shine doesn't move.

use leptos::prelude::*;

const STYLE: &str = "@keyframes gloss-text{0%,60%{background-position:200% 0,0 0}100%{background-position:-100% 0,0 0}}\
[data-slot=gloss-text]{--c:var(--gloss-text-color,oklch(.6 .19 255));display:inline-block;background-image:linear-gradient(105deg,transparent 40%,rgb(255 255 255 / .8) 50%,transparent 60%),linear-gradient(180deg,color-mix(in oklab,var(--c) 45%,white) 0%,color-mix(in oklab,var(--c) 78%,white) 48%,var(--c) 50%,color-mix(in oklab,var(--c) 85%,black) 100%);background-size:300% 100%,100% 100%;background-position:200% 0,0 0;background-repeat:no-repeat;-webkit-background-clip:text;background-clip:text;color:transparent;filter:drop-shadow(0 .03em .03em rgb(0 0 0 / .3))}\
[data-slot=gloss-text]:hover{background-position:-100% 0,0 0;transition:background-position var(--gloss-text-duration,800ms) ease-out}\
[data-slot=gloss-text][data-loop]{animation:gloss-text calc(var(--gloss-text-duration,800ms) * 4) ease-out infinite}\
@media (prefers-reduced-motion:reduce){[data-slot=gloss-text]{animation:none!important;transition:none!important;background-position:200% 0,0 0!important}}\
@media (forced-colors:active){[data-slot=gloss-text]{background:none;color:CanvasText;filter:none}}";

#[component]
pub fn GlossText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The plastic's color, any CSS color. A blue by default.
    #[prop(optional, into)]
    color: Option<String>,
    /// Sends the shine across on a timer instead of on hover.
    #[prop(optional)]
    shine_loop: bool,
    /// One pass of the shine, in milliseconds (800).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = [color.map(|c| format!("--gloss-text-color:{c}")), duration.map(|d| format!("--gloss-text-duration:{d}ms"))].into_iter().flatten().collect::<Vec<_>>().join(";");
    view! {
        <span class=class data-loop=shine_loop.then_some("") data-slot="gloss-text" style=vars>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
