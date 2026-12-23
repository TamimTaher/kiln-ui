//! Examples of Sparkline: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::charts::{Curve, format_number};
use crate::ui::sparkline_chart::{AreaSparkline, BarSparkline, Crosshair, LineSparkline, SparkFill};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "sparkline-chart",
    title: "Sparkline",
    summary: "Small charts for table cells and stat cards: lines, areas and bars, hovered values, crosshair styles, synced rows, ranges and dense grids.",
    examples: &[
        ("sparkline-default", "Sparklines", "Sparkline", "Three stat tiles. Hovering a day on a tile's sparkline puts that day's value in the tile's figure."),
        ("sparkline-line", "Line Sparkline", "Sparkline", "Daily revenue as a line, with a dot and a crosshair on the hovered day."),
        ("sparkline-area", "Area Sparkline", "Sparkline", "Daily visitors over a gradient that fades to the baseline."),
        ("sparkline-area-solid", "Area Sparkline with a Solid Fill", "Sparkline", "One flat tint under the line instead of a gradient."),
        ("sparkline-bar", "Bar Sparkline", "Sparkline", "Daily orders as rounded bars, the hovered one at full strength and the rest faded."),
        ("sparkline-bar-negative", "Bar Sparkline with Negative Values", "Sparkline", "Bars above and below zero for a figure that can be a gain or a loss."),
        ("sparkline-end-dot", "Sparkline with an End Dot", "Sparkline", "A static line with a dot on the latest reading, next to the current figure."),
        ("sparkline-step", "Stepped Area Sparkline", "Sparkline", "A count that steps up and down with each change, and a dot on the current value."),
        ("sparkline-crosshairs", "Sparkline Crosshairs", "Sparkline", "The crosshair styles side by side: dashed, solid, a gradient that fades at both ends, and none."),
        ("sparkline-hover-feel", "Sparkline Hover Springs", "Sparkline", "The hover dot gliding between points, next to one that jumps."),
        ("sparkline-synced", "Synced Sparklines", "Sparkline", "Three metrics share one hovered index, so every crosshair and figure moves to the same day."),
        ("sparkline-table", "Sparklines in a Table", "Sparkline", "A small sparkline in each row of a table, with hovering switched off."),
        ("sparkline-stat-card", "Sparkline Stat Card", "Sparkline", "A big figure over a sparkline; the figure follows the hovered day."),
        ("sparkline-range", "Sparkline with a Range Toggle", "Sparkline", "Buttons switch the sparkline between the last 7, 30 and 90 days."),
        ("sparkline-grid", "Sparkline Grid", "Sparkline", "Forty-eight services in a dense grid, mixing area, line and bar sparklines with hovering off."),
    ],
    source: include_str!("sparkline_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "sparkline-default" => sparkline_default().into_any(),
        "sparkline-line" => sparkline_line().into_any(),
        "sparkline-area" => sparkline_area().into_any(),
        "sparkline-area-solid" => sparkline_area_solid().into_any(),
        "sparkline-bar" => sparkline_bar().into_any(),
        "sparkline-bar-negative" => sparkline_bar_negative().into_any(),
        "sparkline-end-dot" => sparkline_end_dot().into_any(),
        "sparkline-step" => sparkline_step().into_any(),
        "sparkline-crosshairs" => sparkline_crosshairs().into_any(),
        "sparkline-hover-feel" => sparkline_hover_feel().into_any(),
        "sparkline-synced" => sparkline_synced().into_any(),
        "sparkline-table" => sparkline_table().into_any(),
        "sparkline-stat-card" => sparkline_stat_card().into_any(),
        "sparkline-range" => sparkline_range().into_any(),
        "sparkline-grid" => sparkline_grid().into_any(),
        _ => ().into_any(),
    }
}

