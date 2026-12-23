//! Work as bars on a timeline, one row per feature, beside a list that names
//! each row: drag a bar to reschedule it, pull an edge to change its dates,
//! or use the arrow keys. The dates stay in your signal.

use super::class::merge;
use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// A calendar day, counted from 1970-01-01.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct Day(pub i32);

impl Day {
    /// The day for a year, a month (1 to 12) and a day of the month. Days
    /// past the month's end roll into the next one.
    pub fn from_ymd(y: i32, m: i32, d: i32) -> Self {
        // Normalize the month first, then count days (Howard Hinnant's algorithm).
        let (y, m) = (y + (m - 1).div_euclid(12), (m - 1).rem_euclid(12) + 1);
        let y2 = if m <= 2 { y - 1 } else { y };
        let era = y2.div_euclid(400);
        let yoe = y2 - era * 400;
        let mp = (m + 9) % 12;
        let doy = (153 * mp + 2) / 5;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        Day(era * 146097 + doe - 719468 + (d - 1))
    }

    pub fn ymd(self) -> (i32, i32, i32) {
        let z = self.0 + 719468;
        let era = z.div_euclid(146097);
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (yoe + era * 400 + i32::from(m <= 2), m, d)
    }

    /// Today, in local time.
    pub fn today() -> Self {
        let now = web_sys::js_sys::Date::new_0();
        Day::from_ymd(now.get_full_year() as i32, now.get_month() as i32 + 1, now.get_date() as i32)
    }

    /// `n` days later (earlier when negative).
    pub fn add(self, n: i32) -> Self {
        Day(self.0 + n)
    }

    /// 0 is Sunday.
    fn weekday(self) -> i32 {
        (self.0 + 4).rem_euclid(7)
    }

    fn days_in_month(self) -> i32 {
        let (y, m, _) = self.ymd();
        Day::from_ymd(y, m + 1, 1).0 - Day::from_ymd(y, m, 1).0
    }
}

const SHORT: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const LONG: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// "Mar 3, 2026".
pub fn format_day(day: Day) -> String {
    let (y, m, d) = day.ymd();
    format!("{} {d}, {y}", SHORT[m as usize - 1])
}

fn dates_of(start: Day, end: Day) -> String {
    format!("{} to {}", format_day(start), format_day(end))
}

fn duration_of(start: Day, end: Day) -> String {
    let days = (end.0 - start.0 + 1).max(1);
    let (n, unit) = if days < 60 { (days, "day") } else { (((days as f64) / 30.44).round() as i32, "month") };
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

/// How much one column holds.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum GanttRange {
    Daily,
    #[default]
    Monthly,
    Quarterly,
}

/// A status: its name, and its color as any CSS color.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GanttStatus {
    pub id: &'static str,
    pub name: &'static str,
    pub color: &'static str,
}

/// One row: a feature, its first and last day, and its status.
#[derive(Clone, PartialEq, Debug)]
pub struct GanttFeature {
    pub id: String,
    pub name: String,
    pub start: Day,
    pub end: Day,
    pub status: GanttStatus,
}

/// The feature with `id` in `list`, kept current as the list changes: what
/// a row inside a keyed `<For>` hands to its sidebar item and its bar.
pub fn feature_in(list: RwSignal<Vec<GanttFeature>>, id: String) -> Signal<GanttFeature> {
    Memo::new(move |last: Option<&GanttFeature>| {
        list.with(|l| l.iter().find(|f| f.id == id).cloned()).or_else(|| last.cloned()).expect("the feature is in the list")
    })
    .into()
}

/// Writes a bar's new dates back into `list`: an `on_move` for a bar.
pub fn move_in(list: RwSignal<Vec<GanttFeature>>) -> Callback<(String, Day, Day)> {
    Callback::new(move |(id, start, end): (String, Day, Day)| {
        list.update(|l| {
            if let Some(f) = l.iter_mut().find(|f| f.id == id) {
                f.start = start;
                f.end = end;
            }
        })
    })
}

