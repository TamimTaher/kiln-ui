use crate::site::Doc;
use crate::ui::countdown_text::CountdownText;
use leptos::prelude::*;
use web_sys::js_sys::Date;

pub const DOC: Doc = Doc {
    slug: "countdown-text",
    group: "Numbers",
    title: "Countdown Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Time left, counted down in text: seconds, minutes, hours or days, to a moment you name.",
    intro: "Countdown Text counts down to something: a number of seconds from when it appears, or a moment you give it as a timestamp. It writes what's left as compactly as it can, 04:05 under an hour, 03:04:05 under a day, 2d 03:04:05 beyond, and when it reaches zero it calls you back and can swap itself for a word. Use it for a sale's last hours, a code that expires or a launch. It works from the clock, not from counting ticks, so it stays right in a background tab.",
    file: "src/ui/countdown_text.rs",
    source: include_str!("../ui/countdown_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::countdown_text::CountdownText;

view! { <p>\"Offer ends in \" <CountdownText seconds=600 /></p> }",
    a11y: "It has the timer role, which screen readers don't read out as it changes; they read the time left when they reach it. When the end matters, announce it yourself from `on_complete`. The figures are tabular, so the text doesn't shift as it counts.",
    keys: &[],
    demos: &[
        ("until", "To a Moment", "`until` is a moment as milliseconds since 1970, what `Date::now()` returns: the countdown runs to it, whenever the page was opened. `done_label` replaces the zeros once it gets there."),
    ],
    demo_source: include_str!("countdown_text.rs"),
    render,
    api: &[
        (
            "CountdownText",
            &[
                ("seconds", "u32", "0", "How many seconds to count down, from when it mounts."),
                ("until", "Option<f64>", "None", "A moment to count down to instead, in milliseconds since 1970."),
                ("done_label", "Option<String>", "None", "What to show at zero, in place of the zeros."),
                ("on_complete", "Option<Callback<()>>", "None", "Called once when it reaches zero."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "left",
            &[
                ("seconds", "u64", "required", "Returns the time left written out."),
            ],
        ),
    ],
};

demos!(hero, until);

// <hero>
fn hero() -> impl IntoView {
    view! { <CountdownText class="text-6xl font-semibold tracking-tight" seconds=90 /> }
}
// </hero>

// <until>
fn until() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-2">
            <p class="text-2xl font-semibold">
                <CountdownText until={Date::now() + 2.0 * 86_400_000.0 + 3_723_000.0} />
            </p>
            <p class="text-sm text-muted-foreground">
                "Code expires in " <CountdownText class="font-medium text-foreground" done_label="no time: expired" seconds=12 />
            </p>
        </div>
    }
}
// </until>
