//! The map charts' shared ground: projections, the world's countries as
//! paths, the graticule, great-circle arcs, and `MapChart`, the root that
//! fits a projection to its box and lets the reader zoom, pan or turn it.
//! Choropleths, bubble maps, route maps and globes are built on it.

// The docs site doesn't use every part of the kit.
#![allow(dead_code)]

use super::chart_frame::{skeleton, use_frame, ChartFrame, Frame, Skeleton};
use super::charts::{Row, Status};
use super::world_countries::WORLD;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};
use std::f64::consts::PI;

/// How the round world is laid flat.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Projection {
    /// Equal areas, with curved sides.
    #[default]
    EqualEarth,
    /// A compromise that distorts shapes and areas a little each.
    NaturalEarth,
    /// Straight meridians and true angles; areas grow toward the poles.
    Mercator,
    /// A globe seen from far away.
    Orthographic,
}

/// What the map is fitted to.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Fit {
    /// The whole world.
    #[default]
    World,
    /// The chart's own places, with some room around them.
    Data,
}

/// A projection placed in a box: a point's longitude and latitude in, its
/// pixel out.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Geo {
    pub projection: Projection,
    /// The longitude and latitude at the middle: the latitude only turns a globe.
    pub center: (f64, f64),
    pub scale: f64,
    pub tx: f64,
    pub ty: f64,
}

