use crate::site::Doc;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "shimmer",
    group: "Utilities",
    title: "Shimmer",
    icon: crate::icons::NAV_SHIMMER,
    summary: "A band of light that sweeps across a line of text while the work behind it runs, when the label should look in progress.",
    intro: "Shimmer sweeps a band of light across a line of text and loops until the class comes off. Use it on a status line while an answer streams or a tool runs, such as Thinking or Reading 4 files. It's a set of Tailwind utilities, not a component, so it goes on any element that holds text; the highlight is built from currentColor, so muted text gets a muted highlight and it brightens in dark mode.",
    file: "src/ui/shimmer.css",
    source: include_str!("../ui/shimmer.css"),
    depends: &[],
    extra_files: &[],
    crates: &[],
    usage: r#"// Import src/ui/shimmer.css from your Tailwind entry, then:
view! { <p class="shimmer text-sm text-muted-foreground">"Generating response…"</p> }"#,
    a11y: "The sweep is paint only, so a screen reader reads the text as it is. Put role=\"status\" on the line when its words change, so the change is announced; the motion itself announces nothing. Under reduced motion the text is plain and still.",
    keys: &[],
    demos: &[
        ("color", "Color", "shimmer-color-blue-500/60, a theme color at 60%, and shimmer-color-[#378ADD], any color. Set one when the default highlight is too faint on your text, and keep the text readable on its own."),
        ("duration", "Duration", "The default two-second sweep next to shimmer-duration-1000. A fast sweep reads as urgent, so keep the default for a status that may stay up a while."),
        ("spread", "Spread", "shimmer-spread-4 and shimmer-spread-24: a narrow glint and a wide band, on the spacing scale; shimmer-spread-[5rem] takes any length."),
        ("angle", "Angle", "The default 20° tilt next to shimmer-angle-45. The angle shows more on large text."),
        ("once", "Once", "One 1.1-second sweep from shimmer-once with shimmer-duration-1100, then the text rests. Replay mounts the line again to restart it. Use it as a finish when a response is done."),
        ("none", "None", "shimmer md:shimmer-none sweeps on a narrow screen and stops from md up. shimmer-none wins in any class order, so a state such as data-[done]:shimmer-none can turn it off."),
        ("rtl", "RTL", "An English line with dir=\"ltr\" and an Arabic one with dir=\"rtl\": the sweep follows the reading direction with no extra class. shimmer-reverse flips it by hand."),
    ],
    demo_source: include_str!("shimmer.rs"),
    render,
    api: &[(
        "Shimmer",
        &[
            ("shimmer", "class", "—", "Paints the text with a gradient and sweeps it, on a loop."),
            ("shimmer-once", "class", "—", "One sweep, then stops."),
            ("shimmer-reverse", "class", "—", "Sweeps the other way."),
            ("shimmer-none", "class", "—", "Turns it off, in any class order."),
            ("shimmer-color-*", "class", "currentColor", "The highlight: a theme color with /opacity, or [any]."),
            ("shimmer-duration-*", "class", "2000", "One sweep, in milliseconds."),
            ("shimmer-spread-*", "class", "calc(3ch + 40px)", "The band's width."),
            ("shimmer-angle-*", "class", "20", "The band's tilt, in degrees."),
        ],
    )],
};

demos!(hero, color, duration, spread, angle, once, none, rtl);

const LINE: &str = "Generating response…";

// <hero>
fn hero() -> impl IntoView {
    view! { <p class="shimmer text-sm text-muted-foreground">{LINE}</p> }
}
// </hero>

// <color>
fn color() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-2 text-sm text-muted-foreground">
            <p class="shimmer shimmer-color-blue-500/60">{LINE}</p>
            <p class="shimmer shimmer-color-[#378ADD]">{LINE}</p>
        </div>
    }
}
// </color>

// <duration>
fn duration() -> impl IntoView {
    view! {
        <div class="mx-auto grid w-full max-w-lg gap-6 text-center text-sm text-muted-foreground sm:grid-cols-2">
            <div class="flex flex-col gap-3">
                <p class="shimmer">{LINE}</p>
                <p class="font-mono text-xs">"shimmer"</p>
            </div>
            <div class="flex flex-col gap-3">
                <p class="shimmer shimmer-duration-1000">{LINE}</p>
                <p class="font-mono text-xs">"shimmer-duration-1000"</p>
            </div>
        </div>
    }
}
// </duration>

// <spread>
fn spread() -> impl IntoView {
    view! {
        <div class="mx-auto grid w-full max-w-lg gap-6 text-center text-sm text-muted-foreground sm:grid-cols-2">
            <div class="flex flex-col gap-3">
                <p class="shimmer shimmer-spread-4">{LINE}</p>
                <p class="font-mono text-xs">"shimmer-spread-4"</p>
            </div>
            <div class="flex flex-col gap-3">
                <p class="shimmer shimmer-spread-24">{LINE}</p>
                <p class="font-mono text-xs">"shimmer-spread-24"</p>
            </div>
        </div>
    }
}
// </spread>

// <angle>
fn angle() -> impl IntoView {
    view! {
        <div class="mx-auto grid w-full max-w-lg gap-6 text-center text-sm text-muted-foreground sm:grid-cols-2">
            <div class="flex flex-col gap-3">
                <p class="shimmer">{LINE}</p>
                <p class="font-mono text-xs">"shimmer"</p>
            </div>
            <div class="flex flex-col gap-3">
                <p class="shimmer shimmer-angle-45">{LINE}</p>
                <p class="font-mono text-xs">"shimmer-angle-45"</p>
            </div>
        </div>
    }
}
// </angle>

// <once>
fn once() -> impl IntoView {
    use crate::ui::button::{Button, Size, Variant};
    let take = RwSignal::new(0);
    view! {
        <div class="flex flex-col items-center gap-4">
            {move || {
                take.track();
                view! { <p class="shimmer shimmer-duration-1100 shimmer-once text-sm text-muted-foreground">{LINE}</p> }
            }}
            <Button on:click=move |_| take.update(|t| *t += 1) size=Size::Sm variant=Variant::Outline>"Replay"</Button>
        </div>
    }
}
// </once>

// <none>
fn none() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-sm text-muted-foreground">
            <p class="shimmer md:shimmer-none">{LINE}</p>
            <p class="font-mono text-xs">"shimmer md:shimmer-none"</p>
        </div>
    }
}
// </none>

// <rtl>
fn rtl() -> impl IntoView {
    view! {
        <div class="mx-auto grid w-full max-w-lg gap-6 text-center text-sm text-muted-foreground sm:grid-cols-2">
            <div class="flex flex-col gap-3">
                <p class="shimmer" dir="ltr">{LINE}</p>
                <p class="font-mono text-xs">"dir=\"ltr\""</p>
            </div>
            <div class="flex flex-col gap-3">
                <p class="shimmer" dir="rtl">"جارٍ إنشاء الرد…"</p>
                <p class="font-mono text-xs">"dir=\"rtl\""</p>
            </div>
        </div>
    }
}
// </rtl>
