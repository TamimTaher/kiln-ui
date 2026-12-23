use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::gantt::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "gantt",
    group: "Data",
    title: "Gantt",
    icon: crate::icons::NAV_GANTT,
    summary: "Plan features as bars on a timeline: drag one to reschedule it, pull an edge to change its dates. For roadmaps and sprints.",
    intro: "A Gantt chart lays work out as bars on a timeline, one row per feature, beside a list that names each row and says how long it runs. Reach for it when the dates are the point: what runs when, what overlaps, what slips past a milestone. Bars move by drag, by their edges or by the arrow keys, and the dates stay in your signal. For work that moves between stages rather than dates, use a Kanban board, and for one day picked from a month, a Calendar.",
    file: "src/ui/gantt.rs",
    source: include_str!("../ui/gantt.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::gantt::*;

let status = GanttStatus { id: "active", name: "In progress", color: "var(--primary)" };
let features = RwSignal::new(vec![GanttFeature {
    id: "components".into(),
    name: "Component library".into(),
    start: Day::from_ymd(2026, 11, 2),
    end: Day::from_ymd(2026, 11, 20),
    status,
}]);
view! {
    <GanttProvider class="h-96">
        <GanttSidebar>
            <GanttSidebarGroup name="Roadmap">
                <For each=move || features.get() key=|f| f.id.clone() let:f>
                    <GanttSidebarItem feature=feature_in(features, f.id) />
                </For>
            </GanttSidebarGroup>
        </GanttSidebar>
        <GanttTimeline>
            <GanttHeader />
            <GanttFeatureList>
                <GanttFeatureListGroup>
                    <For each=move || features.get() key=|f| f.id.clone() let:f>
                        <GanttFeatureItem feature=feature_in(features, f.id) on_move=move_in(features) />
                    </For>
                </GanttFeatureListGroup>
            </GanttFeatureList>
            <GanttToday />
        </GanttTimeline>
    </GanttProvider>
}"#,
    a11y: "A bar that can move is a button named after its feature, with its dates in words after the name, such as Mar 3, 2026 to Apr 2, 2026, and a hidden line that explains the keys describes it. A polite status line reads out the new dates after each move. A bar with no `on_move` reads the same but is plain text, out of the tab order, since pressing it would do nothing. The sidebar rows are buttons that scroll the chart to their bar. The header and the column grid are hidden from assistive tech, and the dashed add box is out of the tab order, so give keyboard users an add button of their own.",
    keys: &[
        ("Tab", "Moves focus through the sidebar rows, the bars that can move, the marker remove buttons and the add-marker button, in the order they're written."),
        ("Enter", "On a sidebar row, scrolls the chart to that feature's bar. On a marker's remove button, calls `on_remove`. On the add-marker button, hands the day it shows to `on_create_marker`."),
        ("Space", "On a sidebar row, scrolls the chart to that feature's bar. On a marker's remove button, calls `on_remove`. On the add-marker button, hands the day it shows to `on_create_marker`."),
        ("ArrowRight", "On a bar that can move, moves it a day later in the daily range, or a week in the other two. On the add-marker button, moves its day the same way. In a right-to-left layout, it moves earlier."),
        ("ArrowLeft", "On a bar that can move, moves it a day earlier in the daily range, or a week in the other two. On the add-marker button, moves its day the same way. In a right-to-left layout, it moves later."),
        ("Shift+ArrowRight", "On a bar that can move, moves only its end, the way ArrowRight moves the whole bar, and never past its start."),
        ("Shift+ArrowLeft", "On a bar that can move, moves only its end, the way ArrowLeft moves the whole bar, and never past its start."),
        ("Alt+Shift+ArrowRight", "On a bar that can move, moves only its start, the way ArrowRight moves the whole bar, and never past its end. On a Mac, Alt is Option."),
        ("Alt+Shift+ArrowLeft", "On a bar that can move, moves only its start, the way ArrowLeft moves the whole bar, and never past its end."),
        ("Esc", "While a bar or one of its edges is being dragged, cancels the drag and leaves the dates as they were, wherever focus is."),
    ],
    demos: &[
        ("ranges", "Ranges and zoom", "Four platform features with Daily, Monthly and Quarterly buttons that switch range, and zoom buttons that change zoom by 25, from 50 to 200. A daily column is a day with its weekday and weekends shaded, a monthly one is a month under its year, and a quarterly one is a month under its quarter. After each change the chart scrolls back to today."),
        ("groups", "Groups", "A sprint in the daily range, eight tasks in three groups: Design, Build and Ship. Each GanttSidebarGroup has a GanttFeatureListGroup in the same order, and the two line up row for row, with the group's name on the row above its items. Keep the same items in both lists, in the same order, or the rows drift apart."),
        ("status", "Status colors", "A platform roadmap whose bars start with a dot in their status color, the same dot the sidebar rows show, so Done, In progress, At risk and Planned read at a glance. Each GanttFeatureItem holds its own content in place of its label: the dot, the name kept sticky so it stays in view, and the status in hidden text for screen readers. The bars still move."),
        ("markers", "Markers", "Design review and Code freeze stand on their days as GanttMarker lines, each label showing its date on hover and a remove button from `on_remove`. GanttCreateMarkerTrigger puts a button in the header that follows the pointer, or starts on today from the keyboard, and `on_create_marker` receives its day. These bars have no `on_move`, so they show the plan and stay put."),
        ("add_feature", "Add feature", "`on_add_item` on GanttProvider turns an empty spot of the timeline into a dashed box under the pointer, and a click calls it with that day, which here adds a two-week feature. The box is a pointer's shortcut and stays out of the tab order, so the Add feature today button above the chart does the same for keyboard users."),
    ],
    demo_source: include_str!("gantt.rs"),
    render,
    api: &[
        (
            "GanttProvider",
            &[
                ("range", "Signal<GanttRange>", "Monthly", "What a column is: a day (Daily), a month under its year (Monthly) or a month under its quarter (Quarterly)."),
                ("zoom", "Signal<f64>", "100.0", "The columns' width in percent: 150 makes every column half as wide again."),
                ("on_add_item", "Option<Callback<Day>>", "None", "Called with the day under the pointer when someone clicks an empty spot of the timeline. Without it, the timeline has no add helper."),
                ("class", "String", "\"\"", "Extra classes, such as a height. Set `--gantt-sidebar-width` to change the sidebar's width."),
            ],
        ),
        ("GanttSidebar", &[("heading", "String", "\"Issues\"", "The feature column's heading."), ("duration_heading", "String", "\"Duration\"", "The duration column's heading."), ("class", "String", "\"\"", "Extra classes.")]),
        ("GanttSidebarGroup", &[("name", "String", "—", "The group's name, on the row above its items."), ("class", "String", "\"\"", "Extra classes.")]),
        ("GanttSidebarItem", &[("feature", "Signal<GanttFeature>", "—", "The feature the row names."), ("on_select", "Option<Callback<String>>", "None", "Called with the feature's id when the row is pressed, after the chart scrolls to its bar."), ("class", "String", "\"\"", "Extra classes.")]),
        ("GanttFeatureItem", &[("feature", "Signal<GanttFeature>", "—", "The feature the bar draws: its name and its first and last day."), ("on_move", "Option<Callback<(String, Day, Day)>>", "None", "Called with the id and the new dates when a drag or a key moves or resizes the bar. Keep them in your signal: the bar draws the dates it's given. Without it, the bar stays put, and it's text rather than a button."), ("children", "Option<ChildrenFn>", "None", "The bar's content in place of the name."), ("class", "String", "\"\"", "Extra classes.")]),
        ("GanttMarker", &[("date", "Day", "—", "The day the line stands on."), ("id", "String", "—", "The id handed to `on_remove`."), ("label", "String", "—", "The label in the header."), ("on_remove", "Option<Callback<String>>", "None", "Adds a remove button to the label."), ("class", "String", "\"\"", "Extra classes for the label.")]),
        ("GanttToday", &[("label", "String", "\"Today\"", "The label in the header."), ("class", "String", "\"\"", "Extra classes for the label.")]),
        ("GanttCreateMarkerTrigger", &[("on_create_marker", "Callback<Day>", "—", "Called with the day the button shows."), ("class", "String", "\"\"", "Extra classes.")]),
        ("GanttFeature", &[("id", "String", "—", "The feature's id."), ("name", "String", "—", "Its name."), ("start", "Day", "—", "The first day it runs."), ("end", "Day", "—", "The last day it runs, included."), ("status", "GanttStatus", "—", "Its status: an id, a name and a CSS color.")]),
        ("Day", &[("from_ymd", "fn(i32, i32, i32) -> Day", "—", "A day from a year, a month (1 to 12) and a day of the month."), ("today", "fn() -> Day", "—", "Today, in local time."), ("add", "fn(self, i32) -> Day", "—", "A day `n` days later, or earlier when negative.")]),
    ],
};

