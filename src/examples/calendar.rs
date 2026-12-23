//! Examples of Calendar: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::calendar::{Calendar, CalendarMode, Day};
use crate::ui::dialog::{Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger};
use crate::ui::field::{Field, FieldLabel};
use crate::ui::input::Input;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "calendar",
    title: "Calendar",
    summary: "A month of days to choose from: one day, several, or a range, with times, shortcuts, month and year menus and blocked days, each on the page and in a dialog.",
    examples: &[
        ("calendar-as-appointment-picker", "Calendar as Appointment Picker", "Standard", "A calendar with the free times of the day beside it. No time is chosen until you press one."),
        ("calendar-as-appointment-picker-in-dialog", "Calendar as Appointment Picker in Dialog", "Dialog", "A calendar with the free times of the day beside it. No time is chosen until you press one. Here it opens in a dialog from a button."),
        ("calendar-with-custom-select-day-style", "Calendar with Custom Select Day Style", "Standard", "Round days, with three of this month's marked as booked in bold on a tint. They can still be chosen."),
        ("calendar-with-custom-select-day-style-in-dialog", "Calendar with Custom Select Day Style in Dialog", "Dialog", "Round days, with three of this month's marked as booked in bold on a tint. They can still be chosen. Here it opens in a dialog from a button."),
        ("calendar-with-date-and-time", "Calendar with Date and Time", "Standard", "A calendar with a time field under it. The day and the time are kept apart."),
        ("calendar-with-date-and-time-in-dialog", "Calendar with Date and Time in Dialog", "Dialog", "A calendar with a time field under it. The day and the time are kept apart. Here it opens in a dialog from a button."),
        ("calendar-with-disabled-dates", "Calendar with Disabled Dates", "Standard", "Weekends, the 3rd to the 7th of this month and the 22nd are struck out and can't be chosen."),
        ("calendar-with-disabled-dates-in-dialog", "Calendar with Disabled Dates in Dialog", "Dialog", "Weekends, the 3rd to the 7th of this month and the 22nd are struck out and can't be chosen. Here it opens in a dialog from a button."),
        ("calendar-with-month-and-year-selector", "Calendar with Month and Year Selector", "Standard", "The heading is a month menu and a year menu, so a far-off date is two choices away."),
        ("calendar-with-month-and-year-selector-in-dialog", "Calendar with Month and Year Selector in Dialog", "Dialog", "The heading is a month menu and a year menu, so a far-off date is two choices away. Here it opens in a dialog from a button."),
        ("calendar-with-multiple-day-selection", "Calendar with Multiple Day Selection", "Standard", "Any number of days can be chosen. Three of this month's are to begin with."),
        ("calendar-with-multiple-day-selection-in-dialog", "Calendar with Multiple Day Selection in Dialog", "Dialog", "Any number of days can be chosen. Three of this month's are to begin with. Here it opens in a dialog from a button."),
        ("calendar-with-natural-language", "Calendar with Natural Language", "Standard", "Shortcuts in plain words beside the calendar. Each moves the selection and the month on show."),
        ("calendar-with-natural-language-in-dialog", "Calendar with Natural Language in Dialog", "Dialog", "Shortcuts in plain words beside the calendar. Each moves the selection and the month on show. Here it opens in a dialog from a button."),
        ("calendar-with-range", "Calendar with Range", "Standard", "Two months side by side, with a range from the 8th to the 22nd of this month chosen."),
        ("calendar-with-range-in-dialog", "Calendar with Range in Dialog", "Dialog", "Two months side by side, with a range from the 8th to the 22nd of this month chosen. Here it opens in a dialog from a button."),
    ],
    source: include_str!("calendar.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "calendar-as-appointment-picker" => calendar_as_appointment_picker().into_any(),
        "calendar-as-appointment-picker-in-dialog" => calendar_as_appointment_picker_in_dialog().into_any(),
        "calendar-with-custom-select-day-style" => calendar_with_custom_select_day_style().into_any(),
        "calendar-with-custom-select-day-style-in-dialog" => calendar_with_custom_select_day_style_in_dialog().into_any(),
        "calendar-with-date-and-time" => calendar_with_date_and_time().into_any(),
        "calendar-with-date-and-time-in-dialog" => calendar_with_date_and_time_in_dialog().into_any(),
        "calendar-with-disabled-dates" => calendar_with_disabled_dates().into_any(),
        "calendar-with-disabled-dates-in-dialog" => calendar_with_disabled_dates_in_dialog().into_any(),
        "calendar-with-month-and-year-selector" => calendar_with_month_and_year_selector().into_any(),
        "calendar-with-month-and-year-selector-in-dialog" => calendar_with_month_and_year_selector_in_dialog().into_any(),
        "calendar-with-multiple-day-selection" => calendar_with_multiple_day_selection().into_any(),
        "calendar-with-multiple-day-selection-in-dialog" => calendar_with_multiple_day_selection_in_dialog().into_any(),
        "calendar-with-natural-language" => calendar_with_natural_language().into_any(),
        "calendar-with-natural-language-in-dialog" => calendar_with_natural_language_in_dialog().into_any(),
        "calendar-with-range" => calendar_with_range().into_any(),
        "calendar-with-range-in-dialog" => calendar_with_range_in_dialog().into_any(),
        _ => ().into_any(),
    }
}

