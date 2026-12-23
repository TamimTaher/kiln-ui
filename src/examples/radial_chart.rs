//! Examples of Radial Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::chart_frame::palette;
use crate::ui::charts::ChartTooltip;
use crate::ui::radial_chart::RadialGrid;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{DAY, Row, date};
use crate::ui::radial_chart::{AngleType, RadialArea, RadialAxis, RadialBar, RadialCenter, RadialChart, RadialDotBar, RadialLegend, RadialLine, RadialOrientation, RadialRingBar, RadialScrubber, RadialSeries, ScrubberRest};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "radial-chart",
    title: "Radial Chart",
    summary: "Data around a circle: a day as a clock of dots, bars, lines or areas, a year of ranges, categories as stacked bars, half rings and small cards.",
    examples: &[
        ("radial-default", "Radial Chart", "Radial chart", "Pull requests per hour as columns of dots on a 24-hour clock. The hours still to come show yesterday's, faded."),
        ("radial-patterned-dots", "Radial Chart with Patterned Dots", "Radial chart", "Columns of dots with one series drawn hollow, and the busiest hour called out."),
        ("radial-line", "Radial Line Chart", "Radial chart", "Today's merged pull requests as a line up to now, over yesterday's full day dashed."),
        ("radial-temperature", "Radial Area Chart of a Year", "Radial chart", "A year of temperatures around the circle: the record and the normal range as bands, this year's mean on top."),
        ("radial-population", "Radial Stacked Bar Chart by State", "Radial chart", "States around the circle, largest first, each bar stacked by age band."),
        ("radial-semicircle", "Radial Ring Bars on a Semicircle", "Radial chart", "A half ring per device, its content types stacked end to end against its capacity."),
        ("radial-bar-clock", "Radial Stacked Bar Chart", "Radial chart", "Stacked bars on a 24-hour clock. Hovering an hour dims the rest and moves the scrubber to it."),
        ("radial-area-clock", "Radial Stacked Area Chart", "Radial chart", "Two series as stacked areas around the clock."),
        ("radial-activity-card", "Radial Activity Card", "Radial chart", "A small clock beside its numbers, which change to the hovered hour."),
        ("radial-storage-card", "Radial Storage Card", "Radial chart", "A 2 TB plan as one thick half ring: content types stacked, free space left as track."),
        ("radial-seasonal-card", "Radial Temperature Card", "Radial chart", "A small radial year beside its numbers, which change to the hovered week."),
        ("radial-progress-rings", "Radial Bar Chart with Tracks", "Radial chart", "Each category has a colored arc and a full-length track."),
        ("radial-ring-labels", "Radial Bar Chart with Labels", "Radial chart", "Each ring shows its category beside the arc's start."),
        ("radial-ring-grid", "Radial Bar Chart with a Grid", "Radial chart", "The colored arcs sit over concentric grid lines."),
        ("radial-center-total", "Radial Bar Chart with Center Text", "Radial chart", "A rounded progress arc wraps around the trip count."),
        ("radial-shaped-arc", "Radial Bar Chart with a Partial Arc", "Radial chart", "A square-ended bar sits over a shaded full ring."),
        ("radial-stacked-total", "Stacked Radial Bar Chart with a Center Total", "Radial chart", "Two series share one semicircular track."),
    ],
    source: include_str!("radial_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "radial-default" => radial_default().into_any(),
        "radial-patterned-dots" => radial_patterned_dots().into_any(),
        "radial-line" => radial_line().into_any(),
        "radial-temperature" => radial_temperature().into_any(),
        "radial-population" => radial_population().into_any(),
        "radial-semicircle" => radial_semicircle().into_any(),
        "radial-bar-clock" => radial_bar_clock().into_any(),
        "radial-area-clock" => radial_area_clock().into_any(),
        "radial-activity-card" => radial_activity_card().into_any(),
        "radial-storage-card" => radial_storage_card().into_any(),
        "radial-seasonal-card" => radial_seasonal_card().into_any(),
        "radial-progress-rings" => radial_progress_rings().into_any(),
        "radial-ring-labels" => radial_ring_labels().into_any(),
        "radial-ring-grid" => radial_ring_grid().into_any(),
        "radial-center-total" => radial_center_total().into_any(),
        "radial-shaped-arc" => radial_shaped_arc().into_any(),
        "radial-stacked-total" => radial_stacked_total().into_any(),
        _ => ().into_any(),
    }
}