impl Geo {
    /// A point on the unit map, and whether it can be seen: the far side of
    /// a globe can't.
    pub fn unit(&self, longitude: f64, latitude: f64) -> (f64, f64, bool) {
        let lambda = ((longitude - self.center.0 + 540.0).rem_euclid(360.0) - 180.0).to_radians();
        let phi = latitude.clamp(-90.0, 90.0).to_radians();
        match self.projection {
            Projection::EqualEarth => {
                let (a1, a2, a3, a4, m) = (1.340_264, -0.081_106, 0.000_893, 0.003_796, 3f64.sqrt() / 2.0);
                let theta = (m * phi.sin()).asin();
                let (t2, t6) = (theta * theta, theta.powi(6));
                (lambda * theta.cos() / (m * (a1 + 3.0 * a2 * t2 + t6 * (7.0 * a3 + 9.0 * a4 * t2))), theta * (a1 + a2 * t2 + t6 * (a3 + a4 * t2)), true)
            }
            Projection::NaturalEarth => {
                let (p2, p4) = (phi * phi, phi.powi(4));
                (lambda * (0.8707 - 0.131_979 * p2 + p4 * (-0.013_791 + p4 * (0.003_971 * p2 - 0.001_529 * p4))), phi * (1.007_226 + p2 * (0.015_085 + p4 * (-0.044_475 + 0.028_874 * p2 - 0.005_916 * p4))), true)
            }
            Projection::Mercator => (lambda, (PI / 4.0 + phi.clamp(-1.45, 1.45) / 2.0).tan().ln(), true),
            Projection::Orthographic => {
                let phi0 = self.center.1.to_radians();
                (phi.cos() * lambda.sin(), phi0.cos() * phi.sin() - phi0.sin() * phi.cos() * lambda.cos(), phi0.sin() * phi.sin() + phi0.cos() * phi.cos() * lambda.cos() >= 0.0)
            }
        }
    }
    /// A place's pixel, if it can be seen.
    pub fn point(&self, longitude: f64, latitude: f64) -> Option<(f64, f64)> {
        let (x, y, seen) = self.unit(longitude, latitude);
        seen.then_some((self.tx + x * self.scale, self.ty - y * self.scale))
    }
    fn pixel(&self, x: f64, y: f64) -> (f64, f64) {
        (self.tx + x * self.scale, self.ty - y * self.scale)
    }
    /// Places a projection so that the world, or the places given, fill a
    /// box with `pad` pixels to spare.
    pub fn fitted(projection: Projection, center: (f64, f64), places: &[(f64, f64)], width: f64, height: f64, pad: f64) -> Geo {
        let mut geo = Geo { projection, center, scale: 1.0, tx: 0.0, ty: 0.0 };
        let mut corners: Vec<(f64, f64)> = places.iter().filter_map(|(longitude, latitude)| Some(geo.unit(*longitude, *latitude)).filter(|point| point.2).map(|point| (point.0, point.1))).collect();
        if corners.is_empty() {
            corners = if projection == Projection::Orthographic {
                vec![(-1.0, -1.0), (1.0, 1.0)]
            } else {
                // The world's edge: the far meridians and, on a Mercator map, 82 degrees north and south.
                let top = if projection == Projection::Mercator { 82.0 } else { 90.0 };
                (0..=36).flat_map(|i| [(center.0 - 179.999, -top + 2.0 * top * f64::from(i) / 36.0), (center.0 + 179.999, -top + 2.0 * top * f64::from(i) / 36.0), (center.0, top), (center.0, -top)]).map(|(longitude, latitude)| geo.unit(longitude, latitude)).map(|point| (point.0, point.1)).collect()
            };
        }
        let (x0, x1, y0, y1) = corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY), |(x0, x1, y0, y1), (x, y)| (x0.min(*x), x1.max(*x), y0.min(*y), y1.max(*y)));
        // A lone place still needs a window around it.
        let (span_x, span_y) = ((x1 - x0).max(0.12), (y1 - y0).max(0.08));
        geo.scale = ((width - pad * 2.0) / span_x).min((height - pad * 2.0) / span_y).max(1.0);
        geo.tx = width / 2.0 - (x0 + x1) / 2.0 * geo.scale;
        geo.ty = height / 2.0 + (y0 + y1) / 2.0 * geo.scale;
        geo
    }
    /// The path of a shape's rings. Points are hundredths of a degree.
    pub fn path(&self, rings: &[&[(i16, i16)]]) -> String {
        let mut out = String::new();
        let globe = self.projection == Projection::Orthographic;
        for ring in rings {
            let points: Vec<(f64, f64, bool)> = ring.iter().map(|(longitude, latitude)| self.unit(f64::from(*longitude) / 100.0, f64::from(*latitude) / 100.0)).collect();
            if globe && !points.iter().any(|point| point.2) {
                continue;
            }
            let mut last: Option<f64> = None;
            let mut open = false;
            for (x, y, seen) in points {
                // On a globe, a point round the back is pulled onto the rim.
                let (x, y) = if globe && !seen {
                    let far = (x * x + y * y).sqrt().max(1e-9);
                    (x / far, y / far)
                } else {
                    (x, y)
                };
                // On a flat map turned off Greenwich, a ring that crosses the edge is cut there.
                let jump = !globe && last.is_some_and(|before| (x - before).abs() > 2.5);
                let (px, py) = self.pixel(x, y);
                out.push_str(&format!("{}{px:.1},{py:.1}", if open && !jump { "L" } else { "M" }));
                (last, open) = (Some(x), true);
            }
            out.push('Z');
        }
        out
    }
    /// A line through places, broken wherever it can't be seen or crosses the map's edge.
    pub fn line(&self, places: impl Iterator<Item = (f64, f64)>) -> String {
        let mut out = String::new();
        let mut last: Option<f64> = None;
        for (longitude, latitude) in places {
            let (x, y, seen) = self.unit(longitude, latitude);
            if !seen {
                last = None;
                continue;
            }
            let joined = last.is_some_and(|before| (x - before).abs() < 2.5);
            let (px, py) = self.pixel(x, y);
            out.push_str(&format!("{}{px:.1},{py:.1}", if joined { "L" } else { "M" }));
            last = Some(x);
        }
        out
    }
    /// Lines of longitude and latitude every `step` degrees.
    pub fn graticule(&self, step: f64) -> String {
        let step = step.max(1.0);
        let top = if self.projection == Projection::Mercator { 80.0 } else { 90.0 };
        let mut out = String::new();
        let mut longitude = -180.0;
        while longitude < 180.0 {
            out.push_str(&self.line((0..=60).map(|i| (longitude, -top + 2.0 * top * f64::from(i) / 60.0))));
            longitude += step;
        }
        let mut latitude = -(top / step).floor() * step;
        while latitude <= top {
            if latitude.abs() < 89.9 {
                out.push_str(&self.line((0..=120).map(|i| (self.center.0 - 179.99 + 359.98 * f64::from(i) / 120.0, latitude))));
            }
            latitude += step;
        }
        out
    }
    /// The world's outline: a globe's rim, or a flat map's edge.
    pub fn outline(&self) -> String {
        if self.projection == Projection::Orthographic {
            let (cx, cy) = self.pixel(0.0, 0.0);
            let r = self.scale;
            return format!("M{:.1},{cy:.1}a{r:.1},{r:.1} 0 1 0 {:.1},0a{r:.1},{r:.1} 0 1 0 {:.1},0Z", cx - r, r * 2.0, -r * 2.0);
        }
        let top = if self.projection == Projection::Mercator { 82.0 } else { 90.0 };
        let edge = |longitude: f64, up: bool| (0..=40).map(move |i| (longitude, if up { -top + 2.0 * top * f64::from(i) / 40.0 } else { top - 2.0 * top * f64::from(i) / 40.0 }));
        let points: Vec<String> = edge(self.center.0 - 179.999, true).chain(edge(self.center.0 + 179.999, false)).map(|(longitude, latitude)| self.unit(longitude, latitude)).map(|(x, y, _)| self.pixel(x, y)).map(|(x, y)| format!("{x:.1},{y:.1}")).collect();
        format!("M{}Z", points.join("L"))
    }
    /// The shortest path over the globe between two places.
    pub fn great_circle(&self, from: (f64, f64), to: (f64, f64)) -> String {
        let vector = |(longitude, latitude): (f64, f64)| {
            let (l, p) = (longitude.to_radians(), latitude.to_radians());
            (p.cos() * l.cos(), p.cos() * l.sin(), p.sin())
        };
        let (a, b) = (vector(from), vector(to));
        let angle = (a.0 * b.0 + a.1 * b.1 + a.2 * b.2).clamp(-1.0, 1.0).acos();
        if angle < 1e-6 {
            return String::new();
        }
        self.line((0..=48).map(|i| {
            let t = f64::from(i) / 48.0;
            let (wa, wb) = (((1.0 - t) * angle).sin() / angle.sin(), (t * angle).sin() / angle.sin());
            let (x, y, z) = (a.0 * wa + b.0 * wb, a.1 * wa + b.1 * wb, a.2 * wa + b.2 * wb);
            (y.atan2(x).to_degrees(), z.clamp(-1.0, 1.0).asin().to_degrees())
        }))
    }
}