const YEARS: i32 = 3;
const HEADER_HEIGHT: f64 = 60.0;
const ROW_HEIGHT: f64 = 36.0;
const MIN_BAR: f64 = 12.0;
const DEAD_ZONE: f64 = 4.0;

#[derive(Clone, Copy, PartialEq)]
struct Scale {
    range: GanttRange,
    start_year: i32,
    width: f64,
}

impl Scale {
    fn offset_of(self, day: Day) -> f64 {
        match self.range {
            GanttRange::Daily => (day.0 - Day::from_ymd(self.start_year, 1, 1).0) as f64 * self.width,
            _ => {
                let (y, m, d) = day.ymd();
                (((y - self.start_year) * 12 + m - 1) as f64 + (d - 1) as f64 / day.days_in_month() as f64) * self.width
            }
        }
    }

    fn day_in_month(self, x: f64, snap: fn(f64) -> f64) -> Day {
        let month = (x / self.width).floor();
        let share = (x - month * self.width) / self.width;
        let first = Day::from_ymd(self.start_year, month as i32 + 1, 1);
        first.add(snap(share * first.days_in_month() as f64) as i32)
    }

    fn nearest_day(self, x: f64) -> Day {
        match self.range {
            GanttRange::Daily => Day::from_ymd(self.start_year, 1, 1).add((x / self.width).round() as i32),
            _ => self.day_in_month(x, f64::round),
        }
    }

    fn day_at(self, x: f64) -> Day {
        match self.range {
            GanttRange::Daily => Day::from_ymd(self.start_year, 1, 1).add((x / self.width).floor() as i32),
            _ => self.day_in_month(x, f64::floor),
        }
    }

    fn bar_width(self, start: Day, end: Day) -> f64 {
        (self.offset_of(end.add(1)) - self.offset_of(start)).max(MIN_BAR)
    }

    fn marker_x(self, day: Day) -> f64 {
        (self.offset_of(day) + self.offset_of(day.add(1))) / 2.0
    }

    fn step(self) -> i32 {
        if self.range == GanttRange::Daily {
            1
        } else {
            7
        }
    }

    /// Header groups and their columns: months of days, years of months, or
    /// quarters of months.
    fn groups(self) -> Vec<(Day, Vec<Day>)> {
        let months = |first: Day, count: i32| {
            let (y, m, _) = first.ymd();
            (0..count).map(|i| Day::from_ymd(y, m + i, 1)).collect::<Vec<_>>()
        };
        match self.range {
            GanttRange::Daily => months(Day::from_ymd(self.start_year, 1, 1), YEARS * 12)
                .into_iter()
                .map(|month| (month, (0..month.days_in_month()).map(|d| month.add(d)).collect()))
                .collect(),
            GanttRange::Monthly | GanttRange::Quarterly => {
                let size = if self.range == GanttRange::Quarterly { 3 } else { 12 };
                (0..YEARS * 12 / size)
                    .map(|i| {
                        let first = Day::from_ymd(self.start_year, i * size + 1, 1);
                        (first, months(first, size))
                    })
                    .collect()
            }
        }
    }

    fn group_title(self, first: Day) -> String {
        let (y, m, _) = first.ymd();
        match self.range {
            GanttRange::Daily => format!("{} {y}", LONG[m as usize - 1]),
            GanttRange::Monthly => y.to_string(),
            GanttRange::Quarterly => format!("Q{} {y}", (m - 1) / 3 + 1),
        }
    }

    fn unit_label(self, unit: Day) -> String {
        let (_, m, d) = unit.ymd();
        match self.range {
            GanttRange::Daily => d.to_string(),
            _ => SHORT[m as usize - 1].to_string(),
        }
    }

    fn unit_note(self, unit: Day) -> &'static str {
        if self.range == GanttRange::Daily {
            ["S", "M", "T", "W", "T", "F", "S"][unit.weekday() as usize]
        } else {
            ""
        }
    }

    fn weekend(self, unit: Day) -> bool {
        self.range == GanttRange::Daily && matches!(unit.weekday(), 0 | 6)
    }
}

