use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::calendar::*;
use crate::ui::field::*;
use crate::ui::input::Input;
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const DOC: Doc = Doc {
    slug: "calendar",
    group: "Dates",
    title: "Calendar",
    icon: crate::icons::NAV_CALENDAR,
    summary: "A month grid that stays on the page for picking a day, a range or several days, with blocked dates, presets and year menus.",
    intro: "A calendar lays out a month as a grid of days and keeps it on the page, so people pick a day, a range or a handful of separate days by clicking them. Reach for it when choosing the date is the task itself, as on a booking screen, a shift planner or a report filter. When the date is one field in a form, a Date Picker opens a month in a popover instead. For a short strip of the days around today, use a Mini Calendar.",
    file: "src/ui/calendar.rs",
    source: include_str!("../ui/calendar.rs"),
    depends: &["select"],
    extra_files: &[
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::calendar::*;

let date = RwSignal::new(vec![Day::today()]);
view! {
    <Calendar
        class="w-72 rounded-[14px] border border-border"
        value=date
        caption_dropdown=true
        fixed_weeks=true
    />
}"#,
    a11y: "Each month is a grid labeled with its month and year, and each day is a real `<button>` whose label reads the full date and adds today and the selection. Only one day is in the tab order, the arrow keys move between days and skip disabled ones, and the month's name is a live region, so a screen reader announces the new month after a page. To say what the date is for, such as Check-in date, pass `label`, and the calendar becomes a group announced by that name.",
    keys: &[
        ("Arrow Left / Right", "Moves focus to the previous or next day, skipping disabled days, flipped in a right-to-left calendar."),
        ("Arrow Up / Down", "Moves focus to the same day of the week in the previous or next week."),
        ("Shift + Arrow Left / Right", "Moves focus to the same day in the previous or next month."),
        ("Shift + Arrow Up / Down", "Moves focus to the same day in the previous or next year."),
        ("Home / End", "Moves focus to the first or last day of the week."),
        ("Page Up / Down", "Moves focus to the same day in the previous or next month."),
        ("Shift + Page Up / Down", "Moves focus to the same day in the previous or next year."),
        ("Enter / Space", "Selects the focused day."),
    ],
    demos: &[
        ("persian", "Persian calendar", "Navigate Solar Hijri months in Persian and read the corresponding Gregorian date."),
        ("time_zone", "Selected date with time zone", "Today follows your browser’s time zone. The selected value stays a calendar date, so it can be stored as YYYY-MM-DD without shifting to the previous or next day."),
        ("cell_size", "Custom cell size", "Use larger day buttons when a calendar is the primary control on the page."),
        ("basic", "Basic", "One month with previous and next buttons. The calendar keeps track of the selected date."),
        ("range", "Range", "Pick the start and end dates across two months. The months stack when the available space is too narrow for them to sit side by side."),
        ("caption", "Caption", "With `caption_dropdown`, month and year menus replace the month's name. Someone can reach a date years away in two choices instead of paging month by month. The years run from 100 years ago to this year until you set `years`. Use this layout for a birth date or a document date."),
        ("presets", "Presets", "Choose today, tomorrow, three days, one week, or two weeks ahead. The calendar moves to the selected date’s month."),
        ("time", "Date and time", "Pick a date and enter a start and end time with seconds."),
        ("booked_dates", "Booked dates", "Days 12 through 26 are booked. They’re struck through, unavailable for selection, and skipped by the arrow keys."),
        ("custom_days", "Custom days", "Day cells show $100 on weekdays and $120 on weekends. A responsive `--cell-size` gives the prices more room in wider previews."),
        ("week_numbers", "Week numbers", "A column of week numbers runs down the left of the grid, with the 12th of this month selected. `show_week_number` turns it on, counting weeks from Sunday with January 1 in week 1, the US rule."),
        ("multiple", "Multiple", "The 4th, 12th and 18th of this month start selected, and with `mode` set to `Multiple`, clicking a day adds it or takes it back out. Use it for shifts, delivery days or exceptions to a schedule."),
        ("rtl", "RTL", "A month grid with localized month and weekday names and dropdowns for both month and year. In Arabic or Hebrew, ArrowLeft moves to the next day."),
    ],
    demo_source: include_str!("calendar.rs"),
    render,
    api: &[
        (
            "Calendar",
            &[
                ("mode", "CalendarMode", "Single", "`Single`, `Multiple` or `Range`."),
                ("value", "Option<RwSignal<Vec<Day>>>", "None", "The value, when you keep it: one day, several, or a range's start and end."),
                ("default_value", "Vec<Day>", "[]", "The value at the start."),
                ("on_value_change", "Option<Callback<Vec<Day>>>", "None", "Runs with the value after each pick."),
                ("month", "Option<RwSignal<Day>>", "None", "The month on show, when you move it yourself."),
                ("number_of_months", "usize", "1", "Months shown together. They wrap to fit the available width."),
                ("caption_dropdown", "bool", "false", "Month and year menus."),
                ("long_month_names", "bool", "false", "Show full month names in the month menu."),
                ("years", "Option<(i32, i32)>", "100 years back", "The first and last year in the menu."),
                ("disabled", "Option<Callback<Day, bool>>", "None", "Days that can't be picked."),
                ("day_class", "Option<Callback<Day, String>>", "None", "Extra classes for a day."),
                ("day_note", "Option<Callback<Day, String>>", "None", "A short line under a day's number."),
                ("show_week_number", "bool", "false", "A week number column."),
                ("show_outside_days", "bool", "true", "Show dates from adjacent months in otherwise empty cells."),
                ("fixed_weeks", "bool", "false", "Always six rows."),
                ("week_starts_on", "u32", "0", "0 for Sunday, 1 for Monday."),
                ("locale", "Option<CalendarLocale>", "ENGLISH", "Month and weekday names."),
                ("labels", "CalendarLabels", "English labels", "Accessible names for navigation, date controls, and selected and current days."),
                ("system", "CalendarSystem", "Gregorian", "`Persian` displays Solar Hijri months while keeping selections and callbacks in Gregorian dates."),
                ("time_zone", "Option<String>", "Browser zone", "The IANA time zone used to determine today."),
                ("cell_size", "Option<String>", "\"1.75rem\"", "The preferred size of a day. Use `--cell-size` in classes for responsive sizing."),
                ("label", "Option<String>", "None", "Names the calendar."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "Day",
            &[
                ("Day::new(year, month, day)", "Day", "", "A date."),
                ("Day::today()", "Day", "", "Today, in the browser's time zone."),
                ("Day::at_timestamp(ms, zone)", "Option<Day>", "", "Converts an instant in epoch milliseconds to a date in an IANA time zone."),
                ("add_days / add_months", "Day", "", "Date arithmetic."),
                ("weekday()", "u32", "", "0 for Sunday."),
                ("iso()", "String", "", "`2026-11-28`."),
            ],
        ),
    ],
};

demos!(hero, persian, time_zone, basic, range, caption, presets, time, booked_dates, custom_days, cell_size, week_numbers, multiple, rtl);

// <persian>
fn persian() -> impl IntoView {
    let selected = RwSignal::new(vec![Day::new(2026, 3, 21)]);
    let labels = CalendarLabels {
        month: "ماه",
        year: "سال",
        previous_month: "ماه قبل",
        next_month: "ماه بعد",
        today: "امروز",
        selected: "انتخاب‌شده",
    };
    view! {
        <div class="grid min-w-0 max-w-full items-start justify-items-center gap-2">
            <div lang="fa" dir="rtl" class="max-w-full min-w-0">
                <Calendar system=CalendarSystem::Persian value=selected week_starts_on=6 labels=labels label="تقویم خورشیدی" class="rounded-lg border" />
            </div>
            <output class="text-sm text-muted-foreground">
                {move || selected.with(|days| days.first().map(|day| format!("Gregorian date {}", day.iso())).unwrap_or_default())}
            </output>
        </div>
    }
}
// </persian>

// <time_zone>
fn time_zone() -> impl IntoView {
    let zone = Day::browser_time_zone().unwrap_or_else(|| "UTC".to_owned());
    let selected = RwSignal::new(Vec::<Day>::new());
    view! {
        <div class="grid min-w-0 max-w-full justify-items-center gap-2">
            <Calendar label="Date in your time zone" time_zone=zone.clone() value=selected class="rounded-lg border" />
            <p class="max-w-full wrap-anywhere text-center text-sm text-muted-foreground">{zone}</p>
            <output class="text-sm tabular-nums" aria-label="Selected date">
                {move || selected.with(|days| days.first().map_or_else(|| "Choose a date".to_owned(), |day| day.iso()))}
            </output>
        </div>
    }
}
// </time_zone>

// <cell_size>
fn cell_size() -> impl IntoView {
    view! { <Calendar cell_size="2.25rem" label="Choose a date" fixed_weeks=true class="rounded-lg border" /> }
}
// </cell_size>

// <hero>
fn hero() -> impl IntoView {
    let date = RwSignal::new(vec![Day::today()]);
    let this_year = Day::today().year;
    view! {
        <Calendar
            class="w-72 rounded-[14px] border border-border shadow-xs"
            value=date
            caption_dropdown=true
            years=(this_year - 100, this_year + 10)
            fixed_weeks=true
        />
    }
}
// </hero>

// <basic>
fn basic() -> impl IntoView {
    view! { <Calendar class="rounded-[14px] border border-border shadow-xs" /> }
}
// </basic>

// <range>
fn range() -> impl IntoView {
    let today = Day::today();
    let from = Day::new(today.year, 1, 12);
    let dates = RwSignal::new(vec![from, from.add_days(30)]);
    view! {
        <Calendar
            class="rounded-[14px] border border-border shadow-xs"
            mode=CalendarMode::Range
            value=dates
            number_of_months=2
        />
    }
}
// </range>

// <caption>
fn caption() -> impl IntoView {
    view! { <Calendar class="rounded-[14px] border border-border shadow-xs" caption_dropdown=true /> }
}
// </caption>

// <presets>
fn presets() -> impl IntoView {
    let today = Day::today();
    let date = RwSignal::new(vec![today]);
    let month = RwSignal::new(today.first_of_month());
    // A preset moves the selection and the month on show together.
    let choose = move |day: Day| {
        date.set(vec![day]);
        month.set(day.first_of_month());
    };
    view! {
        <div class="flex w-72 max-w-full min-w-0 flex-col gap-2 rounded-[14px] border border-border bg-background p-2 shadow-xs">
            <Calendar value=date month=month fixed_weeks=true class="w-full" />
            <div class="flex flex-wrap gap-2 border-t border-border px-2 pt-3 pb-1" role="group" aria-label="Date presets">
                {[("Today", 0), ("Tomorrow", 1), ("In 3 days", 3), ("In a week", 7), ("In 2 weeks", 14)]
                    .into_iter().map(|(label, offset)| view! {
                        <Button variant=Variant::Outline size=Size::Sm class="flex-1"
                            on:click=move |_| choose(today.add_days(offset))>{label}</Button>
                    }).collect_view()}
            </div>
        </div>
    }
}
// </presets>

// <time>
fn time() -> impl IntoView {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let start_id = format!("calendar-start-{id}");
    let end_id = format!("calendar-end-{id}");
    view! {
        <div class="flex w-fit max-w-full min-w-0 flex-col rounded-[14px] border border-border bg-background shadow-xs">
            <Calendar default_value=vec![Day::today()] class="w-full" />
            <FieldGroup class="gap-3 border-t border-border p-3">
                <Field>
                    <FieldLabel html_for=start_id.clone()>"Start time"</FieldLabel>
                    <Input attr:id=start_id attr:r#type="time" attr:step="1" attr:value="10:30:00" />
                </Field>
                <Field>
                    <FieldLabel html_for=end_id.clone()>"End time"</FieldLabel>
                    <Input attr:id=end_id attr:r#type="time" attr:step="1" attr:value="12:30:00" />
                </Field>
            </FieldGroup>
        </div>
    }
}
// </time>

// <booked_dates>
fn booked_dates() -> impl IntoView {
    let today = Day::today();
    let booked = move |day: Day| day.year == today.year && day.month == 1 && (12..=26).contains(&day.day);
    view! {
        <Calendar
            class="rounded-[14px] border border-border shadow-xs"
            default_value=vec![Day::new(today.year, 1, 6)]
            disabled=booked
            day_class=move |day: Day| if booked(day) { "line-through".to_string() } else { String::new() }
        />
    }
}
// </booked_dates>

// <custom_days>
fn custom_days() -> impl IntoView {
    let year = Day::today().year;
    let month = RwSignal::new(Day::new(year, 12, 1));
    let dates = RwSignal::new(vec![Day::new(year, 12, 8), Day::new(year, 12, 18)]);
    let price = |day: Day| if matches!(day.weekday(), 0 | 6) { "$120".to_string() } else { "$100".to_string() };
    view! {
        <Calendar
            class="rounded-[14px] border border-border shadow-xs [--cell-size:2.5rem] @md:[--cell-size:3rem]"
            mode=CalendarMode::Range
            value=dates
            month=month
            caption_dropdown=true
            long_month_names=true
            day_note=move |day: Day| if day.first_of_month() == month.get() { price(day) } else { String::new() }
        />
    }
}
// </custom_days>

// <week_numbers>
fn week_numbers() -> impl IntoView {
    let today = Day::today();
    view! {
        <Calendar
            class="rounded-[14px] border border-border shadow-xs"
            default_value=vec![Day::new(today.year, 1, 12)]
            show_week_number=true
        />
    }
}
// </week_numbers>

// <multiple>
fn multiple() -> impl IntoView {
    let today = Day::today();
    let days = [4, 12, 18].map(|d| Day::new(today.year, today.month, d)).to_vec();
    view! {
        <Calendar class="rounded-[14px] border border-border shadow-xs" mode=CalendarMode::Multiple default_value=days />
    }
}
// </multiple>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    let labels = CalendarLabels {
        month: lang.text("الشهر", "חודש"),
        year: lang.text("السنة", "שנה"),
        previous_month: lang.text("الشهر السابق", "לחודש הקודם"),
        next_month: lang.text("الشهر التالي", "לחודש הבא"),
        today: lang.text("اليوم", "היום"),
        selected: lang.text("محدد", "נבחר"),
    };
    let locale = CalendarLocale {
        months: [
            lang.text("يناير", "ינואר"), lang.text("فبراير", "פברואר"), lang.text("مارس", "מרץ"),
            lang.text("أبريل", "אפריל"), lang.text("مايو", "מאי"), lang.text("يونيو", "יוני"),
            lang.text("يوليو", "יולי"), lang.text("أغسطس", "אוגוסט"), lang.text("سبتمبر", "ספטמבר"),
            lang.text("أكتوبر", "אוקטובר"), lang.text("نوفمبر", "נובמבר"), lang.text("ديسمبر", "דצמבר"),
        ],
        weekdays_short: [
            lang.text("ح", "א"), lang.text("ن", "ב"), lang.text("ث", "ג"),
            lang.text("ر", "ד"), lang.text("خ", "ה"), lang.text("ج", "ו"),
            lang.text("س", "ש"),
        ],
        weekdays_long: [
            lang.text("يوم الأحد", "יום ראשון"), lang.text("يوم الاثنين", "יום שני"), lang.text("يوم الثلاثاء", "יום שלישי"),
            lang.text("يوم الأربعاء", "יום רביעי"), lang.text("يوم الخميس", "יום חמישי"), lang.text("يوم الجمعة", "יום שישי"),
            lang.text("يوم السبت", "שבת"),
        ],
    };
    view! {
        <Calendar
            class="rounded-[14px] border border-border shadow-xs"
            default_value=vec![Day::today()]
            locale=locale
            labels=labels
            caption_dropdown=true
            label=lang.text("التقويم", "לוח שנה")
            attr:dir="rtl"
        />
    }
}
// </rtl>