thread_local! {
    /// Each ring's box, so a place is only tested against the rings it could be in.
    static BOXES: Vec<Vec<(i16, i16, i16, i16)>> = WORLD
        .iter()
        .map(|country| country.rings.iter().map(|ring| ring.iter().fold((i16::MAX, i16::MAX, i16::MIN, i16::MIN), |(x0, y0, x1, y1), (x, y)| (x0.min(*x), y0.min(*y), x1.max(*x), y1.max(*y)))).collect())
        .collect();
}

/// The country a place is in, as its index in `WORLD`.
pub fn country_at(longitude: f64, latitude: f64) -> Option<usize> {
    let (x, y) = (longitude * 100.0, latitude * 100.0);
    BOXES.with(|boxes| {
        WORLD.iter().enumerate().position(|(c, country)| {
            country.rings.iter().enumerate().any(|(r, ring)| {
                let (x0, y0, x1, y1) = boxes[c][r];
                if x < f64::from(x0) || x > f64::from(x1) || y < f64::from(y0) || y > f64::from(y1) {
                    return false;
                }
                // A ray to the east crosses a ring's edge an odd number of times when the point is inside it.
                let mut inside = false;
                let mut before = ring[ring.len() - 1];
                for point in ring.iter() {
                    let ((x1, y1), (x2, y2)) = ((f64::from(before.0), f64::from(before.1)), (f64::from(point.0), f64::from(point.1)));
                    if (y1 > y) != (y2 > y) && x < (x2 - x1) * (y - y1) / (y2 - y1) + x1 {
                        inside = !inside;
                    }
                    before = *point;
                }
                inside
            })
        })
    })
}

