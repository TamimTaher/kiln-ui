use super::calendar::{days_in_month, Day};
use super::icon::Icon;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

const X: &str = "M18 6 6 18M6 6l12 12";

/// The smallest unit the field takes.
// A library enum: an app is not expected to use every unit.
#[allow(dead_code)]
#[derive(Clone, Copy, Default, PartialEq, PartialOrd)]
pub enum Granularity {
    #[default]
    Day,
    Hour,
    Minute,
    Second,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum DateInputSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// One segment of the field.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Month,
    Day,
    Year,
    Hour,
    Minute,
    Second,
    Period,
}

impl Part {
    fn name(self) -> &'static str {
        match self {
            Part::Month => "Month",
            Part::Day => "Day",
            Part::Year => "Year",
            Part::Hour => "Hour",
            Part::Minute => "Minute",
            Part::Second => "Second",
            Part::Period => "AM/PM",
        }
    }

    /// (lowest, highest, digits, Page Up step)
    fn range(self, parts: &Parts) -> (u32, u32, usize, u32) {
        match self {
            Part::Month => (1, 12, 2, 2),
            Part::Day => {
                let max = match (parts.year, parts.month) {
                    (Some(y), Some(m)) => days_in_month(y as i32, m),
                    (None, Some(m)) => days_in_month(2024, m),
                    _ => 31,
                };
                (1, max, 2, 7)
            }
            Part::Year => (1, 9999, 4, 5),
            Part::Hour => (1, 12, 2, 2),
            Part::Minute | Part::Second => (0, 59, 2, 15),
            Part::Period => (0, 1, 1, 1),
        }
    }

    fn placeholder(self) -> &'static str {
        match self {
            Part::Month => "mm",
            Part::Day => "dd",
            Part::Year => "yyyy",
            Part::Period => "AM",
            _ => "––",
        }
    }
}

/// What has been typed so far. Hours are on a 12-hour clock with `pm`.
#[derive(Clone, Copy, Default, PartialEq)]
struct Parts {
    month: Option<u32>,
    day: Option<u32>,
    year: Option<u32>,
    hour: Option<u32>,
    minute: Option<u32>,
    second: Option<u32>,
    pm: Option<bool>,
}

impl Parts {
    fn of(day: Option<Day>, time: Option<(u32, u32, u32)>) -> Parts {
        let (hour, pm) = match time {
            Some((h, _, _)) => (Some(if h % 12 == 0 { 12 } else { h % 12 }), Some(h >= 12)),
            None => (None, None),
        };
        Parts {
            month: day.map(|d| d.month),
            day: day.map(|d| d.day),
            year: day.map(|d| d.year as u32),
            hour,
            minute: time.map(|t| t.1),
            second: time.map(|t| t.2),
            pm,
        }
    }

    fn get(&self, part: Part) -> Option<u32> {
        match part {
            Part::Month => self.month,
            Part::Day => self.day,
            Part::Year => self.year,
            Part::Hour => self.hour,
            Part::Minute => self.minute,
            Part::Second => self.second,
            Part::Period => self.pm.map(u32::from),
        }
    }

    fn set(&mut self, part: Part, value: Option<u32>) {
        match part {
            Part::Month => self.month = value,
            Part::Day => self.day = value,
            Part::Year => self.year = value,
            Part::Hour => self.hour = value,
            Part::Minute => self.minute = value,
            Part::Second => self.second = value,
            Part::Period => self.pm = value.map(|v| v == 1),
        }
    }

    fn date(&self) -> Option<Day> {
        let (y, m, d) = (self.year?, self.month?, self.day?);
        (d <= days_in_month(y as i32, m)).then(|| Day::new(y as i32, m, d))
    }

    /// 24-hour (hour, minute, second), once every segment shown is filled.
    fn time(&self, granularity: Granularity) -> Option<(u32, u32, u32)> {
        let hour = self.hour? % 12 + if self.pm? { 12 } else { 0 };
        let minute = if granularity >= Granularity::Minute { self.minute? } else { 0 };
        let second = if granularity >= Granularity::Second { self.second? } else { 0 };
        Some((hour, minute, second))
    }
}

