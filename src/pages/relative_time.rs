use crate::site::Doc;
use crate::ui::relative_time::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "relative-time",
    group: "Dates",
    title: "Relative Time",
    icon: crate::icons::NAV_RELATIVE_TIME,
    summary: "A world clock with a row per time zone, each with its date and a live time on one shared timer, with no time zone data to ship.",
    intro: "Relative Time is a world clock: one row per time zone, each with a label, the date there and the time there, all reading one timer so they turn over on the same second. Put it on a team page, a status page or beside a meeting, or give it a fixed moment to show when a meeting falls in every office. The browser's own Intl does the time zone math, so there is no zone data to ship.",
    file: "src/ui/relative_time.rs",
    source: include_str!("../ui/relative_time.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::relative_time::*;

view! {
    <RelativeTime>
        <RelativeTimeZone zone="Europe/Paris">
            <RelativeTimeZoneLabel>"PAR"</RelativeTimeZoneLabel>
            <RelativeTimeZoneDate />
            <RelativeTimeZoneDisplay />
        </RelativeTimeZone>
    </RelativeTime>
}"#,
    a11y: "Each time is a `<time>` element whose `datetime` attribute holds the instant it shows, and the clock isn't a live region, so a screen reader reads the time when it reaches it instead of announcing every second. A short code such as PAR is read out as written and doesn't name the city, so spell out the city in the label, as the Fixed demo does. Nothing here takes focus.",
    keys: &[],
    demos: &[
        ("fixed", "Fixed", "A design review at 15:00 UTC on Thursday, November 12, 2026, shown in four offices from San Francisco to Bangalore. `value` holds that one moment, so the clock stops ticking and every row converts it. The formats are shorter than the defaults, a weekday with the date and hours without seconds."),
        ("formats", "Formats", "A card in en-GB with day-first dates and a 24-hour time, set through `date_options`, `time_options` and `locale`, and under it a second clock showing only the times, each with the zone's short name. Any Intl.DateTimeFormat option works."),
    ],
    demo_source: include_str!("relative_time.rs"),
    render,
    api: &[
        (
            "RelativeTime",
            &[
                ("value", "Option<Signal<f64>>", "now, live", "A fixed moment in milliseconds since the epoch."),
                ("locale", "&'static str", "\"en-US\"", "The locale dates and times are written in."),
                ("date_options", "FormatOptions", "long date", "Intl options for the date."),
                ("time_options", "FormatOptions", "hh:mm:ss", "Intl options for the time."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("RelativeTimeZone", &[("zone", "&'static str", "", "An IANA time zone, such as `Asia/Tokyo`.")]),
        ("RelativeTimeZoneLabel / RelativeTimeZoneDate / RelativeTimeZoneDisplay", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, fixed, formats);

// <hero>
fn hero() -> impl IntoView {
    let zones = [
        ("America/New_York", "NYC"),
        ("Europe/London", "LON"),
        ("Europe/Paris", "PAR"),
        ("Asia/Tokyo", "TYO"),
        ("Australia/Sydney", "SYD"),
    ];
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border bg-card p-4 shadow-xs">
            <p class="mb-3 text-sm font-medium">"World clock"</p>
            <RelativeTime>
                {zones
                    .map(|(zone, code)| {
                        view! {
                            <RelativeTimeZone zone=zone>
                                <RelativeTimeZoneLabel>{code}</RelativeTimeZoneLabel>
                                <RelativeTimeZoneDate />
                                <RelativeTimeZoneDisplay />
                            </RelativeTimeZone>
                        }
                    })
                    .collect_view()}
            </RelativeTime>
        </div>
    }
}
// </hero>

// <fixed>
fn fixed() -> impl IntoView {
    // 15:00 UTC on Thursday, November 12, 2026 (JavaScript months count from 0).
    let review = Signal::stored(web_sys::js_sys::Date::utc(2026.0, 10.0) + 11.0 * 86_400_000.0 + 15.0 * 3_600_000.0);
    let offices = [
        ("America/Los_Angeles", "San Francisco"),
        ("America/New_York", "New York"),
        ("Europe/London", "London"),
        ("Asia/Kolkata", "Bangalore"),
    ];
    view! {
        <div class="w-full max-w-sm rounded-xl border border-border bg-card p-4 shadow-xs">
            <p class="mb-3 text-sm font-medium">"Design review"</p>
            <RelativeTime
                value=review
                date_options=&[("weekday", "short"), ("month", "short"), ("day", "numeric")]
                time_options=&[("hour", "numeric"), ("minute", "2-digit")]
            >
                {offices
                    .map(|(zone, city)| {
                        view! {
                            <RelativeTimeZone zone=zone>
                                <RelativeTimeZoneLabel>{city}</RelativeTimeZoneLabel>
                                <RelativeTimeZoneDate />
                                <RelativeTimeZoneDisplay />
                            </RelativeTimeZone>
                        }
                    })
                    .collect_view()}
            </RelativeTime>
        </div>
    }
}
// </fixed>

// <formats>
fn formats() -> impl IntoView {
    let zones = [("Europe/London", "LON"), ("Europe/Berlin", "BER"), ("Asia/Singapore", "SIN")];
    view! {
        <div class="flex w-full max-w-xs flex-col gap-4 rounded-xl border border-border bg-card p-4 shadow-xs">
            <RelativeTime
                locale="en-GB"
                date_options=&[("day", "numeric"), ("month", "short"), ("year", "numeric")]
                time_options=&[("hour", "2-digit"), ("minute", "2-digit"), ("hourCycle", "h23")]
            >
                {zones
                    .map(|(zone, code)| {
                        view! {
                            <RelativeTimeZone zone=zone>
                                <RelativeTimeZoneLabel>{code}</RelativeTimeZoneLabel>
                                <RelativeTimeZoneDate />
                                <RelativeTimeZoneDisplay />
                            </RelativeTimeZone>
                        }
                    })
                    .collect_view()}
            </RelativeTime>
            <RelativeTime time_options=&[("hour", "numeric"), ("minute", "2-digit"), ("timeZoneName", "short")]>
                {zones
                    .map(|(zone, code)| {
                        view! {
                            <RelativeTimeZone zone=zone>
                                <RelativeTimeZoneLabel>{code}</RelativeTimeZoneLabel>
                                <RelativeTimeZoneDisplay />
                            </RelativeTimeZone>
                        }
                    })
                    .collect_view()}
            </RelativeTime>
        </div>
    }
}
// </formats>
