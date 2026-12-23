use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{DAY, Row, date};
use crate::ui::radial_chart::{AngleType, RadialArea, RadialAxis, RadialBar, RadialCenter, RadialChart, RadialDotBar, RadialLegend, RadialLine, RadialOrientation, RadialRingBar, RadialScrubber, RadialSeries, ScrubberRest};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "radial-chart",
    group: "Radial",
    title: "Radial Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Daily rhythms, categories and seasonal data around a circle, drawn as dots, bars, lines or areas. The center reads out whichever bin the pointer is on.",
    intro: "A radial chart bends the x axis into a circle, which suits anything that repeats: the hours of a day, the months of a year. Pass one row per bin, clockwise, and the `series` to draw. `RadialChart` measures itself and owns the scales; the layers draw in the order you write them, `RadialCenter` sits in the hole and `RadialLegend` goes under the chart. The default angle is a 24-hour clock, so 24 rows are hours and 96 are quarter hours.",
    file: "src/ui/radial_chart.rs",
    source: include_str!("../ui/radial_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::Row;
use crate::ui::radial_chart::{RadialAxis, RadialBar, RadialCenter, RadialChart, RadialLegend, RadialScrubber, RadialSeries};

// One row per hour, from midnight.
let data: Vec<Row> = (0..24).map(|hour| Row::named(\"\", &[(\"opened\", (hour % 7 + 2) as f64)])).collect();
let series = vec![RadialSeries { key: \"opened\", label: \"Opened\", color: \"var(--chart-1)\" }];

view! {
    <RadialChart data=data series=series class=\"max-w-sm\" aria_label=\"Pull requests by hour\">
        <RadialAxis />
        <RadialBar />
        <RadialScrubber />
        <RadialCenter default_label=\"Pull requests today\" />
        <RadialLegend />
    </RadialChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("angles", "Clock, categories or dates", "`angle_type` says what the angle means. Clock, the default, spreads the rows over 24 hours and labels 00, 06, 12 and 18. Band gives each row an equal slice labeled with its name, and Time reads a date from each row and labels the months. When band labels crowd, `label_every=2` on `RadialAxis` keeps every other one."),
        ("today", "Today so far", "A clock chart tracks now: the rows after the last one with data are the future. Name a comparison key in `ghost_data_key` and those bins show it dimmed, here yesterday's count for the rest of today. `RadialScrubber` rests on now and swings to the hovered bin; pass `rest` as Hidden to show it only on hover, or `track_now=false` to the chart to treat every row as past."),
        ("arcs", "Half circles and progress rings", "`start_angle` and `end_angle` are in degrees, 0 at 12 o'clock, unlike the ring chart's radians. -90 to 90 is the top half, and `fit_arc` crops the chart to the arc, so a half circle is about twice as wide as it is tall. With `orientation` set to Angular, each row becomes a ring and its values sweep along the arc: draw it with `RadialRingBar`, and space stacked series with `segment_gap`."),
        ("lines", "Lines, areas and ranges", "`RadialLine` draws one key; a key that isn't a series, such as last year's values, makes a comparison line, and `dash` makes it dashed. `RadialArea` stacks every series by default. Give it a `data_key` and a `base_data_key` and it fills between the two instead, a record low and high for instance. For values that don't start at zero, set `min_value` on the chart."),
        ("dots", "Dots and patterns", "`RadialDotBar` draws each column as rows of dots, 14 of them by default. `hollow` draws a series' dots as rings, so two series read apart without a second color, and `annotations` puts a callout past a bin's tip."),
        ("numbers", "Numbers beside the chart", "`hovered_index` makes the hover yours to read, so numbers next to the chart can follow it. A small clock in a card reads better without the resting scrubber, so pass it `rest` as Hidden."),
        ("animation", "Animation", "The layers fade in over `animation_duration`, 900 ms unless you say otherwise; 0 skips the entrance. New data redraws in place without replaying it. With reduced motion turned on the chart is drawn at once."),
    ],
    demo_source: include_str!("radial_chart.rs"),
    render,
    api: &[
        (
            "RadialChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "One row per bin, clockwise."),
                ("series", "Vec<RadialSeries>", "required", "The series to draw: a `key`, a `label` and a `color` each."),
                ("angle_type", "AngleType", "Clock", "Clock spreads the rows over 24 hours; Band labels each row with its name; Time labels the months of dated rows."),
                ("orientation", "RadialOrientation", "Radial", "Angular makes each row a ring, for `RadialRingBar`."),
                ("start_angle", "f64", "0.0", "Where the circle starts, in degrees clockwise from 12 o'clock."),
                ("end_angle", "f64", "360.0", "Where it ends."),
                ("fit_arc", "bool", "false", "Crops the chart to its arc, so a half circle is twice as wide as tall."),
                ("track_now", "bool", "true", "Treats the rows after the last one with data as the future."),
                ("now_index", "Option<usize>", "None", "The row that is now, in place of the last one with data."),
                ("max_value", "Option<f64>", "None", "The value at the outer edge. Left out, it is the largest row's total."),
                ("min_value", "Option<f64>", "None", "The value at the inner edge, in place of zero."),
                ("inner_ratio", "f64", "0.36", "The hole's radius, as a share of the chart's."),
                ("hovered_index", "Option<RwSignal<Option<usize>>>", "None", "The hovered item, to read, to set, or to share with a legend."),
                ("on_hover_change", "Option<Callback<Option<usize>>>", "None", "Runs when the hovered item changes."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "\"1 / 1\"", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container: its size."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "the chart's kind", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Children", "required", "The layers, in the order to draw them."),
            ],
        ),
        (
            "RadialAxis",
            &[
                ("show_circle", "bool", "true", "The circle around the hole."),
                ("labels", "Vec<&'static str>", "[]", "Labels to print around the circle in place of the angle's own."),
                ("label_every", "usize", "1", "Keeps every nth band label."),
                ("value_ticks", "Vec<f64>", "[]", "Values to draw a ring at."),
                ("show_value_labels", "bool", "true", "Numbers on the value rings."),
                ("stroke", "&'static str", "var(--border)", "The circles' color."),
            ],
        ),
        (
            "RadialBar",
            &[
                ("ghost_data_key", "&'static str", "\"\"", "A comparison key drawn dimmed in the bins after now."),
                ("ghost_opacity", "f64", "0.25", "The comparison bars' opacity."),
                ("pad_angle", "f64", "1.2", "The gap between two bars, in degrees."),
                ("corner_radius", "f64", "2.0", "Rounds the bars."),
                ("stack_gap", "f64", "1.0", "Pixels between the segments of a stack."),
                ("faded_opacity", "f64", "0.35", "The other bins' opacity while one is hovered."),
            ],
        ),
        (
            "RadialDotBar",
            &[
                ("ghost_data_key", "&'static str", "\"\"", "A comparison key drawn dimmed in the bins after now."),
                ("ghost_opacity", "f64", "0.3", "The comparison dots' opacity."),
                ("rows", "usize", "14", "How many dots a full column has."),
                ("dot_size", "Option<f64>", "None", "The dots' radius. Left out, it follows the chart's size."),
                ("hollow", "Vec<&'static str>", "[]", "The keys whose dots are drawn as rings instead of filled."),
                ("annotations", "Vec<(usize, &'static str)>", "[]", "A callout past a bin's tip: the bin's index and what to say."),
                ("faded_opacity", "f64", "0.35", "The other bins' opacity while one is hovered."),
            ],
        ),
        (
            "RadialRingBar",
            &[
                ("max_value", "Option<f64>", "the chart's", "The value that fills a ring."),
                ("segment_gap", "f64", "2.0", "The gap between stacked series, in degrees."),
                ("track", "bool", "true", "A faint ring behind each row."),
                ("track_opacity", "f64", "0.14", "The track's opacity."),
                ("faded_opacity", "f64", "0.35", "The other rings' opacity while one is hovered."),
                ("row_color", "Option<Callback<Row, String>>", "None", "Colors each ring from its row."),
                ("show_labels", "bool", "false", "Writes each category near the start of its ring."),
                ("rounded", "bool", "true", "Rounds the ends of bars and tracks."),
            ],
        ),
        (
            "RadialGrid",
            &[
                ("positions", "Vec<f64>", "[0, 0.25, 0.5, 0.75, 1]", "Ring positions as fractions of the depth from the hole to the outer edge."),
                ("stroke", "&'static str", "var(--border)", "The color of the guide rings."),
                ("band_fill", "Option<&'static str>", "None", "Paints a band between the innermost and outermost guides."),
            ],
        ),
        (
            "RadialLine",
            &[
                ("data_key", "&'static str", "required", "The key it draws: a series, or any other field of the rows."),
                ("stroke", "&'static str", "var(--chart-1)", "The line's color."),
                ("stroke_width", "f64", "2.0", "The line's width."),
                ("dash", "&'static str", "\"\"", "A dash pattern, such as \"4 4\"."),
                ("show_markers", "bool", "false", "A dot on every bin."),
            ],
        ),
        (
            "RadialArea",
            &[
                ("data_key", "&'static str", "\"\"", "The key of the area's outer edge. Left out, every series is stacked."),
                ("base_data_key", "&'static str", "\"\"", "The key of the area's inner edge, for a range such as a low and a high."),
                ("color", "&'static str", "var(--chart-1)", "The color of a single area. Stacked areas take their series' colors."),
                ("fill_opacity", "f64", "0.3", "The fill's opacity."),
                ("stroke_width", "f64", "1.5", "The outline's width."),
            ],
        ),
        (
            "RadialScrubber",
            &[
                ("rest", "ScrubberRest", "Visible", "Visible rests on now; Hidden shows the hand only on hover."),
                ("color", "&'static str", "var(--foreground)", "The hand's color."),
                ("show_dot", "bool", "true", "A dot at the hand's tip."),
            ],
        ),
        (
            "RadialCenter",
            &[
                ("default_label", "String", "\"Total\"", "What the middle says under the total."),
                ("prefix", "String", "\"\"", "Text before the number."),
                ("suffix", "String", "\"\"", "Text after the number."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints the number."),
            ],
        ),
        (
            "RadialLegend",
            &[
                ("show_values", "bool", "true", "The hovered bin's value beside each name."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value."),
            ],
        ),
    ],
};

demos!(hero, angles, today, arcs, lines, dots, numbers, animation);

// <hero>
fn hero() -> impl IntoView {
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
// </hero>

// <angles>
fn angles() -> impl IntoView {
    let week = Row::categories(&["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"], &[("orders", &[310.0, 342.0, 365.0, 351.0, 420.0, 268.0, 214.0])]);
    let year: Vec<Row> = (0..52).map(|week| Row::at(date(2026, 1, 1) + week as f64 * 7.0 * DAY, &[("rain", 22.0 + 16.0 * (week as f64 / 52.0 * 6.283 + 1.2).sin() + 6.0 * (week as f64 * 1.9).cos())])).collect();
    view! {
        <div class="grid w-full max-w-2xl gap-4 sm:grid-cols-2">
            <div class="rounded-xl border border-border p-4">
                <p class="mb-1 text-sm font-medium">"Band: orders by weekday"</p>
                <RadialChart data=week angle_type=AngleType::Band series=vec![RadialSeries { key: "orders", label: "Orders", color: "var(--chart-1)" }] aria_label="Orders by weekday">
                    <RadialAxis />
                    <RadialBar pad_angle=4.0 corner_radius=4.0 />
                    <RadialCenter default_label="Orders" />
                </RadialChart>
            </div>
            <div class="rounded-xl border border-border p-4">
                <p class="mb-1 text-sm font-medium">"Time: rainfall through a year"</p>
                <RadialChart data=year angle_type=AngleType::Time track_now=false series=vec![RadialSeries { key: "rain", label: "Rain (mm)", color: "var(--chart-3)" }] aria_label="Weekly rainfall through a year">
                    <RadialAxis />
                    <RadialBar pad_angle=0.6 corner_radius=1.0 />
                    <RadialCenter default_label="mm this year" />
                </RadialChart>
            </div>
        </div>
    }
}
// </angles>

// <today>
fn today() -> impl IntoView {
    let (opened, merged, yesterday): (&[f64], &[f64], &[f64]) = (&[3.0, 1.0, 4.0, 2.0, 4.0, 5.0, 5.0, 5.0, 9.0, 8.0, 14.0, 15.0, 14.0, 15.0, 16.0], &[5.0, 3.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0, 4.0, 5.0, 7.0, 9.0, 9.0, 8.0], &[5.0, 5.0, 6.0, 4.0, 4.0, 5.0, 6.0, 11.0, 14.0, 16.0, 19.0, 21.0, 24.0, 24.0, 30.0, 29.0, 24.0, 24.0, 24.0, 20.0, 16.0, 16.0, 14.0, 12.0]);
    let data: Vec<Row> = (0..24)
        .map(|hour| {
            let row = Row::named("", &[("yesterday", yesterday[hour])]);
            // The hours still to come have no values of their own.
            if hour < opened.len() { row.with("opened", opened[hour]).with("merged", merged[hour]) } else { row }
        })
        .collect();
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Pull requests today"</CardTitle>
                <CardDescription>"It is two in the afternoon; the rest is yesterday"</CardDescription>
            </CardHeader>
            <CardContent>
                <RadialChart data=data series=vec![
                    RadialSeries { key: "opened", label: "Opened", color: "var(--chart-1)" },
                    RadialSeries { key: "merged", label: "Merged", color: "var(--chart-3)" },
                ] class="mx-auto max-w-80" aria_label="Pull requests so far today, with yesterday's for the hours to come">
                    <RadialAxis />
                    <RadialBar ghost_data_key="yesterday" corner_radius=3.0 />
                    <RadialScrubber />
                    <RadialCenter default_label="So far today" />
                    <RadialLegend />
                </RadialChart>
            </CardContent>
        </Card>
    }
}
// </today>

// <arcs>
fn arcs() -> impl IntoView {
    let months = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[("sales", &[42.0, 51.0, 47.0, 63.0, 58.0, 71.0, 66.0, 79.0])]);
    let teams = Row::categories(&["Web", "Mobile", "Data", "Infra"], &[("done", &[62.0, 48.0, 71.0, 39.0]), ("review", &[18.0, 27.0, 9.0, 22.0])]);
    view! {
        <div class="grid w-full max-w-2xl gap-4 sm:grid-cols-2">
            <div class="rounded-xl border border-border p-4">
                <p class="mb-1 text-sm font-medium">"A half circle of months"</p>
                <RadialChart data=months angle_type=AngleType::Band start_angle=-90.0 end_angle=90.0 fit_arc=true aspect_ratio="2 / 1" series=vec![RadialSeries { key: "sales", label: "Sales", color: "var(--chart-1)" }] aria_label="Sales by month on a half circle">
                    <RadialAxis />
                    <RadialBar pad_angle=2.0 corner_radius=3.0 />
                </RadialChart>
            </div>
            <div class="rounded-xl border border-border p-4">
                <p class="mb-1 text-sm font-medium">"Rings: done and in review, per team"</p>
                <RadialChart data=teams orientation=RadialOrientation::Angular start_angle=0.0 end_angle=270.0 max_value=100.0 inner_ratio=0.3 series=vec![RadialSeries { key: "done", label: "Done", color: "var(--chart-1)" }, RadialSeries { key: "review", label: "In review", color: "var(--chart-4)" }] aria_label="Share of work done and in review per team">
                    <RadialRingBar segment_gap=3.0 />
                    <RadialCenter default_label="Points" />
                    <RadialLegend />
                </RadialChart>
            </div>
        </div>
    }
}
// </arcs>

// <lines>
fn lines() -> impl IntoView {
    let data = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"], &[
        ("low", &[-8.0, -6.0, -2.0, 2.0, 7.0, 11.0, 13.0, 12.0, 8.0, 3.0, -2.0, -6.0]),
        ("high", &[9.0, 12.0, 17.0, 22.0, 27.0, 31.0, 33.0, 32.0, 28.0, 21.0, 14.0, 10.0]),
        ("mean", &[1.0, 3.0, 7.0, 12.0, 17.0, 21.0, 24.0, 23.0, 18.0, 12.0, 6.0, 2.0]),
        ("last", &[-1.0, 1.0, 6.0, 10.0, 16.0, 22.0, 22.0, 24.0, 17.0, 10.0, 5.0, 0.0]),
    ]);
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Temperature through the year"</CardTitle>
                <CardDescription>"The record range, this year and last"</CardDescription>
            </CardHeader>
            <CardContent>
                <RadialChart data=data angle_type=AngleType::Band track_now=false min_value=-10.0 max_value=35.0 inner_ratio=0.2 series=vec![RadialSeries { key: "mean", label: "This year", color: "var(--chart-1)" }] class="mx-auto max-w-80" aria_label="Monthly mean temperature inside its record range, with last year's as a dashed line">
                    <RadialAxis value_ticks=vec![0.0, 20.0] />
                    <RadialArea data_key="high" base_data_key="low" color="var(--chart-2)" fill_opacity=0.2 stroke_width=0.0 />
                    <RadialLine data_key="last" stroke="var(--muted-foreground)" dash="4 4" />
                    <RadialLine data_key="mean" show_markers=true />
                    <RadialLegend />
                </RadialChart>
            </CardContent>
        </Card>
    }
}
// </lines>

// <dots>
fn dots() -> impl IntoView {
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
// </dots>

// <numbers>
fn numbers() -> impl IntoView {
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
// </numbers>

// <animation>
fn animation() -> impl IntoView {
    let (replay, scale) = (RwSignal::new(0), RwSignal::new(1.0));
    let rows = Signal::derive(move || {
        (0..24)
            .map(|hour| {
                let busy = (1.0 + ((hour as f64 - 14.0) / 24.0 * 6.283).cos()) * 7.0 * scale.get();
                Row::named("", &[("opened", busy.round()), ("merged", (busy * 0.6).round())])
            })
            .collect::<Vec<Row>>()
    });
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Pull requests by hour"</CardTitle>
                <CardDescription>"A slow entrance, and new data without one"</CardDescription>
                <CardAction>
                    <div class="flex gap-2">
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| replay.update(|n| *n += 1)>"Replay"</Button>
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| scale.update(|n| *n = if *n > 1.0 { 1.0 } else { 1.8 })>"New data"</Button>
                    </div>
                </CardAction>
            </CardHeader>
            <CardContent>
                {move || {
                    replay.track();
                    view! {
                        <RadialChart data=rows series=vec![
                            RadialSeries { key: "opened", label: "Opened", color: "var(--chart-1)" },
                            RadialSeries { key: "merged", label: "Merged", color: "var(--chart-3)" },
                        ] animation_duration=2400.0 class="mx-auto max-w-72" aria_label="Pull requests by hour of the day">
                            <RadialAxis />
                            <RadialBar />
                            <RadialCenter default_label="Pull requests" />
                        </RadialChart>
                    }
                }}
            </CardContent>
        </Card>
    }
}
// </animation>