/// `day` pulled into `[min, max]` part by part: the year first, then the
/// month, then the day, so a date a year too late keeps its month and day.
pub fn clamp_day(day: Day, min: Option<Day>, max: Option<Day>) -> Day {
    let mut day = day;
    for bound in [min, max].into_iter().flatten() {
        let low = Some(bound) == min;
        let out = |d: Day| if low { d < bound } else { d > bound };
        if out(day) {
            day.year = bound.year;
        }
        if out(day) {
            day.month = bound.month;
        }
        day.day = day.day.min(days_in_month(day.year, day.month));
        if out(day) {
            day.day = bound.day;
        }
    }
    day
}

/// A date typed into month, day and year segments (and hour, minute and
/// AM/PM with a finer `granularity`). Each segment is a spin button that
/// takes digits or steps with the arrow keys.
#[component]
pub fn DateInput(
    /// The date (or a range's start and end), when you keep it. A date
    /// arrives once all its segments are filled.
    #[prop(optional, into)]
    value: Option<RwSignal<Vec<Day>>>,
    #[prop(optional)] default_value: Vec<Day>,
    #[prop(optional, into)] on_value_change: Option<Callback<Vec<Day>>>,
    /// A start and an end date in one field.
    #[prop(optional)]
    range: bool,
    /// An icon between a range's dates, in place of the hyphen.
    #[prop(optional)]
    separator_icon: Option<&'static str>,
    #[prop(optional)] granularity: Granularity,
    /// Only the time segments.
    #[prop(optional)]
    time_only: bool,
    /// The time as 24-hour (hour, minute, second), when you keep it.
    #[prop(optional, into)]
    time: Option<RwSignal<Option<(u32, u32, u32)>>>,
    #[prop(optional)] min: Option<Day>,
    #[prop(optional)] max: Option<Day>,
    /// Pads a short month or day with a zero.
    #[prop(default = true)]
    leading_zeros: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional)] read_only: bool,
    #[prop(optional, into)] invalid: MaybeProp<bool>,
    /// A button that empties the field while it holds a date.
    #[prop(optional)]
    show_clear: bool,
    #[prop(optional)] size: DateInputSize,
    /// A visible label above the segments, which names their group.
    #[prop(optional, into)]
    label: Option<String>,
    /// Names the group when there is no visible label.
    #[prop(optional, into)]
    aria_label: Option<String>,
    /// The id of a hint that describes the field.
    #[prop(optional, into)]
    described_by: Option<String>,
    /// Posts each date as `yyyy-mm-dd` with a form.
    #[prop(optional, into)]
    name: Option<String>,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] class: String,
    /// Shown above the segments, such as a readout.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let time = time.unwrap_or_else(|| RwSignal::new(None));
    let groups = if range { 2 } else { 1 };
    let parts: Vec<RwSignal<Parts>> = (0..groups)
        .map(|i| RwSignal::new(Parts::of(value.get_untracked().get(i).copied(), time.get_untracked())))
        .collect();
    let parts = StoredValue::new(parts);
    let off = Signal::derive(move || disabled.get().unwrap_or(false));
    let bad = Signal::derive(move || invalid.get().unwrap_or(false));
    let root = NodeRef::<leptos::html::Div>::new();
    let label_id = format!("date-input-{}", id.clone().unwrap_or_else(|| "label".into()));

    // A value set from outside (or cleared) shows in the segments.
    Effect::new(move |_| {
        let days = value.get();
        let now = time.get();
        parts.with_value(|parts| {
            for (i, signal) in parts.iter().enumerate() {
                let shown = signal.get_untracked();
                let day = days.get(i).copied();
                if shown.date() != day && (day.is_some() || shown.date().is_some()) {
                    signal.update(|p| {
                        let fresh = Parts::of(day, None);
                        p.month = fresh.month;
                        p.day = fresh.day;
                        p.year = fresh.year;
                    });
                }
                if (granularity > Granularity::Day || time_only) && shown.time(granularity) != now && now.is_some() {
                    signal.update(|p| {
                        let fresh = Parts::of(None, now);
                        p.hour = fresh.hour;
                        p.minute = fresh.minute;
                        p.second = fresh.second;
                        p.pm = fresh.pm;
                    });
                }
            }
        });
    });
    // Segments to value: a date once all of its parts are in.
    let publish = move || {
        let days: Vec<Day> = parts.with_value(|parts| parts.iter().filter_map(|p| p.get_untracked().date()).collect());
        let complete = days.len() == groups || days.is_empty();
        if complete && days != value.get_untracked() {
            value.set(days.clone());
            if let Some(on_value_change) = on_value_change {
                on_value_change.run(days);
            }
        }
        if granularity > Granularity::Day || time_only {
            let t = parts.with_value(|parts| parts[0].get_untracked().time(granularity));
            if t != time.get_untracked() {
                time.set(t);
            }
        }
    };
    // Leaving the field pulls the dates into the min and max window.
    let leave = move |ev: leptos::ev::FocusEvent| {
        let inside = ev
            .related_target()
            .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
            .zip(root.get_untracked())
            .is_some_and(|(to, root)| root.contains(Some(&to)));
        if inside || (min.is_none() && max.is_none()) {
            return;
        }
        parts.with_value(|parts| {
            for signal in parts {
                if let Some(day) = signal.get_untracked().date() {
                    let fixed = clamp_day(day, min, max);
                    signal.update(|p| {
                        p.year = Some(fixed.year as u32);
                        p.month = Some(fixed.month);
                        p.day = Some(fixed.day);
                    });
                }
            }
        });
        publish();
    };

    let mut order: Vec<Part> = Vec::new();
    if !time_only {
        order.extend([Part::Month, Part::Day, Part::Year]);
    }
    if time_only || granularity > Granularity::Day {
        order.push(Part::Hour);
        if granularity >= Granularity::Minute || time_only {
            order.push(Part::Minute);
        }
        if granularity >= Granularity::Second {
            order.push(Part::Second);
        }
        order.push(Part::Period);
    }
    let group = move |index: usize| {
        let signal = parts.with_value(|parts| parts[index]);
        let buffer = StoredValue::new(String::new());
        order
            .iter()
            .enumerate()
            .map(|(at, &part)| {
                let separator = match (at, part) {
                    (0, _) => None,
                    (_, Part::Day | Part::Year) => Some("/"),
                    (_, Part::Hour) if !time_only => Some(","),
                    (_, Part::Minute | Part::Second) => Some(":"),
                    _ => Some(" "),
                };
                let text = move || {
                    let p = signal.get();
                    match (part, p.get(part)) {
                        (Part::Period, Some(v)) => if v == 1 { "PM".to_string() } else { "AM".to_string() },
                        (Part::Year, Some(v)) => if leading_zeros { format!("{v:04}") } else { v.to_string() },
                        (_, Some(v)) => if leading_zeros || matches!(part, Part::Minute | Part::Second) { format!("{v:02}") } else { v.to_string() },
                        (_, None) => part.placeholder().to_string(),
                    }
                };
                let key = move |ev: leptos::ev::KeyboardEvent| {
                    let key = ev.key();
                    let target = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok());
                    let step_focus = |forward: bool| {
                        let Some(root) = root.get_untracked() else { return };
                        let Ok(all) = root.query_selector_all("[role=spinbutton]") else { return };
                        let items: Vec<web_sys::HtmlElement> = (0..all.length()).filter_map(|i| all.item(i)?.dyn_into().ok()).collect();
                        let here = items.iter().position(|el| Some(el) == target.as_ref()).unwrap_or(0);
                        let next = if forward { here + 1 } else { here.wrapping_sub(1) };
                        if let Some(el) = items.get(next) {
                            let _ = el.focus();
                        }
                    };
                    match key.as_str() {
                        "ArrowLeft" if !read_only => {
                            ev.prevent_default();
                            step_focus(false);
                            return;
                        }
                        "ArrowRight" if !read_only => {
                            ev.prevent_default();
                            step_focus(true);
                            return;
                        }
                        "Tab" => return,
                        _ => {}
                    }
                    if read_only || off.get_untracked() {
                        return;
                    }
                    let p = signal.get_untracked();
                    let (low, high, digits, big) = part.range(&p);
                    let now = p.get(part);
                    let wrap = |v: i64| (v - i64::from(low)).rem_euclid(i64::from(high - low + 1)) as u32 + low;
                    let next = match key.as_str() {
                        "ArrowUp" => Some(now.map_or(low, |v| wrap(i64::from(v) + 1))),
                        "ArrowDown" => Some(now.map_or(high, |v| wrap(i64::from(v) - 1))),
                        "PageUp" => Some(now.map_or(low, |v| wrap(i64::from(v) + i64::from(big)))),
                        "PageDown" => Some(now.map_or(high, |v| wrap(i64::from(v) - i64::from(big)))),
                        "Home" => Some(low),
                        "End" => Some(high),
                        "Backspace" | "Delete" => {
                            ev.prevent_default();
                            let mut typed = now.map(|v| v.to_string()).unwrap_or_default();
                            if typed.is_empty() {
                                step_focus(false);
                                return;
                            }
                            typed.pop();
                            buffer.set_value(typed.clone());
                            signal.update(|p| p.set(part, typed.parse().ok()));
                            publish();
                            return;
                        }
                        k if part == Part::Period && (k.eq_ignore_ascii_case("a") || k.eq_ignore_ascii_case("p")) => {
                            Some(u32::from(k.eq_ignore_ascii_case("p")))
                        }
                        k if k.len() == 1 && k.as_bytes()[0].is_ascii_digit() && part != Part::Period => {
                            let mut typed = buffer.get_value();
                            typed.push_str(k);
                            let mut number: u32 = typed.parse().unwrap_or(0);
                            if number > high || typed.len() > digits {
                                typed = k.to_string();
                                number = typed.parse().unwrap_or(0);
                            }
                            buffer.set_value(typed.clone());
                            ev.prevent_default();
                            let full = typed.len() >= digits || number * 10 > high;
                            // A finished segment below its lowest value takes the lowest.
                            let shown = if full && number < low { low } else { number };
                            signal.update(|p| p.set(part, Some(shown)));
                            publish();
                            if full {
                                buffer.set_value(String::new());
                                step_focus(true);
                            }
                            return;
                        }
                        _ => return,
                    };
                    ev.prevent_default();
                    signal.update(|p| p.set(part, next));
                    publish();
                };
                let range_now = move || part.range(&signal.get());
                view! {
                    {separator.map(|s| view! { <span aria-hidden="true" data-type="literal" class="select-none px-px text-muted-foreground/64">{s}</span> })}
                    <span
                        role="spinbutton"
                        tabindex=move || if off.get() { "-1" } else { "0" }
                        aria-label=part.name()
                        aria-valuemin=move || range_now().0
                        aria-valuemax=move || range_now().1
                        aria-valuenow=move || signal.get().get(part)
                        aria-valuetext=move || signal.get().get(part).map_or_else(|| "Empty".to_string(), |_| text())
                        aria-invalid=move || bad.get().then_some("true")
                        aria-readonly=read_only.then_some("true")
                        aria-disabled=move || off.get().then_some("true")
                        data-placeholder=move || signal.get().get(part).is_none().then_some("")
                        class="rounded-sm px-0.5 tabular-nums outline-none focus:bg-primary focus:text-primary-foreground data-placeholder:text-muted-foreground/64 group-data-[invalid]/date-input:text-destructive group-data-[invalid]/date-input:focus:bg-destructive group-data-[invalid]/date-input:focus:text-white"
                        on:focus=move |_| buffer.set_value(String::new())
                        on:keydown=key
                    >
                        {text}
                    </span>
                }
            })
            .collect_view()
    };
    let has_value = move || !value.get().is_empty();
    let clear = move |_| {
        parts.with_value(|parts| parts.iter().for_each(|p| p.set(Parts::default())));
        value.set(Vec::new());
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(Vec::new());
        }
        let first = root
            .get_untracked()
            .and_then(|root| root.query_selector("[role=spinbutton]").ok().flatten())
            .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
        if let Some(first) = first {
            let _ = first.focus();
        }
    };
    let height = match size {
        DateInputSize::Sm => "h-7",
        DateInputSize::Md => "h-8",
        DateInputSize::Lg => "h-9",
    };
    let separator = move || match separator_icon {
        Some(icon) => view! { <span aria-hidden="true" class="pointer-events-none select-none text-muted-foreground [&_svg]:size-3"><Icon d=icon /></span> }.into_any(),
        None => view! { <span aria-hidden="true" class="pointer-events-none select-none text-muted-foreground">"–"</span> }.into_any(),
    };
    let hidden = name.map(|name| {
        view! {
            <input type="hidden" name=name.clone() disabled=move || off.get() prop:value=move || value.get().first().map(|d| d.iso()).unwrap_or_default() />
            {range.then(|| view! { <input type="hidden" name=name disabled=move || off.get() prop:value=move || value.get().get(1).map(|d| d.iso()).unwrap_or_default() /> })}
        }
    });
    view! {
        <div node_ref=root id=id data-slot="date-input" class=format!("group/date-input flex w-full flex-col gap-2 {class}") data-invalid=move || bad.get().then_some("")>
            {children.map(|children| children())}
            {label.as_ref().map(|label| view! { <span id=label_id.clone() class="text-sm font-medium">{label.clone()}</span> })}
            <div
                role="group"
                aria-labelledby=label.as_ref().map(|_| label_id.clone())
                aria-label=aria_label
                aria-describedby=described_by
                aria-disabled=move || off.get().then_some("true")
                data-disabled=move || off.get().then_some("")
                class=format!(
                    "flex {height} w-full min-w-0 items-center gap-2 rounded-control border border-input bg-transparent px-3 text-sm transition-[color,box-shadow] focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50 has-[[data-slot=date-input-clear]]:pe-0 data-disabled:pointer-events-none data-disabled:opacity-64 group-data-[invalid]/date-input:border-destructive group-data-[invalid]/date-input:ring-destructive/20 dark:bg-input/30",
                )
                on:focusout=leave
            >
                <div class="flex min-w-0 flex-1 items-center gap-2">
                    <div class="flex min-w-0 grow items-center gap-px">{group(0)}</div>
                    {range.then(|| view! {
                        {separator()}
                        <div class="flex min-w-0 grow items-center gap-px">{group(1)}</div>
                    })}
                </div>
                {show_clear.then(|| view! {
                    <button
                        type="button"
                        aria-label="Clear date"
                        data-slot="date-input-clear"
                        hidden=move || !has_value()
                        class="me-1 inline-flex size-6 items-center justify-center rounded-[8px] text-muted-foreground hover:bg-muted hover:text-foreground [&_svg]:size-3.5"
                        on:click=clear
                    >
                        <Icon d=X />
                    </button>
                })}
            </div>
            {hidden}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_pull_into_their_window() {
        let (min, max) = (Some(Day::new(2024, 1, 1)), Some(Day::new(2024, 12, 31)));
        assert_eq!(clamp_day(Day::new(2025, 3, 9), min, max), Day::new(2024, 3, 9));
        assert_eq!(clamp_day(Day::new(2023, 7, 4), min, max), Day::new(2024, 7, 4));
        assert_eq!(clamp_day(Day::new(2024, 5, 5), min, max), Day::new(2024, 5, 5));
        let parts = Parts { month: Some(2), day: Some(30), year: Some(2024), ..Parts::default() };
        assert_eq!(parts.date(), None);
    }
}