// <sparkline-default>
fn sparkline_default() -> impl IntoView {
    let tiles = vec![
        ("Revenue", "$", vec![8219.0, 9842.0, 9088.0, 7765.0, 8157.0, 8708.0, 10681.0, 10108.0, 8626.0, 8165.0, 10231.0, 10707.0, 10458.0, 9208.0]),
        ("Orders", "", vec![294.0, 356.0, 310.0, 242.0, 316.0, 414.0, 348.0, 308.0, 363.0, 422.0, 372.0, 304.0, 394.0, 431.0]),
        ("Visitors", "", vec![4855.0, 6239.0, 6071.0, 5758.0, 4684.0, 4695.0, 5568.0, 6182.0, 6064.0, 6079.0, 4945.0, 5384.0, 6005.0, 6785.0]),
    ];
    view! {
        <div class="grid w-full max-w-2xl gap-4 sm:grid-cols-3">
            {tiles
                .into_iter()
                .map(|(name, unit, values)| {
                    let hovered = RwSignal::new(None::<usize>);
                    let shown = values.clone();
                    view! {
                        <div class="rounded-xl border border-border p-4">
                            <p class="text-sm text-muted-foreground">{name}</p>
                            <p class="mb-2 text-2xl font-semibold tabular-nums">{move || format!("{unit}{}", format_number(shown[hovered.get().unwrap_or(shown.len() - 1)]))}</p>
                            <AreaSparkline data=values height=40.0 hover_index=hovered aria_label=name />
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </sparkline-default>

// <sparkline-line>
fn sparkline_line() -> impl IntoView {
    let values = vec![429.0, 464.0, 522.0, 451.0, 421.0, 349.0, 346.0, 469.0, 563.0, 550.0, 493.0, 474.0, 420.0, 438.0, 511.0, 547.0, 570.0, 544.0, 463.0, 465.0, 430.0, 584.0, 627.0, 614.0];
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <p class="text-sm text-muted-foreground">"Revenue, last 24 days"</p>
            <p class="mb-3 text-3xl font-semibold tabular-nums">"$10,240"</p>
            <LineSparkline data=values height=48.0 aria_label="Revenue over the last 24 days" />
        </div>
    }
}
// </sparkline-line>

// <sparkline-area>
fn sparkline_area() -> impl IntoView {
    let values = vec![429.0, 464.0, 522.0, 451.0, 421.0, 349.0, 346.0, 469.0, 563.0, 550.0, 493.0, 474.0, 420.0, 438.0, 511.0, 547.0, 570.0, 544.0, 463.0, 465.0, 430.0, 584.0, 627.0, 614.0];
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <p class="text-sm text-muted-foreground">"Visitors, last 24 days"</p>
            <p class="mb-3 text-3xl font-semibold tabular-nums">"5,418"</p>
            <AreaSparkline data=values height=48.0 aria_label="Visitors over the last 24 days" />
        </div>
    }
}
// </sparkline-area>

// <sparkline-area-solid>
fn sparkline_area_solid() -> impl IntoView {
    let values = vec![429.0, 464.0, 522.0, 451.0, 421.0, 349.0, 346.0, 469.0, 563.0, 550.0, 493.0, 474.0, 420.0, 438.0, 511.0, 547.0, 570.0, 544.0, 463.0, 465.0, 430.0, 584.0, 627.0, 614.0];
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <p class="text-sm text-muted-foreground">"Visitors, last 24 days"</p>
            <p class="mb-3 text-3xl font-semibold tabular-nums">"5,418"</p>
            <AreaSparkline data=values height=48.0 fill=SparkFill::Solid fill_opacity=0.2 aria_label="Visitors over the last 24 days, with a flat fill" />
        </div>
    }
}
// </sparkline-area-solid>

// <sparkline-bar>
fn sparkline_bar() -> impl IntoView {
    let values = vec![429.0, 464.0, 522.0, 451.0, 421.0, 349.0, 346.0, 469.0, 563.0, 550.0, 493.0, 474.0, 420.0, 438.0, 511.0, 547.0, 570.0, 544.0, 463.0, 465.0, 430.0, 584.0, 627.0, 614.0];
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <p class="text-sm text-muted-foreground">"Orders, last 24 days"</p>
            <p class="mb-3 text-3xl font-semibold tabular-nums">"338"</p>
            <BarSparkline data=values height=48.0 bar_radius=2.0 aria_label="Orders over the last 24 days" />
        </div>
    }
}
// </sparkline-bar>

// <sparkline-bar-negative>
fn sparkline_bar_negative() -> impl IntoView {
    let values = vec![12.0, 18.0, -6.0, 9.0, -14.0, -9.0, 7.0, 21.0, 16.0, -3.0, -11.0, 5.0, 14.0, 19.0, -4.0, 23.0];
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <p class="mb-3 text-sm text-muted-foreground">"Net cash flow, last 16 weeks"</p>
            <BarSparkline data=values height=56.0 bar_gap=3.0 bar_radius=2.0 aria_label="Net cash flow over the last 16 weeks" />
        </div>
    }
}
// </sparkline-bar-negative>

// <sparkline-end-dot>
fn sparkline_end_dot() -> impl IntoView {
    let values = vec![45.0, 51.0, 54.0, 48.0, 38.0, 40.0, 47.0, 50.0, 51.0, 42.0, 39.0, 39.0, 42.0, 53.0, 52.0, 43.0, 40.0, 37.0, 42.0, 52.0, 46.0, 45.0, 39.0, 37.0];
    view! {
        <div class="flex w-full max-w-xs items-center gap-4 rounded-xl border border-border p-5">
            <div>
                <p class="text-sm text-muted-foreground">"p50 latency"</p>
                <p class="text-2xl font-semibold tabular-nums">"42 ms"</p>
            </div>
            <LineSparkline data=values class="min-w-0 flex-1" height=40.0 end_dot=true interactive=false aria_label="p50 latency over the last day" />
        </div>
    }
}
// </sparkline-end-dot>

// <sparkline-step>
fn sparkline_step() -> impl IntoView {
    let values = vec![40.0, 40.0, 44.0, 44.0, 44.0, 41.0, 41.0, 48.0, 48.0, 52.0, 52.0, 52.0, 50.0, 55.0, 55.0, 58.0, 58.0, 58.0];
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <p class="text-sm text-muted-foreground">"Paid seats"</p>
            <p class="mb-3 text-3xl font-semibold tabular-nums">"58"</p>
            <AreaSparkline data=values height=48.0 curve=Curve::Step end_dot=true aria_label="Paid seats over the last year" />
        </div>
    }
}
// </sparkline-step>