#[derive(Clone, Copy)]
struct Ctx {
    scale: Memo<Scale>,
    today: Day,
    said: RwSignal<String>,
    help: StoredValue<String>,
    root: NodeRef<Div>,
    add: Option<Callback<Day>>,
}

fn is_rtl(el: &web_sys::Element) -> bool {
    window().get_computed_style(el).ok().flatten().and_then(|s| s.get_property_value("direction").ok()).as_deref() == Some("rtl")
}

impl Ctx {
    /// Scrolls the chart so `x` sits `share` of the way into the timeline.
    fn scroll_to(&self, x: f64, share: f64, smooth: bool) {
        let Some(root) = self.root.get_untracked() else { return };
        let sidebar = root
            .query_selector("[data-slot=gantt-sidebar]")
            .ok()
            .flatten()
            .and_then(|s| s.dyn_into::<web_sys::HtmlElement>().ok())
            .map_or(0, |s| s.offset_width());
        let left = (x - (root.client_width() - sidebar) as f64 * share).max(0.0);
        let left = if is_rtl(&root) { -left } else { left };
        let options = web_sys::ScrollToOptions::new();
        options.set_left(left);
        let reduce = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches());
        options.set_behavior(if smooth && !reduce { web_sys::ScrollBehavior::Smooth } else { web_sys::ScrollBehavior::Auto });
        root.scroll_to_with_scroll_to_options(&options);
    }

    fn say(&self, message: String) {
        self.said.set(message);
    }
}

/// The chart: a box that scrolls both ways, with the sidebar pinned at its
/// start and the header at its top. It opens scrolled to today.
#[component]
pub fn GanttProvider(
    #[prop(optional, into)] range: Signal<GanttRange>,
    /// Column width in percent, 100 by default.
    #[prop(into, default = Signal::from(100.0))]
    zoom: Signal<f64>,
    /// Makes an empty spot of the timeline a button that adds a feature on its day.
    #[prop(optional, into)]
    on_add_item: Option<Callback<Day>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let today = Day::today();
    let start_year = today.ymd().0 - 1;
    let scale = Memo::new(move |_| {
        let range = range.get();
        let column = match range {
            GanttRange::Daily => 50.0,
            GanttRange::Monthly => 150.0,
            GanttRange::Quarterly => 100.0,
        };
        Scale { range, start_year, width: column * zoom.get() / 100.0 }
    });
    let ctx = Ctx {
        scale,
        today,
        said: RwSignal::new(String::new()),
        help: StoredValue::new(format!("gantt-help-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))),
        root: NodeRef::new(),
        add: on_add_item,
    };
    provide_context(ctx);
    Effect::new(move |_| {
        let s = scale.get();
        if ctx.root.get().is_some() {
            // After the new columns are drawn.
            request_animation_frame(move || ctx.scroll_to(s.offset_of(today), 0.35, false));
        }
    });
    view! {
        <div
            node_ref=ctx.root
            data-slot="gantt"
            data-range=move || format!("{:?}", range.get()).to_lowercase()
            class=merge(
                "relative flex h-full w-full select-none overflow-auto overscroll-x-contain rounded-[10px] border bg-background text-foreground [--gantt-sidebar:0px] [container-type:inline-size] has-[[data-slot=gantt-sidebar]]:[--gantt-sidebar:min(var(--gantt-sidebar-width,16rem),40cqi)]",
                &class,
            )
            style=move || format!("--gantt-column-width:{}px;--gantt-header-height:{HEADER_HEIGHT}px;--gantt-row-height:{ROW_HEIGHT}px", scale.get().width)
        >
            <p class="sr-only" id=ctx.help.get_value()>"Arrow keys move the bar along the timeline. Shift with an arrow moves its end, Alt and Shift its start."</p>
            <p aria-live="polite" class="sr-only" role="status">{move || ctx.said.get()}</p>
            {children()}
        </div>
    }
}

/// The list beside the timeline, pinned while the chart scrolls sideways.
#[component]
pub fn GanttSidebar(
    #[prop(into, default = "Issues".to_string())] heading: String,
    #[prop(into, default = "Duration".to_string())] duration_heading: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-slot="gantt-sidebar" class=merge("sticky start-0 z-30 flex h-max min-h-full w-(--gantt-sidebar) shrink-0 flex-col border-e bg-background", &class)>
            <div
                data-slot="gantt-sidebar-header"
                class="sticky top-0 z-10 flex h-(--gantt-header-height) shrink-0 items-end justify-between gap-2 border-b bg-background px-3 pb-2 text-xs font-medium text-muted-foreground"
            >
                <span class="truncate">{heading}</span>
                <span class="shrink-0">{duration_heading}</span>
            </div>
            <div class="flex flex-col gap-4 pb-4">{children()}</div>
        </div>
    }
}

/// A named group of sidebar rows, lined up with a GanttFeatureListGroup.
#[component]
pub fn GanttSidebarGroup(#[prop(into)] name: String, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div data-slot="gantt-sidebar-group" class=merge("flex flex-col", &class)>
            <p class="flex h-(--gantt-row-height) shrink-0 items-center truncate px-3 text-xs font-medium text-muted-foreground">{name}</p>
            <div class="flex flex-col divide-y">{children()}</div>
        </div>
    }
}

