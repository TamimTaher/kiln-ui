//! A Gantt chart: a project's tasks as bars on a date axis, with phases,
//! progress, milestones and dependency arrows. `GanttChart` gives each task
//! a row and each part draws one layer, so a part you leave out isn't drawn.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::charts::{civil, date, format_date, next_id, use_chart, CartesianChart, ChartTooltip, Margin, Mark, Orientation, Row, Series, Status, TooltipRow, DAY};
use leptos::prelude::*;

/// One task. Dates are milliseconds since 1970: `date(2026, 4, 14)`.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct GanttTask {
    pub id: &'static str,
    pub name: &'static str,
    pub start: f64,
    /// Left out, or with `milestone`, the task is a diamond on its start.
    pub end: Option<f64>,
    /// From 0 to 1.
    pub progress: f64,
    /// The ids of the tasks this one waits for.
    pub depends_on: Vec<&'static str>,
    /// Tasks that share a group are gathered under a phase row.
    pub group: &'static str,
    pub milestone: bool,
    /// A color of its own, in place of the chart's.
    pub color: &'static str,
}

impl GanttTask {
    pub fn new(id: &'static str, name: &'static str, start: f64, end: f64) -> Self {
        Self { id, name, start, end: Some(end), ..Self::default() }
    }
    /// A diamond on one date.
    pub fn milestone(id: &'static str, name: &'static str, on: f64) -> Self {
        Self { id, name, start: on, milestone: true, progress: 1.0, ..Self::default() }
    }
    pub fn progress(mut self, progress: f64) -> Self {
        self.progress = progress;
        self
    }
    pub fn after(mut self, ids: &[&'static str]) -> Self {
        self.depends_on = ids.to_vec();
        self
    }
    pub fn group(mut self, group: &'static str) -> Self {
        self.group = group;
        self
    }
    pub fn color(mut self, color: &'static str) -> Self {
        self.color = color;
        self
    }
}

const TASK: f64 = 0.0;
const PHASE: f64 = 1.0;
const MILESTONE: f64 = 2.0;

/// The chart's rows: a phase row before the first task of each group, then
/// the tasks in the order given. Each row carries its dates, its progress,
/// its kind and, for a task, its index in the list.
fn layout(tasks: &[GanttTask]) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for (i, task) in tasks.iter().enumerate() {
        if !task.group.is_empty() && !seen.contains(&task.group) {
            seen.push(task.group);
            let members: Vec<&GanttTask> = tasks.iter().filter(|other| other.group == task.group).collect();
            let start = members.iter().map(|m| m.start).fold(f64::INFINITY, f64::min);
            let end = members.iter().map(|m| m.end.unwrap_or(m.start)).fold(f64::NEG_INFINITY, f64::max);
            // A phase's progress is its tasks', weighted by how long each runs.
            let weight: f64 = members.iter().map(|m| (m.end.unwrap_or(m.start) - m.start).max(DAY)).sum();
            let done: f64 = members.iter().map(|m| m.progress * (m.end.unwrap_or(m.start) - m.start).max(DAY)).sum();
            rows.push(Row::named(task.group, &[("start", start), ("end", end), ("progress", done / weight.max(1.0)), ("kind", PHASE)]));
        }
        let diamond = task.milestone || task.end.is_none();
        rows.push(Row::named(task.name, &[("start", task.start), ("end", if diamond { task.start } else { task.end.unwrap_or(task.start) }), ("progress", task.progress), ("kind", if diamond { MILESTONE } else { TASK }), ("task", i as f64)]));
    }
    rows
}

#[derive(Clone, Copy)]
struct Gantt {
    tasks: Signal<Vec<GanttTask>>,
    row_height: f64,
}

/// The root of a Gantt chart. Its height follows the number of rows, and
/// with `min_width` a long plan scrolls sideways instead of shrinking.
#[component]
pub fn GanttChart(
    #[prop(into)] data: Signal<Vec<GanttTask>>,
    /// The height of one row, in pixels.
    #[prop(default = 36.0)]
    row_height: f64,
    /// The width below which the chart scrolls sideways instead of shrinking.
    #[prop(optional)]
    min_width: Option<f64>,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    #[prop(optional)] margin: Option<Margin>,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    provide_context(Gantt { tasks: data, row_height });
    let rows = Memo::new(move |_| data.with(|tasks| layout(tasks)));
    view! {
        <div data-slot="gantt-chart" class=format!("w-full overflow-x-auto {class}")>
            <div style=move || format!("height:{}px;{}", rows.with(Vec::len).max(1) as f64 * row_height + 46.0, min_width.map_or(String::new(), |width| format!("min-width:{width}px")))>
                <CartesianChart
                    data=rows
                    orientation=Orientation::Horizontal
                    stacked=true
                    status=status
                    loading_label=loading_label
                    animation_duration=animation_duration
                    margin=margin
                    style="height:100%"
                    aria_label=if aria_label.is_empty() { "Gantt chart".to_string() } else { aria_label }
                    aria_description=aria_description
                >
                    {children()}
                </CartesianChart>
            </div>
        </div>
    }
    })
}

