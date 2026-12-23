//! A macOS Safari window drawn around a screen: the three window buttons, an
//! address bar with a padlock and the page's address, and in the default
//! mode the sidebar, back, forward, share, new tab and tabs buttons.

use super::class::merge;
use super::device_screen::screen;
use leptos::prelude::*;

/// How much of the toolbar shows.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum SafariMode {
    /// The sidebar, back and forward, share, new tab and tabs buttons around the address bar.
    #[default]
    Default,
    /// The window buttons and the address bar.
    Simple,
}

fn icon(d: &'static str, class: &'static str) -> impl IntoView {
    view! { <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class=class><path d=d /></svg> }
}

/// The window. The toolbar is a picture, hidden from assistive tech; the
/// screen below is a real box, so an image, a video or any children fill it.
/// It mirrors in right-to-left pages, and a narrow window drops the side
/// buttons (a container query).
#[component]
pub fn Safari(
    /// What the screenshot or video shows, read by screen readers. Empty
    /// when the picture is decoration.
    #[prop(optional, into)]
    alt: String,
    #[prop(optional)] mode: SafariMode,
    /// The screen's width divided by its height; a picture of another shape
    /// is cropped to it, keeping its top.
    #[prop(default = 1.6)]
    ratio: f64,
    #[prop(optional, into)] src: Option<String>,
    /// The address in the address bar, after a padlock.
    #[prop(optional, into)]
    url: Option<String>,
    /// A video that fills the screen, muted and looping, with a pause button.
    #[prop(optional, into)]
    video_src: Option<String>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let full = mode == SafariMode::Default;
    const ICON: &str = "size-4 shrink-0";
    view! {
        <div
            class=merge("@container/safari flex w-full flex-col overflow-hidden rounded-[14px] border bg-card shadow-xs/5", &class)
            data-mode=if full { "default" } else { "simple" }
            data-slot="safari"
        >
            <div aria-hidden="true" class="flex h-11 shrink-0 items-center gap-3 border-b px-3.5 text-muted-foreground @md/safari:gap-4" data-slot="safari-toolbar">
                <div class="flex shrink-0 gap-2" data-slot="safari-controls">
                    <span class="size-3 rounded-full bg-foreground/12"></span>
                    <span class="size-3 rounded-full bg-foreground/12"></span>
                    <span class="size-3 rounded-full bg-foreground/12"></span>
                </div>
                {full.then(|| view! {
                    <div class="hidden shrink-0 items-center gap-3 @md/safari:flex">
                        {icon("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2zM9 3v18", "size-4 shrink-0 rtl:-scale-x-100")}
                        {icon("M0 0m15 18-6-6 6-6", "ms-1 size-4 shrink-0 rtl:-scale-x-100")}
                        {icon("M0 0m9 18 6-6-6-6", "size-4 shrink-0 opacity-50 rtl:-scale-x-100")}
                    </div>
                })}
                <div class="flex min-w-0 flex-1 items-center justify-center gap-2">
                    {full.then(|| icon("M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1zM12 22V2", "hidden size-4 shrink-0 @md/safari:block"))}
                    <div
                        class=format!("relative flex h-7 w-full min-w-0 max-w-md items-center justify-center gap-1.5 rounded-md bg-muted text-xs {}", if full { "px-7" } else { "px-3" })
                        data-slot="safari-address"
                    >
                        {url.map(|url| view! {
                            {icon("M5 11h14a2 2 0 0 1 2 2v7a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-7a2 2 0 0 1 2 -2zM7 11V7a5 5 0 0 1 10 0v4", "size-3 shrink-0")}
                            <span class="truncate" dir="ltr">{url}</span>
                        })}
                        {full.then(|| icon("M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8M21 3v5h-5", "absolute end-2.5 size-3"))}
                    </div>
                </div>
                {if full {
                    view! {
                        <div class="hidden shrink-0 items-center gap-3 @md/safari:flex">
                            {icon("M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8M16 6L12 2L8 6M12 2L12 15", ICON)}
                            {icon("M5 12h14M12 5v14", ICON)}
                            {icon("M10 8h10a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-10a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2zM4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2", ICON)}
                        </div>
                    }
                    .into_any()
                } else {
                    view! { <span class="hidden w-13 shrink-0 @sm/safari:block"></span> }.into_any()
                }}
            </div>
            {screen("safari", "relative aspect-(--safari-ratio)", "object-cover object-top", "bottom-3 end-3", Some(format!("--safari-ratio:{ratio}")), alt, src, video_src, children)}
        </div>
    }
}
