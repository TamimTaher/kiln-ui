//! An Android phone drawn around a screen: a body in your theme's colors,
//! a punch-hole camera and two keys on its right edge.

use super::class::merge;
use super::device_screen::screen;
use leptos::prelude::*;

/// The phone. Size it by width (`w-64`); the height follows. The screen is a
/// real box, so an image, a video or children fill it, clipped to its
/// corners and under the camera.
#[component]
pub fn Android(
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
        <div class=merge("relative aspect-[382/830] w-full max-w-[382px]", &class) data-slot="android">
            <svg aria-hidden="true" class="absolute inset-0 size-full" data-slot="android-frame" fill="none" viewBox="0 0 382 830">
                <path class="fill-border" d="M380 153h.5a1.5 1.5 0 0 1 1.5 1.5v95a1.5 1.5 0 0 1-1.5 1.5h-.5Z" />
                <path class="fill-border" d="M380 301h.5a1.5 1.5 0 0 1 1.5 1.5v49a1.5 1.5 0 0 1-1.5 1.5h-.5Z" />
                <rect class="fill-border" height="830" rx="44" width="378" x="2" />
                <rect class="fill-card" height="825" rx="41.5" width="373" x="4.5" y="2.5" />
            </svg>
            {screen("android", "absolute inset-x-[2.8796%] inset-y-[1.8072%] rounded-[8.8889%/4%]", "object-cover", "bottom-4 end-4", None, alt, src, video_src, children)}
            <svg aria-hidden="true" class="pointer-events-none absolute inset-0 size-full" data-slot="android-camera" fill="none" viewBox="0 0 382 830">
                <circle class="fill-foreground dark:fill-background" cx="191" cy="33" r="7" />
                <circle class="fill-muted-foreground/40" cx="191" cy="33" r="2.5" />
            </svg>
        </div>
    }
}
