//! A card that lies back when hovered, as if a pin had been dropped on it: a
//! line of light rises from its middle to a label, and rings spread on the
//! ground around it. With `href` the whole card is one link.

use super::class::merge;
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const STYLE: &str = "@keyframes pin-3d-ring{0%{opacity:0;scale:0}33%{opacity:1}66%{opacity:.5}100%{opacity:0;scale:1}}";

/// The rings on the ground: when each starts its 6 s, and its size held still.
const RINGS: [(&str, f64); 3] = [("0s", 0.35), ("-2s", 0.65), ("-4s", 0.95)];

/// The card. The tilt is a CSS transition and the rings a CSS animation that
/// runs only while the card is hovered or its link has keyboard focus. With
/// reduced motion the card stays upright and the rings hold still.
#[component]
pub fn Pin3D(
    /// Where the card goes. With it, the whole card is one link, named by
    /// `title` (by the card's own text when there's no title).
    #[prop(optional, into)]
    href: Option<String>,
    /// The link's `rel`, such as `noopener noreferrer`.
    #[prop(optional, into)]
    rel: Option<String>,
    /// Where the link opens, such as `_blank`.
    #[prop(optional, into)]
    target: Option<String>,
    /// The label on the pin, shown above the card while it's hovered.
    #[prop(optional, into)]
    title: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let card_id = format!("pin-3d-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let label = title.clone();
    view! {
        <div class=merge("group/pin-3d relative isolate grid pt-12", &class) data-slot="pin-3d">
            <style>{STYLE}</style>
            {match href {
                Some(href) => view! {
                    <a
                        // Without a title, the card's own text names the link.
                        aria-labelledby=title.is_none().then(|| card_id.clone())
                        class="absolute inset-x-0 bottom-0 top-12 z-30 rounded-[18px] outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
                        data-slot="pin-3d-link"
                        href=href
                        rel=rel
                        target=target
                    >
                        <span class="sr-only">{title.clone()}</span>
                    </a>
                }
                .into_any(),
                // The pin's label is decoration (hidden below): this is what it says.
                None => title.clone().map(|t| view! { <span class="sr-only">{t}</span> }).into_any(),
            }}
            <div class="perspective-[1000px]" data-slot="pin-3d-scene">
                <div
                    class="relative overflow-hidden rounded-[18px] border bg-card p-4 text-foreground shadow-lg transition-[transform,scale,border-color] duration-700 ease-out group-hover/pin-3d:border-foreground/20 group-has-focus-visible/pin-3d:border-foreground/20 motion-safe:group-hover/pin-3d:scale-80 motion-safe:group-hover/pin-3d:rotate-x-40 motion-safe:group-has-focus-visible/pin-3d:scale-80 motion-safe:group-has-focus-visible/pin-3d:rotate-x-40"
                    data-slot="pin-3d-card"
                    id=card_id
                >
                    {children()}
                </div>
            </div>
            <div
                aria-hidden="true"
                class="pointer-events-none absolute inset-0 z-20 opacity-0 transition-opacity duration-500 group-hover/pin-3d:opacity-100 group-has-focus-visible/pin-3d:opacity-100"
                data-slot="pin-3d-perspective"
            >
                {label.map(|t| view! {
                    <div class="absolute inset-x-0 top-0 flex justify-center">
                        <span class="relative rounded-full bg-foreground px-4 py-1 text-xs font-medium text-background ring-1 ring-foreground/10" data-slot="pin-3d-label">
                            {t}
                            <span class="absolute inset-x-4 -bottom-px h-px bg-linear-to-r from-primary/0 via-primary to-primary/0"></span>
                        </span>
                    </div>
                })}
                <div class="absolute inset-x-0 bottom-0 top-12 perspective-[1000px]">
                    <div class="absolute inset-0 grid rotate-x-70 place-items-center" data-slot="pin-3d-rings">
                        {RINGS
                            .map(|(delay, still)| view! {
                                <div
                                    class="size-45 rounded-full bg-primary/10 opacity-0 shadow-[0_8px_16px_--alpha(var(--color-foreground)/20%)] [grid-area:1/1] motion-safe:[animation:pin-3d-ring_6s_linear_infinite] motion-safe:[animation-play-state:paused] motion-safe:group-has-focus-visible/pin-3d:[animation-play-state:running] motion-safe:group-hover/pin-3d:[animation-play-state:running] motion-reduce:scale-(--pin-3d-ring-still) motion-reduce:opacity-60"
                                    style=format!("--pin-3d-ring-still:{still};animation-delay:{delay}")
                                ></div>
                            })
                            .collect_view()}
                    </div>
                    <div class="absolute inset-x-0 -top-5 bottom-1/2 flex justify-center" data-slot="pin-3d-line">
                        <span class="h-full w-px origin-bottom bg-linear-to-b from-transparent to-primary blur-[2px] transition-transform duration-700 group-hover/pin-3d:scale-y-100 group-has-focus-visible/pin-3d:scale-y-100 motion-safe:scale-y-50"></span>
                        <span class="absolute h-full w-px origin-bottom bg-linear-to-b from-transparent to-primary transition-transform duration-700 group-hover/pin-3d:scale-y-100 group-has-focus-visible/pin-3d:scale-y-100 motion-safe:scale-y-50"></span>
                        <span class="absolute -bottom-0.5 size-1 rounded-full bg-primary blur-[3px]"></span>
                        <span class="absolute -bottom-px size-0.5 rounded-full bg-primary-foreground"></span>
                    </div>
                </div>
            </div>
        </div>
    }
}
