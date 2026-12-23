use super::class::merge;
use super::icon::Icon;
use super::select::{Select, SelectSize};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

const LEFT: &str = "M15 18l-6-6 6-6";
const RIGHT: &str = "M9 18l6-6-6-6";

/// A calendar date, with no time and no time zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day {
    pub year: i32,
    /// 1 to 12.
    pub month: u32,
    /// 1 to 31.
    pub day: u32,
}

/// Days in `month` (1 to 12) of `year`.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Day {
    pub fn new(year: i32, month: u32, day: u32) -> Day {
        Day { year, month, day }
    }

    /// Today, in the browser's time zone.
    pub fn today() -> Day {
        let now = web_sys::js_sys::Date::new_0();
        Day::new(now.get_full_year() as i32, now.get_month() + 1, now.get_date())
    }

    /// The browser's IANA time zone, when available.
    pub fn browser_time_zone() -> Option<String> {
        use web_sys::js_sys::{Array, Intl, Object, Reflect};
        let formatter = Intl::DateTimeFormat::new(&Array::new(), &Object::new());
        Reflect::get(&formatter.resolved_options(), &"timeZone".into()).ok()?.as_string()
    }

    /// The Gregorian date of an instant in the given IANA time zone.
    /// Returns `None` for an invalid timestamp or time zone.
    pub fn at_timestamp(timestamp_ms: f64, time_zone: &str) -> Option<Day> {
        use web_sys::js_sys::{global, Array, Date, Function, Intl, Object, Reflect};
        let date = Date::new(&timestamp_ms.into());
        if !date.get_time().is_finite() {
            return None;
        }
        let options = Object::new();
        Reflect::set(&options, &"timeZone".into(), &time_zone.into()).ok()?;
        let intl = Reflect::get(&global(), &"Intl".into()).ok()?;
        let constructor: Function = Reflect::get(&intl, &"DateTimeFormat".into()).ok()?.dyn_into().ok()?;
        let formatter: Intl::DateTimeFormat = Reflect::construct(
            &constructor,
            &Array::of2(&"en-u-ca-gregory-nu-latn".into(), &options),
        ).ok()?.unchecked_into();
        let (year, month, day) = date_parts(&formatter, &date)?;
        Some(Day::new(year, month, day))
    }

    /// Days since 1970-01-01 (Howard Hinnant's `days_from_civil`).
    pub fn ordinal(self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn from_ordinal(days: i64) -> Day {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Day::new(year, month, day)
    }

    pub fn add_days(self, days: i64) -> Day {
        Day::from_ordinal(self.ordinal() + days)
    }

    /// The same day `months` later, pulled back to the month's last day
    /// when it has fewer.
    pub fn add_months(self, months: i32) -> Day {
        let index = self.year * 12 + self.month as i32 - 1 + months;
        let (year, month) = (index.div_euclid(12), index.rem_euclid(12) as u32 + 1);
        Day::new(year, month, self.day.min(days_in_month(year, month)))
    }

    /// 0 for Sunday to 6 for Saturday.
    pub fn weekday(self) -> u32 {
        (self.ordinal() + 4).rem_euclid(7) as u32
    }

    pub fn first_of_month(self) -> Day {
        Day::new(self.year, self.month, 1)
    }

    /// `2026-11-28`.
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Month and weekday names. `ENGLISH` by default.
#[derive(Clone, Copy)]
pub struct CalendarLocale {
    pub months: [&'static str; 12],
    pub weekdays_short: [&'static str; 7],
    pub weekdays_long: [&'static str; 7],
}

/// Accessible names for calendar controls and day states.
#[derive(Clone, Copy)]
pub struct CalendarLabels {
    pub month: &'static str,
    pub year: &'static str,
    pub previous_month: &'static str,
    pub next_month: &'static str,
    pub today: &'static str,
    pub selected: &'static str,
}

impl Default for CalendarLabels {
    fn default() -> Self {
        Self {
            month: "Month",
            year: "Year",
            previous_month: "Go to the Previous Month",
            next_month: "Go to the Next Month",
            today: "today",
            selected: "selected",
        }
    }
}

pub const ENGLISH: CalendarLocale = CalendarLocale {
    months: [
        "January", "February", "March", "April", "May", "June", "July", "August", "September", "October",
        "November", "December",
    ],
    weekdays_short: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"],
    weekdays_long: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
};

pub const PERSIAN: CalendarLocale = CalendarLocale {
    months: ["فروردین", "اردیبهشت", "خرداد", "تیر", "مرداد", "شهریور", "مهر", "آبان", "آذر", "دی", "بهمن", "اسفند"],
    weekdays_short: ["ی", "د", "س", "چ", "پ", "ج", "ش"],
    weekdays_long: ["یکشنبه", "دوشنبه", "سه‌شنبه", "چهارشنبه", "پنجشنبه", "جمعه", "شنبه"],
};

/// The display calendar. Values and callbacks always use Gregorian `Day`s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarSystem {
    #[default]
    Gregorian,
    Persian,
}

thread_local! {
    static PERSIAN_DATE: web_sys::js_sys::Intl::DateTimeFormat = {
        use web_sys::js_sys::{Array, Intl, Object, Reflect};
        let options = Object::new();
        for (key, value) in [("year", "numeric"), ("month", "numeric"), ("day", "numeric"), ("timeZone", "UTC")] {
            let _ = Reflect::set(&options, &key.into(), &value.into());
        }
        Intl::DateTimeFormat::new(&Array::of1(&"en-u-ca-persian-nu-latn".into()), &options)
    };
}

fn date_parts(formatter: &web_sys::js_sys::Intl::DateTimeFormat, date: &web_sys::js_sys::Date) -> Option<(i32, u32, u32)> {
    use web_sys::js_sys::Reflect;
    let (mut year, mut month, mut day) = (None, None, None);
    for part in formatter.format_to_parts(date).iter() {
        let key = Reflect::get(&part, &"type".into()).ok()?.as_string()?;
        let value = Reflect::get(&part, &"value".into()).ok()?.as_string()?;
        match key.as_str() {
            "year" => year = value.parse().ok(),
            "month" => month = value.parse().ok(),
            "day" => day = value.parse().ok(),
            _ => {}
        }
    }
    Some((year?, month?, day?))
}

impl CalendarSystem {
    /// Returns the display year, month (1–12) and day.
    pub fn parts(self, day: Day) -> (i32, u32, u32) {
        if self == Self::Gregorian {
            return (day.year, day.month, day.day);
        }
        use web_sys::js_sys::Date;
        // Calendar dates are timezone-free. Interpret the ordinal at UTC
        // midnight so the user's browser timezone cannot change the result.
        let date = Date::new(&(day.ordinal() as f64 * 86_400_000.0).into());
        PERSIAN_DATE.with(|formatter| date_parts(formatter, &date)).unwrap_or((day.year, day.month, day.day))
    }

    fn digits(self, value: impl std::fmt::Display) -> String {
        let value = value.to_string();
        if self == Self::Gregorian {
            return value;
        }
        const PERSIAN_DIGITS: [char; 10] = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'];
        value.chars().map(|c| c.to_digit(10).map_or(c, |digit| PERSIAN_DIGITS[digit as usize])).collect()
    }

    fn first(self, day: Day) -> Day {
        day.add_days(1 - i64::from(self.parts(day).2))
    }

    fn shift(self, day: Day, months: i32) -> Day {
        if months == 0 {
            return day;
        }
        if self == Self::Gregorian {
            return day.add_months(months);
        }
        let offset = i64::from(self.parts(day).2) - 1;
        let mut first = day.add_days(-offset);
        for _ in 0..months.unsigned_abs() {
            first = self.first(first.add_days(if months < 0 { -1 } else { 32 }));
        }
        let length = self.first(first.add_days(32)).ordinal() - first.ordinal();
        first.add_days(offset.min(length - 1))
    }
}

/// How clicks build the value.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum CalendarMode {
    /// One day.
    #[default]
    Single,
    /// Any days; a click adds or removes one.
    Multiple,
    /// A start and an end: the value holds one or two days.
    Range,
}

fn week_number(row_start: Day, system: CalendarSystem, week_starts_on: u32) -> u32 {
    // Week 1 contains the first day of the display calendar's year.
    let last = row_start.add_days(6);
    let first_month = system.first(last);
    let first_day = system.shift(first_month, 1 - system.parts(first_month).1 as i32);
    let first_week = first_day.add_days(-i64::from((first_day.weekday() + 7 - week_starts_on) % 7));
    ((row_start.ordinal() - first_week.ordinal()) / 7 + 1) as u32
}

/// A month grid that stays on the page, for picking a day, several days or
/// a range. Each day is a button; one is in the tab order, and the arrow
/// keys move between days.
#[component]
pub fn Calendar(
    #[prop(optional)] mode: CalendarMode,
    /// The value: one day, several, or a range's start and end.
    #[prop(optional, into)]
    value: Option<RwSignal<Vec<Day>>>,
    #[prop(optional)] default_value: Vec<Day>,
    #[prop(optional, into)] on_value_change: Option<Callback<Vec<Day>>>,
    /// The month on show, when you move it yourself (any day in it).
    #[prop(optional, into)]
    month: Option<RwSignal<Day>>,
    /// Months side by side.
    #[prop(default = 1)]
    number_of_months: usize,
    /// Month and year menus in place of the month's name.
    #[prop(optional)]
    caption_dropdown: bool,
    /// Uses unabbreviated month names in the dropdown.
    #[prop(optional)]
    long_month_names: bool,
    /// The years the menus list. 100 years back to this year when left out.
    #[prop(optional)]
    years: Option<(i32, i32)>,
    /// Days that can't be picked; the arrow keys skip them.
    #[prop(optional, into)]
    disabled: Option<Callback<Day, bool>>,
    /// Extra classes for a day's button, such as a line through booked days.
    #[prop(optional, into)]
    day_class: Option<Callback<Day, String>>,
    /// A short line under a day's number, such as a price.
    #[prop(optional, into)]
    day_note: Option<Callback<Day, String>>,
    #[prop(optional)] show_week_number: bool,
    /// Shows the adjoining months' dates in otherwise empty cells.
    #[prop(default = true)]
    show_outside_days: bool,
    /// Always six rows, so the frame doesn't jump between months.
    #[prop(optional)]
    fixed_weeks: bool,
    /// 0 for Sunday, 1 for Monday.
    #[prop(optional)]
    week_starts_on: u32,
    #[prop(optional)] locale: Option<CalendarLocale>,
    /// Accessible names for month, year, navigation, and day states.
    #[prop(optional)] labels: CalendarLabels,
    #[prop(optional)] system: CalendarSystem,
    /// Uses this IANA zone to determine today. Selected dates have no zone.
    #[prop(optional, into)]
    time_zone: Option<String>,
    /// The size of a day, `1.75rem` when left out.
    #[prop(optional, into)]
    cell_size: Option<String>,
    /// Names the calendar, such as Check-in date.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let locale = locale.unwrap_or(match system {
        CalendarSystem::Gregorian => ENGLISH,
        CalendarSystem::Persian => PERSIAN,
    });
    let week_starts_on = week_starts_on % 7;
    let number_of_months = number_of_months.max(1);
    let today = time_zone.as_deref()
        .and_then(|zone| Day::at_timestamp(web_sys::js_sys::Date::now(), zone))
        .unwrap_or_else(Day::today);
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let start = value.get_untracked().first().copied().unwrap_or(today);
    let month = month.unwrap_or_else(|| RwSignal::new(system.first(start)));
    let year = system.parts(today).0;
    let (first_year, last_year) = years.unwrap_or((year - 100, year));
    let off = move |day: Day| disabled.is_some_and(|disabled| disabled.run(day));
    let focused = RwSignal::new(start);
    let keyed = StoredValue::new(false);
    let root = NodeRef::<leptos::html::Div>::new();

    let tab_day = Memo::new(move |_| {
        let first = system.first(month.get());
        let end = system.shift(first, number_of_months as i32);
        let enabled = |day| first <= day && day < end && !off(day);
        let focus = focused.get();
        if enabled(focus) {
            return Some(focus);
        }
        value.with(|dates| dates.iter().copied().find(|day| enabled(*day)))
            .or_else(|| enabled(today).then_some(today))
            .or_else(|| (first.ordinal()..end.ordinal()).map(Day::from_ordinal).find(|day| !off(*day)))
    });

    // Move the visible interval just far enough to include a date.
    let reveal = move |day: Day| {
        let first = system.first(month.get_untracked());
        let last = system.shift(first, number_of_months as i32 - 1);
        let target = system.first(day);
        if target < first {
            month.set(target);
        } else if target > last {
            month.set(system.shift(target, 1 - number_of_months as i32));
        }
    };

    let set = move |next: Vec<Day>| {
        value.set(next.clone());
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(next);
        }
    };
    let pick = move |day: Day, outside: bool| {
        if off(day) {
            return;
        }
        if outside {
            reveal(day);
            keyed.set_value(true);
        }
        focused.set(day);
        let now = value.get_untracked();
        let next = match mode {
            CalendarMode::Single => vec![day],
            CalendarMode::Multiple => {
                let mut next = now;
                match next.iter().position(|d| *d == day) {
                    Some(at) => {
                        next.remove(at);
                    }
                    None => next.push(day),
                }
                next
            }
            CalendarMode::Range => match now.as_slice() {
                [from] if *from == day => Vec::new(),
                [from] => vec![(*from).min(day), (*from).max(day)],
                _ => vec![day],
            },
        };
        set(next);
    };
    // Moves focus to `day`, skipping disabled days in the same direction,
    // and pages the view when it leaves the months on show.
    let go = move |day: Day, step: i64| {
        let Some(day) = (0..366).map(|offset| day.add_days(offset * step.signum())).find(|day| !off(*day)) else {
            return false;
        };
        reveal(day);
        keyed.set_value(true);
        focused.set(day);
        true
    };
    Effect::new(move |_| {
        let day = focused.get();
        if !keyed.get_value() {
            return;
        }
        keyed.set_value(false);
        set_timeout(
            move || {
                let button = root
                    .try_get_untracked().flatten()
                    .and_then(|root| root.query_selector(&format!("[data-day='{}'][tabindex='0']", day.iso())).ok().flatten())
                    .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
                if let Some(button) = button {
                    let _ = button.focus();
                }
            },
            std::time::Duration::ZERO,
        );
    });
    let key = move |ev: leptos::ev::KeyboardEvent| {
        let day = focused.get_untracked();
        let rtl = root.get_untracked().is_some_and(|root| root.matches(":dir(rtl)").unwrap_or(false));
        let flip = if rtl { -1 } else { 1 };
        let shift = ev.shift_key();
        let (to, step) = match ev.key().as_str() {
            "ArrowLeft" if shift => (system.shift(day, -flip), -i64::from(flip)),
            "ArrowRight" if shift => (system.shift(day, flip), i64::from(flip)),
            "ArrowUp" if shift => (system.shift(day, -12), -1),
            "ArrowDown" if shift => (system.shift(day, 12), 1),
            "ArrowLeft" => (day.add_days(-i64::from(flip)), -i64::from(flip)),
            "ArrowRight" => (day.add_days(i64::from(flip)), i64::from(flip)),
            "ArrowUp" => (day.add_days(-7), -7),
            "ArrowDown" => (day.add_days(7), 7),
            "Home" => (day.add_days(-i64::from((day.weekday() + 7 - week_starts_on) % 7)), 1),
            "End" => (day.add_days(i64::from(6 - (day.weekday() + 7 - week_starts_on) % 7)), -1),
            "PageUp" => (system.shift(day, if shift { -12 } else { -1 }), -1),
            "PageDown" => (system.shift(day, if shift { 12 } else { 1 }), 1),
            _ => return,
        };
        if go(to, step) {
            ev.prevent_default();
        }
    };

    let nav_button = "inline-flex size-7 shrink-0 items-center justify-center rounded-(--cell-radius) select-none text-foreground hover:bg-muted outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:opacity-50 @max-[12rem]/calendar-month:size-6 [&_svg]:size-4 rtl:[&_svg]:rotate-180";
    let caption_select = "[&>select]:ps-1.5 [&>select]:pe-5 [&>[data-slot=select-arrow]]:end-1 [&>[data-slot=select-arrow]_svg]:size-3 @max-[12rem]/calendar-month:[&>select]:ps-1 @max-[12rem]/calendar-month:[&>select]:pe-4 @max-[12rem]/calendar-month:[&>select]:text-xs @max-[12rem]/calendar-month:[&>[data-slot=select-arrow]_svg]:size-2.5";
    let months = (0..number_of_months)
        .map(|offset| {
            let shown = move || system.shift(system.first(month.get()), offset as i32);
            let display = move || system.parts(shown());
            let caption = move || {
                let (year, month, _) = display();
                format!("{} {}", locale.months[month as usize - 1], system.digits(year))
            };
            let header = if caption_dropdown && offset == 0 {
                let shown_year = Memo::new(move |_| display().0);
                // Navigation can go beyond the dropdown's usual year range.
                let extra_year = Memo::new(move |_| {
                    let active = shown_year.get();
                    (!(first_year..=last_year).contains(&active)).then_some(active)
                });
                let current_year_option = move |y: i32| view! {
                    <option value=y.to_string() selected=true>{system.digits(y)}</option>
                };
                let month_menu = move |value: String| {
                    if let Ok(chosen) = value.parse::<i32>() {
                        month.update(|shown| *shown = system.shift(system.first(*shown), chosen - system.parts(*shown).1 as i32));
                    }
                };
                let year_menu = move |value: String| {
                    if let Ok(chosen) = value.parse::<i32>() {
                        month.update(|shown| *shown = system.shift(system.first(*shown), (chosen - system.parts(*shown).0) * 12));
                    }
                };
                view! {
                    <div class="flex min-w-0 items-center justify-center gap-1 text-sm font-medium">
                        <span class="sr-only" aria-live="polite">{caption}</span>
                        <Select label=labels.month size=SelectSize::Sm
                            class=format!("min-w-0 shrink! {caption_select}")
                            value=Signal::derive(move || display().1.to_string()) on_change=month_menu>
                            {(long_month_names && system == CalendarSystem::Gregorian).then(|| view! {
                                <button type="button">
                                    <span class="@min-[15rem]/calendar-month:hidden">
                                        {move || locale.months[display().1 as usize - 1].chars().take(3).collect::<String>()}
                                    </span>
                                    <span class="hidden @min-[15rem]/calendar-month:inline">
                                        {move || locale.months[display().1 as usize - 1]}
                                    </span>
                                </button>
                            })}
                            {(1..=12u32)
                                .map(|m| {
                                    let name = locale.months[m as usize - 1];
                                    let text = if long_month_names || system == CalendarSystem::Persian { name.to_owned() }
                                        else { name.chars().take(3).collect::<String>() };
                                    view! { <option value=m.to_string()>{text}</option> }
                                })
                                .collect_view()}
                        </Select>
                        <Select label=labels.year size=SelectSize::Sm
                            class=caption_select
                            value=Signal::derive(move || shown_year.get().to_string()) on_change=year_menu>
                            {move || extra_year.get().filter(|y| *y < first_year).map(current_year_option)}
                            {(first_year..=last_year).map(|y| view! { <option value=y.to_string()>{system.digits(y)}</option> }).collect_view()}
                            {move || extra_year.get().filter(|y| *y >= first_year).map(current_year_option)}
                        </Select>
                    </div>
                }
                .into_any()
            } else {
                view! {
                    <span aria-live="polite" class="min-w-0 select-none text-center text-sm font-medium">{caption}</span>
                }
                .into_any()
            };
            let weekdays = (0..7u32)
                .map(|i| {
                    let w = ((week_starts_on + i) % 7) as usize;
                    view! {
                        <div role="columnheader" aria-label=locale.weekdays_long[w] class="min-w-0 flex-1 select-none text-center text-[0.8rem] font-normal text-muted-foreground">
                            {locale.weekdays_short[w]}
                        </div>
                    }
                })
                .collect_view();
            let rows = move || {
                let first = shown();
                let lead = i64::from((first.weekday() + 7 - week_starts_on) % 7);
                let grid_start = first.add_days(-lead);
                let next = system.shift(first, 1);
                let needed = (lead + next.ordinal() - first.ordinal() + 6) / 7;
                let count = if fixed_weeks { 6 } else { needed };
                (0..count)
                    .map(|row| {
                        let row_start = grid_start.add_days(row * 7);
                        let cells = (0..7)
                            .map(|col| {
                                let day = row_start.add_days(col);
                                let outside = day < first || day >= next;
                                if outside && !show_outside_days {
                                    view! { <div role="gridcell" class="aspect-square min-w-0 flex-1"></div> }.into_any()
                                } else {
                                    cell(day, outside, today, mode, value, focused, tab_day, off(day), day_class, day_note, locale, labels, system, pick).into_any()
                                }
                            })
                            .collect_view();
                        view! {
                            <div role="row" class="mt-2 flex w-full">
                                {show_week_number.then(|| view! {
                                    <div role="rowheader" class="flex aspect-square min-w-0 flex-1 select-none items-center justify-center text-[0.8rem] text-muted-foreground">
                                        {system.digits(format_args!("{:02}", week_number(row_start, system, week_starts_on)))}
                                    </div>
                                })}
                                {cells}
                            </div>
                        }
                    })
                    .collect_view()
            };
            view! {
                <div class="@container/calendar-month flex w-(--calendar-month-width) max-w-full min-w-0 flex-auto flex-col gap-3">
                    {if offset == 0 {
                        view! {
                            <div class="grid min-h-7 grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-0.5 @min-[12rem]/calendar-month:gap-1">
                                <button type="button" aria-label=labels.previous_month class=nav_button
                                    on:click=move |_| month.update(|m| *m = system.shift(system.first(*m), -1))>
                                    <Icon d=LEFT />
                                </button>
                                {header}
                                <button type="button" aria-label=labels.next_month class=nav_button
                                    on:click=move |_| month.update(|m| *m = system.shift(system.first(*m), 1))>
                                    <Icon d=RIGHT />
                                </button>
                            </div>
                        }.into_any()
                    } else {
                        view! { <div class="flex min-h-7 items-center justify-center">{header}</div> }.into_any()
                    }}
                    <div role="grid" aria-label=caption class="w-full" on:keydown=key>
                        <div role="row" class="flex">
                            {show_week_number.then(|| view! { <div role="columnheader" aria-label="Week number" class="min-w-0 flex-1" /> })}
                            {weekdays}
                        </div>
                        {rows}
                    </div>
                </div>
            }
        })
        .collect_view();

    let columns = if show_week_number { 8 } else { 7 };
    let size = cell_size.map(|size| format!("--cell-size: {size}"));
    view! {
        <div
            node_ref=root
            role=label.as_ref().map(|_| "group")
            aria-label=label
            data-slot="calendar"
            style=size
            style:--calendar-columns=columns.to_string()
            class=merge("group/calendar w-fit max-w-full min-w-0 bg-background p-2 [--cell-radius:8px] [--calendar-month-width:calc(var(--cell-size,1.75rem)*var(--calendar-columns))]", &class)
        >
            <div class="flex flex-wrap gap-4">
                {months}
            </div>
        </div>
    }
}

