use crate::icons;
use crate::site::Doc;
use crate::ui::android::Android;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "android",
    group: "Media",
    title: "Android",
    icon: crate::icons::NAV_ANDROID,
    summary: "An Android phone frame for an app screenshot, a screen recording or a screen built in markup, drawn in your theme's colors.",
    intro: "The Android component draws a phone around the screen you want to show: a screenshot, a screen recording, or a screen laid out in your own markup. The body is an SVG in your theme's colors, with a punch-hole camera and two keys on its right edge, and it scales with the width you give it. Reach for it in a landing page hero, or beside a feature a screenshot explains best. For an iOS app, use iPhone. A website reads better in a browser window, which Safari draws.",
    file: "src/ui/android.rs",
    source: include_str!("../ui/android.rs"),
    depends: &[],
    extra_files: &[("src/ui/device_screen.rs", include_str!("../ui/device_screen.rs")), ("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::FULL_WEB],
    usage: r#"use crate::ui::android::Android;

view! { <Android alt="The home screen of the app" class="w-64" src="/screens/home.png" /> }"#,
    a11y: "The drawn body and the camera are SVGs marked aria-hidden, so a screen reader meets only the screen. Your `alt` becomes the screenshot's alt, or the video's aria-label when there is one, and a still under the video is then marked as decoration. Describe what the screen shows, such as a cart with two items, or leave `alt` empty when the text beside the phone already says it. A screen built from children is read like any other markup, so when it is only an illustration, add `attr:inert` to the phone to hide it and keep its links out of the tab order. A video gets a Pause video button that takes focus, or under reduced motion its own controls.",
    keys: &[],
    demos: &[
        ("video", "Video", "A short time-lapse of a red flower opening plays on the screen through `video_src`, muted, looping and cropped to fill it, with a pause button on hover. Under reduced motion it waits with its controls showing instead. Use a recording when the point is motion, such as a pull to refresh or a swipe through onboarding, and keep it small."),
        ("app", "App", "The screen here is markup: a status bar, the date, a card for a design review starting in 25 minutes, and three tasks with their times. Every color is a theme token, so the screen turns dark with the page. Build the screen this way when its text should stay sharp and change with the language. At w-72 the phone is 288px wide and the screen about 271px."),
        ("sizes", "Sizes", "Three phones at w-24, w-36 and w-48, lined up along their bottom edges, each with a different image on screen. A width class is all a phone needs, since its height, keys and camera scale from it. The small sizes suit a row of screens in a feature grid, where each phone illustrates one step."),
    ],
    demo_source: include_str!("android.rs"),
    render,
    api: &[(
        "Android",
        &[
            ("alt", "String", "\"\"", "What the screen shows, read by screen readers. Empty when it's decoration."),
            ("src", "Option<String>", "None", "An image that fills the screen, cropped from the middle."),
            ("video_src", "Option<String>", "None", "A video that fills the screen, muted and looping, with a pause button."),
            ("class", "String", "\"\"", "Extra classes, such as a width."),
            ("children", "Option<Children>", "None", "A screen in markup, painted over the image or video."),
        ],
    )],
};

demos!(hero, video, app, sizes);

fn glyph(d: &'static str, class: &'static str) -> impl IntoView {
    view! { <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class=class><path d=d /></svg> }
}

// <hero>
fn hero() -> impl IntoView {
    view! { <Android alt="An abstract wallpaper of soft, folded color" class="w-64" src="https://images.unsplash.com/photo-1618005182384-a83a8bd57fbe?w=800&h=1600&fit=crop" /> }
}
// </hero>

// <video>
fn video() -> impl IntoView {
    view! { <Android alt="A red flower bud opening, in time-lapse" class="w-64" video_src="https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4" /> }
}
// </video>

// <app>
fn app() -> impl IntoView {
    let tasks = [(icons::CALENDAR, "10:00", "Design review"), (icons::PLANE, "13:45", "Flight to Lisbon"), (icons::CIRCLE_CHECK, "18:30", "Pack the charger")];
    view! {
        <Android class="w-72">
            <div class="flex h-full flex-col bg-background text-foreground">
                <div class="flex items-center justify-between px-7 pt-3.5 text-[11px] font-medium tabular-nums">
                    <span>"9:30"</span>
                    <span class="flex items-center gap-1">
                        {glyph(icons::SIGNAL, "size-3")}
                        {glyph(icons::WIFI, "size-3")}
                        {glyph(icons::BATTERY_FULL, "size-3.5")}
                    </span>
                </div>
                <div class="flex flex-1 flex-col gap-5 px-5 pt-8">
                    <div class="flex flex-col gap-1">
                        <p class="text-xs text-muted-foreground">"Thursday, 12 June"</p>
                        <p class="text-2xl font-semibold tracking-tight">"Today"</p>
                    </div>
                    <div class="flex flex-col gap-3 rounded-[26px] bg-primary p-4 text-primary-foreground">
                        <p class="text-xs opacity-80">"Next up, in 25 minutes"</p>
                        <p class="text-lg font-semibold leading-tight">"Design review with the mobile team"</p>
                        <span class="h-1.5 overflow-hidden rounded-full bg-primary-foreground/25">
                            <span class="block h-full w-2/3 rounded-full bg-primary-foreground"></span>
                        </span>
                    </div>
                    <ul class="flex flex-col gap-2">
                        {tasks
                            .map(|(icon, time, title)| view! {
                                <li class="flex items-center gap-3 rounded-[18px] bg-muted px-3 py-2.5">
                                    <span class="flex size-8 shrink-0 items-center justify-center rounded-full bg-background">{glyph(icon, "size-4")}</span>
                                    <span class="min-w-0 flex-1 truncate text-sm font-medium">{title}</span>
                                    <span class="text-xs tabular-nums text-muted-foreground">{time}</span>
                                </li>
                            })
                            .collect_view()}
                    </ul>
                </div>
                <span class="mx-auto mb-2.5 h-1 w-24 rounded-full bg-foreground/40"></span>
            </div>
        </Android>
    }
}
// </app>

// <sizes>
fn sizes() -> impl IntoView {
    view! {
        <div class="flex items-end justify-center gap-6">
            <Android class="w-24" src="https://images.unsplash.com/photo-1614850523459-c2f4c699c52e?w=400&h=880&fit=crop" />
            <Android class="w-36" src="https://images.unsplash.com/photo-1579546929518-9e396f3cc809?w=600&h=1300&fit=crop" />
            <Android class="w-48" src="https://images.unsplash.com/photo-1620641788421-7a1c342ea42e?w=800&h=1740&fit=crop" />
        </div>
    }
}
// </sizes>
