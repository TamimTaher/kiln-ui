//! A heatmap: daily activity on a calendar grid, a column per week. Each
//! level of activity takes a shade or a pattern, and a legend linked to the
//! chart picks out a level's days on hover.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{use_frame, ChartFrame};
use super::chart_layers::{ChartPattern, PatternPreset};
use super::charts::{civil, format_date_long, weekday, Status, TooltipRow, DAY};
use super::class::merge;
use leptos::prelude::*;

/// How one level of activity is painted.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LevelStyle {
    pub color: &'static str,
    /// A pattern in that color, in place of a flat fill.
    pub pattern: Option<PatternPreset>,
}

/// The five levels' default shades: an empty day, then four steps of the
/// first chart color.
pub const LEVELS: [&str; 5] = [
    "color-mix(in oklab, var(--muted-foreground) 16%, transparent)",
    "color-mix(in oklab, var(--chart-1) 30%, transparent)",
    "color-mix(in oklab, var(--chart-1) 55%, transparent)",
    "color-mix(in oklab, var(--chart-1) 80%, transparent)",
    "var(--chart-1)",
];

/// A count's level: 0, 1, 2, 3, and 4 or more.
pub fn level_of(count: f64) -> usize {
    (count.max(0.0).floor() as usize).min(4)
}

/// The level hovered in a chart or its legend, shared by the two.
#[derive(Clone, Copy)]
struct Link(RwSignal<Option<usize>>);

/// Links the charts and legends inside it: hovering a day lights its
/// level's swatch, and hovering a swatch dims every day outside that level.
#[component]
pub fn HeatmapInteractionProvider(children: Children) -> impl IntoView {
    super::charts::isolated(move || {
    provide_context(Link(RwSignal::new(None)));
    children()
    })
}

/// How columns are grouped by a `HeatmapSeparator`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GroupBy {
    /// A new group at each calendar quarter.
    Quarter,
    /// A new group every so many columns.
    Every(usize),
}

#[derive(Clone, Copy, PartialEq)]
struct Separator {
    group_by: GroupBy,
    spacing: f64,
    show_labels: bool,
    dashed: bool,
}

#[derive(Clone, Copy)]
struct Heat {
    data: Signal<Vec<(f64, f64)>>,
    domain: Option<(f64, f64)>,
    bin_size: Option<f64>,
    gap: f64,
    styles: StoredValue<Vec<LevelStyle>>,
    color_scale: Option<fn(f64) -> String>,
    week_start: u32,
    left: RwSignal<f64>,
    top: RwSignal<f64>,
    separator: RwSignal<Option<Separator>>,
    /// The height the grid needs, for the box around the chart.
    height: RwSignal<f64>,
    width: RwSignal<f64>,
    link: Option<Link>,
}

/// The grid as laid out: each day's column and row, and each column's x.
struct Grid {
    size: f64,
    columns: Vec<f64>,
    /// The first day of each column.
    starts: Vec<f64>,
    days: Vec<(usize, usize, f64, f64)>,
    /// Where a group starts: the column, and its label.
    groups: Vec<(usize, String)>,
}

impl Heat {
    fn grid(&self, width: f64) -> Grid {
        let mut days = self.data.get();
        if let Some((from, to)) = self.domain {
            days.retain(|(date, _)| *date >= from && *date <= to);
        }
        days.sort_by(|a, b| a.0.total_cmp(&b.0));
        let Some(first) = days.first().map(|day| day.0) else { return Grid { size: 0.0, columns: Vec::new(), starts: Vec::new(), days: Vec::new(), groups: Vec::new() } };
        // The first column starts on the week's first day, on or before the first date.
        let row = |date: f64| (weekday(date) + 7 - self.week_start) % 7;
        let origin = (first / DAY).floor() * DAY - f64::from(row(first)) * DAY;
        let column = |date: f64| ((date - origin) / (7.0 * DAY)).floor() as usize;
        let count = days.last().map_or(1, |day| column(day.0) + 1);
        let starts: Vec<f64> = (0..count).map(|c| origin + c as f64 * 7.0 * DAY).collect();
        let separator = self.separator.get();
        let quarter = |date: f64| (civil(date).1 - 1) / 3;
        let groups: Vec<(usize, String)> = match separator.map(|separator| separator.group_by) {
            Some(GroupBy::Quarter) => (0..count).filter(|c| *c == 0 || quarter(starts[*c] + 6.0 * DAY) != quarter(starts[*c - 1] + 6.0 * DAY)).map(|c| (c, format!("Q{}", quarter(starts[c] + 6.0 * DAY) + 1))).collect(),
            Some(GroupBy::Every(every)) => (0..count).step_by(every.max(1)).enumerate().map(|(n, c)| (c, format!("{}", n + 1))).collect(),
            None => Vec::new(),
        };
        let spacing = separator.map_or(0.0, |separator| separator.spacing);
        let breaks = groups.iter().filter(|(c, _)| *c > 0).count() as f64;
        let left = self.left.get();
        let size = self.bin_size.unwrap_or_else(|| ((width - left - breaks * spacing - self.gap * (count as f64 - 1.0)) / count as f64).clamp(3.0, 28.0));
        let mut x = left;
        let columns = (0..count)
            .map(|c| {
                if c > 0 && groups.iter().any(|(start, _)| *start == c) {
                    x += spacing;
                }
                let at = x;
                x += size + self.gap;
                at
            })
            .collect();
        Grid { size, columns, starts, days: days.into_iter().map(|(date, count)| (column(date), row(date) as usize, date, count)).collect(), groups }
    }
    fn paint(&self, count: f64, id: usize) -> String {
        if let Some(scale) = self.color_scale {
            return scale(count);
        }
        let level = level_of(count);
        self.styles.with_value(|styles| match styles.get(level) {
            Some(style) if style.pattern.is_some() => format!("url(#heatmap-{id}-{level})"),
            Some(style) => style.color.to_string(),
            None => LEVELS[level].to_string(),
        })
    }
}

