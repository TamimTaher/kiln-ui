use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::sparkline_chart::{AreaSparkline, BarSparkline, Crosshair, LineSparkline};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "sparkline-chart",
    group: "Comparison",
    title: "Sparkline",
    icon: crate::icons::CHART_COLUMN,
    summary: "Small line, area and bar charts for table cells and stat cards. No axes and no tooltip: you read the hovered point from a signal and show it where you want.",
    intro: "A sparkline is a chart the size of a word. Three components, one per shape: `LineSparkline`, `AreaSparkline` and `BarSparkline`. None of them take children; the values, the colors and the hover are all props. With no `width` a sparkline fills its parent, and its height is 32 px unless you set it.",
    file: "src/ui/sparkline_chart.rs",
    source: include_str!("../ui/sparkline_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::sparkline_chart::{AreaSparkline, BarSparkline, LineSparkline, SparkFill};

let values = vec![420.0, 465.0, 398.0, 512.0, 447.0, 530.0, 561.0];

view! {
    <div class=\"grid w-48 gap-3\">
        <LineSparkline data=values.clone() end_dot=true />
        <AreaSparkline data=values.clone() fill=SparkFill::Solid />
        <BarSparkline data=values bar_radius=2.0 />
    </div>
}",
    a11y: "Each sparkline is announced as an image named by `aria_label`: say what it shows and which way it went, since a screen reader can't see the line. It takes no focus and has no keyboard hover, so never make the hovered value the only way to read a number. With reduced motion the entrance and the glide are skipped.",
    keys: &[],
    demos: &[
        ("hovered", "Showing the hovered value", "A sparkline has no tooltip. Keep the hovered index in a signal, pass it as `hover_index`, and render the value wherever it belongs, such as the card's big number. `on_hover_change` runs with the index too, and with `None` when the pointer leaves."),
        ("synced", "Synced rows", "Give several sparklines the same `hover_index` and they move as one: point at a day on any row and every crosshair goes to that day."),
        ("crosshair", "Crosshair styles", "`crosshair` is Dashed by default. Solid draws a plain line, Gradient one that fades at both ends, and None no line at all. `dot=false` hides the dot on the hovered point."),
        ("feel", "Hover feel", "The crosshair and the dot glide from point to point. Set `hover_transition` to false and they jump straight there, which suits a dense series where the glide would lag behind the pointer."),
        ("negative", "Negative values", "`BarSparkline` always includes zero, so losses hang below the baseline without extra props. `bar_gap` and `bar_radius` set the spacing and the corners."),
        ("tables", "Tables and grids", "Give a sparkline a fixed `width` in a table column and it skips measuring. Without one it fills its parent and follows it when the column resizes."),
        ("animation", "Animation", "A sparkline is wiped in from the left over `animation_duration`, 700 ms unless you say otherwise; `animate=false` draws it at once. With reduced motion turned on it is drawn at once whatever you pass."),
    ],
    demo_source: include_str!("sparkline_chart.rs"),
    render,
    api: &[
        (
            "LineSparkline, AreaSparkline, BarSparkline",
            &[
                ("data", "Signal<Vec<f64>>", "required", "The values, oldest first."),
                ("width", "Option<f64>", "None", "A fixed width in pixels. Left out, the sparkline fills its parent."),
                ("height", "f64", "32.0", "The height, in pixels."),
                ("color", "String", "var(--chart-1)", "The line's, the fill's or the bars' color."),
                ("stroke_width", "f64", "1.5", "The line's width."),
                ("curve", "Curve", "Monotone", "How a line runs between points."),
                ("end_dot", "bool", "false", "A dot on the latest point of a line or an area."),
                ("fill", "SparkFill", "Gradient", "How an area is filled: Gradient, or Solid."),
                ("fill_opacity", "f64", "0.3", "The fill's opacity."),
                ("bar_gap", "f64", "2.0", "Pixels between two bars."),
                ("bar_radius", "f64", "1.0", "The bars' corner radius."),
                ("inactive_opacity", "f64", "0.4", "The other bars' opacity while one is hovered."),
                ("padding", "f64", "3.0", "Room inside the box, so the line's width isn't clipped."),
                ("y_domain", "Option<(f64, f64)>", "None", "The value range, in place of the data's own."),
                ("crosshair", "Crosshair", "Dashed", "The line at the hovered point: Dashed, Solid, Gradient or None."),
                ("dot", "bool", "true", "A dot on the hovered point."),
                ("hover_transition", "bool", "true", "Whether the crosshair and the dot glide between points."),
                ("interactive", "bool", "true", "Whether the sparkline answers the pointer at all."),
                ("hover_index", "Option<RwSignal<Option<usize>>>", "None", "The hovered point, to read, to set, or to share between sparklines."),
                ("on_hover_change", "Option<Callback<Option<usize>>>", "None", "Runs with the hovered index, or `None` when the pointer leaves."),
                ("animate", "bool", "true", "Whether it is wiped in from the left on entry."),
                ("animation_duration", "f64", "700.0", "How long the entrance takes, in milliseconds."),
                ("aria_label", "String", "\"Sparkline\"", "The sparkline's name for screen readers."),
                ("class", "String", "\"\"", "Extra classes for the box."),
            ],
        ),
    ],
};