/// The map, as its layers see it.
#[derive(Clone, Copy)]
pub struct Map {
    pub data: Signal<Vec<Row>>,
    pub longitude_key: &'static str,
    pub latitude_key: &'static str,
    projection: Projection,
    fit: Fit,
    /// The longitude and latitude at the middle. A drag turns a globe.
    pub center: RwSignal<(f64, f64)>,
    /// The camera: how far it is zoomed, and where it has been moved to.
    pub camera: RwSignal<(f64, f64, f64)>,
    /// The country zoomed into by a click, as its index in `WORLD`.
    pub focus: RwSignal<Option<usize>>,
    /// What the legend lists: a name and a color per entry. The layers set it.
    pub legend: RwSignal<Vec<(String, String)>>,
    /// What the tooltip calls a value, and how it prints one.
    pub tip: RwSignal<(&'static str, Option<fn(f64) -> String>)>,
    pub turning: RwSignal<bool>,
    /// Whether the pointer moved since it went down: a drag isn't a click.
    pub moved: StoredValue<bool>,
}

/// The map this layer sits in.
pub fn use_map() -> Map {
    expect_context::<Map>()
}

impl Map {
    /// The projection, placed in the chart's box.
    pub fn geo(&self, frame: Frame) -> Geo {
        let (width, height) = frame.size();
        let places: Vec<(f64, f64)> = if self.fit == Fit::Data { self.places().into_iter().map(|place| (place.2, place.3)).collect() } else { Vec::new() };
        Geo::fitted(self.projection, self.center.get(), &places, width, if self.legend.with(Vec::is_empty) { height } else { height - 26.0 }, if self.fit == Fit::Data { 34.0 } else { 6.0 })
    }
    /// The rows that have a place: their index, name, longitude and latitude.
    pub fn places(&self) -> Vec<(usize, String, f64, f64)> {
        self.data.with(|rows| rows.iter().enumerate().filter_map(|(i, row)| Some((i, row.label.clone(), row.get(self.longitude_key)?, row.get(self.latitude_key)?))).collect())
    }
    /// How far the camera is zoomed in: marks divide by it to keep their size.
    pub fn zoom(&self) -> f64 {
        self.camera.get().0
    }
}

/// The root of a map chart: it holds the places and the projection every
/// layer shares, and the camera. Bubble maps and route maps are this
/// component under their own names.
#[component]
pub fn MapChart(
    /// The rows: places with a longitude and a latitude, or values by country name.
    #[prop(default = Signal::stored(Vec::new()), into)]
    data: Signal<Vec<Row>>,
    #[prop(default = "longitude")] longitude_key: &'static str,
    #[prop(default = "latitude")] latitude_key: &'static str,
    #[prop(optional)] projection: Projection,
    /// The longitude and latitude that sit in the middle.
    #[prop(default = (0.0, 0.0))]
    rotate: (f64, f64),
    /// The same, as a signal of your own: set it to turn the map from outside.
    #[prop(optional)]
    rotation: Option<RwSignal<(f64, f64)>>,
    #[prop(optional)] fit: Fit,
    /// Wheel and pinch zoom, and drag to pan.
    #[prop(optional)]
    zoom_enabled: bool,
    #[prop(default = 0.5)] zoom_min: f64,
    #[prop(default = 4.0)] zoom_max: f64,
    /// A drag turns the map: for a globe.
    #[prop(optional)]
    draggable: bool,
    /// Leans the map back, in degrees.
    #[prop(optional)]
    tilt: f64,
    /// Turns the leaned map, in degrees.
    #[prop(optional)]
    yaw: f64,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    #[prop(default = "2 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    let map = Map {
        data,
        longitude_key,
        latitude_key,
        projection,
        fit,
        center: rotation.unwrap_or_else(|| RwSignal::new(rotate)),
        camera: RwSignal::new((1.0, 0.0, 0.0)),
        focus: RwSignal::new(None),
        legend: RwSignal::new(Vec::new()),
        tip: RwSignal::new(("Value", None)),
        turning: RwSignal::new(false),
        moved: StoredValue::new(false),
    };
    provide_context(map);
    let lean = if tilt != 0.0 || yaw != 0.0 { format!("transform:perspective(1100px) rotateX({tilt}deg) rotateZ({yaw}deg);transform-origin:50% 60%;") } else { String::new() };
    view! {
        <ChartFrame
            data=data
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=format!("{lean}{style}")
            aria_label=if aria_label.is_empty() { "Map".to_string() } else { aria_label }
            aria_description=aria_description
        >
            <MapCamera zoom_enabled=zoom_enabled zoom_min=zoom_min zoom_max=zoom_max draggable=draggable>{children()}</MapCamera>
        </ChartFrame>
    }
    })
}