/// A sidebar row: a status dot, the name and the duration. Pressing it
/// scrolls the chart to the feature's bar.
#[component]
pub fn GanttSidebarItem(
    #[prop(into)] feature: Signal<GanttFeature>,
    #[prop(optional, into)] on_select: Option<Callback<String>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    view! {
        <button
            type="button"
            data-slot="gantt-sidebar-item"
            class=merge(
                "flex h-(--gantt-row-height) w-full shrink-0 items-center gap-2.5 px-3 text-start text-xs outline-none transition-colors hover:bg-muted/60 focus-visible:bg-muted/60 focus-visible:ring-[3px] focus-visible:ring-inset focus-visible:ring-ring/50 motion-reduce:transition-none",
                &class,
            )
            on:click=move |_| {
                let f = feature.get_untracked();
                ctx.scroll_to(ctx.scale.get_untracked().offset_of(f.start), 0.1, true);
                if let Some(cb) = on_select {
                    cb.run(f.id);
                }
            }
        >
            <span aria-hidden="true" class="size-2 shrink-0 rounded-full" style=move || format!("background-color:{}", feature.get().status.color)></span>
            <span class="min-w-0 flex-1 truncate font-medium">{move || feature.get().name}</span>
            <span class="sr-only">{move || format!(", {}, ", feature.get().status.name)}</span>
            <bdi class="shrink-0 tabular-nums text-muted-foreground">{move || { let f = feature.get(); duration_of(f.start, f.end) }}</bdi>
        </button>
    }
}

/// The timeline: the header, the rows, and any markers.
#[component]
pub fn GanttTimeline(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="gantt-timeline" class=merge("relative flex min-h-full w-max flex-none flex-col", &class)>{children()}</div> }
}

fn x_in(ev: &ev::PointerEvent) -> f64 {
    let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return 0.0 };
    let b = el.get_bounding_client_rect();
    if is_rtl(&el) {
        b.right() - ev.client_x() as f64
    } else {
        ev.client_x() as f64 - b.left()
    }
}

fn y_in(ev: &ev::PointerEvent) -> f64 {
    ev.current_target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .map_or(0.0, |el| ev.client_y() as f64 - el.get_bounding_client_rect().top())
}

