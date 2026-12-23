use crate::site::Doc;
use crate::ui::safari::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "safari",
    group: "Media",
    title: "Safari",
    icon: crate::icons::NAV_SAFARI,
    summary: "A Safari window to frame a website screenshot, a screen recording or a live page, with the URL you choose, in your theme's colors.",
    intro: "The Safari component draws a macOS browser window around a screen: three window buttons, an address bar with a padlock and the URL you pass, and in its default mode the toolbar buttons either side. The screen takes a screenshot, a recording or a live page in your own markup, at the shape you set with `ratio`. Use it to present a website or web app in a hero, a changelog or a case study. For a mobile app, frame it in an iPhone or an Android phone instead.",
    file: "src/ui/safari.rs",
    source: include_str!("../ui/safari.rs"),
    depends: &[],
    extra_files: &[("src/ui/device_screen.rs", include_str!("../ui/device_screen.rs")), ("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::FULL_WEB],
    usage: r#"use crate::ui::safari::Safari;

view! { <Safari alt="The pricing page with three plans" src="/screens/pricing.png" url="acme.com/pricing" /> }"#,
    a11y: "The toolbar is a picture marked aria-hidden, address included, and none of its buttons can be focused or pressed. When the URL matters, say it in `alt` or in the text beside the window. `alt` becomes the screenshot's alt, or the recording's aria-label when there is one, which leaves a screenshot under it marked as decoration, as an empty alt does. A live page passed as children is ordinary content, read aloud and reached with Tab. When it is only an illustration, add `attr:inert` to the window to take it out of both. A recording gets a Pause video button that takes focus, or under reduced motion its own controls.",
    keys: &[],
    demos: &[
        ("simple", "Simple", "`mode` set to Simple keeps the three window buttons and the address bar, here reading shadcn.io/templates, and drops the sidebar, navigation, share and tab buttons. The quieter toolbar suits a small window, or a screenshot that should hold the eye. In a hero, the default mode's fuller toolbar reads as a browser at a glance."),
        ("video", "Video", "A short clip from a black-and-white film plays through `video_src`, muted and looping, under the address shadcn.io/templates/meeting-iq, in a screen with a `ratio` of 16 by 9. It is cropped like a screenshot, keeping its top edge, and under reduced motion it waits with its controls showing. Set `ratio` to the recording's own shape and none of it is cut."),
        ("page", "Page", "Children fill the screen with a small landing page for Northwind at localhost:3000: a header, a public beta badge, a heading, a line of copy and a Get started button, all in theme tokens. Use it when the product is the page itself and its text should stay live in both themes. The screen keeps its ratio, so content taller than it is cut off at the bottom."),
        ("ratio", "Ratio", "Two simple windows with landscape photos, one at a `ratio` of 4 by 3 and one at 21 by 9, side by side on a wide screen and stacked on a phone. The toolbar stays the same height whatever the shape, as in a real window. Set `ratio` to your screenshot's width over its height and the whole capture shows."),
    ],
    demo_source: include_str!("safari.rs"),
    render,
    api: &[(
        "Safari",
        &[
            ("alt", "String", "\"\"", "What the screen shows, read by screen readers. Empty when it's decoration."),
            ("mode", "SafariMode", "Default", "Default shows the full toolbar; Simple keeps the window buttons and the address bar."),
            ("ratio", "f64", "1.6", "The screen's width over its height."),
            ("src", "Option<String>", "None", "An image that fills the screen, cropped from the top."),
            ("url", "Option<String>", "None", "The address in the address bar, without the scheme."),
            ("video_src", "Option<String>", "None", "A video that fills the screen, muted and looping, with a pause button."),
            ("class", "String", "\"\"", "Extra classes, such as a width."),
            ("children", "Option<Children>", "None", "A live page, painted over the image or video."),
        ],
    )],
};

demos!(hero, simple, video, page, ratio);

// <hero>
fn hero() -> impl IntoView {
    view! { <Safari alt="An abstract wallpaper of soft, folded color" class="max-w-3xl" src="https://images.unsplash.com/photo-1618005182384-a83a8bd57fbe?w=1600&h=1000&fit=crop" url="shadcn.io" /> }
}
// </hero>

// <simple>
fn simple() -> impl IntoView {
    view! {
        <Safari
            alt="Snowy peaks above a sea of clouds at dusk"
            class="max-w-3xl"
            mode=SafariMode::Simple
            src="https://images.unsplash.com/photo-1506905925346-21bda4d32df4?w=1600&h=1000&fit=crop"
            url="shadcn.io/templates"
        />
    }
}
// </simple>

// <video>
fn video() -> impl IntoView {
    view! {
        <Safari
            alt="A black-and-white film scene of a woman in a hat chatting with switchboard operators"
            class="max-w-3xl"
            ratio=16.0 / 9.0
            url="shadcn.io/templates/meeting-iq"
            video_src="https://interactive-examples.mdn.mozilla.net/media/cc0-videos/friday.mp4"
        />
    }
}
// </video>

// <page>
fn page() -> impl IntoView {
    view! {
        <Safari class="max-w-3xl" url="localhost:3000">
            <div class="flex h-full flex-col bg-background">
                <div class="flex items-center justify-between border-b px-6 py-3">
                    <span class="flex items-center gap-2 text-sm font-semibold">
                        <span class="size-5 rounded-md bg-primary"></span>
                        "Northwind"
                    </span>
                    <span class="hidden gap-5 text-xs text-muted-foreground sm:flex">
                        {["Product", "Pricing", "Docs"].map(|link| view! { <span>{link}</span> }).collect_view()}
                    </span>
                </div>
                <div class="flex flex-1 flex-col items-center justify-center gap-4 px-6 text-center">
                    <span class="flex items-center gap-1.5 rounded-full border px-3 py-1 text-xs text-muted-foreground">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-3"><path d=crate::icons::SPARKLES /></svg>
                        "Now in public beta"
                    </span>
                    <p class="max-w-md text-balance text-2xl font-semibold tracking-tight sm:text-4xl">"Ship the page before the coffee cools"</p>
                    <p class="max-w-sm text-balance text-sm text-muted-foreground">"Your app, running live inside the window, not a screenshot of it."</p>
                    <span class="flex items-center gap-1.5 rounded-md bg-primary px-3.5 py-2 text-sm font-medium text-primary-foreground">
                        "Get started"
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-4 rtl:-scale-x-100"><path d=crate::icons::ARROW_RIGHT /></svg>
                    </span>
                </div>
            </div>
        </Safari>
    }
}
// </page>

// <ratio>
fn ratio() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-3xl flex-col items-center gap-6 sm:flex-row sm:items-end">
            <Safari
                alt="A turquoise lake under limestone peaks"
                class="sm:flex-1"
                mode=SafariMode::Simple
                ratio=4.0 / 3.0
                src="https://images.unsplash.com/photo-1501785888041-af3ef285b470?w=1200&h=900&fit=crop"
                url="shadcn.io"
            />
            <Safari
                alt="A climber on a ridge above a misty valley"
                class="sm:flex-[1.4]"
                mode=SafariMode::Simple
                ratio=21.0 / 9.0
                src="https://images.unsplash.com/photo-1469474968028-56623f02e42e?w=1600&h=690&fit=crop"
                url="shadcn.io"
            />
        </div>
    }
}
// </ratio>
