use crate::icons::{Icon, MINUS, PLUS};
use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::sliding_number::{NumberScrollDirection, ScrollingNumber, SlidingNumber};
use crate::ui::text_fx::Trigger;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "sliding-number",
    group: "Numbers",
    title: "Sliding Number",
    icon: crate::icons::NAV_PROSE,
    summary: "Digits roll like an odometer to each new value, when a count, a price or a score changes in front of people.",
    intro: "Sliding Number shows a number whose digits roll to each new value, like an odometer: only the digits that change move, each in its own column, with a small overshoot as it settles. It can also wait at zero and roll up once it scrolls into view. Use it for a value that changes while people watch: a counter, a cart total, a live score, a statistic in a hero. To count through every value on the way instead, use Counting Number. Each digit is a column of 0 to 9 behind a one-digit window, moved by a CSS transition, with no animation library; with reduced motion the digits change in place.",
    file: "src/ui/sliding_number.rs",
    source: include_str!("../ui/sliding_number.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", "cargo add wasm-bindgen-futures", crate::site::TEXT_WEB],
    usage: r#"use crate::ui::sliding_number::SlidingNumber;

let count = RwSignal::new(2026.0);
view! { <SlidingNumber value=count /> }"#,
    a11y: "Screen readers read the number once, formatted (128,450), from a visually hidden copy; the rolling columns are hidden from them. It doesn't announce changes by itself: wrap it in a live region (`role=\"status\"`) when a new value should be read out.",
    keys: &[],
    demos: &[
        ("wheel", "Scrolling wheel", "A fixed highlight marks the current number while the wheel scrolls through neighboring values."),
        ("wheel_horizontal", "Horizontal wheel", "This wheel moves sideways in steps of ten."),
        ("count_up", "Count with rolling digits", "Replay the count to roll each digit while the number climbs to its target."),
        ("format", "Format", "`grouping` adds thousands separators, `decimals` fixes the digits after the point, and `pad` keeps at least that many digits before it (07). The number is written with Intl.NumberFormat in `locale`, en-US by default; pass your locale for its own separators."),
        ("view", "View", "`trigger` set to View waits at zero, with a zero in every place the value will fill, and rolls up once the number scrolls into view. `duration` is one digit's roll, 600 ms by default."),
    ],
    demo_source: include_str!("sliding_number.rs"),
    render,
    api: &[
        ("ScrollingNumber", &[
            ("value", "Signal<i32>", "required", "The target integer."),
            ("from", "Option<i32>", "None", "A starting number before the first target."),
            ("duration", "u32", "1000", "How long each transition lasts, in milliseconds."),
            ("delay", "u32", "0", "Waits before the first roll, in milliseconds."),
            ("step", "u32", "1", "The difference between adjacent labels."),
            ("direction", "NumberScrollDirection", "Up", "Scrolls Up, Down, Left, or Right."),
            ("on_number_change", "Option<Callback<i32>>", "None", "Reports each displayed center value as it changes."),
        ]),
        (
            "SlidingNumber",
            &[
                ("value", "Signal<f64>", "required", "The number. Each change rolls the digits that changed."),
                ("from", "Option<f64>", "None", "Counts through values from here while the digits roll."),
                ("decimals", "u32", "0", "How many digits after the decimal point, always shown."),
                ("duration", "Option<u32>", "600", "How long a digit takes to roll to its new value, in milliseconds."),
                ("grouping", "bool", "false", "Thousands separators (12,480)."),
                ("locale", "String", "\"en-US\"", "The locale the number is written in: its decimal point and grouping."),
                ("pad", "u32", "1", "At least this many digits before the decimal point (05)."),
                ("trigger", "Trigger", "Mount", "When it shows the value: at once, or rolling up from zero once it scrolls into View."),
                ("on_animation_complete", "Option<Callback<()>>", "None", "Runs once after the latest displayed change settles. A newer change supersedes an in-progress one. With reduced motion or no running transition, it runs as soon as the digits update."),
                ("class", "String", "\"\"", "Extra classes for the root span."),
            ],
        ),
        (
            "CSS variables",
            &[
                ("--sliding-number-duration", "time", "600ms", "A digit's roll to its new value."),
                ("--sliding-number-digit", "number", "per digit", "The digit a column shows, 0 to 9."),
            ],
        ),
    ],
};

