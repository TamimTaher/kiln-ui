//! The screen inside a device mockup, shared by iPhone, Android and Safari: an image,
//! a muted looping video with a pause button, and your children over them.

use leptos::html::Video;
use leptos::prelude::*;

/// The screen box, clipped to its corners. The image and the video sit below
/// its own layer, so children paint over them whether or not they're
/// positioned.
/// `class` places the box, `fit` crops the picture (`object-cover`, with
/// `object-top` to keep its top edge), and `corner` places the pause button.
#[allow(clippy::too_many_arguments)]
pub(super) fn screen(
    slot: &'static str,
    class: &'static str,
    fit: &'static str,
    corner: &'static str,
    style: Option<String>,
    alt: String,
    src: Option<String>,
    video_src: Option<String>,
    children: Option<Children>,
) -> impl IntoView {
    let video = NodeRef::<Video>::new();
    // Paused until it plays: a refused autoplay leaves the play button showing.
    let paused = RwSignal::new(true);
    let has_video = video_src.is_some();
    // Played from here rather than by `autoplay`: under reduced motion it
    // waits with its controls showing.
    Effect::new(move |_| {
        let Some(v) = video.get() else { return };
        v.set_attribute("playsinline", "").ok();
        if window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches()) {
            v.set_controls(true);
            return;
        }
        v.set_muted(true);
        let _ = v.play();
    });
    let toggle = move |_| {
        let Some(v) = video.get_untracked() else { return };
        if v.paused() {
            let _ = v.play();
        } else {
            let _ = v.pause();
        }
    };
    let img_alt = if has_video { String::new() } else { alt.clone() };
    let video_label = (!alt.is_empty()).then_some(alt);
    view! {
        <div class=format!("group/screen isolate overflow-hidden bg-muted {class}") data-slot=format!("{slot}-screen") style=style>
            {src.map(|src| view! { <img alt=img_alt class=format!("absolute inset-0 -z-10 size-full {fit}") src=src /> })}
            {video_src.map(|vs| view! {
                <video
                    node_ref=video
                    aria-label=video_label
                    class=format!("absolute inset-0 -z-10 size-full {fit}")
                    loop
                    muted
                    on:pause=move |_| paused.set(true)
                    on:play=move |_| paused.set(false)
                    preload="metadata"
                    src=vs
                ></video>
            })}
            {children.map(|c| c())}
            {has_video.then(|| view! {
                <button
                    type="button"
                    aria-label=move || if paused.get() { "Play video" } else { "Pause video" }
                    class=format!("absolute {corner} flex size-8 items-center justify-center rounded-full bg-background/80 text-foreground opacity-0 shadow-xs outline-none backdrop-blur-sm transition-opacity group-hover/screen:opacity-100 pointer-coarse:opacity-100 focus-visible:opacity-100 focus-visible:ring-[3px] focus-visible:ring-ring/50 data-paused:opacity-100 motion-reduce:hidden")
                    data-paused=move || paused.get().then_some("")
                    data-slot=format!("{slot}-video-toggle")
                    on:click=toggle
                >
                    <svg aria-hidden="true" class="size-3.5" fill="currentColor" viewBox="0 0 24 24">
                        <path d=move || if paused.get() {
                            "M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z"
                        } else {
                            "M6 3h3a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1Zm9 0h3a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1Z"
                        } />
                    </svg>
                </button>
            })}
        </div>
    }
}