// <radial-progress-rings>
fn radial_progress_rings() -> impl IntoView {
    let rows = Row::categories(&["Harbor", "Hill", "Park", "River"], &[("trips", &[78.0, 61.0, 46.0, 33.0])]);
    view! {
        <RadialChart data=rows series=vec![RadialSeries { key: "trips", label: "Trips", color: "var(--chart-1)" }] orientation=RadialOrientation::Angular angle_type=AngleType::Band max_value=100.0 class="mx-auto max-w-80" aria_label="Trips by route shown as concentric progress arcs" >
            <RadialRingBar row_color=Callback::new(|row: Row| palette(row.x as usize)) />
            <ChartTooltip />
        </RadialChart>
    }
}
// </radial-progress-rings>

// <radial-ring-labels>
fn radial_ring_labels() -> impl IntoView {
    let rows = Row::categories(&["Harbor", "Hill", "Park", "River"], &[("trips", &[78.0, 61.0, 46.0, 33.0])]);
    view! {
        <RadialChart data=rows series=vec![RadialSeries { key: "trips", label: "Trips", color: "var(--chart-1)" }] orientation=RadialOrientation::Angular angle_type=AngleType::Band max_value=100.0 class="mx-auto max-w-80" aria_label="Trips by route labeled inside each ring" start_angle=-90.0 end_angle=270.0 inner_ratio=0.32>
            <RadialRingBar show_labels=true rounded=false row_color=Callback::new(|row: Row| palette(row.x as usize)) />
            <ChartTooltip />
        </RadialChart>
    }
}
// </radial-ring-labels>

// <radial-ring-grid>
fn radial_ring_grid() -> impl IntoView {
    let rows = Row::categories(&["Harbor", "Hill", "Park", "River"], &[("trips", &[78.0, 61.0, 46.0, 33.0])]);
    view! {
        <RadialChart data=rows series=vec![RadialSeries { key: "trips", label: "Trips", color: "var(--chart-1)" }] orientation=RadialOrientation::Angular angle_type=AngleType::Band max_value=100.0 class="mx-auto max-w-80" aria_label="Trips by route over a circular grid" >
            <RadialGrid />
            <RadialRingBar track=false row_color=Callback::new(|row: Row| palette(row.x as usize)) />
            <ChartTooltip />
        </RadialChart>
    }
}
// </radial-ring-grid>

// <radial-center-total>
fn radial_center_total() -> impl IntoView {
    let rows = vec![Row::named("June", &[("trips", 72.0)])];
    view! {
        <RadialChart data=rows series=vec![RadialSeries { key: "trips", label: "Trips", color: "var(--chart-1)" }] orientation=RadialOrientation::Angular angle_type=AngleType::Band max_value=100.0 class="mx-auto max-w-80" aria_label="Trips with a count centered in a rounded radial bar" start_angle=0.0 end_angle=300.0 inner_ratio=0.77>
            <RadialRingBar segment_gap=0.0 />
            <RadialCenter default_label="Trips" />
        </RadialChart>
    }
}
// </radial-center-total>

// <radial-shaped-arc>
fn radial_shaped_arc() -> impl IntoView {
    let rows = vec![Row::named("June", &[("trips", 72.0)])];
    view! {
        <RadialChart data=rows series=vec![RadialSeries { key: "trips", label: "Trips", color: "var(--chart-1)" }] orientation=RadialOrientation::Angular angle_type=AngleType::Band max_value=100.0 class="mx-auto max-w-80" aria_label="Trips with a partial arc and a center count" start_angle=-50.0 end_angle=80.0 inner_ratio=0.65>
            <RadialGrid positions=vec![0.23, 0.77] stroke="none" band_fill="var(--muted)" />
            <RadialRingBar rounded=false segment_gap=0.0 />
            <RadialCenter default_label="Trips" />
        </RadialChart>
    }
}
// </radial-shaped-arc>

// <radial-stacked-total>
fn radial_stacked_total() -> impl IntoView {
    let rows = vec![Row::named("June", &[("train", 56.0), ("bus", 38.0)])];
    let series = vec![
        RadialSeries { key: "train", label: "Train", color: "var(--chart-1)" },
        RadialSeries { key: "bus", label: "Bus", color: "var(--chart-3)" },
    ];
    view! {
        <RadialChart data=rows series=series orientation=RadialOrientation::Angular angle_type=AngleType::Band start_angle=-90.0 end_angle=90.0 inner_ratio=0.72 max_value=100.0 class="mx-auto max-w-80" aria_label="June trips by train and bus on a stacked half ring">
            <RadialRingBar segment_gap=3.0 />
            <RadialCenter default_label="Trips" />
            <ChartTooltip />
        </RadialChart>
    }
}
// </radial-stacked-total>


