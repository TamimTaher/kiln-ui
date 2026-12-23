use crate::icons::ARROW_RIGHT;
use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::calendar::Day;
use crate::ui::date_input::*;
use crate::ui::field::*;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

pub const DOC: Doc = Doc {
    slug: "date-input",
    group: "Dates",
    title: "Date Input",
    icon: crate::icons::NAV_DATE_INPUT,
    summary: "A date typed into month, day and year segments, with ranges, time segments and min and max dates.",
    intro: "A date input splits a date into segments, month, day and year in US order, and each segment takes digits or steps with the arrow keys. Use it for a date people already know, such as a birth date or a contract's start, where typing is faster than paging through a calendar. When people need to see the days of a month to choose one, use a Date Picker, which opens a calendar from a field.",
    file: "src/ui/date_input.rs",
    source: include_str!("../ui/date_input.rs"),
    depends: &["calendar"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::date_input::DateInput;

view! { <DateInput class="w-full max-w-64" label="Date of birth" name="birth_date" /> }"#,
    a11y: "Each segment is a spin button named Month, Day or Year, or Hour, Minute and AM/PM once there is a time, and it reports its value. Every segment is its own tab stop, and typing digits fills one and moves to the next once it is complete. The segments sit in a group named by `label`, or `aria_label` when there is no visible one; `described_by` points the group at a hint or an error.",
    keys: &[
        ("Arrow Left / Right", "Moves focus to the previous or next segment."),
        ("Arrow Up / Down", "Adds or takes one from the focused segment, wrapping at the ends."),
        ("Page Up / Down", "A larger step: 5 years, 2 months, 7 days, 2 hours, or 15 minutes or seconds."),
        ("Home / End", "Sets the focused segment to its lowest or highest value."),
        ("Backspace / Delete", "Removes the last digit, or moves to the previous segment when it is already empty."),
        ("A / P", "In the AM/PM segment, picks AM or PM."),
        ("Tab", "Moves focus to the next segment, and from the last one out of the field."),
    ],
    demos: &[
        ("context", "Context", "A line above the segments reads the field back from its signal and prints the date, or None while it is empty. Children of DateInput render before the segments, which is why the line sits on top."),
        ("controlled", "Controlled", "The date lives in a signal, and the line underneath prints it as an ISO date such as 2024-04-04, or (none). A date arrives once all three segments are filled."),
        ("custom_separator", "Custom separator", "A range field with an arrow icon between the start and the end, passed as `separator_icon` in place of the default dash. The separator is hidden from screen readers, which hear the two dates as two groups of segments."),
        ("default_value", "Default value", "`default_value` fills the segments with April 4, 2024, and the field keeps its own state after that. It shows as 04/04/2024, padded because this component adds leading zeros."),
        ("disabled", "Disabled", "`disabled` takes every segment out of the tab order, stops typing and the arrow keys, and dims the field. Its hidden input is disabled too, so the date isn't sent with the form."),
        ("granularity", "Granularity", "`granularity` set to `Minute` adds hour and minute segments after the date, plus AM/PM, for a meeting or an appointment. `Hour` stops at the hour, and `Second` adds seconds."),
        ("invalid", "Invalid", "`invalid` turns the field and the segments red and sets `aria-invalid` on each, while the typed date stays in place and stays editable. Put the message next to the field so color isn't the only sign."),
        ("leading_zeros", "Leading zeros", "`leading_zeros` set to false shows a single-digit month or day as 4 instead of 04 once it is typed. Typing works the same either way."),
        ("min_max", "Min max", "`min` and `max` keep the date inside 2024. When focus leaves the field, a date outside that window is pulled back inside it part by part, so a 2025 date keeps its month and day and becomes 2024."),
        ("range", "Range", "`range` puts a start date and an end date in one field with a dash between them, and the value holds two dates. With a `name`, each date submits as its own hidden input."),
        ("read_only", "Read only", "`read_only` shows April 4, 2024 and keeps every segment focusable, but typing and the arrow keys do nothing, so people move through it with Tab. Unlike disabled, the field isn't dimmed and its hidden input still submits."),
        ("root_provider", "Root provider", "The date lives in a signal made outside the field, with April 4, 2024 to start. A Focus input button outside the field moves focus to the first segment through the field's `id`."),
        ("size_lg", "Size lg", "`size` set to `Lg` makes the field 36 pixels tall, for a date that leads its form, such as a check-in date. Only the height changes."),
        ("size_md", "Size md", "`Md` is the default size, the height of a text input, shown here to compare with the small and large fields."),
        ("size_sm", "Size sm", "`size` set to `Sm` makes the field 28 pixels tall, for a filter bar, a table toolbar or a dense dialog."),
        ("time_only", "Time only", "`time_only` drops the date segments and keeps hour, minute and AM/PM. The time is held in its own signal as a 24-hour (hour, minute, second)."),
        ("with_clear_button", "With clear button", "`show_clear` adds a Clear date button at the end of the field while it holds a date, and the field starts at April 4, 2024 here so the button shows. Pressing it empties the value and moves focus to the first segment."),
        ("with_field", "With field", "A Date of birth label above the field and a hint under it asking for the US date order, with `described_by` pointing the group at the hint. Use Field this way when the date sits in a form with other fields."),
    ],
    demo_source: include_str!("date_input.rs"),
    render,
    api: &[(
        "DateInput",
        &[
            ("value", "Option<RwSignal<Vec<Day>>>", "None", "The date, or a range's start and end, when you keep it."),
            ("default_value", "Vec<Day>", "[]", "The value at the start."),
            ("on_value_change", "Option<Callback<Vec<Day>>>", "None", "Runs once a date is complete, or cleared."),
            ("range", "bool", "false", "A start and an end date."),
            ("separator_icon", "Option<&'static str>", "a dash", "An icon path between a range's dates."),
            ("granularity", "Granularity", "Day", "`Day`, `Hour`, `Minute` or `Second`."),
            ("time_only", "bool", "false", "Only the time segments."),
            ("time", "Option<RwSignal<Option<(u32, u32, u32)>>>", "None", "The time, 24-hour."),
            ("min / max", "Option<Day>", "None", "The window the date is pulled into on leaving."),
            ("leading_zeros", "bool", "true", "Pads a short month or day."),
            ("disabled", "MaybeProp<bool>", "false", "No focus, no typing, not submitted."),
            ("read_only", "bool", "false", "Focusable but fixed."),
            ("invalid", "MaybeProp<bool>", "false", "Red, with `aria-invalid`."),
            ("show_clear", "bool", "false", "A Clear date button."),
            ("size", "DateInputSize", "Md", "`Sm`, `Md` or `Lg`."),
            ("label", "Option<String>", "None", "A visible label that names the group."),
            ("aria_label", "Option<String>", "None", "Names the group without a visible label."),
            ("described_by", "Option<String>", "None", "The id of a hint."),
            ("name", "Option<String>", "None", "Posts each date as `yyyy-mm-dd`."),
            ("id", "Option<String>", "None", "The root's id."),
            ("children", "Option<Children>", "None", "Shown above the segments."),
        ],
    )],
};

demos!(
    hero, context, controlled, custom_separator, default_value, disabled, granularity, invalid,
    leading_zeros, min_max, range, read_only, root_provider, size_lg, size_md, size_sm, time_only,
    with_clear_button, with_field,
);

// <hero>
fn hero() -> impl IntoView {
    view! { <DateInput class="w-full max-w-64" aria_label="Date" /> }
}
// </hero>

// <context>
fn context() -> impl IntoView {
    let date = RwSignal::new(Vec::new());
    let readout = move || date.get().first().map(|d: &Day| d.iso()).unwrap_or_else(|| "None".to_string());
    view! {
        <DateInput class="w-full max-w-64" aria_label="Date" value=date>
            <p class="text-sm text-muted-foreground">"Value: " {readout}</p>
        </DateInput>
    }
}
// </context>

// <controlled>
fn controlled() -> impl IntoView {
    let date = RwSignal::new(vec![Day::new(2024, 4, 4)]);
    let printed = move || date.get().first().map(|d: &Day| d.iso()).unwrap_or_else(|| "(none)".to_string());
    view! {
        <div class="flex w-full max-w-64 flex-col gap-2">
            <DateInput aria_label="Date" value=date />
            <p class="text-sm text-muted-foreground">"Selected: " {printed}</p>
        </div>
    }
}
// </controlled>

// <custom_separator>
fn custom_separator() -> impl IntoView {
    view! { <DateInput class="w-full max-w-80" aria_label="Stay" range=true separator_icon=ARROW_RIGHT /> }
}
// </custom_separator>

// <default_value>
fn default_value() -> impl IntoView {
    view! { <DateInput class="w-full max-w-64" aria_label="Date" default_value=vec![Day::new(2024, 4, 4)] /> }
}
// </default_value>

// <disabled>
fn disabled() -> impl IntoView {
    view! { <DateInput class="w-full max-w-64" aria_label="Return date" disabled=true name="return" /> }
}
// </disabled>

// <granularity>
fn granularity() -> impl IntoView {
    view! { <DateInput class="w-full max-w-80" aria_label="Meeting" granularity=Granularity::Minute /> }
}
// </granularity>

// <invalid>
fn invalid() -> impl IntoView {
    view! { <DateInput class="w-full max-w-64" aria_label="Date" invalid=true default_value=vec![Day::new(2024, 4, 4)] /> }
}
// </invalid>

// <leading_zeros>
fn leading_zeros() -> impl IntoView {
    view! { <DateInput class="w-full max-w-64" aria_label="Date" leading_zeros=false default_value=vec![Day::new(2024, 4, 4)] /> }
}
// </leading_zeros>

// <min_max>
fn min_max() -> impl IntoView {
    view! {
        <DateInput
            class="w-full max-w-64"
            aria_label="Date in 2024"
            min=Day::new(2024, 1, 1)
            max=Day::new(2024, 12, 31)
        />
    }
}
// </min_max>

// <range>
fn range() -> impl IntoView {
    view! { <DateInput class="w-full max-w-80" aria_label="Stay" range=true name="stay" /> }
}
// </range>

// <read_only>
fn read_only() -> impl IntoView {
    view! { <DateInput class="w-full max-w-64" aria_label="Booking" read_only=true default_value=vec![Day::new(2024, 4, 4)] /> }
}
// </read_only>

// <root_provider>
fn root_provider() -> impl IntoView {
    let date = RwSignal::new(vec![Day::new(2024, 4, 4)]);
    let focus = move |_: leptos::ev::MouseEvent| {
        let first = document()
            .query_selector("#provider-date [role=spinbutton]")
            .ok()
            .flatten()
            .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
        if let Some(first) = first {
            let _ = first.focus();
        }
    };
    view! {
        <div class="flex w-full max-w-64 flex-col gap-2">
            <Button variant=Variant::Outline size=Size::Sm on:click=focus>"Focus input"</Button>
            <DateInput id="provider-date" aria_label="Date" value=date />
        </div>
    }
}
// </root_provider>

// <size_lg>
fn size_lg() -> impl IntoView {
    view! { <DateInput class="w-full max-w-64" aria_label="Check-in" size=DateInputSize::Lg /> }
}
// </size_lg>

// <size_md>
fn size_md() -> impl IntoView {
    view! { <DateInput class="w-full max-w-64" aria_label="Date" /> }
}
// </size_md>

// <size_sm>
fn size_sm() -> impl IntoView {
    view! { <DateInput class="w-full max-w-64" aria_label="Date" size=DateInputSize::Sm /> }
}
// </size_sm>

// <time_only>
fn time_only() -> impl IntoView {
    view! { <DateInput class="w-full max-w-48" aria_label="Time" time_only=true /> }
}
// </time_only>

// <with_clear_button>
fn with_clear_button() -> impl IntoView {
    view! { <DateInput class="w-full max-w-64" aria_label="Date" show_clear=true default_value=vec![Day::new(2024, 4, 4)] /> }
}
// </with_clear_button>

// <with_field>
fn with_field() -> impl IntoView {
    view! {
        <Field class="w-full max-w-64">
            <DateInput label="Date of birth" described_by="dob-hint" />
            <FieldDescription id="dob-hint">"Use month, day, then year."</FieldDescription>
        </Field>
    }
}
// </with_field>