demos!(hero, ranges, groups, status, markers, add_feature);

// <hero>
const PLANNED: GanttStatus = GanttStatus { id: "planned", name: "Planned", color: "var(--muted-foreground)" };
const ACTIVE: GanttStatus = GanttStatus { id: "active", name: "In progress", color: "var(--primary)" };
const DONE: GanttStatus = GanttStatus { id: "done", name: "Done", color: "var(--foreground)" };

/// A day `offset` days from today.
fn day(offset: i32) -> Day {
    Day::today().add(offset)
}

fn feature(id: &str, name: &str, start: i32, end: i32, status: GanttStatus) -> GanttFeature {
    GanttFeature { id: id.into(), name: name.into(), start: day(start), end: day(end), status }
}

fn hero() -> impl IntoView {
    let features = RwSignal::new(vec![
        feature("design-system", "Design System Setup", -30, -10, DONE),
        feature("components", "Component Library", -15, 15, ACTIVE),
        feature("docs", "Documentation", 5, 35, PLANNED),
        feature("api", "API Integration", -5, 25, ACTIVE),
        feature("qa", "Testing & QA", 20, 45, PLANNED),
        feature("launch-prep", "Launch Preparation", 40, 55, PLANNED),
    ]);
    let markers = [(day(-20), "kickoff", "Kickoff"), (day(30), "beta", "Beta Release"), (day(50), "launch", "Launch")];
    view! {
        <GanttProvider class="h-[26rem]">
            <GanttSidebar>
                <GanttSidebarGroup name="Product Roadmap">
                    <For each=move || features.get() key=|f| f.id.clone() let:f>
                        <GanttSidebarItem feature=feature_in(features, f.id) />
                    </For>
                </GanttSidebarGroup>
            </GanttSidebar>
            <GanttTimeline>
                <GanttHeader />
                <GanttFeatureList>
                    <GanttFeatureListGroup>
                        <For each=move || features.get() key=|f| f.id.clone() let:f>
                            <GanttFeatureItem feature=feature_in(features, f.id) on_move=move_in(features) />
                        </For>
                    </GanttFeatureListGroup>
                </GanttFeatureList>
                {markers.map(|(date, id, label)| view! { <GanttMarker date=date id=id label=label /> }).collect_view()}
                <GanttToday />
            </GanttTimeline>
        </GanttProvider>
    }
}
// </hero>