/// The header of months (or days), and the column grid behind the rows.
#[component]
pub fn GanttHeader(#[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let hover = RwSignal::new(None::<(f64, f64)>);
    let header = move || {
        let s = ctx.scale.get();
        s.groups()
            .into_iter()
            .map(|(first, units)| {
                view! {
                    <div data-slot="gantt-header-group" class="relative flex flex-col after:absolute after:inset-y-0 after:end-0 after:w-px after:bg-border">
                        <div class="flex h-7 shrink-0 items-end">
                            <span class="sticky start-(--gantt-sidebar) whitespace-nowrap px-3 text-xs font-medium">{s.group_title(first)}</span>
                        </div>
                        <div class="flex flex-1">
                            {units
                                .into_iter()
                                .map(|unit| view! {
                                    <div
                                        data-weekend=s.weekend(unit).then_some("")
                                        class="flex w-(--gantt-column-width) shrink-0 items-center justify-center gap-1 text-xs tabular-nums text-muted-foreground data-weekend:text-muted-foreground/60"
                                    >
                                        <span>{s.unit_label(unit)}</span>
                                        <span class="text-muted-foreground/70 empty:hidden">{s.unit_note(unit)}</span>
                                    </div>
                                })
                                .collect_view()}
                        </div>
                    </div>
                }
            })
            .collect_view()
    };
    let columns = move || {
        let s = ctx.scale.get();
        s.groups()
            .into_iter()
            .map(|(_, units)| {
                view! {
                    <div class="relative flex after:absolute after:inset-y-0 after:end-0 after:w-px after:bg-border">
                        {units
                            .into_iter()
                            .map(|unit| view! { <div data-weekend=s.weekend(unit).then_some("") class="h-full w-(--gantt-column-width) shrink-0 border-e border-border/50 data-weekend:bg-muted/50"></div> })
                            .collect_view()}
                    </div>
                }
            })
            .collect_view()
    };
    // The dashed box that adds a feature, under the pointer. A pointer's
    // shortcut, out of the tab order.
    let helper = move || {
        let add = ctx.add?;
        let (x, y) = hover.get()?;
        let s = ctx.scale.get();
        let day = s.day_at(x);
        Some(view! {
            <button
                type="button"
                tabindex="-1"
                aria-label=format!("Add a feature on {}", format_day(day))
                data-slot="gantt-add-feature-helper"
                class="absolute start-(--gantt-add-x) top-(--gantt-add-y) flex h-(--gantt-row-height) w-(--gantt-column-width) items-center justify-center p-0.5 text-muted-foreground"
                style=format!("--gantt-add-x:{}px;--gantt-add-y:{}px", (x / s.width).floor() * s.width, (y - ROW_HEIGHT / 2.0).max(0.0))
                on:click=move |_| add.run(day)
            >
                <span class="flex size-full items-center justify-center rounded-md border border-dashed border-foreground/25 bg-background/60">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true" class="size-4"><path d="M12 5v14M5 12h14" /></svg>
                </span>
            </button>
        })
    };
    view! {
        <div aria-hidden="true" data-slot="gantt-header" class=merge("sticky top-0 z-20 flex h-(--gantt-header-height) w-max shrink-0 border-b bg-background", &class)>
            {header}
        </div>
        <div
            aria-hidden="true"
            data-slot="gantt-columns"
            class="absolute inset-x-0 bottom-0 top-(--gantt-header-height) flex"
            on:pointermove=move |ev| hover.set(Some((x_in(&ev), y_in(&ev))))
            on:pointerleave=move |_| hover.set(None)
        >
            {columns}
            {helper}
        </div>
    }
}

/// The bars, over the column grid.
#[component]
pub fn GanttFeatureList(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="gantt-feature-list" class=merge("pointer-events-none relative z-10 flex flex-col gap-4 pb-4", &class)>{children()}</div> }
}

/// A group of bars, one row down to line up with its sidebar group's name.
#[component]
pub fn GanttFeatureListGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="gantt-feature-list-group" class=merge("flex flex-col pt-(--gantt-row-height)", &class)>{children()}</div> }
}

#[derive(Clone, Copy, PartialEq)]
enum Edge {
    Move,
    Start,
    End,
}

#[derive(Clone, Copy, PartialEq)]
struct Drag {
    edge: Edge,
    start: i32,
    end: i32,
    rtl: bool,
    x: f64,
}

const CARD: &str = "flex size-full scroll-ms-(--gantt-sidebar) scroll-mt-(--gantt-header-height) items-center gap-2 overflow-clip rounded-md border bg-card px-2 text-start text-xs shadow-xs outline-none transition-shadow focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 data-movable:cursor-grab data-movable:touch-pan-y group-data-[dragging=move]/feature:cursor-grabbing group-data-dragging/feature:shadow-md group-data-dragging/feature:ring-1 group-data-dragging/feature:ring-ring/40 motion-reduce:transition-none";

