use crate::site::Doc;
use crate::ui::calendar::{Day, ENGLISH};
use crate::ui::timer::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "timer",
    group: "Controls",
    title: "Timer",
    icon: crate::icons::NAV_TIMER,
    summary: "A countdown or a stopwatch, from days down to milliseconds, with start, pause and reset buttons you place yourself.",
    intro: "A timer shows time passing on screen, counting down to zero or to a date, or up like a stopwatch, split into the units you choose, from days to milliseconds. It suits a sale that ends, a resend delay on a sign-in code, a focus session or a lap time. When what matters is how much of a task is done rather than the clock, a Progress bar says it better.",
    file: "src/ui/timer.rs",
    source: include_str!("../ui/timer.rs"),
    depends: &["button"],
    extra_files: &[("src/ui/icon.rs", include_str!("../ui/icon.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::timer::*;

view! {
    <Timer auto_start=true countdown=true start_ms=5.0 * 60.0 * 1000.0>
        <TimerArea>
            <TimerItem unit=TimeUnit::Minutes />
            <TimerSeparator />
            <TimerItem unit=TimeUnit::Seconds />
        </TimerArea>
    </Timer>
}"#,
    a11y: "TimerArea has the timer role and a label that spells out the time, such as 0 days 00:04:59, rewritten on every tick. A timer region isn't announced as it changes, which suits a ticking clock, so tell people about the moment that matters yourself, such as the end, through a live region you fill in `on_complete`. The triggers are native buttons with labels of their own; the ones that don't apply are hidden, which also takes them out of the tab order.",
    keys: &[],
    demos: &[
        ("controlled", "Controlled", "A stopwatch counts up from zero to the five seconds in `target_ms`, with Start and Reset buttons. Each tick adds one to the counter above it through `on_tick`, and Completed appears through `on_complete` at the target. Reset carries `keep`, so it stays on screen after the timer completes."),
        ("countdown", "Countdown", "Five minutes run down in minutes and seconds as soon as the card renders, from `countdown`, `auto_start` and a `start_ms` of five minutes. There are no buttons, which suits something that runs out on its own, such as a reservation hold or a resend delay."),
        ("countdown_date", "Countdown date", "The target is a date seven days ahead, printed above the clock, turned into `start_ms` when the timer renders, so days, hours, minutes and seconds count down to it. Pass the real end date rather than a duration, since every visitor arrives at a different moment."),
        ("custom_separator", "Custom separator", "TimerSeparator holds two slashes instead of its default colon, between the minutes and seconds of a five minute countdown, with no unit labels. Screen readers skip the separator either way."),
        ("interval", "Interval", "`interval_ms` is 100, and the clock shows minutes, seconds and milliseconds, counting up to the one minute in `target_ms` once someone presses play, which turns into pause while it runs. Reset stays on screen and brings it back to zero."),
        ("orientation_horizontal", "Orientation horizontal", "`horizontal` on each TimerItem puts the unit label beside its number, on a five minute countdown. Use it where the clock sits in a toolbar or a banner."),
        ("orientation_vertical", "Orientation vertical", "Vertical, the default, puts each label under its number, on the same five minute countdown as the horizontal demo, so the two can be compared."),
        ("pomodoro", "Pomodoro", "A 25 minute countdown waits to be started, with large digits, a tomato emoji above them that screen readers skip, and a Focus caption below. Reset carries `keep`, so it stays on screen even before the first start, and Play gives way to Pause while the clock runs."),
    ],
    demo_source: include_str!("timer.rs"),
    render,
    api: &[
        (
            "Timer",
            &[
                ("start_ms", "f64", "0", "Where the clock starts."),
                ("target_ms", "Option<f64>", "None", "Where a count up stops."),
                ("countdown", "bool", "false", "Counts down to zero."),
                ("auto_start", "bool", "false", "Starts on render."),
                ("interval_ms", "u64", "1000", "Milliseconds between ticks."),
                ("on_tick", "Option<Callback<f64>>", "None", "Runs with the time after each tick."),
                ("on_complete", "Option<Callback<()>>", "None", "Runs when the timer completes."),
            ],
        ),
        (
            "TimerItem",
            &[
                ("unit", "TimeUnit", "", "`Days`, `Hours`, `Minutes`, `Seconds` or `Milliseconds`."),
                ("labeled", "bool", "false", "Shows the unit's name."),
                ("horizontal", "bool", "false", "The name beside the number."),
            ],
        ),
        ("TimerTrigger", &[("action", "TimerAction", "", "`Start`, `Pause`, `Resume`, `Reset` or `Restart`."), ("keep", "bool", "false", "Stays on screen when it doesn't apply.")]),
        ("TimerArea / TimerSeparator / TimerControl / TimerPlay", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, controlled, countdown, countdown_date, custom_separator, interval, orientation_horizontal, orientation_vertical, pomodoro);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Timer auto_start=true countdown=true start_ms=10_000.0>
            <TimerArea>
                <TimerItem unit=TimeUnit::Days labeled=true />
                <TimerSeparator />
                <TimerItem unit=TimeUnit::Hours labeled=true />
                <TimerSeparator />
                <TimerItem unit=TimeUnit::Minutes labeled=true />
                <TimerSeparator />
                <TimerItem unit=TimeUnit::Seconds labeled=true />
            </TimerArea>
        </Timer>
    }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let ticks = RwSignal::new(0);
    let finished = RwSignal::new(false);
    view! {
        <div class="flex flex-col items-start gap-2">
            <p class="text-sm text-muted-foreground">"Ticks: " {ticks}</p>
            <Timer
                target_ms=5_000.0
                on_tick=move |_: f64| ticks.update(|t| *t += 1)
                on_complete=move |_: ()| finished.set(true)
            >
                <TimerArea>
                    <TimerItem unit=TimeUnit::Minutes />
                    <TimerSeparator />
                    <TimerItem unit=TimeUnit::Seconds />
                </TimerArea>
                <TimerControl>
                    <TimerTrigger action=TimerAction::Start>"Start"</TimerTrigger>
                    <TimerTrigger action=TimerAction::Pause>"Pause"</TimerTrigger>
                    <TimerTrigger action=TimerAction::Resume>"Resume"</TimerTrigger>
                    <span
                        on:click=move |_| {
                            ticks.set(0);
                            finished.set(false);
                        }
                    >
                        <TimerTrigger action=TimerAction::Reset keep=true>"Reset"</TimerTrigger>
                    </span>
                </TimerControl>
            </Timer>
            <p class="text-sm font-medium" role="status">{move || finished.get().then_some("Completed")}</p>
        </div>
    }
}
// </controlled>

// <countdown>
fn countdown() -> impl IntoView {
    view! {
        <div class="rounded-xl border border-border bg-card p-6 shadow-xs">
            <Timer auto_start=true countdown=true start_ms=5.0 * 60.0 * 1000.0>
                <TimerArea>
                    <TimerItem unit=TimeUnit::Minutes />
                    <TimerSeparator />
                    <TimerItem unit=TimeUnit::Seconds />
                </TimerArea>
            </Timer>
        </div>
    }
}
// </countdown>

// <countdown_date>
fn countdown_date() -> impl IntoView {
    // Seven days from now, at midnight.
    let target = Day::today().add_days(7);
    let end = web_sys::js_sys::Date::new_with_year_month_day(target.year as u32, target.month as i32 - 1, target.day as i32).get_time();
    let remaining = (end - web_sys::js_sys::Date::now()).max(0.0);
    view! {
        <div class="flex flex-col items-start gap-3">
            <p class="text-sm text-muted-foreground">
                {format!("Sale ends {} {}, {}", ENGLISH.months[target.month as usize - 1], target.day, target.year)}
            </p>
            <Timer auto_start=true countdown=true start_ms=remaining>
                <TimerArea>
                    <TimerItem unit=TimeUnit::Days labeled=true />
                    <TimerSeparator />
                    <TimerItem unit=TimeUnit::Hours labeled=true />
                    <TimerSeparator />
                    <TimerItem unit=TimeUnit::Minutes labeled=true />
                    <TimerSeparator />
                    <TimerItem unit=TimeUnit::Seconds labeled=true />
                </TimerArea>
            </Timer>
        </div>
    }
}
// </countdown_date>

// <custom_separator>
fn custom_separator() -> impl IntoView {
    view! {
        <Timer auto_start=true countdown=true start_ms=5.0 * 60.0 * 1000.0>
            <TimerArea>
                <TimerItem unit=TimeUnit::Minutes />
                <TimerSeparator>"//"</TimerSeparator>
                <TimerItem unit=TimeUnit::Seconds />
            </TimerArea>
        </Timer>
    }
}
// </custom_separator>

// <interval>
fn interval() -> impl IntoView {
    view! {
        <Timer interval_ms=100 target_ms=60_000.0>
            <TimerArea>
                <TimerItem unit=TimeUnit::Minutes />
                <TimerSeparator />
                <TimerItem unit=TimeUnit::Seconds />
                <TimerSeparator>"."</TimerSeparator>
                <TimerItem unit=TimeUnit::Milliseconds />
            </TimerArea>
            <TimerControl>
                <TimerPlay />
                <TimerTrigger action=TimerAction::Reset keep=true>"Reset"</TimerTrigger>
            </TimerControl>
        </Timer>
    }
}
// </interval>

// <orientation_horizontal>
fn orientation_horizontal() -> impl IntoView {
    view! {
        <Timer auto_start=true countdown=true start_ms=5.0 * 60.0 * 1000.0>
            <TimerArea>
                <TimerItem unit=TimeUnit::Minutes labeled=true horizontal=true />
                <TimerSeparator />
                <TimerItem unit=TimeUnit::Seconds labeled=true horizontal=true />
            </TimerArea>
        </Timer>
    }
}
// </orientation_horizontal>

// <orientation_vertical>
fn orientation_vertical() -> impl IntoView {
    view! {
        <Timer auto_start=true countdown=true start_ms=5.0 * 60.0 * 1000.0>
            <TimerArea>
                <TimerItem unit=TimeUnit::Minutes labeled=true />
                <TimerSeparator />
                <TimerItem unit=TimeUnit::Seconds labeled=true />
            </TimerArea>
        </Timer>
    }
}
// </orientation_vertical>

// <pomodoro>
fn pomodoro() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 rounded-xl border border-border bg-card p-6 shadow-xs">
            <span aria-hidden="true" class="text-3xl">"🍅"</span>
            <Timer countdown=true start_ms=25.0 * 60.0 * 1000.0 class="items-center!">
                <TimerArea>
                    <TimerItem unit=TimeUnit::Minutes class="text-5xl!" />
                    <TimerSeparator class="text-4xl!">":"</TimerSeparator>
                    <TimerItem unit=TimeUnit::Seconds class="text-5xl!" />
                </TimerArea>
                <p class="text-sm text-muted-foreground">"Focus"</p>
                <TimerControl>
                    <TimerPlay />
                    <TimerTrigger action=TimerAction::Reset keep=true>"Reset"</TimerTrigger>
                </TimerControl>
            </Timer>
        </div>
    }
}
// </pomodoro>