// <radial-default>
fn radial_default() -> impl IntoView {
    let (opened, merged, yesterday): (&[f64], &[f64], &[f64]) = (&[3.0, 1.0, 4.0, 2.0, 4.0, 5.0, 5.0, 5.0, 9.0, 8.0, 14.0, 15.0, 14.0, 15.0, 16.0], &[5.0, 3.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0, 4.0, 5.0, 7.0, 9.0, 9.0, 8.0], &[5.0, 5.0, 6.0, 4.0, 4.0, 5.0, 6.0, 11.0, 14.0, 16.0, 19.0, 21.0, 24.0, 24.0, 30.0, 29.0, 24.0, 24.0, 24.0, 20.0, 16.0, 16.0, 14.0, 12.0]);
    let data: Vec<Row> = (0..24)
        .map(|hour| {
            let row = Row::named("", &[("yesterday", yesterday[hour])]);
            // The hours still to come have no values of their own.
            if hour < opened.len() { row.with("opened", opened[hour]).with("merged", merged[hour]) } else { row }
        })
        .collect();
    view! {
        <RadialChart data=data series=vec![
            RadialSeries { key: "opened", label: "Opened", color: "var(--chart-1)" },
            RadialSeries { key: "merged", label: "Merged", color: "var(--chart-3)" },
        ] class="mx-auto max-w-80" aria_label="Pull requests so far today as columns of dots, with yesterday's for the hours to come">
            <RadialAxis />
            <RadialDotBar ghost_data_key="yesterday" rows=10 />
            <RadialScrubber />
            <RadialCenter default_label="So far today" />
            <RadialLegend />
        </RadialChart>
    }
}
// </radial-default>

// <radial-patterned-dots>
fn radial_patterned_dots() -> impl IntoView {
    // One row per hour, from midnight.
    let data = Row::categories(&[""; 24], &[
        ("opened", &[3.0, 1.0, 4.0, 2.0, 4.0, 5.0, 5.0, 5.0, 9.0, 8.0, 14.0, 15.0, 14.0, 15.0, 16.0, 17.0, 14.0, 16.0, 13.0, 12.0, 11.0, 9.0, 7.0, 4.0]),
        ("merged", &[5.0, 3.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0, 4.0, 5.0, 7.0, 9.0, 9.0, 8.0, 9.0, 9.0, 9.0, 8.0, 9.0, 8.0, 6.0, 6.0, 4.0]),
    ]);
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Pull requests by hour"</CardTitle>
                <CardDescription>"Opened as dots, merged as rings"</CardDescription>
            </CardHeader>
            <CardContent>
                <RadialChart data=data series=vec![
                    RadialSeries { key: "opened", label: "Opened", color: "var(--chart-1)" },
                    RadialSeries { key: "merged", label: "Merged", color: "var(--chart-3)" },
                ] class="mx-auto max-w-80" aria_label="Pull requests by hour as columns of dots, with the busiest hour called out">
                    <RadialAxis />
                    <RadialDotBar rows=12 hollow=vec!["merged"] annotations=vec![(15, "Peak")] />
                    <RadialCenter default_label="Pull requests" />
                    <RadialLegend />
                </RadialChart>
            </CardContent>
        </Card>
    }
}
// </radial-patterned-dots>

// <radial-line>
fn radial_line() -> impl IntoView {
    let (opened, merged, yesterday): (&[f64], &[f64], &[f64]) = (&[3.0, 1.0, 4.0, 2.0, 4.0, 5.0, 5.0, 5.0, 9.0, 8.0, 14.0, 15.0, 14.0, 15.0, 16.0], &[5.0, 3.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0, 4.0, 5.0, 7.0, 9.0, 9.0, 8.0], &[5.0, 5.0, 6.0, 4.0, 4.0, 5.0, 6.0, 11.0, 14.0, 16.0, 19.0, 21.0, 24.0, 24.0, 30.0, 29.0, 24.0, 24.0, 24.0, 20.0, 16.0, 16.0, 14.0, 12.0]);
    let data: Vec<Row> = (0..24)
        .map(|hour| {
            let row = Row::named("", &[("yesterday", yesterday[hour])]);
            // The hours still to come have no values of their own.
            if hour < opened.len() { row.with("opened", opened[hour]).with("merged", merged[hour]) } else { row }
        })
        .collect();
    view! {
        <RadialChart data=data series=vec![RadialSeries { key: "merged", label: "Merged today", color: "var(--chart-1)" }] class="mx-auto max-w-80" aria_label="Pull requests merged today as a line, over yesterday's">
            <RadialAxis />
            <RadialLine data_key="yesterday" stroke="var(--muted-foreground)" dash="4 4" />
            <RadialLine data_key="merged" show_markers=true />
            <RadialScrubber />
            <RadialLegend />
        </RadialChart>
    }
}
// </radial-line>