/// The group every layer is drawn in: it carries the camera, and listens
/// for the wheel and for drags.
#[component]
fn MapCamera(zoom_enabled: bool, zoom_min: f64, zoom_max: f64, draggable: bool, children: Children) -> impl IntoView {
    let (frame, map) = (use_frame(), use_map());
    let held = StoredValue::new(None::<(f64, f64)>);
    let group = NodeRef::<leptos::svg::G>::new();
    // The wheel zooms about the middle of the box. The listener isn't passive, so the page stays put.
    Effect::new(move |_| {
        let Some(el) = group.get() else { return };
        if !zoom_enabled {
            return;
        }
        let wheel = Closure::<dyn Fn(web_sys::WheelEvent)>::new(move |ev: web_sys::WheelEvent| {
            ev.prevent_default();
            let (width, height) = untrack(|| frame.size());
            let (k, x, y) = map.camera.get_untracked();
            let next = (k * (-ev.delta_y() / 400.0).exp()).clamp(zoom_min, zoom_max);
            let (cx, cy) = (width / 2.0, height / 2.0);
            map.camera.set((next, cx - (cx - x) * next / k, cy - (cy - y) * next / k));
        });
        let options = web_sys::AddEventListenerOptions::new();
        options.set_passive(false);
        let _ = el.add_event_listener_with_callback_and_add_event_listener_options("wheel", wheel.as_ref().unchecked_ref(), &options);
        wheel.forget();
    });
    let clip = format!("map-clip-{}", frame.id);
    view! {
        // A zoomed or fitted map is larger than its box: it is cut at the box's edge.
        <clipPath id=clip.clone()>
            <rect width=move || frame.size().0 height=move || frame.size().1 />
        </clipPath>
        <g clip-path=format!("url(#{clip})")>
        <g
            node_ref=group
            data-slot="map-camera"
            class={if zoom_enabled || draggable { "cursor-grab touch-none" } else { "" }}
            style=move || {
                let (k, x, y) = map.camera.get();
                format!("transform:translate({x:.1}px,{y:.1}px) scale({k:.3});transition:{}", if held.get_value().is_some() { "none" } else { "transform 450ms cubic-bezier(.2,.8,.2,1)" })
            }
            on:pointerdown=move |ev| {
                map.moved.set_value(false);
                if zoom_enabled || draggable {
                    held.set_value(Some((f64::from(ev.client_x()), f64::from(ev.client_y()))));
                }
            }
            on:pointermove=move |ev| {
                let Some((px, py)) = held.get_value() else { return };
                let (dx, dy) = (f64::from(ev.client_x()) - px, f64::from(ev.client_y()) - py);
                if dx.abs() + dy.abs() < 2.0 {
                    return;
                }
                map.moved.set_value(true);
                held.set_value(Some((f64::from(ev.client_x()), f64::from(ev.client_y()))));
                if draggable {
                    // A globe turns 0.35 degrees a pixel, and never rolls over a pole.
                    map.turning.set(true);
                    frame.tip.set(None);
                    map.center.update(|center| *center = (center.0 - dx * 0.35, (center.1 + dy * 0.35).clamp(-80.0, 80.0)));
                } else {
                    map.camera.update(|camera| *camera = (camera.0, camera.1 + dx, camera.2 + dy));
                }
            }
            on:pointerup=move |_| {
                held.set_value(None);
                map.turning.set(false);
            }
            on:pointerleave=move |_| {
                held.set_value(None);
                map.turning.set(false);
            }
        >
            // Something to hold onto between the countries.
            <rect
                x="0"
                y="0"
                width=move || frame.size().0
                height=move || frame.size().1
                fill="transparent"
                on:pointermove=move |_| {
                    // Over open water there is nothing to describe.
                    if frame.tip.get_untracked().is_some() {
                        frame.hide();
                    }
                }
            />
            {children()}
        </g>
        </g>
    }
}

/// The countries.
#[component]
pub fn MapLand(#[prop(default = "color-mix(in oklab, var(--muted-foreground) 30%, var(--background))")] fill: &'static str, #[prop(default = "var(--background)")] stroke: &'static str, #[prop(default = 0.5)] stroke_width: f64) -> impl IntoView {
    let (frame, map) = (use_frame(), use_map());
    view! {
        <g data-slot="map-land" class="pointer-events-none chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(if map.projection == Projection::Orthographic { Skeleton::Circle } else { Skeleton::Blocks }, width, height);
                }
                let geo = map.geo(frame);
                // One path for the whole world: nothing here is hovered on its own.
                let path: String = WORLD.iter().map(|country| geo.path(country.rings)).collect();
                view! { <path d=path fill=fill stroke=stroke stroke-width=move || stroke_width / map.zoom() stroke-linejoin="round" /> }.into_any()
            }}
        </g>
    }
}

