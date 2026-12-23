use super::calendar::{Calendar, CalendarLabels, CalendarLocale, CalendarMode, Day, ENGLISH};
use super::class::merge;
use super::icon::Icon;
use super::input_group::{AddonAlign, InputGroup, InputGroupAddon, GROUP_INPUT};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const DOWN: &str = "M6 9l6 6 6-6";
const CALENDAR: &str = "M8 2v4M16 2v4M5 4h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM3 10h18";
pub(crate) const CALENDAR_POPOVER_LAYOUT: &str = "w-max max-h-[calc(100dvh-1rem)] max-w-[calc(100dvw-1rem)] overflow-auto! overscroll-contain [position-try-fallbacks:flip-block,flip-inline,flip-block_flip-inline,span-all_span-all]!";

/// How a picked date is written.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum DateFormat {
    /// `11/28/2026`
    #[default]
    Numeric,
    /// `November 28, 2026`
    Long,
    /// `Nov 28, 2026`
    Short,
}

impl DateFormat {
    pub fn write(self, day: Day, locale: CalendarLocale) -> String {
        match self {
            DateFormat::Numeric => format!("{:02}/{:02}/{}", day.month, day.day, day.year),
            DateFormat::Long => format!("{} {}, {}", locale.months[day.month as usize - 1], day.day, day.year),
            DateFormat::Short => {
                let month: String = locale.months[day.month as usize - 1].chars().take(3).collect();
                format!("{month} {}, {}", day.day, day.year)
            }
        }
    }
}

/// Reads `mm/dd/yyyy`, the US order.
pub fn parse_numeric(text: &str) -> Option<Day> {
    let mut parts = text.trim().split('/').map(|part| part.trim().parse::<u32>().ok());
    let (month, day, year) = (parts.next()??, parts.next()??, parts.next()??);
    if parts.next().is_some() { return None }
    checked_date(year, month, day)
}

fn checked_date(year: u32, month: u32, day: u32) -> Option<Day> {
    ((1000..=9999).contains(&year)
        && (1..=12).contains(&month)
        && (1..=super::calendar::days_in_month(year as i32, month)).contains(&day))
        .then(|| Day::new(year as i32, month, day))
}

fn parse_text_date(text: &str) -> Option<Day> {
    parse_numeric(text).or_else(|| {
        if text.contains('-') {
            let mut parts = text.trim().split('-');
            let year = parts.next()?.parse().ok()?;
            let month = parts.next()?.parse().ok()?;
            let day = parts.next()?.parse().ok()?;
            return if parts.next().is_none() { checked_date(year, month, day) } else { None };
        }
        let mut parts = text.split_whitespace();
        let name = parts.next()?;
        let month = ENGLISH.months.iter().position(|month| {
            name.eq_ignore_ascii_case(month) || name.eq_ignore_ascii_case(&month[..3])
        })? as u32 + 1;
        let day = parts.next()?;
        let day = day.strip_suffix(',').unwrap_or(day).parse().ok()?;
        let year = parts.next()?.parse().ok()?;
        if parts.next().is_some() { return None }
        checked_date(year, month, day)
    })
}