/// The root of a heatmap. It sizes the cells to its width and maps each
/// count to a level.
#[component]
pub fn HeatmapChart(
    /// One entry per day: its date, in milliseconds since 1970, and its count.
    #[prop(into)]
    data: Signal<Vec<(f64, f64)>>,
    /// The dates to show, in place of all of them.
    #[prop(optional)]
    x_domain: Option<(f64, f64)>,
    /// A fixed cell size in pixels. Left out, the cells shrink to fit the width.
    #[prop(optional)]
    bin_size: Option<f64>,
    /// Pixels between cells.
    #[prop(default = 3.0)]
    gap: f64,
    /// A color, and optionally a pattern, per level: five of them.
    #[prop(optional)]
    level_styles: Vec<LevelStyle>,
    /// The five levels' colors, when no level needs a pattern.
    #[prop(optional)]
    level_colors: Option<[&'static str; 5]>,
    /// A scale of your own, from a count to a color, in place of the levels.
    #[prop(optional)]
    color_scale: Option<fn(f64) -> String>,
    /// The day a week starts on, with Sunday as 0.
    #[prop(optional)]
    week_start_day: u32,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    let styles = match level_colors {
        Some(colors) => colors.into_iter().map(|color| LevelStyle { color, pattern: None }).collect(),
        None => level_styles,
    };
    let heat = Heat {
        data,
        domain: x_domain,
        bin_size,
        gap,
        styles: StoredValue::new(styles),
        color_scale,
        week_start: week_start_day % 7,
        left: RwSignal::new(0.0),
        top: RwSignal::new(0.0),
        separator: RwSignal::new(None),
        height: RwSignal::new(120.0),
        width: RwSignal::new(0.0),
        link: use_context::<Link>(),
    };
    provide_context(heat);
    view! {
        <div data-slot="heatmap-chart" class=merge("w-full", &class) style=move || format!("height:{:.1}px;{}", heat.height.get(), if bin_size.is_some() { format!("width:{:.1}px", heat.width.get()) } else { String::new() })>
            <ChartFrame
                status=status
                loading_label=loading_label
                animation_duration=animation_duration
                style="height:100%"
                aria_label=if aria_label.is_empty() { "Heatmap".to_string() } else { aria_label }
                aria_description=aria_description
            >
                {children()}
            </ChartFrame>
        </div>
    }
    })
}

