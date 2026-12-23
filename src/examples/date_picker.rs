//! Examples of Date Picker: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CALENDAR};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::calendar::{Calendar, CalendarMode, Day, ENGLISH};
use crate::ui::date_picker::{DateFormat, DatePicker, CALENDAR_POPOVER_LAYOUT};
use crate::ui::field::{Field, FieldLabel};
use crate::ui::input::Input;
use crate::ui::popover::{Popover, PopoverContent, PopoverTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "date-picker",
    title: "Date Picker",
    summary: "A button that opens a calendar: single days, ranges and several days, with times, quick picks, month and year menus, and days you can't choose.",
    examples: &[
        ("date-picker-as-appointment-picker", "Date Picker as Appointment Picker", "Standard", "A calendar with the day's free times beside it. The button shows the day and the time you picked."),
        ("date-picker-with-custom-select-day-style", "Date Picker with Custom Select Day Style", "Standard", "A calendar whose days are round, with three days of this month marked in bold on a tint."),
        ("date-picker-with-date-and-time", "Date Picker with Date and Time", "Standard", "A calendar with a time field under it. The button shows both."),
        ("date-picker-with-disabled-dates", "Date Picker with Disabled Dates", "Standard", "Weekends, the 3rd to the 7th of this month and the 22nd are struck out and can't be chosen."),
        ("date-picker-with-month-and-year-selector", "Date Picker with Month and Year Selector", "Standard", "The calendar's heading is a month menu and a year menu, so a date years away is two choices and a click."),
        ("date-picker-with-multiple-day-selection", "Date Picker with Multiple Day Selection", "Standard", "Any number of days can be chosen, and the button counts them. Three are chosen to begin with."),
        ("date-picker-with-natural-language", "Date Picker with Natural Language", "Standard", "Quick picks in plain words beside the calendar: today, tomorrow, in a week. Each moves the selection and the month on show."),
        ("date-picker-with-range", "Date Picker with Range", "Standard", "A first and a last day, chosen across two months shown side by side."),
    ],
    source: include_str!("date_picker.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "date-picker-as-appointment-picker" => date_picker_as_appointment_picker().into_any(),
        "date-picker-with-custom-select-day-style" => date_picker_with_custom_select_day_style().into_any(),
        "date-picker-with-date-and-time" => date_picker_with_date_and_time().into_any(),
        "date-picker-with-disabled-dates" => date_picker_with_disabled_dates().into_any(),
        "date-picker-with-month-and-year-selector" => date_picker_with_month_and_year_selector().into_any(),
        "date-picker-with-multiple-day-selection" => date_picker_with_multiple_day_selection().into_any(),
        "date-picker-with-natural-language" => date_picker_with_natural_language().into_any(),
        "date-picker-with-range" => date_picker_with_range().into_any(),
        _ => ().into_any(),
    }
}

// <date-picker-as-appointment-picker>
fn date_picker_as_appointment_picker() -> impl IntoView {
    let date = RwSignal::new(vec![Day::today()]);
    let time = RwSignal::new("09:00 AM");
    let times = [
        "09:00 AM", "09:30 AM", "10:00 AM", "10:30 AM", "11:00 AM", "11:30 AM", "12:00 PM", "12:30 PM",
        "01:00 PM", "01:30 PM", "02:00 PM", "02:30 PM", "03:00 PM", "03:30 PM", "04:00 PM", "04:30 PM",
    ];
    view! {
        <Popover>
            <PopoverTrigger class="w-64 max-w-full justify-start font-normal">
                <Icon d=CALENDAR />
                <span class="truncate">{move || format!("{}, {}", DateFormat::Long.write(date.get()[0], ENGLISH), time.get())}</span>
            </PopoverTrigger>
            <PopoverContent class=format!("{CALENDAR_POPOVER_LAYOUT} gap-0 p-0 max-[28rem]:w-54 min-[28rem]:flex-row") attr:aria-label="Appointment calendar">
                <Calendar value=date fixed_weeks=true class="shrink-0" />
                <div class="flex w-full shrink-0 flex-col border-t border-border min-[28rem]:w-36 min-[28rem]:border-s min-[28rem]:border-t-0">
                    <p class="border-b border-border px-3 py-2 text-sm font-medium">"Available Times"</p>
                    <div class="flex flex-col gap-1 p-2 min-[28rem]:max-h-64 min-[28rem]:overflow-y-auto">
                        {times
                            .map(|slot| view! {
                                <button
                                    type="button"
                                    class="cursor-pointer rounded-md px-2 py-1.5 text-start text-sm outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring aria-pressed:bg-primary aria-pressed:text-primary-foreground"
                                    aria-pressed=move || (time.get() == slot).to_string()
                                    on:click=move |_| time.set(slot)
                                >
                                    {slot}
                                </button>
                            })
                            .collect_view()}
                    </div>
                </div>
            </PopoverContent>
        </Popover>
    }
}
// </date-picker-as-appointment-picker>

// <date-picker-with-custom-select-day-style>
fn date_picker_with_custom_select_day_style() -> impl IntoView {
    let today = Day::today();
    let date = RwSignal::new(vec![today]);
    // Every day is round; the 6th, 14th and 25th of this month stand out.
    let marked = move |day: Day| {
        if day.year == today.year && day.month == today.month && [6, 14, 25].contains(&day.day) {
            "rounded-full bg-primary/15 font-bold".to_string()
        } else {
            "rounded-full".to_string()
        }
    };
    view! {
        <Popover>
            <PopoverTrigger class="w-56 max-w-full justify-start font-normal">
                <Icon d=CALENDAR />
                {move || DateFormat::Long.write(date.get()[0], ENGLISH)}
            </PopoverTrigger>
            <PopoverContent class=format!("{CALENDAR_POPOVER_LAYOUT} p-0") attr:aria-label="Calendar">
                <Calendar value=date day_class=marked />
            </PopoverContent>
        </Popover>
    }
}
// </date-picker-with-custom-select-day-style>

