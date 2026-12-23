//! An iPhone drawn around a screen: a flat-edged body with deep rounded
//! corners, the Dynamic Island over the top of the screen, the action and
//! volume buttons on the left edge and the side button on the right.

use super::class::merge;
use super::device_screen::screen;
use leptos::prelude::*;

/// The phone. Size it by width (`w-64`); the height follows. The screen is a
/// real box, so an image, a video or children fill it, clipped to its
/// corners and under the island.
#[component]
pub fn Iphone(
    /// What the screenshot or video shows, read by screen readers. Empty
    /// when the picture is decoration.
    #[prop(optional, into)]
    alt: String,
    /// An image that fills the screen, cropped to it from the middle.
    #[prop(optional, into)]
    src: Option<String>,
    /// A video that fills the screen, muted and looping, with a pause button.
    #[prop(optional, into)]
    video_src: Option<String>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class=merge("relative aspect-[434/882] w-full max-w-[434px]", &class) data-slot="iphone">
            <svg aria-hidden="true" class="absolute inset-0 size-full" data-slot="iphone-frame" fill="none" viewBox="0 0 434 882">
                <path class="fill-border" d="M3 170H2a1.5 1.5 0 0 0-1.5 1.5v31A1.5 1.5 0 0 0 2 204h1Z" />
                <path class="fill-border" d="M3 234H2a1.5 1.5 0 0 0-1.5 1.5v61A1.5 1.5 0 0 0 2 298h1Z" />
                <path class="fill-border" d="M3 316H2a1.5 1.5 0 0 0-1.5 1.5v61A1.5 1.5 0 0 0 2 380h1Z" />
                <path class="fill-border" d="M431 280h1a1.5 1.5 0 0 1 1.5 1.5v101a1.5 1.5 0 0 1-1.5 1.5h-1Z" />
                <rect class="fill-border" height="882" rx="72" width="428" x="3" />
                <rect class="fill-card" height="875" rx="68.5" width="421" x="6.5" y="3.5" />
                <rect class="fill-border" height="3" rx="1.5" width="80" x="177" y="8" />
            </svg>
            {screen("iphone", "absolute inset-x-[4.9539%] inset-y-[2.2109%] rounded-[14.0665%/6.5243%]", "object-cover", "bottom-4 end-4", None, alt, src, video_src, children)}
            <svg aria-hidden="true" class="pointer-events-none absolute inset-0 size-full" data-slot="iphone-island" fill="none" viewBox="0 0 434 882">
                <rect class="fill-foreground dark:fill-background" height="36" rx="18" width="124" x="155" y="31" />
                <circle class="fill-muted-foreground/30" cx="260" cy="49" r="6" />
            </svg>
        </div>
    }
}
