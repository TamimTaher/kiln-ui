use crate::site::Doc;
use crate::ui::calendar::{CalendarLabels, CalendarLocale, CalendarMode, Day, ENGLISH};
use crate::ui::date_picker::*;
use crate::ui::field::*;
use crate::ui::input::Input;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "date-picker",
    group: "Dates",
    title: "Date Picker",
    icon: crate::icons::NAV_DATE_PICKER,
    summary: "A button or typed field that opens a month in a popover, for one date or a range, with year menus and a time field.",
    intro: "A date picker is a form field for a date: a button, or a text input, that opens a month in a popover and closes once a day is picked, leaving the date written in the field. Use it when the date is one entry among others, as in a booking form or a profile. When choosing the date is the main task and the month should stay in view, use a Calendar. For a date typed segment by segment with no popover at all, use a Date Input.",
    file: "src/ui/date_picker.rs",
    source: include_str!("../ui/date_picker.rs"),
    depends: &["calendar", "input-group"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::date_picker::{DateFormat, DatePicker};

view! { <DatePicker placeholder="Pick a date" format=DateFormat::Long calendar_icon=true /> }"#,
    a11y: "The trigger is a button that says it opens a dialog, and opening moves focus into the grid, onto the selected day when there is one. Each day is labeled with its full date. The trigger is named Open calendar followed by the date or the placeholder it shows; pass a field label's id as `labelled_by`, as the Basic demo does, and the label takes the place of Open calendar.",
    keys: &[
        ("Enter / Space", "On the trigger, opens the calendar. On a day, selects it and closes the calendar, or in a range waits for the second day. In the input, Enter commits the typed date."),
        ("Arrow keys", "Move focus between days, into the next or previous month when they have to."),
        ("Page Up / Down", "Moves focus to the same day in the previous or next month; with Shift, the previous or next year."),
        ("Esc", "Closes the calendar without changing the date."),
    ],
    demos: &[
        ("basic", "Basic", "A button under a Date label shows the selected day in long form. Pick a day to close the calendar."),
        ("range", "Range Picker", "Two months open side by side when there is room and stack on narrow screens. Pick a start and end date to complete the range."),
        ("disabled_dates", "Disabled dates", "Weekends, the 3rd through the 7th of this month and the 22nd can't be picked: `disabled` returns true for each, and they stay in the grid, dimmed. The button shows the picked date in long form through `format`."),
        ("dob", "Date of Birth", "Choose a month and year from the calendar controls, then select the birthday. `open` and `value` are held in signals."),
        ("input", "Input", "Type June 1, 2025, 06/01/2025, or 2025-06-01. Enter or leaving the field commits the date, and Arrow Down or the calendar button opens the selected month."),
        ("time", "Time Picker", "Choose a date and enter a time with seconds. The fields sit together when there is room and wrap on narrow screens."),
        ("natural_language", "Natural Language Picker", "Try tomorrow, next Friday, or in 2 weeks. The line below shows the resolved date. Picking a day from the calendar writes it into the field."),
        ("rtl", "RTL", "Open a right-to-left calendar in Arabic or Hebrew, then pick a day to see the localized date on the trigger."),
    ],
    demo_source: include_str!("date_picker.rs"),
    render,
    api: &[
        (
            "DatePicker",
            &[
                ("mode", "CalendarMode", "Single", "`Single` or `Range`."),
                ("value", "Option<RwSignal<Vec<Day>>>", "None", "The date, or a range's start and end, when you keep it."),
                ("default_value", "Vec<Day>", "[]", "The value at the start."),
                ("on_value_change", "Option<Callback<Vec<Day>>>", "None", "Runs after each pick."),
                ("open", "Option<RwSignal<bool>>", "None", "Whether the popover is open, when you keep that."),
                ("placeholder", "String", "\"Pick a date\"", "Shown before a date is picked."),
                ("format", "DateFormat", "Numeric", "`Numeric`, `Short` (Nov 28, 2026), or `Long` (November 28, 2026)."),
                ("number_of_months", "usize", "1", "Months shown at once. They stack when the popover is narrow."),
                ("caption_dropdown", "bool", "false", "Month and year menus."),
                ("disabled", "Option<Callback<Day, bool>>", "None", "Days that can't be picked."),
                ("locale", "Option<CalendarLocale>", "ENGLISH", "Month and weekday names."),
                ("calendar_labels", "CalendarLabels", "English labels", "Accessible names for navigation and day states."),
                ("calendar_label", "&str", "Calendar", "Accessible name of the calendar popover."),
                ("labelled_by", "Option<String>", "None", "The id of a visible label."),
                ("id", "Option<String>", "None", "The trigger button's id for a label's `html_for`."),
                ("calendar_icon", "bool", "false", "Shows a leading calendar icon in place of the chevron."),
                ("class", "String", "\"\"", "Classes for the button; a width replaces `w-[212px]`."),
            ],
        ),
        (
            "DatePickerInput",
            &[
                ("value / default_value / on_value_change", "", "", "As on DatePicker."),
                ("default_text", "Option<String>", "the date", "The text at the start."),
                ("parse", "Option<Callback<String, Option<Day>>>", "None", "Reads custom phrases alongside US numeric, named-month, and ISO dates."),
                ("keep_text", "bool", "false", "Keeps a valid typed phrase until a calendar day is picked."),
                ("id", "Option<String>", "None", "For a label's `html_for`."),
                ("label", "Option<String>", "None", "Its accessible name."),
            ],
        ),
    ],
};