/// The popover's calendar, shared by both pickers.
#[allow(clippy::too_many_arguments)]
fn panel(
    id: String,
    node: NodeRef<leptos::html::Div>,
    mode: CalendarMode,
    value: RwSignal<Vec<Day>>,
    open: Option<RwSignal<bool>>,
    on_value_change: Option<Callback<Vec<Day>>>,
    number_of_months: usize,
    caption_dropdown: bool,
    years: Option<(i32, i32)>,
    disabled: Option<Callback<Day, bool>>,
    locale: CalendarLocale,
    calendar_labels: CalendarLabels,
    calendar_label: &'static str,
) -> impl IntoView {
    // Picking the day (or a range's second day) closes the popover.
    let picked = move |next: Vec<Day>| {
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(next.clone());
        }
        let done = match mode {
            CalendarMode::Range => next.len() == 2,
            _ => !next.is_empty(),
        };
        if done {
            if let Some(panel) = node.get_untracked() {
                let _ = panel.hide_popover();
            }
        }
    };
    if let Some(open) = open {
        Effect::new(move |_| {
            let want = open.get();
            let Some(panel) = node.get() else { return };
            if panel.matches(":popover-open").unwrap_or(false) != want {
                let _ = if want { panel.show_popover() } else { panel.hide_popover() };
            }
        });
    }
    let month = RwSignal::new(value.get_untracked().first().copied().unwrap_or_else(Day::today).first_of_month());
    let toggle = move |_| {
        let Some(el) = node.get_untracked() else { return };
        let is_open = el.matches(":popover-open").unwrap_or(false);
        if let Some(open) = open {
            open.set(is_open);
        }
        if is_open {
            // Show the picked month, and put focus on its day.
            let selected = value.get_untracked().first().copied();
            if let Some(first) = selected {
                month.set(first.first_of_month());
            }
            request_animation_frame(move || {
                if !el.matches(":popover-open").unwrap_or(false) {
                    return;
                }
                let day = selected.and_then(|day| {
                    el.query_selector(&format!("[role=gridcell]:not([data-outside]) > button[data-day='{}']:enabled", day.iso())).ok().flatten()
                }).or_else(|| el.query_selector("button[data-day][tabindex='0']").ok().flatten());
                if let Some(day) = day.and_then(|day| day.dyn_into::<web_sys::HtmlElement>().ok()) {
                    let _ = day.focus();
                }
            });
        }
    };
    view! {
        <div
            node_ref=node
            id=id.clone()
            popover="auto"
            role="dialog"
            aria-label=calendar_label
            data-slot="date-picker-content"
            style=format!("position-anchor: --{id}")
            class=merge(
                &format!("{CALENDAR_POPOVER_LAYOUT} rounded-[10px] border border-border bg-background p-0 text-foreground shadow-md supports-[position-area:span-all]:inset-auto supports-[position-area:span-all]:m-0 supports-[position-area:span-all]:mt-1.5 [position-area:block-end_span-inline-end]"),
                if number_of_months > 1 { "max-[28rem]:w-54" } else { "" },
            )
            on:toggle=toggle
        >
            <Calendar
                mode=mode
                value=value
                month=month
                on_value_change=picked
                number_of_months=number_of_months
                caption_dropdown=caption_dropdown
                years=years.unwrap_or_else(|| { let y = Day::today().year; (y - 100, y) })
                disabled=disabled.unwrap_or_else(|| Callback::new(|_: Day| false))
                locale=locale
                labels=calendar_labels
            />
        </div>
    }
}