// <ranges>
fn ranges() -> impl IntoView {
    let features = RwSignal::new(vec![
        feature("billing", "Usage-based billing", -18, 12, ACTIVE),
        feature("sso", "Single sign-on", -4, 40, ACTIVE),
        feature("mobile", "Mobile app", 30, 95, PLANNED),
        feature("regions", "EU data region", 75, 150, PLANNED),
    ]);
    let range = RwSignal::new(GanttRange::Monthly);
    let zoom = RwSignal::new(100.0);
    let options = [("Daily", GanttRange::Daily), ("Monthly", GanttRange::Monthly), ("Quarterly", GanttRange::Quarterly)];
    view! {
        <div class="flex w-full flex-col gap-3">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <fieldset class="flex items-center gap-1">
                    <legend class="sr-only">"Range"</legend>
                    {options
                        .map(|(label, value)| view! {
                            <Button
                                attr:aria-pressed=move || (range.get() == value).to_string()
                                class="aria-pressed:bg-secondary aria-pressed:text-secondary-foreground"
                                on:click=move |_| range.set(value)
                                size=Size::Sm
                                variant=Variant::Ghost
                            >
                                {label}
                            </Button>
                        })
                        .collect_view()}
                </fieldset>
                <div class="flex items-center gap-1">
                    <Button attr:aria-label="Zoom out" disabled=Signal::derive(move || zoom.get() <= 50.0) on:click=move |_| zoom.update(|z| *z -= 25.0) size=Size::IconSm variant=Variant::Outline>
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                            <path d=crate::icons::ZOOM_OUT />
                        </svg>
                    </Button>
                    <span aria-live="polite" class="w-12 text-center text-xs tabular-nums text-muted-foreground">{move || format!("{}%", zoom.get())}</span>
                    <Button attr:aria-label="Zoom in" disabled=Signal::derive(move || zoom.get() >= 200.0) on:click=move |_| zoom.update(|z| *z += 25.0) size=Size::IconSm variant=Variant::Outline>
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                            <path d=crate::icons::ZOOM_IN />
                        </svg>
                    </Button>
                </div>
            </div>
            <GanttProvider class="h-80" range=range zoom=zoom>
                <GanttSidebar heading="Feature">
                    <GanttSidebarGroup name="Platform">
                        <For each=move || features.get() key=|f| f.id.clone() let:f>
                            <GanttSidebarItem feature=feature_in(features, f.id) />
                        </For>
                    </GanttSidebarGroup>
                </GanttSidebar>
                <GanttTimeline>
                    <GanttHeader />
                    <GanttFeatureList>
                        <GanttFeatureListGroup>
                            <For each=move || features.get() key=|f| f.id.clone() let:f>
                                <GanttFeatureItem feature=feature_in(features, f.id) on_move=move_in(features) />
                            </For>
                        </GanttFeatureListGroup>
                    </GanttFeatureList>
                    <GanttToday />
                </GanttTimeline>
            </GanttProvider>
        </div>
    }
}
// </ranges>