demos!(hero, basic, range, disabled_dates, dob, input, time, natural_language, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! { <DatePicker placeholder="Pick a date" format=DateFormat::Long calendar_icon=true /> }
}
// </hero>

// <basic>
fn basic() -> impl IntoView {
    view! {
        <Field class="w-fit">
            <FieldLabel html_for="date-basic" attr:id="date-basic-label">"Date"</FieldLabel>
            <DatePicker id="date-basic" labelled_by="date-basic-label" format=DateFormat::Long calendar_icon=true />
        </Field>
    }
}
// </basic>

// <range>
fn range() -> impl IntoView {
    let from = Day::new(Day::today().year, 1, 20);
    view! {
        <Field class="w-full max-w-72">
            <FieldLabel html_for="date-range" attr:id="date-range-label">"Date range"</FieldLabel>
            <DatePicker id="date-range" labelled_by="date-range-label" mode=CalendarMode::Range
                default_value=vec![from, from.add_days(20)] number_of_months=2
                placeholder="Pick a range" format=DateFormat::Short calendar_icon=true class="w-full" />
        </Field>
    }
}
// </range>

// <disabled_dates>
fn disabled_dates() -> impl IntoView {
    let today = Day::today();
    let unavailable = move |day: Day| {
        let this_month = day.year == today.year && day.month == today.month;
        matches!(day.weekday(), 0 | 6) || (this_month && ((3..=7).contains(&day.day) || day.day == 22))
    };
    view! { <DatePicker disabled=unavailable format=DateFormat::Long class="w-60" /> }
}
// </disabled_dates>

// <dob>
fn dob() -> impl IntoView {
    let open = RwSignal::new(false);
    let birthday = RwSignal::new(Vec::new());
    view! {
        <Field class="w-fit">
            <FieldLabel html_for="date-dob" attr:id="dob-label">"Date of birth"</FieldLabel>
            <DatePicker
                id="date-dob"
                open=open
                value=birthday
                caption_dropdown=true
                placeholder="Select date"
                format=DateFormat::Long
                labelled_by="dob-label"
            />
        </Field>
    }
}
// </dob>

// <input>
fn input() -> impl IntoView {
    view! {
        <Field class="w-fit">
            <FieldLabel html_for="subscription-date">"Subscription Date"</FieldLabel>
            <DatePickerInput id="subscription-date" format=DateFormat::Long placeholder="June 1, 2025" default_value=vec![Day::new(2025, 6, 1)] />
        </Field>
    }
}
// </input>