// <calendar-as-appointment-picker>
fn calendar_as_appointment_picker() -> impl IntoView {
    let time = RwSignal::new("");
    let times = ["09:00 AM", "09:30 AM", "10:00 AM", "10:30 AM", "11:00 AM", "11:30 AM", "01:00 PM", "01:30 PM", "02:00 PM", "02:30 PM", "03:00 PM", "03:30 PM", "04:00 PM", "04:30 PM"];
    view! {
        <div class="flex w-fit max-w-full rounded-[14px] border border-border bg-background shadow-xs">
            <Calendar default_value=vec![Day::today()] fixed_weeks=true />
            <div class="flex w-36 flex-col border-s border-border">
                <p class="border-b border-border px-3 py-2 text-sm font-medium">"Available Times"</p>
                <div class="flex max-h-64 flex-col gap-1 overflow-y-auto p-2">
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
        </div>
    }
}
// </calendar-as-appointment-picker>

// <calendar-as-appointment-picker-in-dialog>
fn calendar_as_appointment_picker_in_dialog() -> impl IntoView {
    let time = RwSignal::new("");
    let times = ["09:00 AM", "09:30 AM", "10:00 AM", "10:30 AM", "11:00 AM", "11:30 AM", "01:00 PM", "01:30 PM", "02:00 PM", "02:30 PM", "03:00 PM", "03:30 PM", "04:00 PM", "04:30 PM"];
    view! {
        <Dialog>
            <DialogTrigger>"Book Appointment"</DialogTrigger>
            <DialogContent class="sm:max-w-fit">
                <DialogHeader>
                    <DialogTitle>"Book Appointment"</DialogTitle>
                    <DialogDescription>"Choose from the calendar, then close the dialog."</DialogDescription>
                </DialogHeader>
                <div class="flex justify-center overflow-x-auto">
                    <div class="flex w-fit max-w-full rounded-[14px] border border-border">
                        <Calendar default_value=vec![Day::today()] fixed_weeks=true />
                        <div class="flex w-36 flex-col border-s border-border">
                            <p class="border-b border-border px-3 py-2 text-sm font-medium">"Available Times"</p>
                            <div class="flex max-h-64 flex-col gap-1 overflow-y-auto p-2">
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
                    </div>
                </div>
            </DialogContent>
        </Dialog>
    }
}
// </calendar-as-appointment-picker-in-dialog>

// <calendar-with-custom-select-day-style>
fn calendar_with_custom_select_day_style() -> impl IntoView {
    let today = Day::today();
    let booked = move |day: Day| {
        if day.year == today.year && day.month == today.month && [6, 14, 25].contains(&day.day) {
            "rounded-full bg-primary/15 font-bold".to_string()
        } else {
            "rounded-full".to_string()
        }
    };
    view! {
        <Calendar class="rounded-[14px] border border-border bg-background shadow-xs" default_value=vec![today] day_class=booked />
    }
}
// </calendar-with-custom-select-day-style>

// <calendar-with-custom-select-day-style-in-dialog>
fn calendar_with_custom_select_day_style_in_dialog() -> impl IntoView {
    let today = Day::today();
    let booked = move |day: Day| {
        if day.year == today.year && day.month == today.month && [6, 14, 25].contains(&day.day) {
            "rounded-full bg-primary/15 font-bold".to_string()
        } else {
            "rounded-full".to_string()
        }
    };
    view! {
        <Dialog>
            <DialogTrigger>"Select Date"</DialogTrigger>
            <DialogContent class="sm:max-w-fit">
                <DialogHeader>
                    <DialogTitle>"Select Date"</DialogTitle>
                    <DialogDescription>"Choose from the calendar, then close the dialog."</DialogDescription>
                </DialogHeader>
                <div class="flex justify-center overflow-x-auto">
                    <Calendar class="rounded-[14px] border border-border" default_value=vec![today] day_class=booked />
                </div>
            </DialogContent>
        </Dialog>
    }
}
// </calendar-with-custom-select-day-style-in-dialog>