// <sparkline-crosshairs>
fn sparkline_crosshairs() -> impl IntoView {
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
// </sparkline-crosshairs>

// <sparkline-hover-feel>
fn sparkline_hover_feel() -> impl IntoView {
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
// </sparkline-hover-feel>

// <sparkline-synced>
fn sparkline_synced() -> impl IntoView {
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
// </sparkline-synced>

// <sparkline-table>
fn sparkline_table() -> impl IntoView {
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
// </sparkline-table>

// <sparkline-stat-card>
fn sparkline_stat_card() -> impl IntoView {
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
// </sparkline-stat-card>

// <sparkline-range>
fn sparkline_range() -> impl IntoView {
    let all = Signal::stored(vec![1298.0, 1466.0, 1561.0, 1484.0, 1585.0, 1320.0, 1334.0, 1236.0, 1051.0, 1167.0, 1296.0, 1328.0, 1492.0, 1640.0, 1660.0, 1604.0, 1537.0, 1316.0, 1264.0, 1230.0, 1125.0, 1277.0, 1470.0, 1540.0, 1596.0, 1647.0, 1575.0, 1599.0, 1423.0, 1341.0, 1280.0, 1239.0, 1323.0, 1523.0, 1634.0, 1707.0, 1828.0, 1760.0, 1590.0, 1437.0, 1431.0, 1350.0, 1288.0, 1400.0, 1606.0, 1703.0, 1805.0, 1865.0, 1844.0, 1621.0, 1476.0, 1346.0, 1390.0, 1349.0, 1418.0, 1645.0, 1720.0, 1783.0, 1947.0, 1774.0, 1790.0, 1629.0, 1563.0, 1430.0, 1394.0, 1592.0, 1644.0, 1788.0, 1910.0, 1930.0, 1945.0, 1735.0, 1726.0, 1485.0, 1555.0, 1458.0, 1546.0, 1809.0, 1938.0, 2049.0, 1970.0, 1928.0, 1910.0, 1727.0, 1692.0, 1585.0, 1664.0, 1631.0, 1898.0, 1888.0]);
    let days = RwSignal::new(30usize);
    let values = Signal::derive(move || all.with(|all| all[all.len() - days.get()..].to_vec()));
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <div class="mb-3 flex items-center justify-between">
                <p class="text-sm text-muted-foreground">"Sessions"</p>
                <div class="flex gap-1">
                    {[7usize, 30, 90]
                        .into_iter()
                        .map(|n| view! { <Button variant=Variant::Outline size=Size::Sm on:click=move |_| days.set(n)>{format!("{n}d")}</Button> })
                        .collect_view()}
                </div>
            </div>
            <AreaSparkline data=values height=56.0 animate=false aria_label="Sessions over the chosen range" />
        </div>
    }
}
// </sparkline-range>

// <sparkline-grid>
fn sparkline_grid() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-3xl grid-cols-4 gap-2 sm:grid-cols-6 md:grid-cols-8">
            {(0..48)
                .map(|service| {
                    let seed = service as f64;
                    let values: Vec<f64> = (0..20).map(|i| { let t = i as f64; 50.0 + 18.0 * (t / (2.0 + seed % 5.0) + seed).sin() + 9.0 * (t * 1.7 + seed * 0.6).cos() + seed % 7.0 }).collect();
                    let name = format!("svc-{:02}", service + 1);
                    view! {
                        <div class="rounded-md border border-border p-2">
                            <p class="mb-1 truncate text-[10px] text-muted-foreground">{name.clone()}</p>
                            {match service % 3 {
                                0 => view! { <AreaSparkline data=values height=22.0 interactive=false animate=false aria_label=name /> }.into_any(),
                                1 => view! { <LineSparkline data=values height=22.0 interactive=false animate=false aria_label=name /> }.into_any(),
                                _ => view! { <BarSparkline data=values height=22.0 bar_gap=1.0 interactive=false animate=false aria_label=name /> }.into_any(),
                            }}
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </sparkline-grid>
