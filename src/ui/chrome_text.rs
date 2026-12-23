//! Lettering in polished metal. Two backgrounds are clipped to the
//! letters: a vertical gradient with a hard line at the horizon, sky
//! above and ground below, and over it a thin slanted band of light that a
//! keyframe animation carries across now and then. A fine dark stroke and
//! a drop shadow give the letters an edge. With reduced motion the glint rests.

use leptos::prelude::*;

const STYLE: &str = "@keyframes chrome-text{0%,55%{background-position:200% 0,0 0}100%{background-position:-100% 0,0 0}}\
[data-slot=chrome-text]{display:inline-block;background-image:linear-gradient(105deg,transparent 42%,rgb(255 255 255 / .95) 50%,transparent 58%),var(--chrome-text-metal);background-size:300% 100%,100% 100%;background-position:200% 0,0 0;background-repeat:no-repeat;-webkit-background-clip:text;background-clip:text;color:transparent;-webkit-text-stroke:.012em rgb(0 0 0 / .35);filter:drop-shadow(0 .035em .02em rgb(0 0 0 / .45));padding-inline:.06em}\
[data-slot=chrome-text][data-glint]{animation:chrome-text var(--chrome-text-duration,4500ms) ease-in-out infinite}\
@media (prefers-reduced-motion:reduce){[data-slot=chrome-text]{animation:none!important}}\
@media (forced-colors:active){[data-slot=chrome-text]{background:none;color:CanvasText;filter:none}}";

/// The alloy the letters are cast in.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Metal {
    #[default]
    Silver,
    Gold,
    Copper,
}

impl Metal {
    /// Sky down to a hard horizon at the middle, then lit ground.
    fn gradient(self) -> &'static str {
        match self {
            Metal::Silver => "linear-gradient(180deg,#fdfefe 0%,#cfd8e3 28%,#8794a6 49%,#2f3743 50%,#7d8a9c 64%,#e9eef4 100%)",
            Metal::Gold => "linear-gradient(180deg,#fffbe6 0%,#f7d774 28%,#c8962b 49%,#5c3d0b 50%,#b98a2e 64%,#fbe9a8 100%)",
            Metal::Copper => "linear-gradient(180deg,#fff1e8 0%,#f2b592 28%,#c0704a 49%,#4f2414 50%,#a9603f 64%,#f6cdb5 100%)",
        }
    }
}

#[component]
pub fn ChromeText(
    /// The text.
    #[prop(into)]
    text: String,
    #[prop(optional)] metal: Metal,
    /// Whether a glint crosses the letters now and then.
    #[prop(default = true)]
    glint: bool,
    /// The time from one glint to the next, in milliseconds (4500).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!("--chrome-text-metal:{}{}", metal.gradient(), duration.map(|d| format!(";--chrome-text-duration:{d}ms")).unwrap_or_default());
    view! {
        <span class=class data-glint=glint.then_some("") data-slot="chrome-text" style=vars>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