demos!(hero, hovered, synced, crosshair, feel, negative, tables, animation);

// <hero>
fn hero() -> impl IntoView {
    let values = Signal::stored(vec![421.0, 493.0, 514.0, 481.0, 387.0, 381.0, 394.0, 476.0, 486.0, 542.0, 482.0, 450.0, 407.0, 435.0, 466.0, 519.0, 549.0, 538.0, 457.0, 465.0, 427.0, 534.0, 530.0, 600.0]);
    view! {
        <div class="grid w-full max-w-sm gap-5 rounded-xl border border-border p-5">
            <div class="flex items-center justify-between gap-6">
                <span class="text-sm text-muted-foreground">"Line"</span>
                <LineSparkline data=values class="max-w-48" end_dot=true aria_label="Visitors, line" />
            </div>
            <div class="flex items-center justify-between gap-6">
                <span class="text-sm text-muted-foreground">"Area"</span>
                <AreaSparkline data=values class="max-w-48" aria_label="Visitors, area" />
            </div>
            <div class="flex items-center justify-between gap-6">
                <span class="text-sm text-muted-foreground">"Bar"</span>
                <BarSparkline data=values class="max-w-48" bar_radius=2.0 aria_label="Visitors, bars" />
            </div>
        </div>
    }
}
// </hero>

// <hovered>
fn hovered() -> impl IntoView {
    let values = &[421.0, 493.0, 514.0, 481.0, 387.0, 381.0, 394.0, 476.0, 486.0, 542.0, 482.0, 450.0, 407.0, 435.0, 466.0, 519.0, 549.0, 538.0, 457.0, 465.0, 427.0, 534.0, 530.0, 600.0];
    let hovered = RwSignal::new(None::<usize>);
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <p class="text-sm text-muted-foreground">{move || hovered.get().map_or("Visitors today".to_string(), |i| format!("{} days ago", values.len() - 1 - i))}</p>
            <p class="mb-3 text-3xl font-semibold tabular-nums">{move || format!("{:.0}", values[hovered.get().unwrap_or(values.len() - 1)])}</p>
            <AreaSparkline data=values.to_vec() height=48.0 hover_index=hovered aria_label="Visitors over the last 24 days" />
        </div>
    }
}
// </hovered>