demos!(hero, wheel, wheel_horizontal, count_up, format, view);

// <wheel_horizontal>
fn wheel_horizontal() -> impl IntoView {
    let count = RwSignal::new(40_i32);
    view! {
        <div class="grid w-full max-w-xs justify-items-center gap-3">
            <ScrollingNumber from=10_i32 value=count delay=120 step=10 direction=NumberScrollDirection::Left class="text-lg font-medium" />
            <Button variant=Variant::Outline on:click=move |_| count.update(|n| *n = n.saturating_add(30))>"Advance 30"</Button>
        </div>
    }
}
// </wheel_horizontal>

// <count_up>
fn count_up() -> impl IntoView {
    let run = RwSignal::new(0_u32);
    view! {
        <div class="grid justify-items-center gap-4">
            {move || { run.track(); view! { <SlidingNumber value=1284.0 from=0.0 pad=4u32 duration=120u32 class="text-4xl font-semibold" /> } }}
            <Button variant=Variant::Outline on:click=move |_| run.update(|n| *n = n.wrapping_add(1))>"Replay count"</Button>
        </div>
    }
}
// </count_up>

// <wheel>
fn wheel() -> impl IntoView {
    let count = RwSignal::new(12_i32);
    view! {
        <div class="flex items-center gap-4">
            <Button size=Size::Icon variant=Variant::Outline attr:aria-label="Scroll backward" on:click=move |_| count.update(|n| *n = n.saturating_sub(7))><Icon d=MINUS /></Button>
            <ScrollingNumber from=4_i32 value=count class="text-2xl font-medium" />
            <Button size=Size::Icon variant=Variant::Outline attr:aria-label="Scroll forward" on:click=move |_| count.update(|n| *n = n.saturating_add(7))><Icon d=PLUS /></Button>
        </div>
    }
}
// </wheel>

// <hero>
fn hero() -> impl IntoView {
    let count = RwSignal::new(2026.0);
    view! {
        <div class="flex items-center gap-4">
            <Button attr:aria-label="Decrease" size=Size::Icon variant=Variant::Outline on:click=move |_| count.update(|count| *count -= 1.0)>
                <Icon d=MINUS />
            </Button>
            <SlidingNumber class="text-4xl font-semibold" value=count />
            <Button attr:aria-label="Increase" size=Size::Icon variant=Variant::Outline on:click=move |_| count.update(|count| *count += 1.0)>
                <Icon d=PLUS />
            </Button>
        </div>
    }
}
// </hero>

// <format>
fn format() -> impl IntoView {
    view! {
        <dl class="grid grid-cols-3 gap-8 text-center">
            <div>
                <dt class="text-sm text-muted-foreground">"Revenue"</dt>
                <dd class="text-2xl font-semibold" dir="ltr">"$"<SlidingNumber grouping=true value=128_450.0 /></dd>
            </div>
            <div>
                <dt class="text-sm text-muted-foreground">"Rating"</dt>
                <dd class="text-2xl font-semibold"><SlidingNumber decimals=1 value=4.8 /></dd>
            </div>
            <div>
                <dt class="text-sm text-muted-foreground">"Hour"</dt>
                <dd class="text-2xl font-semibold"><SlidingNumber pad=2 value=7.0 /></dd>
            </div>
        </dl>
    }
}
// </format>

// <view>
fn view() -> impl IntoView {
    view! {
        <p class="text-center">
            <SlidingNumber class="text-5xl font-semibold" duration=1200u32 grouping=true trigger=Trigger::View value=48_215.0 />
            <span class="block text-sm text-muted-foreground">"teams shipped this month"</span>
        </p>
    }
}
// </view>
