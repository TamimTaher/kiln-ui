//! Map blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::bubble_map_chart::{BubbleMapBubbles, BubbleMapChart, BubbleMapLand, BubbleMapLegend, BubbleMapTooltip};
use crate::ui::charts::Row;
use crate::ui::choropleth_chart::{ChoroplethChart, ChoroplethFeatures, ChoroplethTooltip};
use crate::ui::progress::Progress;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "map",
    title: "Map",
    summary: "Data on a map: a country's share beside its shading, measurements at cities, and two measures in one color.",
    examples: &[
        ("map-analytics-card", "Analytics Card Map", "Charts on the map", "Visits by country: the map shaded by visits, beside the five countries that send the most."),
        ("map-air-quality", "Air Quality Map", "Air, land and water", "Air quality at fourteen cities: a bubble per city, larger and warmer in color where the air is worse, with a legend for the bands."),
        ("map-bivariate-choropleth", "Bivariate Choropleth Map", "Charts on the map", "Two measures in one map: each country takes one of nine colors, from a grid that crosses income with internet use."),
    ],
    source: include_str!("map.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "map-analytics-card" => map_analytics_card().into_any(),
        "map-air-quality" => map_air_quality().into_any(),
        "map-bivariate-choropleth" => map_bivariate_choropleth().into_any(),
        _ => ().into_any(),
    }
}

