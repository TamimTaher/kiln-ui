use crate::site::Doc;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider, palette};
use crate::ui::charts::ChartTooltip;
use crate::ui::radar_chart::{RadarArea, RadarAxis, RadarChart, RadarGrid, RadarLabels, RadarSeries};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "radar-chart",
    group: "Radial",
    title: "Radar Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Compare a few profiles on the same measures, one polygon each. Hovering a shape highlights it, and the grid, spokes and labels are parts you can leave out.",
    intro: "A radar chart puts several measures on spokes around a center, so each profile becomes a shape you can compare at a glance. `metrics` lists the spokes, clockwise from 12 o'clock, and each series has a label and a score per metric. The scale is fixed at 0 to 100 and values outside it are clamped, so convert yours to scores first. Each part is a child you include or leave out, drawn in the order you write them.",
    file: "src/ui/radar_chart.rs",
    source: include_str!("../ui/radar_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::radar_chart::{RadarArea, RadarAxis, RadarChart, RadarGrid, RadarLabels, RadarSeries};

let data = vec![
    RadarSeries::new(\"Spring launch\", &[(\"Reach\", 82.0), (\"Clicks\", 64.0), (\"Sign-ups\", 71.0)]),
    RadarSeries::new(\"Summer sale\", &[(\"Reach\", 58.0), (\"Clicks\", 79.0), (\"Sign-ups\", 52.0)]),
];

view! {
    <RadarChart data=data metrics=vec![\"Reach\", \"Clicks\", \"Sign-ups\"] class=\"max-w-sm\" aria_label=\"Two campaigns compared\">
        <RadarGrid />
        <RadarAxis />
        <RadarLabels />
        <RadarArea index=0 />
        <RadarArea index=1 color=\"var(--chart-3)\" />
    </RadarChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("hover", "Hover and highlight", "The pointer picks the polygon under it. That series grows a little and fills in more strongly while the others fade, and `show_glow` on its `RadarArea` adds a soft shadow in its color. `hovered_index` makes the hover yours to read, so you can name the hovered series outside the chart, as this one does under it. `RadarLabels` with `interactive` dims the metric names and prints the hovered series' scores beside them."),
        ("legend", "With a legend", "Inside a `ChartLegendHoverProvider` a `ChartLegend` shares the chart's hover, so a row and its polygon light up together from either side. Its items are yours to compute: here, each campaign's average score."),
        ("grid", "Grid rings and spokes", "`levels` sets the number of grid rings, 5 unless you say otherwise, each an equal step of the 0 to 100 scale; pick a count that divides 100 evenly, or pass `show_labels=false` to `RadarGrid`. Leave out `RadarAxis` to drop the spokes, and `RadarGrid` as well for a polygon with only its labels."),
        ("fills", "Fills, outlines and dots", "Each `RadarArea` draws a fill, an outline and a dot on every value. `show_stroke=false` and `show_points=false` take away the last two, which keeps two overlapping series easy to tell apart."),
    ],
    demo_source: include_str!("radar_chart.rs"),
    render,
    api: &[
        (
            "RadarChart",
            &[
                ("data", "Signal<Vec<RadarSeries>>", "required", "The profiles: a label and a score from 0 to 100 per metric."),
                ("metrics", "Vec<&'static str>", "required", "The spokes, clockwise from 12 o'clock."),
                ("levels", "usize", "5", "How many grid rings, each an equal step of the scale."),
                ("margin", "f64", "44.0", "Room around the polygon for the metric names, in pixels."),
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
                ("children", "Children", "required", "The grid, the spokes, the labels and the series, in the order to draw them."),
            ],
        ),
        (
            "RadarGrid",
            &[
                ("show_labels", "bool", "true", "The rings' values along the first spoke."),
                ("stroke", "&'static str", "var(--border)", "The rings' color."),
                ("stroke_opacity", "f64", "1.0", "The rings' opacity."),
                ("shape", "RadarGridShape", "Polygon", "Draws polygon rings or concentric circles."),
                ("fill", "&'static str", "none", "Paints the outer grid shape behind the profiles."),
                ("fill_opacity", "f64", "1.0", "Opacity of the grid fill."),
            ],
        ),
        (
            "RadarAxis",
            &[
                ("stroke", "&'static str", "var(--border)", "The spokes' color."),
                ("stroke_opacity", "f64", "1.0", "The spokes' opacity."),
            ],
        ),
        (
            "RadarLabels",
            &[
                ("offset", "f64", "14.0", "Pixels between the outer ring and a name."),
                ("interactive", "bool", "false", "Dims the names while a series is hovered and prints its scores beside them."),
                ("show_series_values", "bool", "false", "Prints all profile values above each metric."),
            ],
        ),
        (
            "RadarArea",
            &[
                ("index", "usize", "required", "Which item of the data it draws."),
                ("color", "Option<String>", "the theme color for its index", "The series' color."),
                ("show_points", "bool", "true", "A dot on every value."),
                ("show_stroke", "bool", "true", "The outline."),
                ("fill_opacity", "f64", "0.22", "Opacity of the profile fill. Use zero for an outline-only profile."),
                ("show_glow", "bool", "false", "A soft shadow in its color while it is hovered."),
            ],
        ),
        (
            "ChartLegend",
            &[
                ("items", "Vec<(String, String)>", "required", "Each row's label and color, in the chart's order."),
                ("values", "Vec<String>", "[]", "A value to print after each label."),
                ("vertical", "bool", "false", "One row per line instead of a wrapping row."),
                ("class", "String", "\"\"", "Extra classes for the list."),
            ],
        ),
        (
            "ChartLegendHoverProvider",
            &[
                ("hover", "Option<RwSignal<Option<usize>>>", "None", "The shared index, to read or set it yourself."),
                ("children", "Children", "required", "The chart and its legend."),
            ],
        ),
        (
            "ChartTooltip",
            &[
                ("show_date_pill", "bool", "true", "The hovered row's name in a pill on the x axis."),
                ("show_crosshair", "bool", "true", "The line, or on a bar chart the band, at the hovered row."),
                ("show_dots", "bool", "true", "A dot on each series at the hovered row."),
                ("dot_variant", "DotVariant", "Dot", "Dot fills the dot with the series' color; Ring outlines it."),
                ("dot_size", "f64", "4.0", "The dots' radius."),
                ("indicator_color", "String", "var(--chart-crosshair)", "The crosshair's color."),
                ("indicator_dasharray", "&'static str", "\"\"", "The crosshair's dash pattern."),
                ("indicator_to_point", "bool", "false", "Stops the crosshair at the highest dot instead of the top of the plot."),
                ("content", "Option<Callback<(Row, usize), AnyView>>", "None", "The panel's whole contents, from the hovered row and its index."),
                ("rows", "Option<Callback<Row, Vec<TooltipRow>>>", "None", "The panel's rows, in place of one per series."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value in the panel."),
                ("date_labels", "Vec<String>", "[]", "The pill's and the panel's title per row, in place of the rows' own."),
                ("pinnable", "bool", "false", "A click pins the panel on the hovered row until the next click."),
                ("animation_duration", "f64", "100.0", "How long the panel takes to glide to the next row, in milliseconds; 0 jumps."),
                ("class", "String", "\"\"", "Extra classes for the panel."),
            ],
        ),
    ],
};

demos!(hero, hover, legend, grid, fills);

// <hero>
fn hero() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Spring launch", &[("Reach", 82.0), ("Clicks", 64.0), ("Sign-ups", 71.0), ("Retention", 48.0), ("Revenue", 59.0), ("Referrals", 36.0)]),
        RadarSeries::new("Summer sale", &[("Reach", 58.0), ("Clicks", 79.0), ("Sign-ups", 52.0), ("Retention", 67.0), ("Revenue", 84.0), ("Referrals", 61.0)]),
    ];
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Radar Chart"</CardTitle>
                <CardDescription>"Two campaigns, six measures"</CardDescription>
            </CardHeader>
            <CardContent>
                <RadarChart data=data metrics=vec!["Reach", "Clicks", "Sign-ups", "Retention", "Revenue", "Referrals"] class="mx-auto max-w-80" aria_label="Two campaigns compared on six measures">
                    <RadarGrid />
                    <RadarAxis />
                    <RadarLabels />
                    <RadarArea index=0 />
                    <RadarArea index=1 color="var(--chart-3)" />
                    <ChartTooltip />
                </RadarChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <hover>
fn hover() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Spring launch", &[("Reach", 82.0), ("Clicks", 64.0), ("Sign-ups", 71.0), ("Retention", 48.0), ("Revenue", 59.0), ("Referrals", 36.0)]),
        RadarSeries::new("Summer sale", &[("Reach", 58.0), ("Clicks", 79.0), ("Sign-ups", 52.0), ("Retention", 67.0), ("Revenue", 84.0), ("Referrals", 61.0)]),
    ];
    let hovered = RwSignal::new(None::<usize>);
    view! {
        <div class="flex w-full max-w-md flex-col items-center gap-2 rounded-xl border border-border p-5">
            <RadarChart data=data metrics=vec!["Reach", "Clicks", "Sign-ups", "Retention", "Revenue", "Referrals"] hovered_index=hovered class="max-w-80" aria_label="Two campaigns compared on six measures">
                <RadarGrid show_labels=false />
                <RadarAxis />
                <RadarLabels interactive=true />
                <RadarArea index=0 show_glow=true />
                <RadarArea index=1 color="var(--chart-3)" show_glow=true />
            </RadarChart>
            <p class="text-sm text-muted-foreground">{move || match hovered.get() {
                Some(0) => "Spring launch",
                Some(_) => "Summer sale",
                None => "Hover a shape",
            }}</p>
        </div>
    }
}
// </hover>

// <legend>
fn legend() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Spring launch", &[("Reach", 82.0), ("Clicks", 64.0), ("Sign-ups", 71.0), ("Retention", 48.0), ("Revenue", 59.0), ("Referrals", 36.0)]),
        RadarSeries::new("Summer sale", &[("Reach", 58.0), ("Clicks", 79.0), ("Sign-ups", 52.0), ("Retention", 67.0), ("Revenue", 84.0), ("Referrals", 61.0)]),
    ];
    view! {
        <ChartLegendHoverProvider>
            <div class="flex w-full max-w-md flex-col items-center gap-3 rounded-xl border border-border p-5">
                <RadarChart data=data.clone() metrics=vec!["Reach", "Clicks", "Sign-ups", "Retention", "Revenue", "Referrals"] class="max-w-80" aria_label="Two campaigns compared on six measures">
                    <RadarGrid />
                    <RadarAxis />
                    <RadarLabels />
                    <RadarArea index=0 />
                    <RadarArea index=1 color="var(--chart-3)" />
                </RadarChart>
                <ChartLegend
                    items=data.iter().enumerate().map(|(i, series)| (series.label.clone(), if i == 0 { palette(0) } else { "var(--chart-3)".to_string() })).collect()
                    values=data.iter().map(|series| format!("avg {:.0}", series.values.iter().map(|value| value.1).sum::<f64>() / series.values.len() as f64)).collect()
                />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </legend>

// <grid>
fn grid() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Spring launch", &[("Reach", 82.0), ("Clicks", 64.0), ("Sign-ups", 71.0), ("Retention", 48.0), ("Revenue", 59.0), ("Referrals", 36.0)]),
        RadarSeries::new("Summer sale", &[("Reach", 58.0), ("Clicks", 79.0), ("Sign-ups", 52.0), ("Retention", 67.0), ("Revenue", 84.0), ("Referrals", 61.0)]),
    ];
    view! {
        <div class="grid w-full max-w-2xl gap-4 sm:grid-cols-2">
            <div class="rounded-xl border border-border p-4">
                <p class="mb-1 text-sm font-medium">"Four rings, no spokes"</p>
                <RadarChart data=data.clone() metrics=vec!["Reach", "Clicks", "Sign-ups", "Retention", "Revenue", "Referrals"] levels=4 aria_label="Skills profile with four grid rings">
                    <RadarGrid />
                    <RadarLabels />
                    <RadarArea index=0 />
                </RadarChart>
            </div>
            <div class="rounded-xl border border-border p-4">
                <p class="mb-1 text-sm font-medium">"Labels only"</p>
                <RadarChart data=data metrics=vec!["Reach", "Clicks", "Sign-ups", "Retention", "Revenue", "Referrals"] aria_label="Skills profile with no grid">
                    <RadarLabels />
                    <RadarArea index=0 />
                </RadarChart>
            </div>
        </div>
    }
}
// </grid>

// <fills>
fn fills() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Spring launch", &[("Reach", 82.0), ("Clicks", 64.0), ("Sign-ups", 71.0), ("Retention", 48.0), ("Revenue", 59.0), ("Referrals", 36.0)]),
        RadarSeries::new("Summer sale", &[("Reach", 58.0), ("Clicks", 79.0), ("Sign-ups", 52.0), ("Retention", 67.0), ("Revenue", 84.0), ("Referrals", 61.0)]),
    ];
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Two campaigns"</CardTitle>
                <CardDescription>"One with dots and an outline, one a plain fill"</CardDescription>
            </CardHeader>
            <CardContent>
                <RadarChart data=data metrics=vec!["Reach", "Clicks", "Sign-ups", "Retention", "Revenue", "Referrals"] class="mx-auto max-w-80" aria_label="Two campaigns, one outlined and one filled">
                    <RadarGrid show_labels=false />
                    <RadarAxis />
                    <RadarLabels />
                    <RadarArea index=1 color="var(--chart-3)" show_points=false show_stroke=false />
                    <RadarArea index=0 />
                </RadarChart>
            </CardContent>
        </Card>
    }
}
// </fills>
