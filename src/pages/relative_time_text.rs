use crate::site::Doc;
use crate::ui::relative_time_text::RelativeTimeText;
use leptos::prelude::*;
use web_sys::js_sys::Date;

pub const DOC: Doc = Doc {
    slug: "relative-time-text",
    group: "Numbers",
    title: "Relative Time Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A moment said the way people say it, 3 minutes ago or in 2 days, and kept true as time passes.",
    intro: "Relative Time Text turns a timestamp into the phrase you'd use for it: just now, 3 minutes ago, yesterday, in 2 weeks. It picks the unit by how far away the moment is, writes it in the reader's language with the browser's own formatter, and checks again every few seconds so a page left open doesn't go stale. Use it beside comments, deploys, messages and anything else with a when. Hovering it gives the exact date and time.",
    file: "src/ui/relative_time_text.rs",
    source: include_str!("../ui/relative_time_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::relative_time_text::RelativeTimeText;

view! { <p>\"Deployed \" <RelativeTimeText time=deployed_at /></p> }",
    a11y: "It is a `<time>` element with the exact moment in `datetime` and in its tooltip, so the precise time is there for anyone who needs it. It doesn't announce itself when the phrase changes.",
    keys: &[],
    demos: &[
        ("range", "Past and Future", "The unit follows the distance: seconds, minutes, hours, days, weeks, months, years. A moment ahead of now reads as in 3 days. `locale` picks the language; `refresh` is how often it checks, in seconds."),
    ],
    demo_source: include_str!("relative_time_text.rs"),
    render,
    api: &[
        (
            "RelativeTimeText",
            &[
                ("time", "f64", "required", "The moment, in milliseconds since 1970."),
                ("locale", "String", "\"en\"", "The language the phrase is written in."),
                ("refresh", "u32", "10", "How often it checks the clock, in seconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "relative",
            &[
                ("seconds", "f64", "required", "Returns the count and the unit a span of seconds is best said in."),
            ],
        ),
    ],
};

demos!(hero, range);

// <hero>
fn hero() -> impl IntoView {
    let now = Date::now();
    view! {
        <p class="text-2xl font-medium">
            "Last saved " <RelativeTimeText class="font-semibold" time={now - 50_000.0} />
        </p>
    }
}
// </hero>

// <range>
fn range() -> impl IntoView {
    let now = Date::now();
    view! {
        <ul class="flex flex-col gap-1.5 text-sm">
            <li>"Comment posted " <RelativeTimeText class="font-medium" time={now - 5.0 * 3_600_000.0} /></li>
            <li>"Invoice due " <RelativeTimeText class="font-medium" time={now + 3.0 * 86_400_000.0} /></li>
            <li>"Compte créé " <RelativeTimeText class="font-medium" locale="fr" time={now - 400.0 * 86_400_000.0} /></li>
        </ul>
    }
}
// </range>
