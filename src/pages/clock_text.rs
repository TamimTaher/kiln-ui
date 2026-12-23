use crate::site::Doc;
use crate::ui::clock_text::ClockText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "clock-text",
    group: "Numbers",
    title: "Clock Text",
    icon: crate::icons::NAV_PROSE,
    summary: "The time of day, kept current: a live clock set as text, in the visitor's zone or any other.",
    intro: "Clock Text shows what time it is and keeps showing it. It reads the visitor's own clock by default; give it an offset from UTC and it shows that zone instead, which makes a row of world clocks a few lines of markup. Seconds are optional, so is a 12-hour face, and the colons can blink the way a bedside clock's do. Use it in a footer, a dashboard header or a booking form that should say what time it is over there. A timer checks the clock four times a second and the text changes only when the time does.",
    file: "src/ui/clock_text.rs",
    source: include_str!("../ui/clock_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::clock_text::ClockText;

view! { <ClockText /> }",
    a11y: "It is a `<time>` element whose `datetime` is always the time shown. It doesn't announce each second; screen readers read the time when they reach it. The figures are tabular, so the clock doesn't jitter as it ticks. Blinking colons stop with reduced motion.",
    keys: &[],
    demos: &[
        ("zones", "Zones and Faces", "`utc_offset` is the zone to show, in hours from UTC; without it the clock is the visitor's own. `hour12` switches to a 12-hour face, `seconds` false leaves the seconds out, and `blink` blinks the colons once a second."),
    ],
    demo_source: include_str!("clock_text.rs"),
    render,
    api: &[
        (
            "ClockText",
            &[
                ("seconds", "bool", "true", "Whether the seconds show."),
                ("hour12", "bool", "false", "A 12-hour face with AM and PM."),
                ("utc_offset", "Option<f64>", "None", "The zone to show, in hours from UTC. The visitor's own zone by default."),
                ("blink", "bool", "false", "Blinks the colons once a second."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "clock",
            &[
                ("hours, minutes, seconds, hour12", "u32, u32, Option<u32>, bool", "required", "Returns a time of day written out."),
            ],
        ),
    ],
};

demos!(hero, zones);

// <hero>
fn hero() -> impl IntoView {
    view! { <ClockText class="text-6xl font-semibold tracking-tight" /> }
}
// </hero>

// <zones>
fn zones() -> impl IntoView {
    view! {
        <dl class="grid grid-cols-3 gap-8 text-center">
            <div>
                <dt class="text-sm text-muted-foreground">"UTC"</dt>
                <dd class="text-2xl font-semibold"><ClockText utc_offset=0.0 /></dd>
            </div>
            <div>
                <dt class="text-sm text-muted-foreground">"Tokyo"</dt>
                <dd class="text-2xl font-semibold"><ClockText blink=true seconds=false utc_offset=9.0 /></dd>
            </div>
            <div>
                <dt class="text-sm text-muted-foreground">"New York, winter"</dt>
                <dd class="text-2xl font-semibold"><ClockText hour12=true seconds=false utc_offset={-5.0} /></dd>
            </div>
        </dl>
    }
}
// </zones>
