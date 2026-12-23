//! An icon-only toggle Button (like, bookmark, star) that fills its icon
//! when on. A press that turns it on pops the icon and sends a ring and six
//! dots out from it: the press swaps the icon slot between two names of the
//! same keyframes, which restarts them. `aria-pressed` carries the state;
//! the fill is a CSS transition. No pop or burst with reduced motion.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

const STYLE: &str = "@keyframes icon-button-burst{from{opacity:1;scale:var(--icon-button-from,1);translate:0 0}to{opacity:0;scale:var(--icon-button-to,1);translate:var(--icon-button-x,0) var(--icon-button-y,0)}}@keyframes icon-button-burst-again{from{opacity:1;scale:var(--icon-button-from,1);translate:0 0}to{opacity:0;scale:var(--icon-button-to,1);translate:var(--icon-button-x,0) var(--icon-button-y,0)}}@keyframes icon-button-pop{0%{scale:.4}55%{scale:1.25}100%{scale:1}}@keyframes icon-button-pop-again{0%{scale:.4}55%{scale:1.25}100%{scale:1}}";

/// Each part of the burst plays when the slot's `data-burst` flips.
const BURST: &str = "pointer-events-none absolute opacity-0 group-data-[burst=a]/icon:animate-[icon-button-burst_600ms_cubic-bezier(0.2,0.7,0.3,1)] group-data-[burst=b]/icon:animate-[icon-button-burst-again_600ms_cubic-bezier(0.2,0.7,0.3,1)] motion-reduce:hidden";

/// Where each of the six dots flies to: 20px out, 60 degrees apart, from the top.
const DOTS: [(i32, i32); 6] = [(0, -20), (17, -10), (17, 10), (0, 20), (-17, 10), (-17, -10)];

/// The icon goes in as children. The button has no text, so give it an
/// `attr:aria-label` that says what it does: Like, Bookmark.
#[component]
pub fn IconButton(
    /// Whether it's on, when you hold that.
    #[prop(optional)]
    active: Option<RwSignal<bool>>,
    /// Whether it starts on, when it keeps its own state.
    #[prop(optional)]
    default_active: bool,
    /// Called with the new state on each press.
    #[prop(optional, into)]
    on_active_change: Option<Callback<bool>>,
    /// The color of the filled icon and its burst; the primary color by default.
    #[prop(optional, into)]
    active_color: Option<String>,
    /// The pop and the burst when a press turns it on. The icon fills either way.
    #[prop(default = true)]
    animate: bool,
    /// Replays the burst on every activation, including when switching off.
    #[prop(optional)] burst_on_every_press: bool,
    #[prop(default = Variant::Ghost)] variant: Variant,
    #[prop(default = Size::Icon)] size: Size,
    /// Round, unless you turn it off.
    #[prop(default = true)]
    pill: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let on = active.unwrap_or_else(|| RwSignal::new(default_active));
    let burst = RwSignal::new(None::<&'static str>);
    let press = move |_| {
        let next = !on.get_untracked();
        if animate && (next || burst_on_every_press) {
            burst.update(|b| *b = Some(if *b == Some("a") { "b" } else { "a" }));
        }
        on.set(next);
        if let Some(cb) = on_active_change {
            cb.run(next);
        }
    };
    view! {
        <Button attr:aria-pressed=move || on.get().to_string() class=class on:click=press pill=pill size=size variant=variant press_motion=burst_on_every_press>
            <span
                aria-hidden="true"
                class="group/icon relative grid place-items-center [--icon-button-color:var(--primary)]"
                data-burst=move || burst.get()
                data-slot="icon-button-icon"
                data-state=move || if on.get() { "on" } else { "off" }
                style=active_color.map(|color| format!("--icon-button-color:{color}"))
            >
                <style>{STYLE}</style>
                <span
                    class=format!("{BURST} -inset-2 rounded-full border-2 border-(--icon-button-color) bg-[radial-gradient(circle,color-mix(in_oklch,var(--icon-button-color)_35%,transparent),transparent_70%)] [--icon-button-from:0.4] [--icon-button-to:1.5]")
                    data-slot="icon-button-ring"
                ></span>
                {DOTS
                    .map(|(x, y)| view! {
                        <span
                            class=format!("{BURST} inset-0 m-auto size-1 rounded-full bg-(--icon-button-color) [--icon-button-from:1] [--icon-button-to:0.2]")
                            data-slot="icon-button-dot"
                            style=format!("--icon-button-x:{x}px;--icon-button-y:{y}px")
                        ></span>
                    })
                    .collect_view()}
                <span
                    class="relative grid place-items-center transition-[color] duration-200 group-hover/button:text-(--icon-button-color) group-focus-visible/button:text-(--icon-button-color) group-data-[state=on]/icon:text-(--icon-button-color) motion-safe:group-data-[burst=a]/icon:animate-[icon-button-pop_450ms_cubic-bezier(0.34,1.56,0.64,1)] motion-safe:group-data-[burst=b]/icon:animate-[icon-button-pop-again_450ms_cubic-bezier(0.34,1.56,0.64,1)] [&_svg]:fill-transparent [&_svg]:transition-[fill] [&_svg]:duration-200 group-data-[state=on]/icon:[&_svg]:fill-(--icon-button-color)"
                    data-slot="icon-button-glyph"
                >
                    {children()}
                </span>
            </span>
        </Button>
    }
}