// <map-analytics-card>
fn map_analytics_card() -> impl IntoView {
    // A row per country, named as the map names it, largest first.
    let rows = vec![
        Row::named("United States of America", &[("value", 412.0)]),
        Row::named("Brazil", &[("value", 188.0)]),
        Row::named("Germany", &[("value", 164.0)]),
        Row::named("India", &[("value", 151.0)]),
        Row::named("United Kingdom", &[("value", 122.0)]),
        Row::named("France", &[("value", 96.0)]),
        Row::named("Japan", &[("value", 88.0)]),
        Row::named("Canada", &[("value", 71.0)]),
        Row::named("Australia", &[("value", 64.0)]),
        Row::named("Spain", &[("value", 52.0)]),
        Row::named("Mexico", &[("value", 47.0)]),
        Row::named("Nigeria", &[("value", 38.0)]),
        Row::named("South Africa", &[("value", 29.0)]),
        Row::named("Indonesia", &[("value", 26.0)]),
        Row::named("Argentina", &[("value", 22.0)]),
    ];
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex items-baseline justify-between gap-3"><h2 class="font-semibold">"Visits by country"</h2><p class="text-sm text-muted-foreground">"Last 30 days, in thousands"</p></div>
                    <div class="mt-4 grid items-center gap-6 @3xl:grid-cols-[1.7fr_1fr]">
                        <ChoroplethChart data=rows.clone() aria_label="Visits by country, highest in the United States">
                            <ChoroplethFeatures />
                            <ChoroplethTooltip value_label="Visits" format_value=|value| format!("{value:.0}k") />
                        </ChoroplethChart>
                        <ol class="grid gap-3 text-sm">
                            {rows
                                .iter()
                                .take(5)
                                .map(|row| {
                                    let visits = row.get("value").unwrap_or(0.0);
                                    view! {
                                        <li><span class="flex justify-between gap-3"><span class="truncate">{row.label.clone()}</span><span class="tabular-nums text-muted-foreground">{format!("{visits:.0}k")}</span></span><Progress aria_label=format!("Visits from {}", row.label) value={visits / 412.0 * 100.0} class="mt-1.5" /></li>
                                    }
                                })
                                .collect_view()}
                        </ol>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </map-analytics-card>

// <map-air-quality>
fn map_air_quality() -> impl IntoView {
    let rows = vec![
        Row::named("Delhi", &[("longitude", 77.2), ("latitude", 28.6), ("aqi", 168.0), ("band", 3.0)]),
        Row::named("Lagos", &[("longitude", 3.4), ("latitude", 6.5), ("aqi", 121.0), ("band", 2.0)]),
        Row::named("Mexico City", &[("longitude", -99.1), ("latitude", 19.4), ("aqi", 96.0), ("band", 1.0)]),
        Row::named("Los Angeles", &[("longitude", -118.2), ("latitude", 34.1), ("aqi", 62.0), ("band", 1.0)]),
        Row::named("Sao Paulo", &[("longitude", -46.6), ("latitude", -23.5), ("aqi", 58.0), ("band", 1.0)]),
        Row::named("Cairo", &[("longitude", 31.2), ("latitude", 30.0), ("aqi", 134.0), ("band", 2.0)]),
        Row::named("Beijing", &[("longitude", 116.4), ("latitude", 39.9), ("aqi", 112.0), ("band", 2.0)]),
        Row::named("Jakarta", &[("longitude", 106.8), ("latitude", -6.2), ("aqi", 141.0), ("band", 2.0)]),
        Row::named("London", &[("longitude", -0.1), ("latitude", 51.5), ("aqi", 34.0), ("band", 0.0)]),
        Row::named("Sydney", &[("longitude", 151.2), ("latitude", -33.9), ("aqi", 22.0), ("band", 0.0)]),
        Row::named("Tokyo", &[("longitude", 139.7), ("latitude", 35.7), ("aqi", 41.0), ("band", 0.0)]),
        Row::named("Stockholm", &[("longitude", 18.1), ("latitude", 59.3), ("aqi", 14.0), ("band", 0.0)]),
        Row::named("Santiago", &[("longitude", -70.7), ("latitude", -33.4), ("aqi", 71.0), ("band", 1.0)]),
        Row::named("Nairobi", &[("longitude", 36.8), ("latitude", -1.3), ("aqi", 55.0), ("band", 1.0)]),
    ];
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex items-baseline justify-between gap-3"><h2 class="font-semibold">"Air quality index"</h2><p class="text-sm text-muted-foreground">"Sample readings, PM2.5"</p></div>
                    <div class="mt-4">
                        <BubbleMapChart data=rows aria_label="Air quality index at fourteen cities" aria_description="Worst in Delhi, Jakarta and Cairo; best in Stockholm and Sydney.">
                            <BubbleMapLand />
                            <BubbleMapBubbles data_key="aqi" color_key="band" groups=vec!["Good", "Moderate", "Unhealthy", "Hazardous"] max_radius=18.0 min_radius=4.0 />
                            <BubbleMapTooltip value_label="AQI" />
                            <BubbleMapLegend />
                        </BubbleMapChart>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </map-air-quality>

// <map-bivariate-choropleth>
fn map_bivariate_choropleth() -> impl IntoView {
    // The class is income (0 to 2) times three, plus internet use (0 to 2): nine classes, one color each.
    let rows = vec![
        Row::named("United States of America", &[("value", 8.0)]),
        Row::named("Canada", &[("value", 7.0)]),
        Row::named("Brazil", &[("value", 5.0)]),
        Row::named("Mexico", &[("value", 4.0)]),
        Row::named("Argentina", &[("value", 3.0)]),
        Row::named("United Kingdom", &[("value", 7.0)]),
        Row::named("France", &[("value", 6.0)]),
        Row::named("Germany", &[("value", 8.0)]),
        Row::named("Spain", &[("value", 3.0)]),
        Row::named("Poland", &[("value", 4.0)]),
        Row::named("Nigeria", &[("value", 2.0)]),
        Row::named("South Africa", &[("value", 1.0)]),
        Row::named("Egypt", &[("value", 2.0)]),
        Row::named("India", &[("value", 5.0)]),
        Row::named("China", &[("value", 8.0)]),
        Row::named("Japan", &[("value", 6.0)]),
        Row::named("Indonesia", &[("value", 2.0)]),
        Row::named("Australia", &[("value", 7.0)]),
        Row::named("Russia", &[("value", 3.0)]),
        Row::named("Turkey", &[("value", 4.0)]),
    ];
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="grid gap-6 @3xl:grid-cols-[1fr_auto]">
                        <div>
                            <h2 class="font-semibold">"Income and internet use"</h2>
                            <p class="text-sm text-muted-foreground">"Sample classes, three by three."</p>
                            <div class="mt-4">
                                <ChoroplethChart data=rows aria_label="Countries colored by income class and internet use class together">
                                    <ChoroplethFeatures domain={(0.0, 9.0)} colors=vec!["#e8e8e8", "#b5c0da", "#6c83b5", "#b8d6be", "#90b2b3", "#567994", "#73ae80", "#5a9178", "#2a5a5b"] />
                                    <ChoroplethTooltip value_label="Class" format_value=|value| format!("income {}, online {}", ["low", "middle", "high"][value as usize / 3], ["low", "middle", "high"][value as usize % 3]) />
                                </ChoroplethChart>
                            </div>
                        </div>
                        <div class="flex items-end gap-2 self-center">
                            <span class="text-xs text-muted-foreground [writing-mode:vertical-rl] rotate-180">"Income →"</span>
                            <div>
                                <div class="grid grid-cols-3 gap-0.5" role="img" aria-label="The nine colors: darker green for higher income, darker blue for more people online">
                                    <span class="size-7" style="background:#73ae80"></span><span class="size-7" style="background:#5a9178"></span><span class="size-7" style="background:#2a5a5b"></span><span class="size-7" style="background:#b8d6be"></span><span class="size-7" style="background:#90b2b3"></span><span class="size-7" style="background:#567994"></span><span class="size-7" style="background:#e8e8e8"></span><span class="size-7" style="background:#b5c0da"></span><span class="size-7" style="background:#6c83b5"></span>
                                </div>
                                <p class="mt-1 text-xs text-muted-foreground">"Online →"</p>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </map-bivariate-choropleth>