// <synced>
fn synced() -> impl IntoView {
    let hovered = RwSignal::new(None::<usize>);
    let rows = vec![
        ("Sessions", vec![852.0, 919.0, 921.0, 872.0, 779.0, 767.0, 882.0, 926.0, 994.0, 831.0, 794.0, 784.0, 846.0, 957.0, 963.0, 951.0, 819.0, 827.0, 965.0, 1020.0]),
        ("Sign-ups", vec![89.0, 122.0, 113.0, 94.0, 86.0, 109.0, 111.0, 109.0, 87.0, 82.0, 114.0, 121.0, 121.0, 97.0, 98.0, 110.0, 130.0, 120.0, 101.0, 101.0]),
        ("Orders", vec![40.0, 48.0, 47.0, 49.0, 38.0, 31.0, 35.0, 42.0, 52.0, 51.0, 46.0, 38.0, 34.0, 42.0, 47.0, 59.0, 56.0, 57.0, 48.0, 35.0]),
    ];
    view! {
        <div class="w-full max-w-md divide-y divide-border rounded-xl border border-border">
            {rows
                .into_iter()
                .map(|(name, values)| {
                    let shown = values.clone();
                    view! {
                        <div class="flex items-center gap-4 px-4 py-3">
                            <span class="w-20 text-sm">{name}</span>
                            <LineSparkline data=values class="min-w-0 flex-1" hover_index=hovered aria_label=name />
                            <span class="w-12 text-right text-sm tabular-nums text-muted-foreground">{move || format!("{:.0}", shown[hovered.get().unwrap_or(shown.len() - 1)])}</span>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </synced>

// <crosshair>
fn crosshair() -> impl IntoView {
    let values = Signal::stored(vec![421.0, 493.0, 514.0, 481.0, 387.0, 381.0, 394.0, 476.0, 486.0, 542.0, 482.0, 450.0, 407.0, 435.0, 466.0, 519.0, 549.0, 538.0, 457.0, 465.0, 427.0, 534.0, 530.0, 600.0]);
    view! {
        <div class="grid w-full max-w-md gap-4 rounded-xl border border-border p-5">
            {[("Dashed", Crosshair::Dashed, true), ("Solid", Crosshair::Solid, true), ("Gradient", Crosshair::Gradient, true), ("None, no dot", Crosshair::None, false)]
                .into_iter()
                .map(|(name, style, dot)| {
                    view! {
                        <div class="flex items-center gap-4">
                            <span class="w-24 text-sm text-muted-foreground">{name}</span>
                            <LineSparkline data=values class="min-w-0 flex-1" height=36.0 crosshair=style dot=dot aria_label=name />
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </crosshair>

// <feel>
fn feel() -> impl IntoView {
    let values = Signal::stored(vec![421.0, 493.0, 514.0, 481.0, 387.0, 381.0, 394.0, 476.0, 486.0, 542.0, 482.0, 450.0, 407.0, 435.0, 466.0, 519.0, 549.0, 538.0, 457.0, 465.0, 427.0, 534.0, 530.0, 600.0]);
    view! {
        <div class="grid w-full max-w-md gap-4 rounded-xl border border-border p-5">
            <div class="flex items-center gap-4">
                <span class="w-24 text-sm text-muted-foreground">"Glide"</span>
                <LineSparkline data=values class="min-w-0 flex-1" height=36.0 aria_label="Glides between points" />
            </div>
            <div class="flex items-center gap-4">
                <span class="w-24 text-sm text-muted-foreground">"Jump"</span>
                <LineSparkline data=values class="min-w-0 flex-1" height=36.0 hover_transition=false aria_label="Jumps between points" />
            </div>
        </div>
    }
}
// </feel>

// <negative>
fn negative() -> impl IntoView {
    let values = vec![12.0, 18.0, -6.0, 9.0, -14.0, -9.0, 7.0, 21.0, 16.0, -3.0, -11.0, 5.0, 14.0, 19.0, -4.0, 23.0];
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <p class="mb-3 text-sm text-muted-foreground">"Net cash flow, last 16 weeks"</p>
            <BarSparkline data=values height=56.0 bar_gap=3.0 bar_radius=2.0 aria_label="Net cash flow over the last 16 weeks" />
        </div>
    }
}
// </negative>

// <tables>
fn tables() -> impl IntoView {
    let rows = vec![
        ("api", "42 ms", vec![923.0, 1078.0, 1109.0, 1167.0, 1070.0, 1007.0, 919.0, 778.0, 637.0, 649.0, 682.0, 833.0, 934.0, 983.0, 1073.0, 1143.0, 1101.0, 1043.0, 892.0, 771.0, 723.0, 703.0, 671.0, 834.0]),
        ("auth", "18 ms", vec![339.0, 375.0, 424.0, 385.0, 337.0, 253.0, 248.0, 253.0, 309.0, 375.0, 409.0, 389.0, 302.0, 251.0, 246.0, 220.0, 304.0, 367.0, 427.0, 391.0, 306.0, 236.0, 213.0, 258.0]),
        ("search", "96 ms", vec![508.0, 618.0, 654.0, 570.0, 444.0, 465.0, 525.0, 732.0, 761.0, 586.0, 488.0, 442.0, 639.0, 781.0, 742.0, 599.0, 430.0, 395.0, 590.0, 687.0, 683.0, 644.0, 460.0, 460.0]),
        ("billing", "61 ms", vec![122.0, 140.0, 153.0, 152.0, 137.0, 108.0, 104.0, 102.0, 87.0, 109.0, 110.0, 134.0, 149.0, 144.0, 134.0, 110.0, 97.0, 100.0, 105.0, 103.0, 128.0, 131.0, 149.0, 139.0]),
    ];
    view! {
        <table class="w-full max-w-lg text-sm">
            <thead>
                <tr class="border-b border-border text-left text-muted-foreground">
                    <th class="py-2 font-medium">"Service"</th>
                    <th class="py-2 font-medium">"Requests, 24h"</th>
                    <th class="py-2 text-right font-medium">"p50"</th>
                </tr>
            </thead>
            <tbody>
                {rows
                    .into_iter()
                    .map(|(name, latency, values)| {
                        view! {
                            <tr class="border-b border-border last:border-0">
                                <td class="py-2">{name}</td>
                                <td class="py-2"><LineSparkline data=values width=140.0 height=24.0 interactive=false aria_label=format!("{name} requests over 24 hours") /></td>
                                <td class="py-2 text-right tabular-nums">{latency}</td>
                            </tr>
                        }
                    })
                    .collect_view()}
            </tbody>
        </table>
    }
}
// </tables>

// <animation>
fn animation() -> impl IntoView {
    let values = Signal::stored(vec![421.0, 493.0, 514.0, 481.0, 387.0, 381.0, 394.0, 476.0, 486.0, 542.0, 482.0, 450.0, 407.0, 435.0, 466.0, 519.0, 549.0, 538.0, 457.0, 465.0, 427.0, 534.0, 530.0, 600.0]);
    let replay = RwSignal::new(0);
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 rounded-xl border border-border p-5">
            {move || {
                replay.track();
                view! {
                    <AreaSparkline data=values height=48.0 animation_duration=1800.0 aria_label="Visitors, drawn slowly" />
                    <BarSparkline data=values height=40.0 animate=false aria_label="Visitors, drawn at once" />
                }
            }}
            <Button variant=Variant::Outline size=Size::Sm class="self-start" on:click=move |_| replay.update(|n| *n += 1)>"Replay"</Button>
        </div>
    }
}
// </animation>