// <calendar-with-date-and-time>
fn calendar_with_date_and_time() -> impl IntoView {
    view! {
        <div class="flex w-fit flex-col rounded-[14px] border border-border bg-background shadow-xs">
            <Calendar default_value=vec![Day::today()] fixed_weeks=true />
            <Field class="border-t border-border p-3">
                <FieldLabel html_for="date-plain-time">"Time"</FieldLabel>
                <Input attr:id="date-plain-time" attr:r#type="time" attr:value="12:00" />
            </Field>
        </div>
    }
}
// </calendar-with-date-and-time>

// <calendar-with-date-and-time-in-dialog>
fn calendar_with_date_and_time_in_dialog() -> impl IntoView {
    view! {
        <Dialog>
            <DialogTrigger>"Select Date & Time"</DialogTrigger>
            <DialogContent class="sm:max-w-fit">
                <DialogHeader>
                    <DialogTitle>"Select Date & Time"</DialogTitle>
                    <DialogDescription>"Choose from the calendar, then close the dialog."</DialogDescription>
                </DialogHeader>
                <div class="flex justify-center overflow-x-auto">
                    <div class="flex w-fit flex-col rounded-[14px] border border-border">
                        <Calendar default_value=vec![Day::today()] fixed_weeks=true />
                        <Field class="border-t border-border p-3">
                            <FieldLabel html_for="date-dialog-time">"Time"</FieldLabel>
                            <Input attr:id="date-dialog-time" attr:r#type="time" attr:value="12:00" />
                        </Field>
                    </div>
                </div>
            </DialogContent>
        </Dialog>
    }
}
// </calendar-with-date-and-time-in-dialog>

// <calendar-with-disabled-dates>
fn calendar_with_disabled_dates() -> impl IntoView {
    let today = Day::today();
    let unavailable = move |day: Day| {
        let this_month = day.year == today.year && day.month == today.month;
        matches!(day.weekday(), 0 | 6) || (this_month && ((3..=7).contains(&day.day) || day.day == 22))
    };
    view! {
        <Calendar class="rounded-[14px] border border-border bg-background shadow-xs" disabled=unavailable />
    }
}
// </calendar-with-disabled-dates>

// <calendar-with-disabled-dates-in-dialog>
fn calendar_with_disabled_dates_in_dialog() -> impl IntoView {
    let today = Day::today();
    let unavailable = move |day: Day| {
        let this_month = day.year == today.year && day.month == today.month;
        matches!(day.weekday(), 0 | 6) || (this_month && ((3..=7).contains(&day.day) || day.day == 22))
    };
    view! {
        <Dialog>
            <DialogTrigger>"Select Date"</DialogTrigger>
            <DialogContent class="sm:max-w-fit">
                <DialogHeader>
                    <DialogTitle>"Select Date"</DialogTitle>
                    <DialogDescription>"Choose from the calendar, then close the dialog."</DialogDescription>
                </DialogHeader>
                <div class="flex justify-center overflow-x-auto">
                    <Calendar class="rounded-[14px] border border-border" disabled=unavailable />
                </div>
            </DialogContent>
        </Dialog>
    }
}
// </calendar-with-disabled-dates-in-dialog>

// <calendar-with-month-and-year-selector>
fn calendar_with_month_and_year_selector() -> impl IntoView {
    view! {
        <Calendar class="rounded-[14px] border border-border bg-background shadow-xs" caption_dropdown=true default_value=vec![Day::today()] fixed_weeks=true />
    }
}
// </calendar-with-month-and-year-selector>

// <calendar-with-month-and-year-selector-in-dialog>
fn calendar_with_month_and_year_selector_in_dialog() -> impl IntoView {
    view! {
        <Dialog>
            <DialogTrigger>"Select Date"</DialogTrigger>
            <DialogContent class="sm:max-w-fit">
                <DialogHeader>
                    <DialogTitle>"Select Date"</DialogTitle>
                    <DialogDescription>"Choose from the calendar, then close the dialog."</DialogDescription>
                </DialogHeader>
                <div class="flex justify-center overflow-x-auto">
                    <Calendar class="rounded-[14px] border border-border" caption_dropdown=true default_value=vec![Day::today()] fixed_weeks=true />
                </div>
            </DialogContent>
        </Dialog>
    }
}
// </calendar-with-month-and-year-selector-in-dialog>

// <calendar-with-multiple-day-selection>
fn calendar_with_multiple_day_selection() -> impl IntoView {
    let today = Day::today();
    let days = [6, 15, 24].map(|day| Day::new(today.year, today.month, day)).to_vec();
    view! {
        <Calendar class="rounded-[14px] border border-border bg-background shadow-xs" mode=CalendarMode::Multiple default_value=days />
    }
}
// </calendar-with-multiple-day-selection>