/// The task bars with their progress, the phase bars and the milestone
/// diamonds.
#[component]
pub fn GanttTasks(
    #[prop(default = "var(--chart-1)")] fill: &'static str,
    /// The bars' thickness. Left out, it is half the row.
    #[prop(optional)]
    bar_size: Option<f64>,
    #[prop(default = 4.0)] radius: f64,
    /// Fills each bar to its progress over a lighter track.
    #[prop(default = true)]
    show_progress: bool,
    #[prop(default = "var(--muted-foreground)")] phase_fill: &'static str,
    /// The other rows' opacity while one is hovered.
    #[prop(default = 0.35)]
    faded_opacity: f64,
) -> impl IntoView {
    let chart = use_chart();
    let gantt = expect_context::<Gantt>();
    let id = next_id();
    chart.register(Series { id, key: "start", keys: Vec::new(), label: String::new(), color: fill.to_string(), axis: "left", kind: Mark::Bar, stack: false, zero: false, tooltip: false, dot: false });
    // The date axis runs from the first start to the last end, with a little room.
    Effect::new(move |_| {
        let (from, to) = chart.rows().iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(from, to), row| (from.min(row.get("start").unwrap_or(from)), to.max(row.get("end").unwrap_or(to))));
        let room = (to - from).max(DAY) * 0.04;
        chart.fit(id, "left", from - room, to + room, true);
    });
    view! {
        <g data-slot="gantt-tasks" class="chart-grow-x">
            {move || {
                if chart.loading() {
                    let (width, height) = chart.plot();
                    return view! {
                        <g class="chart-pulse">
                            {(0..5).map(|i| view! { <rect x=width * (0.05 + 0.16 * i as f64) y=height / 5.0 * i as f64 + height / 14.0 width=width * (0.22 + 0.05 * (i % 3) as f64) height=height / 10.0 rx="4" fill="var(--muted-foreground)" fill-opacity="0.35" /> }).collect_view()}
                        </g>
                    }
                        .into_any();
                }
                let (rows, tasks) = (chart.rows(), gantt.tasks.get());
                let thick = bar_size.unwrap_or(gantt.row_height * 0.5);
                rows.iter()
                    .enumerate()
                    .filter_map(|(i, row)| {
                        let (start, end, kind) = (row.get("start")?, row.get("end")?, row.get("kind")?);
                        let (x1, x2, y) = (chart.y("left", start), chart.y("left", end), chart.x(row.x));
                        let progress = row.get("progress").unwrap_or(0.0).clamp(0.0, 1.0);
                        let color = row.get("task").and_then(|index| tasks.get(index as usize)).map(|task| task.color).filter(|color| !color.is_empty()).unwrap_or(fill);
                        let shape = if kind == PHASE {
                            view! {
                                <rect x=x1 y=y - 3.0 width=(x2 - x1).max(2.0) height="6" rx="3" fill=phase_fill fill-opacity="0.35" />
                                <rect x=x1 y=y - 3.0 width=((x2 - x1) * progress).max(0.0) height="6" rx="3" fill=phase_fill />
                                <path d=format!("M{x1},{}v8l5,-5z M{x2},{}v8l-5,-5z", y - 3.0, y - 3.0) fill=phase_fill />
                            }
                                .into_any()
                        } else if kind == MILESTONE {
                            let half = thick * 0.45;
                            view! { <path d=format!("M{x1},{}l{half},{half}l{},{half}l{},{}z", y - half, -half, -half, -half) fill=color stroke="var(--background)" stroke-width="1.5" /> }.into_any()
                        } else {
                            let width = (x2 - x1).max(2.0);
                            view! {
                                <rect x=x1 y=y - thick / 2.0 width=width height=thick rx=radius fill=color fill-opacity=if show_progress { 0.3 } else { 1.0 } />
                                {show_progress.then(|| view! { <rect x=x1 y=y - thick / 2.0 width=width * progress height=thick rx=radius fill=color /> })}
                            }
                                .into_any()
                        };
                        Some(view! { <g opacity=move || if chart.active.get().is_some_and(|active| active != i) { faded_opacity } else { 1.0 }>{shape}</g> })
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// An arrow from the end of each task a task waits for to its own start.
/// When a task starts before the one it waits on has ended, the arrow goes
/// around the rows instead of back through them.
#[component]
pub fn GanttDependencies(#[prop(default = "var(--muted-foreground)")] stroke: &'static str, #[prop(default = 1.5)] stroke_width: f64) -> impl IntoView {
    let chart = use_chart();
    let gantt = expect_context::<Gantt>();
    view! {
        <g data-slot="gantt-dependencies" class="pointer-events-none chart-fade" fill="none">
            {move || {
                if chart.loading() {
                    return ().into_any();
                }
                let (rows, tasks) = (chart.rows(), gantt.tasks.get());
                // Where each task's row sits, by its index in the list.
                let place = |index: usize| rows.iter().enumerate().find(|(_, row)| row.get("task") == Some(index as f64)).map(|(i, row)| (i, chart.y("left", row.get("start").unwrap_or(0.0)), chart.y("left", row.get("end").unwrap_or(0.0)), chart.x(row.x)));
                let half = gantt.row_height / 2.0;
                tasks
                    .iter()
                    .enumerate()
                    .flat_map(|(to, task)| task.depends_on.iter().filter_map(|id| tasks.iter().position(|other| other.id == *id)).map(move |from| (from, to)).collect::<Vec<_>>())
                    .filter_map(|(from, to)| {
                        let ((a, _, x1, y1), (b, x2, _, y2)) = (place(from)?, place(to)?);
                        let path = if x2 >= x1 + 16.0 {
                            format!("M{x1},{y1}H{}V{y2}H{}", x1 + 8.0, x2 - 5.0)
                        } else {
                            // Out, down between the rows, back, and in from the left.
                            let lane = y1 + if y2 > y1 { half } else { -half };
                            format!("M{x1},{y1}h8V{lane}H{}V{y2}H{}", x2 - 12.0, x2 - 5.0)
                        };
                        Some(view! {
                            <g opacity=move || match chart.active.get() { Some(active) if active != a && active != b => 0.2, _ => 1.0 }>
                                <path d=path stroke=stroke stroke-width=stroke_width stroke-linejoin="round" />
                                <path d=format!("M{},{}l5,3.5l-5,3.5z", x2 - 6.0, y2 - 3.5) fill=stroke />
                            </g>
                        })
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// A line at one date, with a label at its head.
#[component]
pub fn GanttToday(
    /// The date, in milliseconds since 1970.
    date: f64,
    #[prop(default = "Today")] label: &'static str,
    #[prop(default = "var(--chart-negative, var(--destructive))")] stroke: &'static str,
) -> impl IntoView {
    let chart = use_chart();
    view! {
        <g data-slot="gantt-today" class="pointer-events-none">
            {move || {
                let x = chart.y("left", date);
                view! {
                    <line x1=x x2=x y1="-4" y2=chart.plot().1 stroke=stroke stroke-width="1.5" stroke-dasharray="4 3" />
                    <text x=x + 5.0 y="6" fill=stroke class="text-[10px] font-medium">{label}</text>
                }
            }}
        </g>
    }
}

/// Where a `GanttXAxis` prints its dates.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum AxisPosition {
    #[default]
    Bottom,
    Top,
}

/// Dates that fall on round days between `from` and `to`, about `count`
/// of them: every day, every week or every month.
pub fn date_ticks(from: f64, to: f64, count: usize) -> Vec<f64> {
    let days = (to - from) / DAY;
    let want = count.max(1) as f64;
    if days / 28.0 >= want * 0.75 {
        // Firsts of months, every one, two, three or six of them.
        let months = days / 30.4;
        let every = [1, 2, 3, 6, 12].into_iter().find(|step| months / f64::from(*step) <= want).unwrap_or(12);
        let (mut year, mut month, _) = civil(from);
        let mut out = Vec::new();
        loop {
            let at = date(year, month, 1);
            if at > to {
                return out;
            }
            if at >= from && (month - 1) % every as u32 == 0 {
                out.push(at);
            }
            month += 1;
            if month > 12 {
                (year, month) = (year + 1, 1);
            }
        }
    }
    let every = [1.0, 2.0, 7.0, 14.0].into_iter().find(|step| days / step <= want).unwrap_or(14.0);
    let first = (from / DAY).ceil();
    (0..).map(|i| (first + i as f64 * every) * DAY).take_while(|at| *at <= to).collect()
}

/// The dates along the plot. It also sets where the `Grid`'s lines fall.
#[component]
pub fn GanttXAxis(
    /// About how many dates to print.
    #[prop(default = 6)]
    num_ticks: usize,
    /// Prints a date, given in milliseconds.
    #[prop(optional)]
    format_value: Option<fn(f64) -> String>,
    #[prop(optional)] position: AxisPosition,
) -> impl IntoView {
    let chart = use_chart();
    let top = position == AxisPosition::Top;
    chart.reserve(if top { Margin::new(20.0, 0.0, 0.0, 0.0) } else { Margin::new(0.0, 0.0, 22.0, 0.0) });
    let marks = Memo::new(move |_| {
        let (from, to) = chart.y_domain("left");
        date_ticks(from, to, num_ticks)
    });
    Effect::new(move |_| chart.tick_values.set(marks.get()));
    view! {
        <g data-slot="gantt-x-axis">
            {move || {
                let height = chart.plot().1;
                marks
                    .get()
                    .into_iter()
                    .map(|at| view! { <text x=chart.y("left", at) y=if top { -8.0 } else { height + 16.0 } text-anchor="middle" class="fill-(--chart-label,var(--muted-foreground)) text-[11px] tabular-nums">{format_value.map_or_else(|| format_date(at), |f| f(at))}</text> })
                    .collect_view()
            }}
        </g>
    }
}

/// The task names down the left side, with the phases in a heavier weight.
#[component]
pub fn GanttYAxis(
    /// Room for the names, in pixels.
    #[prop(default = 150.0)]
    width: f64,
) -> impl IntoView {
    let chart = use_chart();
    chart.reserve(Margin::new(0.0, 0.0, 0.0, width));
    view! {
        <g data-slot="gantt-y-axis">
            {move || {
                chart
                    .rows()
                    .iter()
                    .map(|row| {
                        let phase = row.get("kind") == Some(PHASE);
                        view! {
                            <text x=if phase { -width } else { -width + 12.0 } y=chart.x(row.x) + 4.0 class=if phase { "fill-foreground text-xs font-semibold" } else { "fill-muted-foreground text-xs" }>
                                {row.label.clone()}
                            </text>
                        }
                    })
                    .collect_view()
            }}
        </g>
    }
}

/// What the tooltip says about a row: its dates and its progress.
pub fn gantt_tooltip_rows(row: Row) -> Vec<TooltipRow> {
    let line = |label: &str, value: String| TooltipRow { color: "transparent".to_string(), label: label.to_string(), value };
    let (start, end) = (row.get("start").unwrap_or(0.0), row.get("end").unwrap_or(0.0));
    if row.get("kind") == Some(MILESTONE) {
        return vec![line("Due", format_date(start))];
    }
    vec![line("Start", format_date(start)), line("End", format_date(end)), line("Progress", format!("{:.0}%", row.get("progress").unwrap_or(0.0) * 100.0))]
}

/// The kit's tooltip, set up for a Gantt chart's rows.
#[component]
pub fn GanttTooltip() -> impl IntoView {
    view! { <ChartTooltip rows=Callback::new(gantt_tooltip_rows) /> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_group_gets_a_phase_row_spanning_its_tasks() {
        let tasks = vec![
            GanttTask::new("a", "Research", date(2026, 4, 1), date(2026, 4, 11)).group("Discovery").progress(1.0),
            GanttTask::new("b", "Interviews", date(2026, 4, 6), date(2026, 4, 21)).group("Discovery").progress(0.0),
            GanttTask::milestone("c", "Kickoff", date(2026, 4, 22)),
        ];
        let rows = layout(&tasks);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].label, "Discovery");
        assert_eq!((rows[0].get("start"), rows[0].get("end")), (Some(date(2026, 4, 1)), Some(date(2026, 4, 21))));
        // Ten done days out of twenty-five.
        assert!((rows[0].get("progress").unwrap() - 0.4).abs() < 1e-9);
        assert_eq!(rows[3].get("kind"), Some(MILESTONE));
    }

    #[test]
    fn date_ticks_fall_on_weeks_or_months() {
        let weeks = date_ticks(date(2026, 4, 1), date(2026, 5, 10), 6);
        assert!(weeks.windows(2).all(|pair| pair[1] - pair[0] == 7.0 * DAY), "{weeks:?}");
        let months = date_ticks(date(2026, 1, 10), date(2026, 12, 20), 6);
        assert!(months.iter().all(|at| civil(*at).2 == 1));
        assert!(months.len() <= 7);
    }
}