// <radial-temperature>
fn radial_temperature() -> impl IntoView {
    // A week per row: the normal range, the records either side of it and this year's mean.
    let data: Vec<Row> = (0..52)
        .map(|week| {
            let season = (week as f64 / 52.0 * 6.283 - 2.0).sin();
            let mean = 14.5 + 4.2 * season + 1.3 * (week as f64 * 1.3).sin();
            Row::at(date(2026, 1, 1) + week as f64 * 7.0 * DAY, &[("mean", mean), ("low", 10.5 + 3.6 * season), ("high", 18.5 + 4.6 * season), ("record_low", 4.0 + 3.0 * season), ("record_high", 27.0 + 5.0 * season)])
        })
        .collect();
    view! {
        <RadialChart data=data angle_type=AngleType::Time track_now=false min_value=-5.0 max_value=35.0 inner_ratio=0.2 series=vec![RadialSeries { key: "mean", label: "This year", color: "var(--chart-1)" }] class="mx-auto max-w-80" aria_label="A year of weekly temperatures against the normal and record ranges">
            <RadialAxis value_ticks=vec![0.0, 15.0, 30.0] />
            <RadialArea data_key="record_high" base_data_key="record_low" color="var(--chart-2)" fill_opacity=0.12 stroke_width=0.0 />
            <RadialArea data_key="high" base_data_key="low" color="var(--chart-2)" fill_opacity=0.25 stroke_width=0.0 />
            <RadialLine data_key="mean" />
            <RadialLegend />
        </RadialChart>
    }
}
// </radial-temperature>

// <radial-population>
fn radial_population() -> impl IntoView {
    // Millions of people, in round sample numbers.
    let data = Row::categories(&["CA", "TX", "FL", "NY", "PA", "IL", "OH", "GA", "NC", "MI", "NJ", "VA"], &[
        ("young", &[8.7, 7.5, 4.3, 4.0, 2.6, 2.7, 2.6, 2.5, 2.3, 2.1, 2.0, 1.9]),
        ("adult", &[24.4, 18.6, 12.9, 12.2, 7.8, 7.8, 7.0, 6.8, 6.5, 6.1, 5.7, 5.4]),
        ("senior", &[6.0, 3.9, 4.7, 3.5, 2.5, 2.1, 2.1, 1.6, 1.8, 1.8, 1.6, 1.4]),
    ]);
    view! {
        <RadialChart data=data angle_type=AngleType::Band series=vec![
            RadialSeries { key: "young", label: "Under 18", color: "var(--chart-1)" },
            RadialSeries { key: "adult", label: "18 to 64", color: "var(--chart-3)" },
            RadialSeries { key: "senior", label: "65 and over", color: "var(--chart-5)" },
        ] class="mx-auto max-w-96" aria_label="Population of the twelve largest states by age band">
            <RadialAxis />
            <RadialBar pad_angle=2.5 corner_radius=2.0 />
            <RadialCenter default_label="Million people" format_value=|value| format!("{value:.1}") />
            <RadialLegend format_value=|value| format!("{value:.1}M") />
        </RadialChart>
    }
}
// </radial-population>

// <radial-semicircle>
fn radial_semicircle() -> impl IntoView {
    let data = Row::categories(&["Phone", "Tablet", "Laptop"], &[("photos", &[148.0, 62.0, 96.0]), ("video", &[94.0, 121.0, 180.0]), ("apps", &[71.0, 38.0, 144.0])]);
    view! {
        <RadialChart data=data orientation=RadialOrientation::Angular start_angle=-90.0 end_angle=90.0 fit_arc=true max_value=512.0 inner_ratio=0.3 aspect_ratio="2 / 1" series=vec![
            RadialSeries { key: "photos", label: "Photos", color: "var(--chart-1)" },
            RadialSeries { key: "video", label: "Video", color: "var(--chart-3)" },
            RadialSeries { key: "apps", label: "Apps", color: "var(--chart-5)" },
        ] class="mx-auto max-w-96" aria_label="Storage used on three devices by content type, each against 512 GB">
            <RadialRingBar segment_gap=3.0 />
            <RadialLegend format_value=|value| format!("{value:.0} GB") />
        </RadialChart>
    }
}
// </radial-semicircle>

