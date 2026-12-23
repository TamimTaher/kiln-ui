use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::counting_number::CountingNumber;
use crate::ui::text_fx::Trigger;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "counting-number",
    group: "Numbers",
    title: "Counting Number",
    icon: crate::icons::NAV_PROSE,
    summary: "Counts up through every number on the way to its value, slowing as it lands, when a statistic should arrive with momentum.",
    intro: "Counting Number counts to its value through every number on the way, like a ticker: it races off, then slows as it closes in, so the last digits tick over one by one before it lands. Give it a new value and it counts on from wherever it is. Use it for a statistic in a hero, a total on a dashboard, or a figure that grows as people watch. For digits that roll like an odometer, each in its own column, use Sliding Number; for a percentage, Progress Text. A small timer moves the count on every 30 ms and each number is written with Intl.NumberFormat, with no animation library; with reduced motion the value shows at once.",
    file: "src/ui/counting_number.rs",
    source: include_str!("../ui/counting_number.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: r#"use crate::ui::counting_number::CountingNumber;

view! { <CountingNumber value=48215.0 /> }"#,
    a11y: "Screen readers read the value once, formatted (48,215), from a visually hidden copy, never the numbers on the way; the count itself is hidden from them. It doesn't announce changes by itself: wrap it in a live region (`role=\"status\"`) when a new value should be read out. The figures are tabular, so the number doesn't shift sideways as its digits change.",
    keys: &[],
    demos: &[
        ("format", "Format", "`grouping` adds thousands separators, and `decimals` fixes the digits after the point, so 4.8 counts as 0.0, 0.1… rather than in whole numbers. The number is written in `locale`, en-US by default; pass your own for its separators, as de-DE writes 1.249,90."),
        ("change", "Change", "Each new value counts on from the number showing, even mid-count, so a total that keeps changing never jumps. `from` is where the first count starts: here, the total itself, so it only counts the sales. `duration` is one count, 2000 ms by default; a short one suits a figure that changes often."),
        ("from", "From", "`from` can be above the value, and it counts down. `trigger` set to View holds it at `from` until it scrolls into view."),
    ],
    demo_source: include_str!("counting_number.rs"),
    render,
    api: &[(
        "CountingNumber",
        &[
            ("value", "Signal<f64>", "required", "The number. Each new value counts on from wherever the number is."),
            ("decimals", "u32", "0", "How many digits after the decimal point, always shown."),
            ("duration", "u32", "2000", "How long a count takes from start to finish, in milliseconds."),
            ("from", "f64", "0.0", "Where the first count starts."),
            ("grouping", "bool", "false", "Thousands separators (12,480)."),
            ("locale", "String", "\"en-US\"", "The locale the number is written in: its digits, decimal point and grouping."),
            ("pad", "u32", "1", "At least this many digits before the decimal point (05)."),
            ("trigger", "Trigger", "Mount", "When the count starts: on Mount, or once it scrolls into View."),
            ("on_complete", "Option<Callback<()>>", "None", "Called each time a count reaches its value."),
            ("class", "String", "\"\"", "Extra classes for the root span."),
        ],
    )],
};

demos!(hero, format, change, from);

// <hero>
fn hero() -> impl IntoView {
    view! { <CountingNumber class="text-5xl font-semibold tracking-tight" grouping=true trigger=Trigger::View value=48_215.0 /> }
}
// </hero>

// <format>
fn format() -> impl IntoView {
    view! {
        <dl class="grid grid-cols-3 gap-8 text-center">
            <div>
                <dt class="text-sm text-muted-foreground">"Revenue"</dt>
                <dd class="text-2xl font-semibold" dir="ltr">"$"<CountingNumber grouping=true value=128_450.0 /></dd>
            </div>
            <div>
                <dt class="text-sm text-muted-foreground">"Rating"</dt>
                <dd class="text-2xl font-semibold"><CountingNumber decimals=1 value=4.8 /></dd>
            </div>
            <div>
                <dt class="text-sm text-muted-foreground">"Basket, de-DE"</dt>
                <dd class="text-2xl font-semibold" dir="ltr"><CountingNumber decimals=2 grouping=true locale="de-DE" value=1249.9 />" €"</dd>
            </div>
        </dl>
    }
}
// </format>

// <change>
fn change() -> impl IntoView {
    const START: f64 = 12_480.0;
    const SALES: [f64; 4] = [129.0, 1240.0, 86.0, 512.0];
    let total = RwSignal::new(START);
    let sales = RwSignal::new(0_usize);
    let sell = move |_| {
        total.update(|total| *total += SALES[sales.get_untracked() % SALES.len()]);
        sales.update(|sales| *sales += 1);
    };
    view! {
        <div class="flex flex-col items-center gap-4">
            <p class="text-4xl font-semibold tracking-tight" dir="ltr">
                "$"<CountingNumber duration=800 from=START grouping=true value=total />
            </p>
            <Button variant=Variant::Outline on:click=sell>"Add a sale"</Button>
        </div>
    }
}
// </change>

// <from>
fn from() -> impl IntoView {
    view! {
        <p class="text-center">
            <CountingNumber class="text-5xl font-semibold tracking-tight" from=250.0 trigger=Trigger::View value=12.0 />
            <span class="block text-sm text-muted-foreground">"seats left at this price"</span>
        </p>
    }
}
// </from>