#[allow(clippy::too_many_arguments)]
fn cell(
    day: Day,
    outside: bool,
    today: Day,
    mode: CalendarMode,
    value: RwSignal<Vec<Day>>,
    focused: RwSignal<Day>,
    tab_day: Memo<Option<Day>>,
    off: bool,
    day_class: Option<Callback<Day, String>>,
    day_note: Option<Callback<Day, String>>,
    locale: CalendarLocale,
    labels: CalendarLabels,
    system: CalendarSystem,
    pick: impl Fn(Day, bool) + Copy + 'static,
) -> impl IntoView {
    // (selected, single, range start, range middle, range end)
    let state = move || {
        let value = value.get();
        let selected = value.contains(&day);
        match (mode, value.as_slice()) {
            (CalendarMode::Range, [from, to]) => {
                let inside = *from <= day && day <= *to;
                (inside, false, day == *from, inside && day != *from && day != *to, day == *to)
            }
            (CalendarMode::Range, [from]) => (selected, false, day == *from, false, day == *from),
            _ => (selected, selected, false, false, false),
        }
    };
    let extra = day_class.map(|f| f.run(day)).unwrap_or_default();
    let (year, month, number) = system.parts(day);
    let number = system.digits(number);
    let note = day_note.map(|note| note.run(day)).filter(|note| !note.is_empty());
    let mut name = format!(
        "{}, {} {}, {}",
        locale.weekdays_long[day.weekday() as usize],
        locale.months[month as usize - 1],
        number,
        system.digits(year),
    );
    if day == today {
        name.push_str(", ");
        name.push_str(labels.today);
    }
    if let Some(note) = &note {
        name.push_str(", ");
        name.push_str(note);
    }
    view! {
        <div
            role="gridcell"
            aria-selected=move || state().0.to_string()
            data-today=(day == today).then_some("")
            data-outside=outside.then_some("")
            class=move || {
                let (selected, _, start, middle, end) = state();
                let mut class = String::from("group/day relative aspect-square min-w-0 flex-1 select-none p-0 text-center");
                if day == today && !selected {
                    class.push_str(" rounded-(--cell-radius) bg-muted");
                }
                if start && !end {
                    class.push_str(" isolate z-0 rounded-s-(--cell-radius) bg-muted");
                } else if end && !start {
                    class.push_str(" isolate z-0 rounded-e-(--cell-radius) bg-muted");
                } else if middle {
                    class.push_str(" bg-muted");
                }
                class
            }
        >
            <button
                type="button"
                data-day=day.iso()
                aria-label=move || if state().0 { format!("{name}, {}", labels.selected) } else { name.clone() }
                aria-pressed=move || state().0.to_string()
                aria-current=(day == today).then_some("date")
                tabindex=move || if !outside && !off && tab_day.get() == Some(day) { "0" } else { "-1" }
                disabled=off
                data-selected-single=move || state().1.then_some("true")
                data-range-start=move || state().2.then_some("true")
                data-range-middle=move || state().3.then_some("true")
                data-range-end=move || state().4.then_some("true")
                class=format!(
                    "absolute inset-0 isolate z-10 flex flex-col items-center justify-center gap-0.5 rounded-(--cell-radius) text-sm font-normal leading-none outline-none hover:bg-muted focus-visible:z-10 focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none data-[range-middle=true]:rounded-none data-[range-middle=true]:bg-transparent data-[range-middle=true]:text-foreground data-[range-start=true]:bg-primary data-[range-start=true]:text-primary-foreground data-[range-end=true]:bg-primary data-[range-end=true]:text-primary-foreground data-[selected-single=true]:bg-primary data-[selected-single=true]:text-primary-foreground {} {} {extra}",
                    if outside { "text-muted-foreground" } else { "" },
                    if off { "text-muted-foreground opacity-50" } else { "" },
                )
                on:focus=move |_| { if focused.get_untracked() != day { focused.set(day); } }
                on:click=move |_| pick(day, outside)
            >
                {number}
                {day_note.map(|_| view! {
                    <span aria-hidden="true" class="text-[0.5625rem] tabular-nums tracking-tight opacity-70 @min-[15rem]/calendar-month:text-xs">
                        {note.unwrap_or_else(|| "\u{a0}".to_owned())}
                    </span>
                })}
            </button>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_count_right() {
        let day = Day::new(2026, 11, 28);
        assert_eq!(Day::from_ordinal(day.ordinal()), day);
        assert_eq!(Day::new(1970, 1, 1).ordinal(), 0);
        assert_eq!(day.weekday(), 6); // a Saturday
        assert_eq!(day.add_days(4), Day::new(2026, 12, 2));
        assert_eq!(Day::new(2026, 1, 31).add_months(1), Day::new(2026, 2, 28));
        assert_eq!(Day::new(2024, 1, 31).add_months(1), Day::new(2024, 2, 29));
        assert_eq!(Day::new(2026, 1, 15).add_months(-1), Day::new(2025, 12, 15));
        assert_eq!(week_number(Day::new(2025, 12, 28), CalendarSystem::Gregorian, 0), 1);
        assert_eq!(week_number(Day::new(2026, 1, 4), CalendarSystem::Gregorian, 0), 2);
    }
}
