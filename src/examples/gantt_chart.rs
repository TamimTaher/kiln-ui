//! Examples of Gantt Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Grid, Status, civil, date};
use crate::ui::gantt_chart::{AxisPosition, GanttChart, GanttDependencies, GanttTask, GanttTasks, GanttToday, GanttTooltip, GanttXAxis, GanttYAxis};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "gantt-chart",
    title: "Gantt Chart",
    summary: "Project schedules: phases with progress, dependencies and today's line, bars colored by team, milestones, and a loading state.",
    examples: &[
        ("gantt-default", "Gantt Chart", "Gantt chart", "A redesign in three phases, with progress fills, dependency arrows and a line on today."),
        ("gantt-roadmap", "Roadmap Gantt Chart", "Gantt chart", "Bars colored per task, with the owner in the tooltip."),
        ("gantt-milestones", "Gantt Chart with Milestones", "Gantt chart", "Diamond milestones between the bars, and arrows from each task to the one that waits for it."),
        ("gantt-loading", "Gantt Chart Loading State", "Gantt chart", "Skeleton rows hold the layout while the plan loads."),
    ],
    source: include_str!("gantt_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "gantt-default" => gantt_default().into_any(),
        "gantt-roadmap" => gantt_roadmap().into_any(),
        "gantt-milestones" => gantt_milestones().into_any(),
        "gantt-loading" => gantt_loading().into_any(),
        _ => ().into_any(),
    }
}

// <gantt-default>
fn gantt_default() -> impl IntoView {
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
// </gantt-default>

// <gantt-roadmap>
fn gantt_roadmap() -> impl IntoView {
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
// </gantt-roadmap>

// <gantt-milestones>
fn gantt_milestones() -> impl IntoView {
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
// </gantt-milestones>

// <gantt-loading>
fn gantt_loading() -> impl IntoView {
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
// </gantt-loading>