// <calendar-with-multiple-day-selection-in-dialog>
fn calendar_with_multiple_day_selection_in_dialog() -> impl IntoView {
    let today = Day::today();
    let days = [6, 15, 24].map(|day| Day::new(today.year, today.month, day)).to_vec();
    view! {
        <Dialog>
            <DialogTrigger>"Select Dates"</DialogTrigger>
            <DialogContent class="sm:max-w-fit">
                <DialogHeader>
                    <DialogTitle>"Select Dates"</DialogTitle>
                    <DialogDescription>"Choose from the calendar, then close the dialog."</DialogDescription>
                </DialogHeader>
                <div class="flex justify-center overflow-x-auto">
                    <Calendar class="rounded-[14px] border border-border" mode=CalendarMode::Multiple default_value=days />
                </div>
            </DialogContent>
        </Dialog>
    }
}
// </calendar-with-multiple-day-selection-in-dialog>

// <calendar-with-natural-language>
fn calendar_with_natural_language() -> impl IntoView {
    let today = Day::today();
    let date = RwSignal::new(vec![today]);
    let month = RwSignal::new(today.first_of_month());
    let choose = move |day: Day| {
        date.set(vec![day]);
        month.set(day.first_of_month());
    };
    let picks = [("Today", 0), ("Tomorrow", 1), ("In 3 days", 3), ("In a week", 7), ("In 2 weeks", 14), ("In a month", 30)];
    view! {
        <div class="flex w-fit max-w-full rounded-[14px] border border-border bg-background shadow-xs">
            <div class="flex w-32 flex-col gap-1 border-e border-border p-2">
                {picks
                    .map(|(label, days)| view! {
                        <Button variant=Variant::Ghost size=Size::Sm class="justify-start" on:click=move |_| choose(today.add_days(days))>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </div>
            <Calendar value=date month=month fixed_weeks=true />
        </div>
    }
}
// </calendar-with-natural-language>

// <calendar-with-natural-language-in-dialog>
fn calendar_with_natural_language_in_dialog() -> impl IntoView {
    let today = Day::today();
    let date = RwSignal::new(vec![today]);
    let month = RwSignal::new(today.first_of_month());
    let choose = move |day: Day| {
        date.set(vec![day]);
        month.set(day.first_of_month());
    };
    let picks = [("Today", 0), ("Tomorrow", 1), ("In 3 days", 3), ("In a week", 7), ("In 2 weeks", 14), ("In a month", 30)];
    view! {
        <Dialog>
            <DialogTrigger>"Select Date"</DialogTrigger>
            <DialogContent class="sm:max-w-fit">
                <DialogHeader>
                    <DialogTitle>"Select Date"</DialogTitle>
                    <DialogDescription>"Choose from the calendar, then close the dialog."</DialogDescription>
                </DialogHeader>
                <div class="flex justify-center overflow-x-auto">
                    <div class="flex w-fit max-w-full rounded-[14px] border border-border">
                        <div class="flex w-32 flex-col gap-1 border-e border-border p-2">
                            {picks
                                .map(|(label, days)| view! {
                                    <Button variant=Variant::Ghost size=Size::Sm class="justify-start" on:click=move |_| choose(today.add_days(days))>
                                        {label}
                                    </Button>
                                })
                                .collect_view()}
                        </div>
                        <Calendar value=date month=month fixed_weeks=true />
                    </div>
                </div>
            </DialogContent>
        </Dialog>
    }
}
// </calendar-with-natural-language-in-dialog>

// <calendar-with-range>
fn calendar_with_range() -> impl IntoView {
    let today = Day::today();
    view! {
        <Calendar
            class="rounded-[14px] border border-border bg-background shadow-xs"
            mode=CalendarMode::Range
            default_value=vec![Day::new(today.year, today.month, 8), Day::new(today.year, today.month, 22)]
            number_of_months=2
        />
    }
}
// </calendar-with-range>

// <calendar-with-range-in-dialog>
fn calendar_with_range_in_dialog() -> impl IntoView {
    let today = Day::today();
    view! {
        <Dialog>
            <DialogTrigger>"Select Date Range"</DialogTrigger>
            <DialogContent class="sm:max-w-fit">
                <DialogHeader>
                    <DialogTitle>"Select Date Range"</DialogTitle>
                    <DialogDescription>"Choose from the calendar, then close the dialog."</DialogDescription>
                </DialogHeader>
                <div class="flex justify-center overflow-x-auto">
                    <Calendar
                        class="rounded-[14px] border border-border"
                        mode=CalendarMode::Range
                        default_value=vec![Day::new(today.year, today.month, 8), Day::new(today.year, today.month, 22)]
                        number_of_months=2
                    />
                </div>
            </DialogContent>
        </Dialog>
    }
}
// </calendar-with-range-in-dialog>