/// A button that opens a month in a popover and closes once a day is
/// picked, leaving the date written on it. For one date or a range.
#[component]
pub fn DatePicker(
    #[prop(optional)] mode: CalendarMode,
    /// The value, when you keep it: one day, or a range's start and end.
    #[prop(optional, into)]
    value: Option<RwSignal<Vec<Day>>>,
    #[prop(optional)] default_value: Vec<Day>,
    #[prop(optional, into)] on_value_change: Option<Callback<Vec<Day>>>,
    /// Whether the popover is open, when you keep that.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    #[prop(into, default = "Pick a date".to_string())] placeholder: String,
    #[prop(optional)] format: DateFormat,
    #[prop(default = 1)] number_of_months: usize,
    /// Month and year menus in the popover.
    #[prop(optional)]
    caption_dropdown: bool,
    #[prop(optional)] years: Option<(i32, i32)>,
    #[prop(optional, into)] disabled: Option<Callback<Day, bool>>,
    #[prop(optional)] locale: Option<CalendarLocale>,
    /// Accessible labels for controls and states inside the calendar.
    #[prop(optional)] calendar_labels: CalendarLabels,
    /// The accessible name of the calendar popover.
    #[prop(default = "Calendar")] calendar_label: &'static str,
    /// The id of a visible label that names the field.
    #[prop(optional, into)]
    labelled_by: Option<String>,
    /// The button's id for a label's `html_for`.
    #[prop(optional, into)]
    id: Option<String>,
    /// Places a calendar icon before the date.
    #[prop(optional)]
    calendar_icon: bool,
    /// Classes for the button. Replaces its width, `w-[212px]`.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let popover = format!("date-picker-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let locale = locale.unwrap_or(ENGLISH);
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let node = NodeRef::<leptos::html::Div>::new();
    let text = move || match value.get().as_slice() {
        [] => None,
        [one] => Some(format.write(*one, locale)),
        [from, to, ..] => Some(format!("{} - {}", format.write(*from, locale), format.write(*to, locale))),
    };
    let value_id = format!("{popover}-value");
    let labelled = format!("{} {value_id}", labelled_by.unwrap_or_else(|| format!("{popover}-open")));
    view! {
        <span id=format!("{popover}-open") hidden=true>"Open calendar"</span>
        <button
            id=id
            type="button"
            popovertarget=popover.clone()
            aria-haspopup="dialog"
            aria-labelledby=labelled
            data-slot="date-picker-trigger"
            data-placeholder=move || text().is_none().then_some("")
            data-calendar-icon=calendar_icon.then_some("")
            style=format!("anchor-name: --{popover}")
            class=merge(
                "inline-flex min-h-8 w-[212px] max-w-full items-center justify-between gap-1.5 rounded-control border border-border bg-background px-2.5 py-1 text-start text-sm font-normal outline-none hover:bg-muted focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 data-calendar-icon:justify-start data-placeholder:[&>span]:text-muted-foreground dark:border-input dark:bg-input/30 dark:hover:bg-input/50 [&_svg]:size-4 [&_svg]:shrink-0 [&_svg]:text-muted-foreground",
                &class,
            )
        >
            {calendar_icon.then(|| view! { <Icon d=CALENDAR /> })}
            <span id=value_id class="min-w-0 wrap-anywhere">{move || text().unwrap_or_else(|| placeholder.clone())}</span>
            {(!calendar_icon).then(|| view! { <Icon d=DOWN /> })}
        </button>
        {panel(popover, node, mode, value, open, on_value_change, number_of_months, caption_dropdown, years, disabled, locale, calendar_labels, calendar_label)}
    }
}