/// A bar from the feature's first day through its last. With `on_move` it's
/// a button that drags, resizes from its edges and steps with the arrow
/// keys; without, plain text.
#[component]
pub fn GanttFeatureItem(
    #[prop(into)] feature: Signal<GanttFeature>,
    /// Gets the id and the new first and last day after each move.
    #[prop(optional, into)]
    on_move: Option<Callback<(String, Day, Day)>>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let drag = RwSignal::new(None::<Drag>);
    let shown = move || {
        let f = feature.get();
        let d = drag.get();
        (f.start.add(d.map_or(0, |d| d.start)), f.end.add(d.map_or(0, |d| d.end)))
    };
    let land = move |start: Day, end: Day| {
        let f = feature.get_untracked();
        if let Some(cb) = on_move {
            cb.run((f.id.clone(), start, end));
        }
        ctx.say(format!("{}: {}.", f.name, dates_of(start, end)));
    };
    let begin = move |edge: Edge, ev: ev::PointerEvent| {
        if ev.button() != 0 || on_move.is_none() {
            return;
        }
        ev.stop_propagation();
        let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let _ = el.set_pointer_capture(ev.pointer_id());
        drag.set(Some(Drag { edge, start: 0, end: 0, rtl: is_rtl(&el), x: ev.client_x() as f64 }));
    };
    let track = move |ev: ev::PointerEvent| {
        let Some(d) = drag.get_untracked() else { return };
        let moved = (ev.client_x() as f64 - d.x) * if d.rtl { -1.0 } else { 1.0 };
        let delta = if moved.abs() < DEAD_ZONE { 0.0 } else { moved };
        let f = feature.get_untracked();
        let s = ctx.scale.get_untracked();
        let span = f.end.0 - f.start.0;
        let start = s.nearest_day(s.offset_of(f.start) + delta).0 - f.start.0;
        let end = s.nearest_day(s.offset_of(f.end.add(1)) + delta).add(-1).0 - f.end.0;
        drag.set(Some(match d.edge {
            Edge::Move => Drag { start, end: start, ..d },
            Edge::Start => Drag { start: start.min(span), end: 0, ..d },
            Edge::End => Drag { start: 0, end: end.max(-span), ..d },
        }));
    };
    let release = move |_| {
        let Some(d) = drag.get_untracked() else { return };
        let (start, end) = shown();
        drag.set(None);
        if d.start != 0 || d.end != 0 {
            land(start, end);
        }
    };
    // Escape drops a drag wherever focus is.
    let escape = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" && drag.get_untracked().is_some() {
            drag.set(None);
        }
    });
    on_cleanup(move || escape.remove());
    let press = move |ev: ev::KeyboardEvent| {
        let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let rtl = is_rtl(&el);
        let step = ctx.scale.get_untracked().step();
        let (later, earlier) = if rtl { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
        let days = if ev.key() == later { step } else if ev.key() == earlier { -step } else { 0 };
        if on_move.is_none() || days == 0 {
            return;
        }
        ev.prevent_default();
        let f = feature.get_untracked();
        let span = f.end.0 - f.start.0;
        let (start, end) = if ev.shift_key() && ev.alt_key() {
            (f.start.add(days.min(span)), f.end)
        } else if ev.shift_key() {
            (f.start, f.end.add(days.max(-span)))
        } else {
            (f.start.add(days), f.end.add(days))
        };
        land(start, end);
    };
    let label = move || {
        let (start, end) = shown();
        view! {
            {match &children {
                Some(children) => children().into_any(),
                None => view! { <span class="sticky start-[calc(var(--gantt-sidebar)+0.5rem)] min-w-0 max-w-full truncate">{move || feature.get().name}</span> }.into_any(),
            }}
            <span class="sr-only">{format!(", {}", dates_of(start, end))}</span>
        }
    };
    let handle = move |edge: Edge, side: &'static str, which: &'static str| {
        view! {
            <span
                aria-hidden="true"
                data-slot="gantt-feature-handle"
                class=format!("absolute inset-y-0 {side} z-10 flex w-3 cursor-col-resize touch-none justify-center")
                on:pointerdown=move |ev| begin(edge, ev)
                on:pointermove=track
                on:lostpointercapture=release
            >
                <span class=format!("my-1.5 w-1 rounded-full bg-muted-foreground opacity-0 transition-opacity group-hover/feature:opacity-100 group-data-[dragging={which}]/feature:opacity-100 motion-reduce:transition-none")></span>
            </span>
        }
    };
    let movable = on_move.is_some();
    view! {
        <div data-slot="gantt-feature-item" class=merge("relative h-(--gantt-row-height) shrink-0", &class)>
            <div
                class="group/feature pointer-events-auto absolute inset-y-0.5 start-(--gantt-feature-start) w-(--gantt-feature-width)"
                data-dragging=move || drag.get().map(|d| match d.edge {
                    Edge::Move => "move",
                    Edge::Start => "start",
                    Edge::End => "end",
                })
                style=move || {
                    let s = ctx.scale.get();
                    let (start, end) = shown();
                    format!("--gantt-feature-start:{}px;--gantt-feature-width:{}px", s.offset_of(start), s.bar_width(start, end))
                }
            >
                {if movable {
                    view! {
                        <button
                            type="button"
                            aria-describedby=ctx.help.get_value()
                            data-movable=""
                            data-slot="gantt-feature-item-card"
                            class=CARD
                            on:keydown=press
                            on:pointerdown=move |ev| begin(Edge::Move, ev)
                            on:pointermove=track
                            on:lostpointercapture=release
                        >
                            {label}
                        </button>
                        {handle(Edge::Start, "-start-1.5", "start")}
                        {handle(Edge::End, "-end-1.5", "end")}
                    }
                    .into_any()
                } else {
                    view! { <div data-slot="gantt-feature-item-card" class=CARD>{label}</div> }.into_any()
                }}
                {move || drag.get().map(|_| {
                    let (start, end) = shown();
                    view! {
                        <span
                            aria-hidden="true"
                            data-slot="gantt-feature-dates"
                            class="pointer-events-none absolute start-0 top-full z-30 mt-1 whitespace-nowrap rounded-md border bg-card px-2 py-1 text-xs shadow-md"
                        >
                            <bdi>{dates_of(start, end)}</bdi>
                        </span>
                    }
                })}
            </div>
        </div>
    }
}