// <time>
fn time() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-72 flex-wrap items-start gap-x-4 gap-y-3">
            <Field class="w-fit">
                <FieldLabel html_for="time-date" attr:id="time-date-label">"Date"</FieldLabel>
                <DatePicker id="time-date" caption_dropdown=true labelled_by="time-date-label" placeholder="Select date" format=DateFormat::Long class="w-36" />
            </Field>
            <Field class="w-32 max-w-full">
                <FieldLabel html_for="time-picker">"Time"</FieldLabel>
                <Input
                    class="appearance-none bg-background [&::-webkit-calendar-picker-indicator]:hidden"
                    attr:id="time-picker"
                    attr:r#type="time"
                    attr:step="1"
                    attr:value="10:30:00"
                />
            </Field>
        </div>
    }
}
// </time>

// <natural_language>
fn relative_day(today: Day, text: &str) -> Option<Day> {
    let text = text.trim().to_ascii_lowercase();
    match text.as_str() {
        "today" => return Some(today),
        "tomorrow" => return Some(today.add_days(1)),
        "yesterday" => return Some(today.add_days(-1)),
        "next week" => return Some(today.add_days(7)),
        "last week" => return Some(today.add_days(-7)),
        _ => {}
    }
    if let Some(name) = text.strip_prefix("next ") {
        let weekday = ENGLISH.weekdays_long.iter().position(|day| name.eq_ignore_ascii_case(day) || name.eq_ignore_ascii_case(&day[..3]))?;
        let ahead = (weekday as i64 - i64::from(today.weekday()) - 1).rem_euclid(7) + 1;
        return Some(today.add_days(ahead));
    }
    let (phrase, sign) = if let Some(phrase) = text.strip_prefix("in ") {
        (phrase, 1)
    } else {
        (text.strip_suffix(" ago")?, -1)
    };
    let mut words = phrase.split_whitespace();
    let amount = match words.next()? {
        "a" | "an" => 1,
        number => number.parse::<i32>().ok().filter(|amount| (0..=100_000).contains(amount))?,
    } * sign;
    let unit = words.next()?;
    if words.next().is_some() { return None }
    let day = match unit {
        "day" | "days" => today.add_days(i64::from(amount)),
        "week" | "weeks" => today.add_days(i64::from(amount) * 7),
        "month" | "months" => today.add_months(amount),
        "year" | "years" => today.add_months(amount * 12),
        _ => return None,
    };
    (1000..=9999).contains(&day.year).then_some(day)
}

fn natural_language() -> impl IntoView {
    let date = RwSignal::new(vec![Day::today().add_days(2)]);
    let spelled = move || {
        date.get().first().map(|day| format!("Your post will be published on {}.", DateFormat::Long.write(*day, ENGLISH)))
    };
    view! {
        <Field class="w-72 max-w-full">
            <FieldLabel html_for="natural-date">"Schedule Date"</FieldLabel>
            <DatePickerInput
                id="natural-date"
                class="w-full"
                value=date
                default_text="In 2 days"
                placeholder="Tomorrow or next week"
                parse=|text: String| relative_day(Day::today(), &text)
                format=DateFormat::Long
                caption_dropdown=true
                keep_text=true
            />
            <FieldDescription>{spelled}</FieldDescription>
        </Field>
    }
}
// </natural_language>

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
        <div dir="rtl">
            <span id="rtl-date-label" class="sr-only">{lang.text("التاريخ", "תאריך")}</span>
            <DatePicker locale=locale placeholder=lang.text("اختر تاريخًا", "בחרו תאריך")
                calendar_label=lang.text("التقويم", "לוח שנה") calendar_labels=labels
                labelled_by="rtl-date-label" format=DateFormat::Long calendar_icon=true />
        </div>
    }
}
// </rtl>
