use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Grid, Status, civil, date};
use crate::ui::gantt_chart::{AxisPosition, GanttChart, GanttDependencies, GanttTask, GanttTasks, GanttToday, GanttTooltip, GanttXAxis, GanttYAxis};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "gantt-chart",
    group: "Comparison",
    title: "Gantt Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Project schedules with phases, progress, milestones and dependency arrows. The height follows the number of rows, and a long plan can scroll sideways on a phone instead of shrinking.",
    intro: "A Gantt chart lays a plan out on a calendar: one row per task, a bar from its start to its end. `GanttChart` takes the tasks and gives each a row, `row_height` pixels tall. Each part draws one layer, and a part you leave out isn't drawn: without `GanttDependencies` there are no arrows, and without `GanttYAxis` no task names.",
    file: "src/ui/gantt_chart.rs",
    source: include_str!("../ui/gantt_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::{date, Grid};
use crate::ui::gantt_chart::{GanttChart, GanttDependencies, GanttTask, GanttTasks, GanttToday, GanttTooltip, GanttXAxis, GanttYAxis};

// A task has an id, a name, a start and an end. `progress` runs from 0 to 1,
// and `after` lists the ids it waits for.
let tasks = vec![
    GanttTask::new(\"research\", \"User research\", date(2026, 4, 1), date(2026, 4, 12)).progress(1.0),
    GanttTask::new(\"wireframes\", \"Wireframes\", date(2026, 4, 13), date(2026, 4, 27)).progress(0.4).after(&[\"research\"]),
    GanttTask::milestone(\"review\", \"Design review\", date(2026, 4, 28)).after(&[\"wireframes\"]),
];

view! {
    <GanttChart data=tasks min_width=560.0 aria_label=\"Project plan\">
        <Grid vertical=true />
        <GanttTasks />
        <GanttDependencies />
        <GanttToday date=date(2026, 4, 14) />
        <GanttXAxis />
        <GanttYAxis />
        <GanttTooltip />
    </GanttChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("phases", "Phases and progress", "Tasks that share a `group` are gathered under a phase row whose bar spans all of them. Phases appear in the order of their first task, and a phase's progress is its tasks' progress weighted by how long each one runs. Each task bar fills to its `progress` over a lighter track; pass `show_progress=false` to `GanttTasks` for solid bars."),
        ("milestones", "Milestones and dependencies", "A task made with `GanttTask::milestone`, or one with no end, becomes a diamond on its start date. `GanttDependencies` draws an arrow from the end of each task in `depends_on` to the start of the task waiting on it. When a task starts before the one it waits on has ended, the arrow goes around the rows instead of cutting back through them. Hovering a row picks out its arrows and fades the rest."),
        ("colors", "Colors per task", "A task's `color` wins over the `fill` on `GanttTasks`, so a roadmap can color each bar by team. `format_value` on `GanttXAxis` changes the date labels, and `num_ticks` sets roughly how many there are; over a long plan they fall on the first of the month."),
        ("small", "Small screens", "Set `min_width` and the chart stops shrinking below that many pixels and scrolls sideways instead, so a three-month plan stays readable on a phone. The height doesn't depend on the width: it is the number of rows times `row_height`, plus the margins."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the tasks are on their way: the bars become a pulsing skeleton, and the chart ignores the pointer."),
    ],
    demo_source: include_str!("gantt_chart.rs"),
    render,
    api: &[
        (
            "GanttChart",
            &[
                ("data", "Signal<Vec<GanttTask>>", "required", "The tasks, in the order to list them."),
                ("row_height", "f64", "36.0", "The height of one row, in pixels."),
                ("min_width", "Option<f64>", "None", "The width below which the chart scrolls sideways instead of shrinking."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("margin", "Option<Margin>", "None", "Room around the plot. Left out, the axes ask for what they need."),
                ("class", "String", "\"\"", "Extra classes for the scrolling container."),
                ("aria_label", "String", "\"Gantt chart\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Children", "required", "The layers to draw."),
            ],
        ),
        (
            "GanttTask",
            &[
                ("id", "&'static str", "required", "What other tasks' `depends_on` refer to."),
                ("name", "&'static str", "required", "The row's label."),
                ("start", "f64", "required", "The start, in milliseconds since 1970: `date(2026, 4, 1)`."),
                ("end", "Option<f64>", "None", "The end. Left out, the task is a milestone."),
                ("progress", "f64", "0.0", "From 0 to 1."),
                ("depends_on", "Vec<&'static str>", "[]", "The ids of the tasks this one waits for."),
                ("group", "&'static str", "\"\"", "Tasks that share a group are gathered under a phase row."),
                ("milestone", "bool", "false", "Draws a diamond on the start date."),
                ("color", "&'static str", "\"\"", "A color of its own, in place of the chart's."),
            ],
        ),
        (
            "GanttTasks",
            &[
                ("fill", "&'static str", "var(--chart-1)", "The bars' color, unless a task has its own."),
                ("bar_size", "Option<f64>", "half the row", "The bars' thickness."),
                ("radius", "f64", "4.0", "The corners' radius."),
                ("show_progress", "bool", "true", "Fills each bar to its progress over a lighter track."),
                ("phase_fill", "&'static str", "var(--muted-foreground)", "The phase bars' color."),
                ("faded_opacity", "f64", "0.35", "The other rows' opacity while one is hovered."),
            ],
        ),
        (
            "GanttDependencies",
            &[
                ("stroke", "&'static str", "var(--muted-foreground)", "The arrows' color."),
                ("stroke_width", "f64", "1.5", "The arrows' width."),
            ],
        ),
        (
            "GanttToday",
            &[
                ("date", "f64", "required", "The date, in milliseconds since 1970."),
                ("label", "&'static str", "\"Today\"", "The word at the line's head."),
                ("stroke", "&'static str", "var(--chart-negative, var(--destructive))", "The line's color."),
            ],
        ),
        (
            "GanttXAxis",
            &[
                ("num_ticks", "usize", "6", "About how many dates to print."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a date, given in milliseconds."),
                ("position", "AxisPosition", "Bottom", "Bottom, or Top."),
            ],
        ),
        (
            "GanttYAxis",
            &[
                ("width", "f64", "150.0", "Room for the names, in pixels."),
            ],
        ),
        (
            "Grid",
            &[
                ("horizontal", "bool", "false", "Lines across the plot, one per value tick."),
                ("vertical", "bool", "false", "Lines down the plot, one per x tick."),
                ("num_ticks_rows", "usize", "5", "About how many value lines to draw."),
                ("num_ticks_columns", "usize", "6", "About how many x lines to draw."),
                ("row_tick_values", "Vec<f64>", "[]", "The exact values to draw lines at."),
                ("stroke", "String", "var(--chart-grid, var(--border))", "The lines' color."),
                ("stroke_opacity", "f64", "1.0", "The lines' opacity."),
                ("stroke_width", "f64", "1.0", "The lines' width."),
                ("stroke_dasharray", "&'static str", "\"4 4\"", "The lines' dash pattern."),
                ("highlight_row_values", "Vec<f64>", "[]", "Values whose line is drawn heavier, such as 0."),
                ("highlight_row_stroke", "String", "var(--muted-foreground)", "The heavier lines' color."),
                ("fade_horizontal", "bool", "false", "Fades the lines out toward the left and right edges."),
                ("shimmer", "bool", "true", "A light that runs along the lines while the chart loads."),
            ],
        ),
    ],
};

demos!(hero, phases, milestones, colors, small, loading);

// <hero>
fn hero() -> impl IntoView {
    let tasks = vec![
        GanttTask::new("research", "User research", date(2026, 4, 1), date(2026, 4, 12)).group("Discovery").progress(1.0),
        GanttTask::new("audit", "Content audit", date(2026, 4, 6), date(2026, 4, 17)).group("Discovery").progress(0.8),
        GanttTask::new("wireframes", "Wireframes", date(2026, 4, 15), date(2026, 4, 29)).group("Design").progress(0.55).after(&["research"]),
        GanttTask::new("visual", "Visual design", date(2026, 4, 27), date(2026, 5, 14)).group("Design").progress(0.2).after(&["wireframes"]),
        GanttTask::new("build", "Build", date(2026, 5, 11), date(2026, 6, 5)).group("Delivery").after(&["visual"]),
        GanttTask::new("qa", "QA", date(2026, 6, 1), date(2026, 6, 12)).group("Delivery").after(&["build"]),
    ];
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Gantt Chart"</CardTitle>
                <CardDescription>"Website redesign, April to June"</CardDescription>
            </CardHeader>
            <CardContent>
                <GanttChart data=tasks min_width=560.0 aria_label="Website redesign plan from April to June">
                    <Grid vertical=true />
                    <GanttTasks />
                    <GanttDependencies />
                    <GanttToday date=date(2026, 5, 4) />
                    <GanttXAxis />
                    <GanttYAxis />
                    <GanttTooltip />
                </GanttChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <phases>
fn phases() -> impl IntoView {
    let tasks = vec![
        GanttTask::new("research", "User research", date(2026, 4, 1), date(2026, 4, 12)).group("Discovery").progress(1.0),
        GanttTask::new("audit", "Content audit", date(2026, 4, 6), date(2026, 4, 17)).group("Discovery").progress(0.8),
        GanttTask::new("wireframes", "Wireframes", date(2026, 4, 15), date(2026, 4, 29)).group("Design").progress(0.55).after(&["research"]),
        GanttTask::new("visual", "Visual design", date(2026, 4, 27), date(2026, 5, 14)).group("Design").progress(0.2).after(&["wireframes"]),
        GanttTask::new("build", "Build", date(2026, 5, 11), date(2026, 6, 5)).group("Delivery").after(&["visual"]),
        GanttTask::new("qa", "QA", date(2026, 6, 1), date(2026, 6, 12)).group("Delivery").after(&["build"]),
    ];
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Website redesign"</CardTitle>
                <CardDescription>"Solid bars, no progress"</CardDescription>
            </CardHeader>
            <CardContent>
                <GanttChart data=tasks min_width=560.0 aria_label="Website redesign plan in three phases">
                    <Grid vertical=true />
                    <GanttTasks show_progress=false />
                    <GanttXAxis />
                    <GanttYAxis />
                    <GanttTooltip />
                </GanttChart>
            </CardContent>
        </Card>
    }
}
// </phases>

// <milestones>
fn milestones() -> impl IntoView {
    let tasks = vec![
        GanttTask::new("spec", "Write the spec", date(2026, 9, 1), date(2026, 9, 9)).progress(1.0),
        GanttTask::milestone("signoff", "Spec sign-off", date(2026, 9, 10)).after(&["spec"]),
        GanttTask::new("api", "Build the API", date(2026, 9, 11), date(2026, 9, 26)).progress(0.6).after(&["signoff"]),
        // It starts before the API is done, so its arrow goes around.
        GanttTask::new("docs", "Write the docs", date(2026, 9, 21), date(2026, 10, 2)).progress(0.1).after(&["api"]),
        GanttTask::new("beta", "Private beta", date(2026, 9, 28), date(2026, 10, 9)).after(&["api"]),
        GanttTask::milestone("launch", "Launch", date(2026, 10, 12)).after(&["beta", "docs"]),
    ];
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Launch plan"</CardTitle>
                <CardDescription>"Diamonds are dates, arrows are waits"</CardDescription>
            </CardHeader>
            <CardContent>
                <GanttChart data=tasks min_width=560.0 aria_label="Launch plan with milestones and dependencies">
                    <Grid vertical=true />
                    <GanttTasks />
                    <GanttDependencies />
                    <GanttXAxis />
                    <GanttYAxis />
                    <GanttTooltip />
                </GanttChart>
            </CardContent>
        </Card>
    }
}
// </milestones>

// <colors>
fn colors() -> impl IntoView {
    let tasks = vec![
        GanttTask::new("sso", "Single sign-on", date(2026, 7, 6), date(2026, 8, 21)).color("var(--chart-1)"),
        GanttTask::new("audit", "Audit log", date(2026, 8, 10), date(2026, 9, 25)).color("var(--chart-1)"),
        GanttTask::new("ios", "iOS app", date(2026, 7, 20), date(2026, 10, 16)).color("var(--chart-3)"),
        GanttTask::new("offline", "Offline mode", date(2026, 10, 5), date(2026, 12, 11)).color("var(--chart-3)"),
        GanttTask::new("pricing", "New pricing", date(2026, 9, 1), date(2026, 10, 30)).color("var(--chart-5)"),
        GanttTask::new("partners", "Partner program", date(2026, 11, 2), date(2026, 12, 18)).color("var(--chart-5)"),
    ];
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Roadmap"</CardTitle>
                <CardDescription>"One color per team, months along the top"</CardDescription>
            </CardHeader>
            <CardContent>
                <GanttChart data=tasks min_width=560.0 aria_label="Roadmap for the second half of 2026, colored by team">
                    <Grid vertical=true />
                    <GanttTasks show_progress=false radius=6.0 />
                    <GanttXAxis position=AxisPosition::Top num_ticks=6 format_value=|ms| ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][civil(ms).1 as usize - 1].to_string() />
                    <GanttYAxis width=132.0 />
                    <GanttTooltip />
                </GanttChart>
            </CardContent>
        </Card>
    }
}
// </colors>

// <small>
fn small() -> impl IntoView {
    let tasks = vec![
        GanttTask::new("research", "User research", date(2026, 4, 1), date(2026, 4, 12)).group("Discovery").progress(1.0),
        GanttTask::new("audit", "Content audit", date(2026, 4, 6), date(2026, 4, 17)).group("Discovery").progress(0.8),
        GanttTask::new("wireframes", "Wireframes", date(2026, 4, 15), date(2026, 4, 29)).group("Design").progress(0.55).after(&["research"]),
        GanttTask::new("visual", "Visual design", date(2026, 4, 27), date(2026, 5, 14)).group("Design").progress(0.2).after(&["wireframes"]),
        GanttTask::new("build", "Build", date(2026, 5, 11), date(2026, 6, 5)).group("Delivery").after(&["visual"]),
        GanttTask::new("qa", "QA", date(2026, 6, 1), date(2026, 6, 12)).group("Delivery").after(&["build"]),
    ];
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-3">
            <p class="mb-2 text-sm font-medium">"A phone's width"</p>
            <GanttChart data=tasks min_width=620.0 row_height=30.0 aria_label="Website redesign plan, scrolling sideways">
                <Grid vertical=true />
                <GanttTasks />
                <GanttDependencies />
                <GanttToday date=date(2026, 5, 4) />
                <GanttXAxis />
                <GanttYAxis />
                <GanttTooltip />
            </GanttChart>
        </div>
    }
}
// </small>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let tasks = vec![
        GanttTask::new("research", "User research", date(2026, 4, 1), date(2026, 4, 12)).group("Discovery").progress(1.0),
        GanttTask::new("audit", "Content audit", date(2026, 4, 6), date(2026, 4, 17)).group("Discovery").progress(0.8),
        GanttTask::new("wireframes", "Wireframes", date(2026, 4, 15), date(2026, 4, 29)).group("Design").progress(0.55).after(&["research"]),
        GanttTask::new("visual", "Visual design", date(2026, 4, 27), date(2026, 5, 14)).group("Design").progress(0.2).after(&["wireframes"]),
        GanttTask::new("build", "Build", date(2026, 5, 11), date(2026, 6, 5)).group("Delivery").after(&["visual"]),
        GanttTask::new("qa", "QA", date(2026, 6, 1), date(2026, 6, 12)).group("Delivery").after(&["build"]),
    ];
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Website redesign"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <GanttChart data=tasks status=status loading_label="Loading the plan" min_width=560.0 aria_label="Website redesign plan">
                    <Grid vertical=true />
                    <GanttTasks />
                    <GanttDependencies />
                    <GanttToday date=date(2026, 5, 4) />
                    <GanttXAxis />
                    <GanttYAxis />
                    <GanttTooltip />
                </GanttChart>
            </CardContent>
        </Card>
    }
}
// </loading>