/// The day cells, their hover dimming and their place in the grid. A chart
/// without it is empty.
#[component]
pub fn HeatmapCells(
    #[prop(default = 2.5)] corner_radius: f64,
    /// The opacity of the days outside the hovered level.
    #[prop(default = 0.25)]
    inactive_opacity: f64,
    /// An opacity per displayed row, to fade the weekend for instance.
    #[prop(optional)]
    row_opacity: Vec<f64>,
) -> impl IntoView {
    let frame = use_frame();
    let heat = expect_context::<Heat>();
    let id = frame.id;
    view! {
        <g data-slot="heatmap-cells" class="chart-fade">
            {move || heat.styles.with_value(|styles| styles.iter().enumerate().filter_map(|(level, style)| style.pattern.map(|preset| view! { <ChartPattern id=format!("heatmap-{id}-{level}") preset=preset color=style.color size=4.0 stroke_width=1.2 /> })).collect_view())}
            {move || {
                let grid = heat.grid(frame.size().0);
                let top = heat.top.get();
                let step = grid.size + heat.gap;
                // The box around the chart follows the grid.
                let (tall, wide) = (top + step * 7.0, grid.columns.last().map_or(0.0, |x| x + grid.size));
                if (heat.height.get_untracked() - tall).abs() > 0.5 {
                    heat.height.set(tall);
                }
                if (heat.width.get_untracked() - wide).abs() > 0.5 {
                    heat.width.set(wide);
                }
                if frame.loading() {
                    return (0..grid.columns.len().max(20) * 7)
                        .map(|n| view! { <rect class="chart-pulse" x=grid.columns.get(n / 7).copied().unwrap_or((n / 7) as f64 * 14.0) y=top + (n % 7) as f64 * step.max(11.0) width=grid.size.max(8.0) height=grid.size.max(8.0) rx=corner_radius fill="var(--muted-foreground)" fill-opacity=0.12 + 0.2 * ((n * 7919 % 13) as f64 / 13.0) /> })
                        .collect_view()
                        .into_any();
                }
                grid.days
                    .iter()
                    .enumerate()
                    .map(|(i, (column, row, date, count))| {
                        let level = level_of(*count);
                        let (date, count) = (*date, *count);
                        let fade = row_opacity.get(*row).copied().unwrap_or(1.0);
                        let fill = heat.paint(count, id);
                        let rows = vec![TooltipRow { color: fill.clone(), label: if count == 1.0 { "contribution".to_string() } else { "contributions".to_string() }, value: format!("{count:.0}") }];
                        view! {
                            <rect
                                x=grid.columns[*column]
                                y=top + *row as f64 * step
                                width=grid.size
                                height=grid.size
                                rx=corner_radius.min(grid.size / 2.0)
                                fill=fill
                                opacity=move || {
                                    let picked = heat.link.and_then(|link| link.0.get());
                                    fade * if picked.is_some_and(|picked| picked != level) { inactive_opacity } else { 1.0 }
                                }
                                on:pointermove=move |ev| {
                                    frame.show(&ev, i, format_date_long(date), rows.clone());
                                    if let Some(link) = heat.link {
                                        if link.0.get_untracked() != Some(level) {
                                            link.0.set(Some(level));
                                        }
                                    }
                                }
                                on:pointerleave=move |_| {
                                    if let Some(link) = heat.link {
                                        link.0.set(None);
                                    }
                                }
                            />
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// Month names above the columns.
#[component]
pub fn HeatmapXAxis() -> impl IntoView {
    let frame = use_frame();
    let heat = expect_context::<Heat>();
    heat.top.update(|top| *top += 18.0);
    view! {
        <g data-slot="heatmap-x-axis" class="pointer-events-none">
            {move || {
                let grid = heat.grid(frame.size().0);
                let mut seen = 0;
                let mut last = f64::NEG_INFINITY;
                grid.starts
                    .iter()
                    .enumerate()
                    .filter_map(|(c, start)| {
                        // A column is named for the month its last day falls in.
                        let month = civil(start + 6.0 * DAY).1;
                        let x = grid.columns[c];
                        (month != seen && x - last > 26.0).then(|| {
                            (seen, last) = (month, x);
                            view! { <text x=x y=heat.top.get() - 7.0 class="fill-muted-foreground text-[10px]">{["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][month as usize - 1]}</text> }
                        })
                    })
                    .collect_view()
            }}
        </g>
    }
}

/// Weekday names down the left side, on every other row unless
/// `tick_filter` says which rows.
#[component]
pub fn HeatmapYAxis(
    /// Whether a displayed row, from 0 to 6, gets its name.
    #[prop(optional)]
    tick_filter: Option<fn(usize) -> bool>,
    /// An opacity per displayed row, to match the cells'.
    #[prop(optional)]
    row_opacity: Vec<f64>,
) -> impl IntoView {
    let frame = use_frame();
    let heat = expect_context::<Heat>();
    heat.left.update(|left| *left += 30.0);
    view! {
        <g data-slot="heatmap-y-axis" class="pointer-events-none">
            {move || {
                let grid = heat.grid(frame.size().0);
                let step = grid.size + heat.gap;
                (0..7usize)
                    .filter(|row| tick_filter.map_or(row % 2 == 1, |keep| keep(*row)))
                    .map(|row| {
                        let name = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][(row + heat.week_start as usize) % 7];
                        view! { <text x="0" y=heat.top.get() + row as f64 * step + grid.size / 2.0 + 3.5 opacity=row_opacity.get(row).copied().unwrap_or(1.0) class="fill-muted-foreground text-[10px]">{name}</text> }
                    })
                    .collect_view()
            }}
        </g>
    }
}

/// Opens each group of columns with a gap, a line and, if you ask, a label.
#[component]
pub fn HeatmapSeparator(
    #[prop(default = GroupBy::Quarter)] group_by: GroupBy,
    /// The gap before a group, in pixels.
    #[prop(default = 12.0)]
    spacing: f64,
    #[prop(optional)] show_labels: bool,
    /// A dashed line in place of a solid one.
    #[prop(optional)]
    dashed: bool,
) -> impl IntoView {
    let frame = use_frame();
    let heat = expect_context::<Heat>();
    heat.separator.set(Some(Separator { group_by, spacing, show_labels, dashed }));
    if show_labels {
        heat.top.update(|top| *top += 14.0);
    }
    view! {
        <g data-slot="heatmap-separator" class="pointer-events-none">
            {move || {
                let grid = heat.grid(frame.size().0);
                let top = heat.top.get();
                let bottom = top + (grid.size + heat.gap) * 7.0 - heat.gap;
                grid.groups
                    .iter()
                    .map(|(column, label)| {
                        let x = grid.columns[*column];
                        view! {
                            {(*column > 0).then(|| view! { <line x1=x - spacing / 2.0 - heat.gap / 2.0 x2=x - spacing / 2.0 - heat.gap / 2.0 y1=top - 2.0 y2=bottom + 2.0 stroke="var(--border)" stroke-dasharray=if dashed { "3 3" } else { "" } /> })}
                            {show_labels.then(|| view! { <text x=x y="9" class="fill-foreground text-[10px] font-semibold">{label.clone()}</text> })}
                        }
                    })
                    .collect_view()
            }}
        </g>
    }
}

/// Turns on the panel that names the hovered day and its count.
#[component]
pub fn HeatmapTooltip() -> impl IntoView {
    use_frame().tooltip.set(true);
}

/// How a legend shows the levels.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum LegendVariant {
    /// One swatch per level.
    #[default]
    Cells,
    /// One bar running through the levels' colors.
    Gradient,
}

/// The levels' swatches between "Less" and "More". Inside a
/// `HeatmapInteractionProvider`, hovering a swatch dims every day outside
/// that level. It sits outside the chart.
#[component]
pub fn HeatmapLegend(
    #[prop(default = "Less")] less_label: &'static str,
    #[prop(default = "More")] more_label: &'static str,
    /// The swatches' size, in pixels.
    #[prop(default = 12.0)]
    cell_size: f64,
    #[prop(optional)] variant: LegendVariant,
    /// The same styles given to the chart, so the swatches match.
    #[prop(optional)]
    level_styles: Vec<LevelStyle>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let link = use_context::<Link>();
    let colors: Vec<&'static str> = (0..5).map(|level| level_styles.get(level).map_or(LEVELS[level], |style| style.color)).collect();
    let swatches = match variant {
        LegendVariant::Gradient => view! { <span class="rounded-sm" style=format!("height:{cell_size}px;width:{}px;background:linear-gradient(to right, {})", cell_size * 6.0, colors.join(", "))></span> }.into_any(),
        LegendVariant::Cells => colors
            .into_iter()
            .enumerate()
            .map(|(level, color)| {
                let hatched = level_styles.get(level).is_some_and(|style| style.pattern.is_some());
                view! {
                    <span
                        class="rounded-[3px] transition-[opacity,transform]"
                        style=move || {
                            let picked = link.and_then(|link| link.0.get());
                            // A patterned level shows as stripes of its color.
                            let paint = if hatched { format!("repeating-linear-gradient(45deg, {color} 0 1.5px, transparent 1.5px 4px)") } else { color.to_string() };
                            format!("width:{cell_size}px;height:{cell_size}px;background:{paint};opacity:{};transform:scale({})", if picked.is_some_and(|picked| picked != level) { 0.35 } else { 1.0 }, if picked == Some(level) { 1.2 } else { 1.0 })
                        }
                        on:pointerenter=move |_| {
                            if let Some(link) = link {
                                link.0.set(Some(level));
                            }
                        }
                        on:pointerleave=move |_| {
                            if let Some(link) = link {
                                link.0.set(None);
                            }
                        }
                    ></span>
                }
            })
            .collect_view()
            .into_any(),
    };
    view! {
        <div data-slot="heatmap-legend" class=merge("flex items-center justify-end gap-1.5 text-[11px] text-muted-foreground", &class)>
            <span>{less_label}</span>
            {swatches}
            <span>{more_label}</span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_fall_into_five_levels() {
        assert_eq!([0.0, 1.0, 2.0, 3.0, 4.0, 19.0].map(level_of), [0, 1, 2, 3, 4, 4]);
    }
}