/// A labeled line on one day. Its label shows the date on hover, and a
/// remove button when there's `on_remove`.
#[component]
pub fn GanttMarker(
    date: Day,
    #[prop(into)] id: String,
    #[prop(into)] label: String,
    #[prop(optional, into)] on_remove: Option<Callback<String>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    view! {
        <div
            data-slot="gantt-marker"
            class="pointer-events-none absolute inset-y-0 start-(--gantt-marker-x) flex w-0 flex-col items-center"
            style=move || format!("--gantt-marker-x:{}px", ctx.scale.get().marker_x(date))
        >
            <span aria-hidden="true" class="absolute bottom-0 top-(--gantt-header-height) w-px bg-foreground/25"></span>
            <div
                data-slot="gantt-marker-label"
                class=merge(
                    "group/marker pointer-events-auto sticky top-(--gantt-header-height) z-10 mt-(--gantt-header-height) flex items-center gap-1 whitespace-nowrap rounded-b-md border border-t-0 bg-card px-2 py-0.5 text-xs font-medium shadow-xs",
                    &class,
                )
            >
                <span>{label.clone()}</span>
                <span class="sr-only font-normal opacity-70 group-focus-within/marker:not-sr-only group-hover/marker:not-sr-only">{format_day(date)}</span>
                {on_remove.map(|cb| view! {
                    <button
                        type="button"
                        aria-label=format!("Remove {label}")
                        class="-me-1 flex size-4 items-center justify-center rounded-sm opacity-60 outline-none hover:opacity-100 focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-ring/50"
                        on:click={
                            let id = id.clone();
                            move |_| cb.run(id.clone())
                        }
                    >
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true" class="size-3"><path d="M18 6 6 18M6 6l12 12" /></svg>
                    </button>
                })}
            </div>
        </div>
    }
}