// <radial-bar-clock>
fn radial_bar_clock() -> impl IntoView {
    // One row per hour, from midnight.
    let data = Row::categories(&[""; 24], &[
        ("opened", &[3.0, 1.0, 4.0, 2.0, 4.0, 5.0, 5.0, 5.0, 9.0, 8.0, 14.0, 15.0, 14.0, 15.0, 16.0, 17.0, 14.0, 16.0, 13.0, 12.0, 11.0, 9.0, 7.0, 4.0]),
        ("merged", &[5.0, 3.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0, 4.0, 5.0, 7.0, 9.0, 9.0, 8.0, 9.0, 9.0, 9.0, 8.0, 9.0, 8.0, 6.0, 6.0, 4.0]),
    ]);
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Radial Chart"</CardTitle>
                <CardDescription>"Pull requests by hour of the day"</CardDescription>
            </CardHeader>
            <CardContent>
                <RadialChart data=data series=vec![
                    RadialSeries { key: "opened", label: "Opened", color: "var(--chart-1)" },
                    RadialSeries { key: "merged", label: "Merged", color: "var(--chart-3)" },
                ] class="mx-auto max-w-80" aria_label="Pull requests opened and merged by hour of the day">
                    <RadialAxis />
                    <RadialBar />
                    <RadialScrubber />
                    <RadialCenter default_label="Pull requests" />
                    <RadialLegend />
                </RadialChart>
            </CardContent>
        </Card>
    }
}
// </radial-bar-clock>

// <radial-area-clock>
fn radial_area_clock() -> impl IntoView {
    let data: Vec<Row> = (0..24)
        .map(|hour| {
            let busy = (1.0 + ((hour as f64 - 14.0) / 24.0 * 6.283).cos()) * 7.0;
            let (opened, merged) = ((busy + 2.0).round(), (busy * 0.6 + 1.0).round());
            // The second area sits on the first: it runs from `opened` up to the total.
            Row::named("", &[("opened", opened), ("merged", merged), ("total", opened + merged)])
        })
        .collect();
    view! {
        <RadialChart data=data series=vec![
            RadialSeries { key: "opened", label: "Opened", color: "var(--chart-1)" },
            RadialSeries { key: "merged", label: "Merged", color: "var(--chart-3)" },
        ] class="mx-auto max-w-80" aria_label="Pull requests opened and merged by hour, as stacked areas">
            <RadialAxis />
            <RadialArea data_key="opened" />
            <RadialArea data_key="total" base_data_key="opened" color="var(--chart-3)" />
            <RadialScrubber />
            <RadialLegend />
        </RadialChart>
    }
}
// </radial-area-clock>

// <radial-activity-card>
fn radial_activity_card() -> impl IntoView {
    // One row per hour, from midnight.
    let data = Row::categories(&[""; 24], &[
        ("opened", &[3.0, 1.0, 4.0, 2.0, 4.0, 5.0, 5.0, 5.0, 9.0, 8.0, 14.0, 15.0, 14.0, 15.0, 16.0, 17.0, 14.0, 16.0, 13.0, 12.0, 11.0, 9.0, 7.0, 4.0]),
        ("merged", &[5.0, 3.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0, 4.0, 5.0, 7.0, 9.0, 9.0, 8.0, 9.0, 9.0, 9.0, 8.0, 9.0, 8.0, 6.0, 6.0, 4.0]),
    ]);
    let hovered = RwSignal::new(None::<usize>);
    view! {
        <div class="flex w-full max-w-md items-center gap-5 rounded-xl border border-border p-5">
            <RadialChart data=data.clone() series=vec![
            RadialSeries { key: "opened", label: "Opened", color: "var(--chart-1)" },
            RadialSeries { key: "merged", label: "Merged", color: "var(--chart-3)" },
        ] hovered_index=hovered class="w-40 shrink-0" aria_label="Pull requests by hour of the day">
                <RadialBar />
                <RadialScrubber rest=ScrubberRest::Hidden />
            </RadialChart>
            <div>
                <p class="text-sm text-muted-foreground">{move || hovered.get().map_or("All day".to_string(), |hour| format!("{hour:02}:00 to {:02}:00", hour + 1))}</p>
                <p class="text-3xl font-semibold tabular-nums">{move || {
                    let count = |row: &Row| row.get("opened").unwrap_or(0.0) + row.get("merged").unwrap_or(0.0);
                    format!("{:.0}", hovered.get().and_then(|hour| data.get(hour)).map_or_else(|| data.iter().map(count).sum(), count))
                }}</p>
                <p class="text-sm text-muted-foreground">"pull requests"</p>
            </div>
        </div>
    }
}
// </radial-activity-card>

