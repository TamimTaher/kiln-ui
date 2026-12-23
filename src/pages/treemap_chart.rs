use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::TreeNode;
use crate::ui::charts::{ChartTooltip, Status, compact};
use crate::ui::treemap_chart::{Tile, TreemapChart, TreemapLabels};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "treemap-chart",
    group: "Flow",
    title: "Treemap",
    icon: crate::icons::CHART_COLUMN,
    summary: "Shows what takes up the space in a cloud bill, a bundle or a portfolio. Cells are sized by value, and a click drills into a branch.",
    intro: "A treemap fills a rectangle with smaller ones, each as large as its share. `data` is the root node: a leaf has a value, a branch has children, and a branch's size is what its leaves add up to. `TreemapChart` does the tiling and the drawing, and colors each top-level branch. Both children are optional: without `TreemapLabels` the cells are bare, and without `ChartTooltip` hovering only dims the rest.",
    file: "src/ui/treemap_chart.rs",
    source: include_str!("../ui/treemap_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::chart_frame::TreeNode;
use crate::ui::charts::ChartTooltip;
use crate::ui::treemap_chart::{TreemapChart, TreemapLabels};

let data = TreeNode::branch(\"Disk\", vec![
    TreeNode::branch(\"Media\", vec![TreeNode::leaf(\"Photos\", 48.0), TreeNode::leaf(\"Video\", 31.0)]),
    TreeNode::leaf(\"Documents\", 12.0),
]);

view! {
    <TreemapChart data=data value_label=\"Stored\" aria_label=\"Disk use by folder\">
        <TreemapLabels />
        <ChartTooltip />
    </TreemapChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("drill", "Drilling down", "`depth` sets how many levels show at once, 2 unless you say otherwise. Deeper levels fold into their parent's cell until you click it; a button over the map goes back up. `on_drill_change` gets the path you are at, as child indices from the root, which this example writes under the chart. `drill_down=false` turns zooming off."),
        ("tiling", "Tiling and labels", "`tile` picks the layout: Squarify keeps cells close to square, Binary balances them, and SliceDice alternates rows and columns by level. `gap` and `radius` set the spacing and the corners. `TreemapLabels` with `show_headers=false` drops the branch headers for a flat look. Labels that don't fit their cell are left out, and `min_width` sets how much room one needs."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the tree is on its way and the map pulses a few placeholder blocks. Switch to Ready and the cells appear in the same box."),
    ],
    demo_source: include_str!("treemap_chart.rs"),
    render,
    api: &[
        (
            "TreemapChart",
            &[
                ("data", "Signal<TreeNode>", "required", "The root node."),
                ("depth", "usize", "2", "How many levels show at once. Deeper ones fold into their parent's cell."),
                ("gap", "f64", "3.0", "Pixels between cells."),
                ("radius", "f64", "6.0", "The cells' corner radius."),
                ("tile", "Tile", "Squarify", "Squarify, Binary or SliceDice."),
                ("colors", "Vec<&'static str>", "[]", "A color per top-level branch, in place of the theme's."),
                ("drill_down", "bool", "true", "Whether a click on a branch zooms into it."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value."),
                ("value_label", "&'static str", "\"Value\"", "What the tooltip calls the value."),
                ("on_drill_change", "Option<Callback<Vec<usize>>>", "None", "Runs with the path you are at, as child indices from the root: empty at the top."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "\"16 / 9\"", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container: its size."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "the chart's kind", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Option<Children>", "None", "`TreemapLabels` and a `ChartTooltip`."),
            ],
        ),
        (
            "TreemapLabels",
            &[
                ("show_values", "bool", "true", "Each cell's value under its name."),
                ("show_headers", "bool", "true", "A header strip naming each open branch."),
                ("min_width", "f64", "36.0", "The narrowest cell that still gets a label, in pixels."),
            ],
        ),
        (
            "TreeNode",
            &[
                ("name", "String", "required", "The node's name. Siblings need different ones."),
                ("value", "f64", "0.0", "A leaf's size. A branch's is what its leaves add up to."),
                ("color", "String", "\"\"", "A color or `url(#id)` for this node and everything under it."),
                ("children", "Vec<TreeNode>", "[]", "The nodes under it. `TreeNode::leaf(name, value)` and `TreeNode::branch(name, children)` build them."),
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

demos!(hero, drill, tiling, loading);

// <hero>
fn hero() -> impl IntoView {
    let data = TreeNode::branch("Cloud bill", vec![
        TreeNode::branch("Compute", vec![TreeNode::leaf("API servers", 4200.0), TreeNode::leaf("Workers", 2600.0), TreeNode::leaf("Batch jobs", 1400.0), TreeNode::leaf("CI runners", 900.0)]),
        TreeNode::branch("Storage", vec![TreeNode::leaf("Object store", 2100.0), TreeNode::leaf("Backups", 1300.0), TreeNode::leaf("Logs", 700.0)]),
        TreeNode::branch("Database", vec![TreeNode::leaf("Primary", 2400.0), TreeNode::leaf("Replicas", 1500.0), TreeNode::leaf("Cache", 600.0)]),
        TreeNode::branch("Network", vec![TreeNode::leaf("Egress", 1100.0), TreeNode::leaf("CDN", 800.0)]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Treemap"</CardTitle>
                <CardDescription>"This month's cloud bill"</CardDescription>
            </CardHeader>
            <CardContent>
                <TreemapChart data=data format_value=|value| format!("${}", compact(value)) value_label="Monthly cost" aria_label="This month's cloud bill by service">
                    <TreemapLabels />
                    <ChartTooltip />
                </TreemapChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <drill>
fn drill() -> impl IntoView {
    let data = TreeNode::branch("Cloud bill", vec![
        TreeNode::branch("Compute", vec![TreeNode::leaf("API servers", 4200.0), TreeNode::leaf("Workers", 2600.0), TreeNode::leaf("Batch jobs", 1400.0), TreeNode::leaf("CI runners", 900.0)]),
        TreeNode::branch("Storage", vec![TreeNode::leaf("Object store", 2100.0), TreeNode::leaf("Backups", 1300.0), TreeNode::leaf("Logs", 700.0)]),
        TreeNode::branch("Database", vec![TreeNode::leaf("Primary", 2400.0), TreeNode::leaf("Replicas", 1500.0), TreeNode::leaf("Cache", 600.0)]),
        TreeNode::branch("Network", vec![TreeNode::leaf("Egress", 1100.0), TreeNode::leaf("CDN", 800.0)]),
    ]);
    let at = RwSignal::new(Vec::<usize>::new());
    view! {
        <div class="w-full max-w-2xl rounded-xl border border-border p-5">
            <TreemapChart data=data depth=1 format_value=|value| format!("${}", compact(value)) value_label="Monthly cost" on_drill_change=Callback::new(move |path: Vec<usize>| at.set(path)) aria_label="Cloud bill; click a service to see inside it">
                <TreemapLabels />
                <ChartTooltip />
            </TreemapChart>
            <p class="mt-3 text-sm text-muted-foreground">{move || match at.get().first() {
                Some(index) => format!("Inside {}", ["Compute", "Storage", "Database", "Network"][*index]),
                None => "At the top: click a service".to_string(),
            }}</p>
        </div>
    }
}
// </drill>

// <tiling>
fn tiling() -> impl IntoView {
    let data = TreeNode::branch("Cloud bill", vec![
        TreeNode::branch("Compute", vec![TreeNode::leaf("API servers", 4200.0), TreeNode::leaf("Workers", 2600.0), TreeNode::leaf("Batch jobs", 1400.0), TreeNode::leaf("CI runners", 900.0)]),
        TreeNode::branch("Storage", vec![TreeNode::leaf("Object store", 2100.0), TreeNode::leaf("Backups", 1300.0), TreeNode::leaf("Logs", 700.0)]),
        TreeNode::branch("Database", vec![TreeNode::leaf("Primary", 2400.0), TreeNode::leaf("Replicas", 1500.0), TreeNode::leaf("Cache", 600.0)]),
        TreeNode::branch("Network", vec![TreeNode::leaf("Egress", 1100.0), TreeNode::leaf("CDN", 800.0)]),
    ]);
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-3">
            {[("Squarify", Tile::Squarify), ("Binary", Tile::Binary), ("Slice and dice", Tile::SliceDice)]
                .into_iter()
                .map(|(name, tile)| {
                    view! {
                        <div class="rounded-xl border border-border p-3">
                            <p class="mb-2 text-sm font-medium">{name}</p>
                            <TreemapChart data=data.clone() tile=tile gap=2.0 radius=3.0 aspect_ratio="1 / 1" drill_down=false aria_label=format!("Cloud bill, {name} tiling")>
                                <TreemapLabels show_headers=false show_values=false />
                            </TreemapChart>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </tiling>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let data = TreeNode::branch("Cloud bill", vec![
        TreeNode::branch("Compute", vec![TreeNode::leaf("API servers", 4200.0), TreeNode::leaf("Workers", 2600.0), TreeNode::leaf("Batch jobs", 1400.0), TreeNode::leaf("CI runners", 900.0)]),
        TreeNode::branch("Storage", vec![TreeNode::leaf("Object store", 2100.0), TreeNode::leaf("Backups", 1300.0), TreeNode::leaf("Logs", 700.0)]),
        TreeNode::branch("Database", vec![TreeNode::leaf("Primary", 2400.0), TreeNode::leaf("Replicas", 1500.0), TreeNode::leaf("Cache", 600.0)]),
        TreeNode::branch("Network", vec![TreeNode::leaf("Egress", 1100.0), TreeNode::leaf("CDN", 800.0)]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Cloud bill"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <TreemapChart data=data status=status loading_label="Loading" format_value=|value| format!("${}", compact(value)) value_label="Monthly cost" aria_label="This month's cloud bill">
                    <TreemapLabels />
                </TreemapChart>
            </CardContent>
        </Card>
    }
}
// </loading>