// <groups>
fn groups() -> impl IntoView {
    let (todo, doing) = (
        GanttStatus { id: "todo", name: "To do", color: "var(--muted-foreground)" },
        GanttStatus { id: "doing", name: "In progress", color: "var(--primary)" },
    );
    // Each task's team, by the task's id.
    let teams = [("design", "Design", &["research", "wireframes", "visual"][..]), ("build", "Build", &["api", "frontend", "tests"]), ("ship", "Ship", &["beta", "notes"])];
    let tasks = RwSignal::new(vec![
        feature("research", "User interviews", -7, -3, DONE),
        feature("wireframes", "Wireframes", -3, 1, doing),
        feature("visual", "Visual design", 1, 6, todo),
        feature("api", "API endpoints", -5, 3, doing),
        feature("frontend", "Checkout screens", 3, 10, todo),
        feature("tests", "End-to-end tests", 8, 12, todo),
        feature("beta", "Beta rollout", 12, 14, todo),
        feature("notes", "Release notes", 11, 13, todo),
    ]);
    let in_team = move |ids: &'static [&'static str]| move || tasks.get().into_iter().filter(|t| ids.contains(&t.id.as_str())).collect::<Vec<_>>();
    view! {
        <GanttProvider class="h-[28rem]" range=GanttRange::Daily>
            <GanttSidebar heading="Task">
                {teams
                    .map(|(_, name, ids)| view! {
                        <GanttSidebarGroup name=name>
                            <For each=in_team(ids) key=|t| t.id.clone() let:t>
                                <GanttSidebarItem feature=feature_in(tasks, t.id) />
                            </For>
                        </GanttSidebarGroup>
                    })
                    .collect_view()}
            </GanttSidebar>
            <GanttTimeline>
                <GanttHeader />
                <GanttFeatureList>
                    {teams
                        .map(|(_, _, ids)| view! {
                            <GanttFeatureListGroup>
                                <For each=in_team(ids) key=|t| t.id.clone() let:t>
                                    <GanttFeatureItem feature=feature_in(tasks, t.id) on_move=move_in(tasks) />
                                </For>
                            </GanttFeatureListGroup>
                        })
                        .collect_view()}
                </GanttFeatureList>
                <GanttToday />
            </GanttTimeline>
        </GanttProvider>
    }
}
// </groups>

// <status>
fn status() -> impl IntoView {
    let at_risk = GanttStatus { id: "at-risk", name: "At risk", color: "var(--destructive)" };
    let features = RwSignal::new(vec![
        feature("api", "Public API v2", -40, -8, DONE),
        feature("billing", "Billing migration", -20, 18, ACTIVE),
        feature("sso", "Single sign-on", -12, 12, at_risk),
        feature("audit", "Audit log", 20, 50, PLANNED),
    ]);
    view! {
        <GanttProvider class="h-80">
            <GanttSidebar>
                <GanttSidebarGroup name="Platform">
                    <For each=move || features.get() key=|f| f.id.clone() let:f>
                        <GanttSidebarItem feature=feature_in(features, f.id) />
                    </For>
                </GanttSidebarGroup>
            </GanttSidebar>
            <GanttTimeline>
                <GanttHeader />
                <GanttFeatureList>
                    <GanttFeatureListGroup>
                        <For each=move || features.get() key=|f| f.id.clone() let:f>
                            <GanttFeatureItem feature=feature_in(features, f.id.clone()) on_move=move_in(features)>
                                // Sticky like the default label, so the name stays in view under the sidebar.
                                <span class="sticky start-[calc(var(--gantt-sidebar)+0.5rem)] flex min-w-0 max-w-full items-center gap-2">
                                    <span aria-hidden="true" class="size-2 shrink-0 rounded-full" style=format!("background-color:{}", f.status.color)></span>
                                    <span class="truncate">{f.name.clone()}</span>
                                    <span class="sr-only">{format!(", {}", f.status.name)}</span>
                                </span>
                            </GanttFeatureItem>
                        </For>
                    </GanttFeatureListGroup>
                </GanttFeatureList>
                <GanttToday />
            </GanttTimeline>
        </GanttProvider>
    }
}
// </status>