// <radial-storage-card>
fn radial_storage_card() -> impl IntoView {
    let data = Row::categories(&["Plan"], &[("photos", &[620.0]), ("video", &[480.0]), ("backups", &[240.0])]);
    view! {
        <div class="flex w-full max-w-md flex-col gap-2 rounded-xl border border-border p-5">
            <div class="flex items-baseline justify-between">
                <p class="text-sm font-medium">"Storage"</p>
                <p class="text-sm text-muted-foreground">"1,340 of 2,000 GB used"</p>
            </div>
            <RadialChart data=data orientation=RadialOrientation::Angular start_angle=-90.0 end_angle=90.0 fit_arc=true max_value=2000.0 inner_ratio=0.62 aspect_ratio="2 / 1" series=vec![
                RadialSeries { key: "photos", label: "Photos", color: "var(--chart-1)" },
                RadialSeries { key: "video", label: "Video", color: "var(--chart-3)" },
                RadialSeries { key: "backups", label: "Backups", color: "var(--chart-5)" },
            ] aria_label="1,340 of 2,000 gigabytes used, by content type">
                <RadialRingBar segment_gap=3.0 />
                <RadialLegend format_value=|value| format!("{value:.0} GB") />
            </RadialChart>
        </div>
    }
}
// </radial-storage-card>

// <radial-seasonal-card>
fn radial_seasonal_card() -> impl IntoView {
    // A week per row: the normal range, the records either side of it and this year's mean.
    let data: Vec<Row> = (0..52)
        .map(|week| {
            let season = (week as f64 / 52.0 * 6.283 - 2.0).sin();
            let mean = 14.5 + 4.2 * season + 1.3 * (week as f64 * 1.3).sin();
            Row::at(date(2026, 1, 1) + week as f64 * 7.0 * DAY, &[("mean", mean), ("low", 10.5 + 3.6 * season), ("high", 18.5 + 4.6 * season), ("record_low", 4.0 + 3.0 * season), ("record_high", 27.0 + 5.0 * season)])
        })
        .collect();
    let (hovered, weeks) = (RwSignal::new(None::<usize>), StoredValue::new(data.clone()));
    view! {
        <div class="flex w-full max-w-md items-center gap-5 rounded-xl border border-border p-5">
            <RadialChart data=data angle_type=AngleType::Time track_now=false min_value=-5.0 max_value=35.0 inner_ratio=0.25 hovered_index=hovered series=vec![RadialSeries { key: "mean", label: "Mean", color: "var(--chart-1)" }] class="w-40 shrink-0" aria_label="Weekly mean temperature through the year">
                <RadialArea data_key="high" base_data_key="low" color="var(--chart-2)" fill_opacity=0.25 stroke_width=0.0 />
                <RadialLine data_key="mean" />
                <RadialScrubber rest=ScrubberRest::Hidden />
            </RadialChart>
            <div>
                <p class="text-sm text-muted-foreground">{move || weeks.with_value(|weeks| hovered.get().and_then(|week| weeks.get(week)).map_or("Year so far".to_string(), |row| format!("Week of {}", row.name())))}</p>
                <p class="text-3xl font-semibold tabular-nums">{move || weeks.with_value(|weeks| {
                    let mean = hovered.get().and_then(|week| weeks.get(week)).and_then(|row| row.get("mean")).unwrap_or_else(|| weeks.iter().filter_map(|row| row.get("mean")).sum::<f64>() / weeks.len() as f64);
                    format!("{mean:.1}°")
                })}</p>
                <p class="text-sm text-muted-foreground">"mean temperature"</p>
            </div>
        </div>
    }
}
// </radial-seasonal-card>
