use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::calendar::{Day, ENGLISH};
use crate::ui::mini_calendar::MiniCalendar;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "mini-calendar",
    group: "Dates",
    title: "Mini Calendar",
    icon: crate::icons::NAV_MINI_CALENDAR,
    summary: "A strip of days between two arrows that page through them, for picking a day close to today.",
    intro: "A mini calendar shows a short run of days in a row, each with its month and number, between two arrows that page through them. It suits a day that is close at hand, such as a delivery slot, a class this week or an appointment, where a whole month would be more than people need. When the day could be weeks or months away, use a Calendar, or a Date Picker inside a form.",
    file: "src/ui/mini_calendar.rs",
    source: include_str!("../ui/mini_calendar.rs"),
    depends: &["calendar"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::mini_calendar::MiniCalendar;

view! { <MiniCalendar label="Delivery day" days=7 /> }"#,
    a11y: "The strip is a group, so give MiniCalendar a `label` that says what the day is for, as every demo does. Each day is a toggle button named with its full date, such as Wednesday, November 11, 2026, pressed while it is selected and marked as the current date when it is today. Only one day is in the tab order, and the arrows either side are labeled with the strip's count, such as Previous 5 days.",
    keys: &[
        ("Tab", "Moves focus into the days, onto the day last moved to, the selected day, today or the first day, in that order."),
        ("Arrow Left / Right", "Moves focus to the previous or next day, paging the strip when it passes an end. Flipped on a right-to-left page."),
        ("Home / End", "Moves focus to the first or last day in view."),
        ("Page Up / Down", "Moves focus back or on by as many days as the strip shows, and pages the strip with it."),
        ("Enter / Space", "Selects the focused day."),
    ],
    demos: &[
        ("controlled", "Controlled", "Five days, with the selected day and the first day in view both held in signals, the selected date written out below, or No day selected, and a Today button that sets both back to today. Hold `start` when something outside the strip has to move it."),
        ("days", "Days", "Two strips, one of three days and one of five, set with `days`, and each arrow pages by its own count. Both start on today. Choose the count from the room you have and from how far ahead people usually pick."),
        ("week_strip", "Week strip", "Seven days from this week's Monday to Sunday, with the week's first day written under the strip. `start` holds the Monday, so the arrows move a whole week at a time. Use it for a weekly schedule, such as classes or shifts."),
        ("weekends", "Weekends", "Seven days from today, with Saturday and Sunday dimmed through `day_class`. The dimmed days can still be selected, so this marks weekends without blocking them."),
    ],
    demo_source: include_str!("mini_calendar.rs"),
    render,
    api: &[(
        "MiniCalendar",
        &[
            ("days", "usize", "5", "How many days show; the arrows page by as many."),
            ("value", "Option<RwSignal<Option<Day>>>", "None", "The selected day, when you keep it."),
            ("default_value", "Option<Day>", "None", "The day selected at the start."),
            ("on_value_change", "Option<Callback<Day>>", "None", "Runs with the day picked."),
            ("start", "Option<RwSignal<Day>>", "today", "The first day in view, when you move it yourself."),
            ("day_class", "Option<Callback<Day, String>>", "None", "Extra classes for a day."),
            ("label", "String", "", "Says what the day is for."),
            ("class", "String", "\"\"", "Extra classes."),
        ],
    )],
};

demos!(hero, controlled, days, week_strip, weekends);

// <hero>
fn hero() -> impl IntoView {
    view! { <MiniCalendar label="Delivery day" days=7 /> }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let today = Day::today();
    let picked = RwSignal::new(Some(today));
    let start = RwSignal::new(today);
    let written = move || match picked.get() {
        Some(day) => format!("{} {}, {}", ENGLISH.months[day.month as usize - 1], day.day, day.year),
        None => "No day selected".to_string(),
    };
    view! {
        <div class="flex flex-col items-center gap-3">
            <MiniCalendar label="Appointment day" value=picked start=start />
            <p class="text-sm text-muted-foreground" role="status">{written}</p>
            <Button
                variant=Variant::Outline
                size=Size::Sm
                on:click=move |_| {
                    picked.set(Some(today));
                    start.set(today);
                }
            >
                "Today"
            </Button>
        </div>
    }
}
// </controlled>

// <days>
fn days() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <MiniCalendar label="Class day" days=3 />
            <MiniCalendar label="Delivery day" days=5 />
        </div>
    }
}
// </days>

// <week_strip>
fn week_strip() -> impl IntoView {
    let today = Day::today();
    // This week's Monday.
    let monday = today.add_days(-i64::from((today.weekday() + 6) % 7));
    let start = RwSignal::new(monday);
    let week = move || {
        let day = start.get();
        format!("Week of {} {}", ENGLISH.months[day.month as usize - 1], day.day)
    };
    view! {
        <div class="flex flex-col items-center gap-3">
            <MiniCalendar label="Shift day" days=7 start=start />
            <p class="text-sm text-muted-foreground">{week}</p>
        </div>
    }
}
// </week_strip>

// <weekends>
fn weekends() -> impl IntoView {
    let dim = |day: Day| if matches!(day.weekday(), 0 | 6) { "opacity-50".to_string() } else { String::new() };
    view! { <MiniCalendar label="Pickup day" days=7 day_class=dim /> }
}
// </weekends>
