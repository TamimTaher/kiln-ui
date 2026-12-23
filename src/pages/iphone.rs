use crate::icons;
use crate::site::Doc;
use crate::ui::iphone::Iphone;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "iphone",
    group: "Media",
    title: "iPhone",
    icon: crate::icons::NAV_IPHONE,
    summary: "An iPhone frame with the Dynamic Island over its screen, for app screenshots, screen recordings or live markup, in theme colors.",
    intro: "The component draws an iPhone around your screen, with flat edges, deep rounded corners, buttons on both sides and the Dynamic Island over the top of the display. Fill it with a screenshot, a screen recording or a screen built in your own markup, and it scales with the width you set. Use it wherever an iOS app needs to be seen in place, from a hero to a release note. For an Android app, use Android. A website belongs in Safari.",
    file: "src/ui/iphone.rs",
    source: include_str!("../ui/iphone.rs"),
    depends: &[],
    extra_files: &[("src/ui/device_screen.rs", include_str!("../ui/device_screen.rs")), ("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::FULL_WEB],
    usage: r#"use crate::ui::iphone::Iphone;

view! { <Iphone alt="The home screen of the app" class="w-64" src="/screens/home.png" /> }"#,
    a11y: "Everything drawn, the body, its buttons and the island, is an SVG marked aria-hidden, so assistive tech meets only the screen. The `alt` you pass labels it: it becomes the image's alt, or the video's aria-label when there is a recording, and a still under the recording is then marked as decoration. Say what the screen shows, such as a booking confirmation, or leave `alt` empty when the copy next to the phone already says it. Markup you pass as children is read in full and its links take focus, so when that screen is only an illustration, add `attr:inert` to the phone. A recording gets a Pause video button that takes focus, or under reduced motion its own controls.",
    keys: &[],
    demos: &[
        ("video", "Video", "A time-lapse of a red flower opening plays through `video_src`, muted, looping and cropped to the screen, with the Dynamic Island over its top and a pause button on hover. Under reduced motion it waits with its controls showing. Pick a recording for something a still can't show, such as a sheet sliding up, and keep the file small."),
        ("lock_screen", "Lock screen", "A mountain photo as `src`, with children over it: a status bar either side of the island, the date, a large 9:41, a message from Maya, and two shortcuts. Children paint above the picture without a position of their own. Use this pairing to show a notification or a widget on a real wallpaper, and give text over a photo a shadow or a dark backing, as here."),
        ("sizes", "Sizes", "Three iPhones at w-24, w-36 and w-48, aligned at the bottom, each with a different image on screen. The width class is the only size each one gets, and the body, the four buttons and the island scale from it. A small phone fits beside a feature's description, and a large one suits the center of a hero."),
    ],
    demo_source: include_str!("iphone.rs"),
    render,
    api: &[(
        "Iphone",
        &[
            ("alt", "String", "\"\"", "What the screen shows, read by screen readers. Empty when it's decoration."),
            ("src", "Option<String>", "None", "An image that fills the screen, cropped from the middle."),
            ("video_src", "Option<String>", "None", "A video that fills the screen, muted and looping, with a pause button."),
            ("class", "String", "\"\"", "Extra classes, such as a width."),
            ("children", "Option<Children>", "None", "A screen in markup, painted over the image or video."),
        ],
    )],
};

demos!(hero, video, lock_screen, sizes);

fn glyph(d: &'static str, class: &'static str) -> impl IntoView {
    view! { <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class=class><path d=d /></svg> }
}

// <hero>
fn hero() -> impl IntoView {
    view! { <Iphone alt="An abstract wallpaper of soft, folded color" class="w-64" src="https://images.unsplash.com/photo-1618005182384-a83a8bd57fbe?w=800&h=1600&fit=crop" /> }
}
// </hero>

// <video>
fn video() -> impl IntoView {
    view! { <Iphone alt="A red flower bud opening, in time-lapse" class="w-64" video_src="https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4" /> }
}
// </video>

// <lock_screen>
fn lock_screen() -> impl IntoView {
    view! {
        <Iphone class="w-72" src="https://images.unsplash.com/photo-1506905925346-21bda4d32df4?w=800&h=1600&fit=crop">
            <div class="flex h-full flex-col text-white">
                <div class="flex items-center justify-between px-7 pt-4 text-xs font-semibold tabular-nums">
                    <span class="w-14 text-center">"9:41"</span>
                    <span class="flex w-14 items-center justify-center gap-1">
                        {glyph(icons::SIGNAL, "size-3")}
                        {glyph(icons::WIFI, "size-3")}
                        {glyph(icons::BATTERY_FULL, "size-4")}
                    </span>
                </div>
                <div class="mt-10 flex flex-col items-center gap-1 text-shadow-xs">
                    <p class="text-sm font-medium">"Thursday, 12 June"</p>
                    <p class="text-7xl font-semibold tabular-nums tracking-tight">"9:41"</p>
                </div>
                <div class="mt-auto flex flex-col gap-6 px-3 pb-8">
                    <div class="flex items-start gap-2.5 rounded-[26px] bg-black/35 p-3 backdrop-blur-md">
                        <span class="flex size-8 shrink-0 items-center justify-center rounded-[10px] bg-white/90 text-black">{glyph(icons::MESSAGE_CIRCLE, "size-4")}</span>
                        <span class="flex min-w-0 flex-1 flex-col text-xs">
                            <span class="flex justify-between gap-2">
                                <span class="font-semibold">"Maya"</span>
                                <span class="text-white/70">"now"</span>
                            </span>
                            <span class="truncate text-white/90">"Made it to the summit. The view is unreal."</span>
                        </span>
                    </div>
                    <div class="flex justify-between px-6">
                        <span class="flex size-11 items-center justify-center rounded-full bg-black/35 backdrop-blur-md">{glyph(icons::FLASHLIGHT, "size-5")}</span>
                        <span class="flex size-11 items-center justify-center rounded-full bg-black/35 backdrop-blur-md">{glyph(icons::CAMERA, "size-5")}</span>
                    </div>
                </div>
            </div>
        </Iphone>
    }
}
// </lock_screen>

// <sizes>
fn sizes() -> impl IntoView {
    view! {
        <div class="flex items-end justify-center gap-6">
            <Iphone class="w-24" src="https://images.unsplash.com/photo-1557683316-973673baf926?w=400&h=820&fit=crop" />
            <Iphone class="w-36" src="https://images.unsplash.com/photo-1604076913837-52ab5629fba9?w=600&h=1220&fit=crop" />
            <Iphone class="w-48" src="https://images.unsplash.com/photo-1635776062127-d379bfcba9f8?w=800&h=1630&fit=crop" />
        </div>
    }
}
// </sizes>
