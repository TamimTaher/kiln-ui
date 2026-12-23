//! A globe: the world on a sphere you turn by dragging, with markers that
//! slip out of sight round the back.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::chart_geo::MapGraticule as GlobeGraticule;
pub use super::chart_geo::MapLand as GlobeLand;
pub use super::chart_geo::MapSphere as GlobeSphere;
pub use super::chart_geo::MapTooltip as GlobeTooltip;
use super::chart_frame::use_frame;
use super::chart_geo::{use_map, MapChart, Projection};
use super::charts::{format_number, Row, Status, TooltipRow};
use leptos::prelude::*;

/// The root of a globe: a map chart seen from far away, turned by a drag.
#[component]
pub fn GlobeChart(
    /// The markers' rows: places with a longitude and a latitude.
    #[prop(default = Signal::stored(Vec::new()), into)]
    data: Signal<Vec<Row>>,
    /// The longitude and latitude that face the reader at first.
    #[prop(default = (10.0, 20.0))]
    center: (f64, f64),
    /// The same, as a signal of your own: set it to turn the globe from outside.
    #[prop(optional)]
    rotation: Option<RwSignal<(f64, f64)>>,
    /// A drag turns the globe. Off, a touch on it scrolls the page as usual.
    #[prop(default = true)]
    draggable: bool,
    #[prop(default = "longitude")] longitude_key: &'static str,
    #[prop(default = "latitude")] latitude_key: &'static str,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = "1 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(default = "Globe".to_string(), into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    children: Children,
) -> impl IntoView {
    let rotation = rotation.unwrap_or_else(|| RwSignal::new(center));
    view! {
        <MapChart
            data=data
            projection=Projection::Orthographic
            rotation=rotation
            draggable=draggable
            longitude_key=longitude_key
            latitude_key=latitude_key
            status=status
            loading_label=loading_label
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=aria_label
            aria_description=aria_description
        >
            {children()}
        </MapChart>
    }
}

/// A dot per row. One round the back of the globe isn't drawn.
#[component]
pub fn GlobeMarkers(
    /// A field to size the dots by: a dot's area follows its value. Left out, every dot is `radius`.
    #[prop(optional)]
    data_key: &'static str,
    /// A dot's radius, or with `data_key` the largest value's.
    #[prop(default = 5.0)]
    radius: f64,
    #[prop(default = "var(--chart-1)")] color: &'static str,
    #[prop(default = true)] fade_on_hover: bool,
    #[prop(default = 0.3)] inactive_opacity: f64,
) -> impl IntoView {
    let (frame, map) = (use_frame(), use_map());
    view! {
        <g data-slot="globe-markers">
            {move || {
                if frame.loading() {
                    return ().into_any();
                }
                let geo = map.geo(frame);
                let rows = map.data.get();
                let largest = rows.iter().filter_map(|row| row.get(data_key)).fold(0.0, f64::max).max(1e-9);
                let (label, format) = map.tip.get();
                map.places()
                    .into_iter()
                    .filter_map(|(i, name, longitude, latitude)| {
                        let (x, y) = geo.point(longitude, latitude)?;
                        let value = rows[i].get(data_key);
                        let r = value.map_or(radius, |value| ((value / largest).max(0.0).sqrt() * radius).max(1.5));
                        let lines = value.map(|value| vec![TooltipRow { color: color.to_string(), label: label.to_string(), value: format.map_or_else(|| format_number(value), |f| f(value)) }]).unwrap_or_default();
                        Some(view! {
                            <circle
                                cx=x
                                cy=y
                                r=r
                                fill=color
                                fill-opacity="0.8"
                                stroke="var(--background)"
                                stroke-width="1"
                                opacity=move || if fade_on_hover { frame.dim(i, inactive_opacity) } else { 1.0 }
                                on:pointermove=move |ev| {
                                    // No panel while the globe is being turned.
                                    if !map.turning.get_untracked() {
                                        frame.show(&ev, i, name.clone(), lines.clone());
                                    }
                                }
                            />
                        })
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}