// <markers>
fn markers() -> impl IntoView {
    let features = [
        feature("onboarding", "New onboarding", -25, 20, ACTIVE),
        feature("pricing", "Pricing page", 10, 48, PLANNED),
        feature("campaign", "Launch campaign", 35, 70, PLANNED),
    ];
    let markers = RwSignal::new(vec![(day(-30), "review".to_string(), "Design review".to_string()), (day(42), "freeze".to_string(), "Code freeze".to_string())]);
    let count = RwSignal::new(1);
    let create = move |date: Day| {
        let n = count.get_untracked();
        markers.update(|m| m.push((date, format!("milestone-{n}"), format!("Milestone {n}"))));
        count.set(n + 1);
    };
    let remove = move |id: String| markers.update(|m| m.retain(|x| x.1 != id));
    let rows = features.clone();
    view! {
        <GanttProvider class="h-80">
            <GanttSidebar>
                <GanttSidebarGroup name="Marketing site">
                    {rows.map(|f| view! { <GanttSidebarItem feature=f /> }).collect_view()}
                </GanttSidebarGroup>
            </GanttSidebar>
            <GanttTimeline>
                <GanttHeader />
                <GanttFeatureList>
                    <GanttFeatureListGroup>
                        {features.map(|f| view! { <GanttFeatureItem feature=f /> }).collect_view()}
                    </GanttFeatureListGroup>
                </GanttFeatureList>
                <For each=move || markers.get() key=|m| m.1.clone() let:m>
                    <GanttMarker date=m.0 id=m.1 label=m.2 on_remove=remove />
                </For>
                <GanttToday />
                <GanttCreateMarkerTrigger on_create_marker=create />
            </GanttTimeline>
        </GanttProvider>
    }
}
// </markers>

// <add_feature>
fn add_feature() -> impl IntoView {
    let features = RwSignal::new(vec![feature("search", "Search filters", -12, 16, ACTIVE), feature("exports", "CSV exports", 18, 38, PLANNED)]);
    // Two weeks from `date`, its last day included.
    let add = move |date: Day| {
        let next = features.with_untracked(|f| f.len()) + 1;
        features.update(|f| f.push(GanttFeature { id: format!("feature-{next}"), name: format!("New feature {next}"), start: date, end: date.add(13), status: PLANNED }));
    };
    view! {
        <div class="flex w-full flex-col gap-3">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <p class="text-sm text-muted-foreground">"Click an empty spot to add a feature on that day."</p>
                <Button on:click=move |_| add(day(0)) size=Size::Sm variant=Variant::Outline>
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                        <path d=crate::icons::PLUS />
                    </svg>
                    "Add feature today"
                </Button>
            </div>
            <GanttProvider class="h-80" on_add_item=add>
                <GanttSidebar>
                    <GanttSidebarGroup name="Reports">
                        <For each=move || features.get() key=|f| f.id.clone() let:f>
                            <GanttSidebarItem feature=feature_in(features, f.id) />
                        </For>
                    </GanttSidebarGroup>
                </GanttSidebar>
                <GanttTimeline>
                    <GanttHeader />
                    <GanttFeatureList>
                        <GanttFeatureListGroup>
                            <For each=move || features.get() key=|f| f.id.clone() let:f>
                                <GanttFeatureItem feature=feature_in(features, f.id) on_move=move_in(features) />
                            </For>
                        </GanttFeatureListGroup>
                    </GanttFeatureList>
                    <GanttToday />
                </GanttTimeline>
            </GanttProvider>
        </div>
    }
}
// </add_feature>