/// Lines of longitude and latitude, and optionally the world's outline.
#[component]
pub fn MapGraticule(
    /// Degrees between two lines.
    #[prop(default = 20.0)]
    step: f64,
    #[prop(default = "var(--border)")] stroke: &'static str,
    #[prop(default = 0.6)] stroke_width: f64,
    /// The world's outline as well.
    #[prop(default = true)]
    outline: bool,
) -> impl IntoView {
    let (frame, map) = (use_frame(), use_map());
    view! {
        <g data-slot="map-graticule" class="pointer-events-none" fill="none">
            {move || {
                let geo = map.geo(frame);
                view! {
                    <path d=geo.graticule(step) stroke=stroke stroke-width=move || stroke_width / map.zoom() />
                    {outline.then(|| view! { <path d=geo.outline() stroke=stroke stroke-width=move || stroke_width * 1.6 / map.zoom() /> })}
                }
            }}
        </g>
    }
}

/// The ocean and the globe's rim.
#[component]
pub fn MapSphere(#[prop(default = "color-mix(in oklab, var(--chart-1) 8%, var(--background))")] fill: &'static str, #[prop(default = "var(--border)")] stroke: &'static str) -> impl IntoView {
    let (frame, map) = (use_frame(), use_map());
    view! { <path data-slot="map-sphere" class="pointer-events-none" d=move || map.geo(frame).outline() fill=fill stroke=stroke /> }
}

/// Turns on the panel that follows the pointer, and names and formats its value.
#[component]
pub fn MapTooltip(
    /// What the panel calls the value.
    #[prop(default = "Value")]
    value_label: &'static str,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
) -> impl IntoView {
    use_frame().tooltip.set(true);
    use_map().tip.set((value_label, format_value));
}

/// The map's legend under it: what its colors stand for.
#[component]
pub fn MapLegend(#[prop(optional, into)] title: String) -> impl IntoView {
    let (frame, map) = (use_frame(), use_map());
    frame.overlay(move || {
        let title = title.clone();
        view! {
            <div data-slot="chart-legend" class="absolute inset-x-0 bottom-0 flex flex-wrap items-center justify-center gap-x-4 gap-y-1 text-[11px] text-muted-foreground">
                {(!title.is_empty()).then(|| view! { <span class="font-medium text-foreground">{title.clone()}</span> })}
                {move || {
                    map.legend
                        .get()
                        .into_iter()
                        .map(|(name, color)| {
                            view! {
                                <span class="flex items-center gap-1.5">
                                    <span class="size-2.5 rounded-full" style=format!("background:{color}")></span>
                                    {name}
                                </span>
                            }
                        })
                        .collect_view()
                }}
            </div>
        }
        .into_any()
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projections_put_north_up_and_east_right() {
        for projection in [Projection::EqualEarth, Projection::NaturalEarth, Projection::Mercator, Projection::Orthographic] {
            let geo = Geo::fitted(projection, (0.0, 0.0), &[], 800.0, 400.0, 0.0);
            let (middle, north, east) = (geo.point(0.0, 0.0).unwrap(), geo.point(0.0, 40.0).unwrap(), geo.point(40.0, 0.0).unwrap());
            assert!(north.1 < middle.1 && east.0 > middle.0, "{projection:?}");
            assert!((middle.0 - 400.0).abs() < 1.0 && (middle.1 - 200.0).abs() < 1.0, "{projection:?}: {middle:?}");
        }
        // The far side of a globe is hidden.
        let globe = Geo::fitted(Projection::Orthographic, (0.0, 0.0), &[], 400.0, 400.0, 0.0);
        assert!(globe.point(170.0, 0.0).is_none() && globe.point(60.0, 10.0).is_some());
    }

    #[test]
    fn places_fall_in_the_right_countries() {
        let name = |longitude: f64, latitude: f64| country_at(longitude, latitude).map(|index| WORLD[index].name);
        assert_eq!(name(2.35, 48.85), Some("France"));
        assert_eq!(name(-47.9, -15.8), Some("Brazil"));
        assert_eq!(name(138.5, 36.2), Some("Japan"));
        // The middle of the Atlantic.
        assert_eq!(name(-35.0, 30.0), None);
    }

    #[test]
    fn a_great_circle_bows_toward_the_pole() {
        let geo = Geo::fitted(Projection::Mercator, (0.0, 0.0), &[], 800.0, 400.0, 0.0);
        let path = geo.great_circle((-74.0, 40.7), (2.35, 48.85));
        assert!(path.starts_with('M') && path.matches('L').count() == 48);
    }
}