/// The line on today, in the primary color.
#[component]
pub fn GanttToday(#[prop(into, default = "Today".to_string())] label: String, #[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    view! {
        <div
            data-slot="gantt-today"
            class="pointer-events-none absolute inset-y-0 start-(--gantt-marker-x) flex w-0 flex-col items-center"
            style=move || format!("--gantt-marker-x:{}px", ctx.scale.get().marker_x(ctx.today))
        >
            <span aria-hidden="true" class="absolute bottom-0 top-(--gantt-header-height) w-px bg-primary"></span>
            <div
                data-slot="gantt-today-label"
                class=merge(
                    "group/today pointer-events-auto sticky top-(--gantt-header-height) z-10 mt-(--gantt-header-height) flex items-center gap-1 whitespace-nowrap rounded-b-md bg-primary px-2 py-0.5 text-xs font-medium text-primary-foreground",
                    &class,
                )
            >
                <span>{label}</span>
                <span class="sr-only font-normal opacity-80 group-hover/today:not-sr-only">{format_day(ctx.today)}</span>
            </div>
        </div>
    }
}

/// A button in the header that follows the pointer, or starts on today from
/// the keyboard, and hands its day to `on_create_marker`.
#[component]
pub fn GanttCreateMarkerTrigger(#[prop(into)] on_create_marker: Callback<Day>, #[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let pick = RwSignal::new(None::<Day>);
    let day = move || pick.get().unwrap_or(ctx.today);
    view! {
        <div data-slot="gantt-create-marker-trigger" class="pointer-events-none absolute inset-0">
            <div
                class=merge("group/create pointer-events-auto sticky top-0 z-20 h-(--gantt-header-height)", &class)
                on:pointermove=move |ev| pick.set(Some(ctx.scale.get_untracked().day_at(x_in(&ev))))
                on:pointerleave=move |_| pick.set(None)
            >
                <div
                    class="absolute inset-y-0 start-(--gantt-pick-x) flex w-0 flex-col items-center opacity-0 group-hover/create:opacity-100 has-focus-visible:opacity-100"
                    style=move || format!("--gantt-pick-x:{}px", ctx.scale.get().marker_x(day()))
                >
                    <button
                        type="button"
                        aria-label=move || format!("Add a marker on {}", format_day(day()))
                        data-slot="gantt-create-marker-button"
                        class="mt-1 flex items-center gap-1 whitespace-nowrap rounded-full border bg-background px-2 py-0.5 text-xs font-medium shadow-xs outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
                        on:click=move |_| on_create_marker.run(day())
                        on:keydown=move |ev| {
                            let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
                            let step = ctx.scale.get_untracked().step();
                            let (later, earlier) = if is_rtl(&el) { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
                            let days = if ev.key() == later { step } else if ev.key() == earlier { -step } else { 0 };
                            if days != 0 {
                                ev.prevent_default();
                                pick.set(Some(day().add(days)));
                            }
                        }
                    >
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true" class="size-3"><path d="M12 5v14M5 12h14" /></svg>
                        {move || format_day(day())}
                    </button>
                    <span aria-hidden="true" class="w-px flex-1 border-s border-dashed border-foreground/40"></span>
                </div>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_round_trip() {
        assert_eq!(Day::from_ymd(1970, 1, 1), Day(0));
        assert_eq!(Day::from_ymd(2026, 3, 3).ymd(), (2026, 3, 3));
        assert_eq!(Day::from_ymd(2026, 13, 1).ymd(), (2027, 1, 1));
        assert_eq!(Day::from_ymd(2026, 1, 32).ymd(), (2026, 2, 1));
        assert_eq!(Day::from_ymd(2024, 2, 1).days_in_month(), 29);
        assert_eq!(Day::from_ymd(2026, 11, 28).weekday(), 6);
        assert_eq!(duration_of(Day(0), Day(29)), "30 days");
        assert_eq!(duration_of(Day(0), Day(90)), "3 months");
        assert_eq!(format_day(Day::from_ymd(2026, 3, 3)), "Mar 3, 2026");
    }
}