// <date-picker-with-date-and-time>
fn date_picker_with_date_and_time() -> impl IntoView {
    let date = RwSignal::new(vec![Day::today()]);
    let time = RwSignal::new("12:00".to_string());
    view! {
        <Popover>
            <PopoverTrigger class="w-64 max-w-full justify-start font-normal">
                <Icon d=CALENDAR />
                <span class="truncate">{move || format!("{} at {}", DateFormat::Long.write(date.get()[0], ENGLISH), time.get())}</span>
            </PopoverTrigger>
            <PopoverContent class=format!("{CALENDAR_POPOVER_LAYOUT} p-0") attr:aria-label="Date and time">
                <Calendar value=date fixed_weeks=true class="shrink-0" />
                <Field class="border-t border-border p-3">
                    <FieldLabel html_for="date-and-time-time">"Time"</FieldLabel>
                    <Input
                        attr:id="date-and-time-time"
                        attr:r#type="time"
                        prop:value=move || time.get()
                        on:input=move |ev| time.set(event_target_value(&ev))
                    />
                </Field>
            </PopoverContent>
        </Popover>
    }
}
// </date-picker-with-date-and-time>

// <date-picker-with-disabled-dates>
fn date_picker_with_disabled_dates() -> impl IntoView {
    let today = Day::today();
    let unavailable = move |day: Day| {
        let this_month = day.year == today.year && day.month == today.month;
        matches!(day.weekday(), 0 | 6) || (this_month && ((3..=7).contains(&day.day) || day.day == 22))
    };
    view! {
        <DatePicker disabled=unavailable format=DateFormat::Long class="w-60" />
    }
}
// </date-picker-with-disabled-dates>

// <date-picker-with-month-and-year-selector>
fn date_picker_with_month_and_year_selector() -> impl IntoView {
    view! {
        <DatePicker caption_dropdown=true default_value=vec![Day::today()] format=DateFormat::Long class="w-60" />
    }
}
// </date-picker-with-month-and-year-selector>

// <date-picker-with-multiple-day-selection>
fn date_picker_with_multiple_day_selection() -> impl IntoView {
    let today = Day::today();
    let dates = RwSignal::new([4, 15, 24].map(|day| Day::new(today.year, today.month, day)).to_vec());
    view! {
        <Popover>
            <PopoverTrigger class="w-56 max-w-full justify-start font-normal">
                <Icon d=CALENDAR />
                {move || match dates.with(Vec::len) {
                    0 => "Pick dates".to_string(),
                    1 => "1 date selected".to_string(),
                    n => format!("{n} dates selected"),
                }}
            </PopoverTrigger>
            <PopoverContent class=format!("{CALENDAR_POPOVER_LAYOUT} p-0") attr:aria-label="Calendar">
                <Calendar mode=CalendarMode::Multiple value=dates />
            </PopoverContent>
        </Popover>
    }
}
// </date-picker-with-multiple-day-selection>

// <date-picker-with-natural-language>
fn date_picker_with_natural_language() -> impl IntoView {
    let today = Day::today();
    let date = RwSignal::new(vec![today]);
    let month = RwSignal::new(today.first_of_month());
    let choose = move |day: Day| {
        date.set(vec![day]);
        month.set(day.first_of_month());
    };
    let picks = [("Today", 0), ("Tomorrow", 1), ("In 3 days", 3), ("In a week", 7), ("In 2 weeks", 14), ("In a month", 30)];
    view! {
        <Popover>
            <PopoverTrigger class="w-56 max-w-full justify-start font-normal">
                <Icon d=CALENDAR />
                {move || DateFormat::Long.write(date.get()[0], ENGLISH)}
            </PopoverTrigger>
            <PopoverContent class=format!("{CALENDAR_POPOVER_LAYOUT} gap-0 p-0 max-[28rem]:w-54 min-[28rem]:flex-row") attr:aria-label="Calendar with quick picks">
                <div class="flex w-full shrink-0 flex-col gap-1 border-b border-border p-2 min-[28rem]:w-36 min-[28rem]:border-e min-[28rem]:border-b-0">
                    <p class="px-2 py-1 text-xs font-medium text-muted-foreground">"Quick Select"</p>
                    {picks
                        .map(|(label, days)| view! {
                            <Button variant=Variant::Ghost size=Size::Sm class="justify-start" on:click=move |_| choose(today.add_days(days))>
                                {label}
                            </Button>
                        })
                        .collect_view()}
                </div>
                <Calendar value=date month=month fixed_weeks=true class="shrink-0" />
            </PopoverContent>
        </Popover>
    }
}
// </date-picker-with-natural-language>

// <date-picker-with-range>
fn date_picker_with_range() -> impl IntoView {
    let today = Day::today();
    view! {
        <DatePicker
            mode=CalendarMode::Range
            default_value=vec![Day::new(today.year, today.month, 6), Day::new(today.year, today.month, 22)]
            number_of_months=2
            placeholder="Pick a range"
            class="w-72"
        />
    }
}
// </date-picker-with-range>