/// A text field for a date, with a calendar button at its end. People type
/// a date in US order (or what `parse` reads), and Enter or leaving the field
/// commits it.
#[component]
pub fn DatePickerInput(
    #[prop(optional, into)] value: Option<RwSignal<Vec<Day>>>,
    #[prop(optional)] default_value: Vec<Day>,
    #[prop(optional, into)] on_value_change: Option<Callback<Vec<Day>>>,
    /// The text at the start, when it isn't the date itself.
    #[prop(optional, into)]
    default_text: Option<String>,
    /// Reads phrases in addition to dates in US order.
    #[prop(optional, into)]
    parse: Option<Callback<String, Option<Day>>>,
    /// Leaves a valid typed phrase alone. Selecting a day writes the date.
    #[prop(optional)]
    keep_text: bool,
    #[prop(optional)] format: DateFormat,
    #[prop(optional)] caption_dropdown: bool,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] label: Option<String>,
    #[prop(into, default = "mm/dd/yyyy".to_string())] placeholder: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let popover = format!("date-picker-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let node = NodeRef::<leptos::html::Div>::new();
    let start = default_text.unwrap_or_else(|| value.get_untracked().first().map(|d| format.write(*d, ENGLISH)).unwrap_or_default());
    let text = RwSignal::new(start);
    let read = move |typed: &str| parse.and_then(|parse| parse.run(typed.to_string())).or_else(|| parse_text_date(typed));
    let set = move |next: Vec<Day>| {
        if value.with_untracked(|current| *current == next) {
            return;
        }
        value.set(next.clone());
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(next);
        }
    };
    let formatted = move |days: &[Day]| days.first().map(|day| format.write(*day, ENGLISH)).unwrap_or_default();
    Effect::new(move |previous: Option<Vec<Day>>| {
        let now = value.get();
        if !keep_text && previous.is_some_and(|previous| previous != now) {
            text.set(formatted(&now));
        }
        now
    });
    let calendar_pick = Callback::new(move |next: Vec<Day>| {
        text.set(formatted(&next));
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(next);
        }
    });
    let commit = move || {
        let typed = text.get_untracked();
        match read(&typed) {
            Some(day) => {
                set(vec![day]);
                if !keep_text {
                    text.set(format.write(day, ENGLISH));
                }
            }
            None if typed.trim().is_empty() => set(Vec::new()),
            // Bad text snaps back to the date it had.
            None => text.set(value.with_untracked(|days| formatted(days))),
        }
    };
    let open_calendar = move || {
        if let Some(panel) = node.get_untracked() {
            let _ = panel.show_popover();
        }
    };
    let anchor = format!("anchor-name: --{popover}");
    let target = popover.clone();
    view! {
        <InputGroup class=merge("w-[212px] max-w-full", &class) attr:style=anchor>
            <input
                id=id
                aria-label=label
                placeholder=placeholder
                autocomplete="off"
                data-slot="input-group-control"
                class=merge(GROUP_INPUT, "h-full")
                prop:value=move || text.get()
                on:input=move |ev| {
                    let typed = event_target_value(&ev);
                    text.set(typed.clone());
                    if let Some(day) = read(&typed).filter(|_| keep_text) {
                        set(vec![day]);
                    }
                }
                on:keydown=move |ev| {
                    if ev.is_composing() || ev.key_code() == 229 {
                        return;
                    }
                    match ev.key().as_str() {
                        "Enter" => commit(),
                        "ArrowDown" => {
                            ev.prevent_default();
                            commit();
                            open_calendar();
                        }
                        _ => {}
                    }
                }
                on:blur=move |_| commit()
            />
            <InputGroupAddon align=AddonAlign::InlineEnd class="py-0!">
                <button
                    type="button"
                    aria-label="Open calendar"
                    aria-haspopup="dialog"
                    popovertarget=target
                    on:click=move |_| commit()
                    class="inline-flex size-6 items-center justify-center rounded-[8px] text-muted-foreground hover:bg-muted hover:text-foreground focus-visible:outline-2 focus-visible:outline-ring [&_svg]:size-4"
                >
                    <Icon d=CALENDAR />
                </button>
            </InputGroupAddon>
        </InputGroup>
        {panel(popover, node, CalendarMode::Single, value, None, Some(calendar_pick), 1, caption_dropdown, None, None, ENGLISH, CalendarLabels::default(), "Calendar")}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_dates_read() {
        assert_eq!(parse_numeric("06/01/2025"), Some(Day::new(2025, 6, 1)));
        assert_eq!(parse_numeric("2/29/2024"), Some(Day::new(2024, 2, 29)));
        assert_eq!(parse_numeric("2/29/2025"), None);
        assert_eq!(parse_numeric("13/01/2025"), None);
        assert_eq!(parse_numeric("1/1/4294967295"), None);
        assert_eq!(parse_numeric("tomorrow"), None);
        assert_eq!(DateFormat::Numeric.write(Day::new(2026, 1, 5), ENGLISH), "01/05/2026");
    }

    #[test]
    fn reads_named_months_and_rejects_impossible_days() {
        assert_eq!(parse_text_date("june 01, 2025"), Some(Day::new(2025, 6, 1)));
        assert_eq!(parse_text_date("Feb 29 2024"), Some(Day::new(2024, 2, 29)));
        assert_eq!(parse_text_date("2024-02-29"), Some(Day::new(2024, 2, 29)));
        assert_eq!(parse_text_date("February 29, 2025"), None);
        assert_eq!(parse_text_date("April 31, 2025"), None);
    }
}
