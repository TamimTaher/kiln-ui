//! A map people pan and zoom, drawn from OpenStreetMap's tiles (no API key)
//! in your theme's grays, light or dark with the page. Your markers, popups,
//! routes and arcs sit on it as ordinary elements, kept on their coordinates
//! as the camera moves.

use super::button::{Button, Size, Variant};
use super::button_group::{ButtonGroup, Orientation};
use super::class::merge;
use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast, JsValue};
use std::f64::consts::PI;
use std::sync::atomic::{AtomicUsize, Ordering};
use web_sys::js_sys::{Date, Function, Reflect};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// The world's width at zoom 0, as MapLibre counts zoom; a raster tile is half that.
const WORLD: f64 = 512.0;
const TILE: f64 = 256.0;
const MAX_ZOOM: f64 = 18.0;
const MAX_LAT: f64 = 85.051_128_78;

/// A point in degrees: east and north are positive.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct LngLat {
    pub longitude: f64,
    pub latitude: f64,
}

/// The camera: its center as `(longitude, latitude)` and its zoom level.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Viewport {
    pub center: (f64, f64),
    pub zoom: f64,
}

impl Default for Viewport {
    fn default() -> Self {
        Viewport { center: (0.0, 0.0), zoom: 1.0 }
    }
}

/// Web Mercator: a point's place in pixels on the world at `zoom`.
fn project((lng, lat): (f64, f64), zoom: f64) -> (f64, f64) {
    let size = WORLD * 2f64.powf(zoom);
    let lat = lat.clamp(-MAX_LAT, MAX_LAT).to_radians();
    ((lng + 180.0) / 360.0 * size, (1.0 - (lat.tan() + 1.0 / lat.cos()).ln() / PI) / 2.0 * size)
}

fn unproject((x, y): (f64, f64), zoom: f64) -> (f64, f64) {
    let size = WORLD * 2f64.powf(zoom);
    let lng = x / size * 360.0 - 180.0;
    let lat = (PI * (1.0 - 2.0 * y / size)).sinh().atan().to_degrees();
    (lng, lat)
}

fn reduced_motion() -> bool {
    window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches())
}

/// The map's camera and size, from `use_map()` inside a MapView.
#[derive(Clone, Copy)]
pub struct MapContext {
    view: RwSignal<Viewport>,
    size: RwSignal<(f64, f64)>,
    root: NodeRef<Div>,
    /// Counts clicks on the map itself: popups close on one.
    clicks: RwSignal<u32>,
    /// The running flight: a new one, or a drag, stops the old.
    flight: StoredValue<u32>,
}

impl MapContext {
    /// The camera.
    pub fn viewport(&self) -> Viewport {
        self.view.get_untracked()
    }

    /// Where a point sits in the map's box, in pixels; tracked, so a
    /// closure that calls it follows the camera. The copy of the world
    /// nearest the center is the one used.
    pub fn point(&self, (lng, lat): (f64, f64)) -> (f64, f64) {
        let v = self.view.get();
        let (w, h) = self.size.get();
        let world = WORLD * 2f64.powf(v.zoom);
        let (cx, cy) = project(v.center, v.zoom);
        let (x, y) = project((lng, lat), v.zoom);
        let dx = x - cx;
        let dx = dx - (dx / world).round() * world;
        (w / 2.0 + dx, h / 2.0 + y - cy)
    }

    /// The point under a spot of the map's box.
    pub fn lnglat_at(&self, (x, y): (f64, f64)) -> LngLat {
        let v = self.view.get_untracked();
        let (w, h) = self.size.get_untracked();
        let (cx, cy) = project(v.center, v.zoom);
        let (lng, lat) = unproject((cx + x - w / 2.0, cy + y - h / 2.0), v.zoom);
        LngLat { longitude: (lng + 540.0).rem_euclid(360.0) - 180.0, latitude: lat }
    }

    fn set(&self, center: (f64, f64), zoom: f64) {
        let zoom = zoom.clamp(0.0, MAX_ZOOM);
        let lng = (center.0 + 540.0).rem_euclid(360.0) - 180.0;
        self.view.set(Viewport { center: (lng, center.1.clamp(-MAX_LAT, MAX_LAT)), zoom });
    }

    /// Moves the camera by pixels.
    pub fn pan_by(&self, dx: f64, dy: f64) {
        let v = self.view.get_untracked();
        let (cx, cy) = project(v.center, v.zoom);
        self.set(unproject((cx + dx, cy + dy), v.zoom), v.zoom);
    }

    /// Zooms by `delta` levels, keeping the point under `around` (a spot in
    /// the box, the center when `None`) where it is.
    pub fn zoom_by(&self, delta: f64, around: Option<(f64, f64)>) {
        let v = self.view.get_untracked();
        let (w, h) = self.size.get_untracked();
        let zoom = (v.zoom + delta).clamp(0.0, MAX_ZOOM);
        let (ax, ay) = around.unwrap_or((w / 2.0, h / 2.0));
        let anchor = self.lnglat_at((ax, ay));
        let (px, py) = project((anchor.longitude, anchor.latitude), zoom);
        self.set(unproject((px - (ax - w / 2.0), py - (ay - h / 2.0)), zoom), zoom);
    }

    fn stop(&self) -> u32 {
        let token = self.flight.get_value() + 1;
        self.flight.set_value(token);
        token
    }

    /// Flies the camera to a center and zoom over `duration` milliseconds,
    /// pulling back on the way when the trip is long. It jumps instead under
    /// reduced motion.
    pub fn fly_to(&self, center: (f64, f64), zoom: f64, duration: f64) {
        let token = self.stop();
        let from = self.view.get_untracked();
        if duration <= 0.0 || reduced_motion() {
            self.set(center, zoom);
            return;
        }
        // The trip's length in pixels at the higher zoom, against the view's width.
        let top = from.zoom.max(zoom);
        let (ax, ay) = project(from.center, top);
        let (bx, by) = project(center, top);
        let width = self.size.get_untracked().0.max(1.0);
        let pull = ((ax - bx).hypot(ay - by) / width).log2().max(0.0);
        let (a, b) = (project(from.center, 0.0), project(center, 0.0));
        let start = Date::now();
        let ctx = *self;
        let step = move |t: f64| {
            let e = if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 };
            let z = from.zoom + (zoom - from.zoom) * e - pull * (PI * e).sin();
            let p = unproject((a.0 + (b.0 - a.0) * e, a.1 + (b.1 - a.1) * e), 0.0);
            ctx.set(p, z);
        };
        fn frame(ctx: MapContext, token: u32, start: f64, duration: f64, step: impl Fn(f64) + Clone + 'static) {
            request_animation_frame(move || {
                if ctx.flight.get_value() != token {
                    return;
                }
                let t = ((Date::now() - start) / duration).min(1.0);
                step(t);
                if t < 1.0 {
                    frame(ctx, token, start, duration, step);
                }
            });
        }
        frame(ctx, token, start, duration, step);
    }

    /// Frames the box from `sw` to `ne` (each `(longitude, latitude)`),
    /// leaving `padding` pixels clear (top, right, bottom, left), no closer
    /// than `max_zoom`.
    pub fn fit_bounds(&self, sw: (f64, f64), ne: (f64, f64), padding: (f64, f64, f64, f64), max_zoom: f64, duration: f64) {
        let (w, h) = self.size.get_untracked();
        let (top, right, bottom, left) = padding;
        let (x0, y0) = project((sw.0, ne.1), 0.0);
        let (x1, y1) = project((ne.0, sw.1), 0.0);
        let fit_w = ((w - left - right).max(1.0) / (x1 - x0).max(1e-9)).log2();
        let fit_h = ((h - top - bottom).max(1.0) / (y1 - y0).max(1e-9)).log2();
        let zoom = fit_w.min(fit_h).min(max_zoom);
        // The box's middle, moved so the padding's difference stays clear.
        let scale = 2f64.powf(zoom);
        let mid = (((x0 + x1) / 2.0) * scale + (right - left) / 2.0, ((y0 + y1) / 2.0) * scale + (bottom - top) / 2.0);
        self.fly_to(unproject(mid, zoom), zoom, duration);
    }
}

/// The map that holds this part.
pub fn use_map() -> MapContext {
    expect_context::<MapContext>()
}

fn tile_url(z: i32, x: i64, y: i64) -> String {
    format!("https://tile.openstreetmap.org/{z}/{x}/{y}.png")
}

/// The map: a box of tiles that pans by drag, zooms by wheel, double click
/// or keys, and holds markers, popups, routes and controls as children.
#[component]
pub fn MapView(
    /// The camera, held where you say: pass your own signal to read it on
    /// every frame or set it.
    #[prop(optional, into)]
    viewport: Option<RwSignal<Viewport>>,
    /// Where the camera starts, when `viewport` isn't given.
    #[prop(optional)]
    default_viewport: Viewport,
    /// Called on a click on the map itself (not on a marker or a popup), with where.
    #[prop(optional, into)]
    on_map_click: Option<Callback<LngLat>>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = MapContext {
        view: viewport.unwrap_or_else(|| RwSignal::new(default_viewport)),
        size: RwSignal::new((0.0, 0.0)),
        root: NodeRef::new(),
        clicks: RwSignal::new(0),
        flight: StoredValue::new(0),
    };
    provide_context(ctx);

    // The box's size, kept as it changes.
    Effect::new(move |_| {
        let Some(el) = ctx.root.get() else { return };
        let measure = {
            let el = el.clone();
            move || ctx.size.set((el.client_width() as f64, el.client_height() as f64))
        };
        measure();
        let callback = Closure::<dyn Fn()>::new(measure);
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&el);
            let observer = StoredValue::new_local(observer);
            on_cleanup(move || observer.with_value(|o| o.disconnect()));
        }
        callback.forget();
        // The wheel zooms round the pointer; not passive, so the page stays put.
        let wheel = Closure::<dyn Fn(web_sys::WheelEvent)>::new(move |ev: web_sys::WheelEvent| {
            ev.prevent_default();
            ctx.stop();
            let Some(root) = ctx.root.get_untracked() else { return };
            let b = root.get_bounding_client_rect();
            let lines = if ev.delta_mode() == 1 { 40.0 } else { 1.0 };
            ctx.zoom_by(-ev.delta_y() * lines / 300.0, Some((ev.client_x() as f64 - b.left(), ev.client_y() as f64 - b.top())));
        });
        let options = web_sys::AddEventListenerOptions::new();
        options.set_passive(false);
        let _ = el.add_event_listener_with_callback_and_add_event_listener_options("wheel", wheel.as_ref().unchecked_ref(), &options);
        wheel.forget();
    });

    // A drag pans; a press that doesn't move is a click.
    let drag = StoredValue::new(None::<(f64, f64, bool)>);
    let offset = move |ev: &ev::PointerEvent| {
        let b = ctx.root.get_untracked().map(|r| r.get_bounding_client_rect());
        b.map_or((0.0, 0.0), |b| (ev.client_x() as f64 - b.left(), ev.client_y() as f64 - b.top()))
    };
    let down = move |ev: ev::PointerEvent| {
        if ev.button() != 0 {
            return;
        }
        ctx.stop();
        if let Some(t) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
            let _ = t.set_pointer_capture(ev.pointer_id());
        }
        drag.set_value(Some((ev.client_x() as f64, ev.client_y() as f64, false)));
    };
    let moved = move |ev: ev::PointerEvent| {
        let Some((x, y, far)) = drag.get_value() else { return };
        let (nx, ny) = (ev.client_x() as f64, ev.client_y() as f64);
        let far = far || (nx - x).hypot(ny - y) > 3.0;
        if far {
            ctx.pan_by(x - nx, y - ny);
            drag.set_value(Some((nx, ny, true)));
        }
    };
    let up = move |ev: ev::PointerEvent| {
        let Some((_, _, far)) = drag.get_value() else { return };
        drag.set_value(None);
        if !far {
            ctx.clicks.update(|c| *c += 1);
            if let Some(cb) = on_map_click {
                cb.run(ctx.lnglat_at(offset(&ev)));
            }
        }
    };
    let key = move |ev: ev::KeyboardEvent| {
        let shift = if ev.shift_key() { 2.0 } else { 1.0 };
        match ev.key().as_str() {
            "ArrowUp" => ctx.pan_by(0.0, -100.0),
            "ArrowDown" => ctx.pan_by(0.0, 100.0),
            "ArrowLeft" => ctx.pan_by(-100.0, 0.0),
            "ArrowRight" => ctx.pan_by(100.0, 0.0),
            "=" | "+" => ctx.zoom_by(shift, None),
            "-" | "_" => ctx.zoom_by(-shift, None),
            "Escape" => ctx.clicks.update(|c| *c += 1),
            _ => return,
        }
        ev.prevent_default();
    };

    // The tiles that cover the box, at the zoom level under the camera's.
    let tiles = move || {
        let v = ctx.view.get();
        let (w, h) = ctx.size.get();
        // Tile zoom `z` has 2^z tiles of 256 pixels: the world at map zoom z - 1.
        let z = (v.zoom + 1.0).round().clamp(0.0, MAX_ZOOM + 1.0) as i32;
        let scale = 2f64.powf(v.zoom + 1.0 - z as f64);
        let (cx, cy) = project(v.center, z as f64 - 1.0);
        let (left, top) = (cx - w / 2.0 / scale, cy - h / 2.0 / scale);
        let count = 1i64 << z;
        let mut out = vec![];
        for ty in (top / TILE).floor() as i64..=((top + h / scale) / TILE).floor() as i64 {
            if ty < 0 || ty >= count {
                continue;
            }
            for tx in (left / TILE).floor() as i64..=((left + w / scale) / TILE).floor() as i64 {
                out.push((z, tx, ty));
            }
        }
        out
    };
    let place = move |(z, tx, ty): (i32, i64, i64)| {
        let v = ctx.view.get();
        let (w, h) = ctx.size.get();
        let scale = 2f64.powf(v.zoom + 1.0 - z as f64);
        let (cx, cy) = project(v.center, z as f64 - 1.0);
        let x = (tx as f64 * TILE - cx) * scale + w / 2.0;
        let y = (ty as f64 * TILE - cy) * scale + h / 2.0;
        format!("transform:translate({x}px,{y}px) scale({scale})")
    };

    view! {
        <div
            node_ref=ctx.root
            data-slot="map"
            class=merge(
                "relative isolate h-96 w-full overflow-clip bg-muted text-foreground has-[[data-slot=map-canvas]:focus-visible]:ring-[3px] has-[[data-slot=map-canvas]:focus-visible]:ring-ring/50",
                &class,
            )
        >
            <div
                aria-label="Map"
                class="absolute inset-0 cursor-grab touch-none select-none outline-none active:cursor-grabbing"
                data-slot="map-canvas"
                role="region"
                tabindex="0"
                on:pointerdown=down
                on:pointermove=moved
                on:pointerup=up
                on:pointercancel=move |_| drag.set_value(None)
                on:dblclick=move |ev| ctx.zoom_by(if ev.shift_key() { -1.0 } else { 1.0 }, Some((ev.offset_x() as f64, ev.offset_y() as f64)))
                on:keydown=key
            >
                // The tiles in grays, inverted for a dark theme: a themed basemap
                // from one set of tiles.
                <div
                    aria-hidden="true"
                    class="pointer-events-none absolute inset-0 [filter:grayscale(1)_contrast(0.9)_brightness(1.03)] dark:[filter:grayscale(1)_invert(1)_contrast(0.85)_brightness(0.8)]"
                >
                    <For each=tiles key=|t| *t let:t>
                        <img
                            alt=""
                            class="absolute left-0 top-0 size-64 max-w-none origin-top-left select-none"
                            draggable="false"
                            src=tile_url(t.0, t.1.rem_euclid(1i64 << t.0), t.2)
                            style=move || place(t)
                        />
                    </For>
                </div>
            </div>
            {children.map(|c| c())}
            <p class="pointer-events-auto absolute bottom-0 end-0 z-40 m-0 rounded-tl-md bg-background/80 px-1.5 py-0.5 text-[0.625rem] text-muted-foreground">
                "© OpenStreetMap contributors"
            </p>
        </div>
    }
}

/// Which point of a marker sits on its coordinate.
#[allow(dead_code)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum MapAnchor {
    #[default]
    Center,
    Top,
    Bottom,
    Left,
    Right,
}

/// A side of the marker, for its tooltip, label or popup.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum MapSide {
    #[default]
    Top,
    Bottom,
}

#[derive(Clone, Copy)]
struct MarkerContext {
    open: RwSignal<bool>,
    has_popup: RwSignal<bool>,
    has_tooltip: RwSignal<bool>,
    draggable: bool,
    label: StoredValue<Option<String>>,
    id: StoredValue<String>,
    /// Moves the marker by pixels, as a drag or an arrow key does.
    nudge: Callback<(f64, f64)>,
    /// Where the marker stands in the map's box.
    at: Memo<(f64, f64)>,
}

/// Your element on a coordinate, kept there as the map moves. It holds the
/// marker's parts: its content, a tooltip, a popup, a label.
#[component]
pub fn MapMarker(
    /// Degrees north (negative for south).
    #[prop(into)]
    latitude: Signal<f64>,
    /// Degrees east (negative for west).
    #[prop(into)]
    longitude: Signal<f64>,
    /// Its name for assistive tech, such as the place it marks.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional)] anchor: MapAnchor,
    /// Pixels from the anchor, `(x, y)`.
    #[prop(optional)]
    offset: (f64, f64),
    /// Drag it with a pointer, or move it with the arrow keys once focused.
    #[prop(optional)]
    draggable: bool,
    /// Whether its popup starts open.
    #[prop(optional)]
    default_open: bool,
    /// Called as a drag or an arrow key moves it.
    #[prop(optional, into)]
    on_position_change: Option<Callback<LngLat>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let map = use_map();
    let at = Memo::new(move |_| map.point((longitude.get(), latitude.get())));
    let dragging = RwSignal::new(None::<(f64, f64)>);
    let nudge = Callback::new(move |(dx, dy): (f64, f64)| {
        let (x, y) = at.get_untracked();
        let to = map.lnglat_at((x + dx, y + dy));
        if let Some(cb) = on_position_change {
            cb.run(to);
        }
    });
    let ctx = MarkerContext {
        open: RwSignal::new(default_open),
        has_popup: RwSignal::new(false),
        has_tooltip: RwSignal::new(false),
        draggable,
        label: StoredValue::new(label),
        id: StoredValue::new(format!("map-marker-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))),
        nudge,
        at,
    };
    provide_context(ctx);
    // A click on the map closes the popup.
    Effect::new(move |last: Option<u32>| {
        let c = map.clicks.get();
        if last.is_some_and(|l| l != c) {
            ctx.open.set(false);
        }
        c
    });
    let shift = match anchor {
        MapAnchor::Center => "-50%,-50%",
        MapAnchor::Top => "-50%,0",
        MapAnchor::Bottom => "-50%,-100%",
        MapAnchor::Left => "0,-50%",
        MapAnchor::Right => "-100%,-50%",
    };
    view! {
        <div
            data-slot="map-marker"
            data-state=move || if ctx.open.get() { "open" } else { "closed" }
            data-dragging=move || dragging.get().map(|_| "")
            class=move || merge(
                &format!(
                    "group/map-marker absolute left-0 top-0 z-10 hover:z-20 has-focus-visible:z-20 data-[state=open]:z-30 data-dragging:z-30 {}",
                    if draggable { "cursor-grab touch-none select-none data-dragging:cursor-grabbing" } else { "" }
                ),
                &class,
            )
            style=move || {
                let (x, y) = at.get();
                format!("transform:translate({}px,{}px) translate({shift})", x + offset.0, y + offset.1)
            }
            on:pointerdown=move |ev: ev::PointerEvent| {
                if !draggable || ev.button() != 0 {
                    return;
                }
                ev.stop_propagation();
                if let Some(t) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                    let _ = t.set_pointer_capture(ev.pointer_id());
                }
                dragging.set(Some((ev.client_x() as f64, ev.client_y() as f64)));
            }
            on:pointermove=move |ev: ev::PointerEvent| {
                let Some((x, y)) = dragging.get_untracked() else { return };
                let (nx, ny) = (ev.client_x() as f64, ev.client_y() as f64);
                nudge.run((nx - x, ny - y));
                dragging.set(Some((nx, ny)));
            }
            on:pointerup=move |_| dragging.set(None)
            on:pointercancel=move |_| dragging.set(None)
        >
            {children()}
        </div>
    }
}

/// What the marker shows: your element, or a dot in the primary color. With
/// a popup, a drag or `on_click`, it's a button.
#[component]
pub fn MapMarkerContent(
    #[prop(optional, into)] on_click: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let m = expect_context::<MarkerContext>();
    let interactive = move || m.has_popup.get() || m.draggable || on_click.is_some();
    let toggle = move || {
        if let Some(cb) = on_click {
            cb.run(());
        }
        if m.has_popup.get_untracked() {
            m.open.update(|o| *o = !*o);
        }
    };
    let id = m.id.get_value();
    view! {
        <div
            aria-controls=move || m.open.get().then(|| format!("{id}-popup"))
            aria-describedby=move || m.has_tooltip.get().then(|| format!("{}-tooltip", m.id.get_value()))
            aria-expanded=move || m.has_popup.get().then(|| m.open.get().to_string())
            aria-haspopup=move || m.has_popup.get().then_some("dialog")
            aria-label=m.label.get_value()
            aria-roledescription=m.draggable.then_some("draggable marker")
            class=move || merge(
                &format!(
                    "relative flex items-center justify-center rounded-full outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 {}",
                    if m.has_popup.get() { "cursor-pointer" } else { "" }
                ),
                &class,
            )
            data-slot="map-marker-content"
            role=move || if interactive() { Some("button") } else { m.label.get_value().map(|_| "img") }
            tabindex=move || interactive().then_some("0")
            on:click=move |_| toggle()
            on:keydown=move |ev: ev::KeyboardEvent| {
                let key = ev.key();
                if (key == "Enter" || key == " ") && (m.has_popup.get_untracked() || on_click.is_some()) {
                    ev.prevent_default();
                    toggle();
                    return;
                }
                let step = if ev.shift_key() { 40.0 } else { 10.0 };
                let arrow = match key.as_str() {
                    "ArrowUp" => (0.0, -step),
                    "ArrowDown" => (0.0, step),
                    "ArrowLeft" => (-step, 0.0),
                    "ArrowRight" => (step, 0.0),
                    _ => return,
                };
                if m.draggable {
                    ev.prevent_default();
                    ev.stop_propagation();
                    m.nudge.run(arrow);
                }
            }
        >
            {match children {
                Some(c) => c().into_any(),
                None => view! { <span class="block size-4 rounded-full border-2 border-background bg-primary shadow-md ring-1 ring-foreground/10" data-slot="map-marker-dot"></span> }.into_any(),
            }}
        </div>
    }
}

fn side_class(side: MapSide) -> &'static str {
    match side {
        MapSide::Top => "bottom-full left-1/2 mb-(--map-offset) -translate-x-1/2",
        MapSide::Bottom => "top-full left-1/2 mt-(--map-offset) -translate-x-1/2",
    }
}

/// A short line over the marker while a pointer rests on it or it has
/// keyboard focus. It's the marker's description for screen readers.
#[component]
pub fn MapMarkerTooltip(#[prop(optional)] side: MapSide, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let m = expect_context::<MarkerContext>();
    m.has_tooltip.set(true);
    on_cleanup(move || m.has_tooltip.set(false));
    view! {
        <div
            class=merge(
                &format!(
                    "pointer-events-none absolute inline-flex w-max max-w-56 items-center gap-1.5 rounded-md bg-foreground px-3 py-1.5 text-xs text-background opacity-0 transition-opacity duration-150 group-hover/map-marker:opacity-100 group-has-focus-visible/map-marker:opacity-100 group-data-[state=open]/map-marker:hidden group-data-dragging/map-marker:hidden motion-reduce:transition-none {}",
                    side_class(side)
                ),
                &class,
            )
            data-slot="map-marker-tooltip"
            id=format!("{}-tooltip", m.id.get_value())
            role="tooltip"
            style="--map-offset:8px"
        >
            {children()}
        </div>
    }
}

/// Text that stays beside the marker, haloed so it reads on any basemap.
#[component]
pub fn MapMarkerLabel(
    /// Under the marker (the default) or over it.
    #[prop(optional)]
    position: Option<MapSide>,
    #[prop(optional, into)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let side = position.unwrap_or(MapSide::Bottom);
    view! {
        <div
            class=move || merge(
                &format!(
                    "pointer-events-none absolute w-max max-w-40 text-center text-[0.6875rem] font-medium leading-tight text-foreground [text-shadow:0_0_2px_var(--background),0_0_3px_var(--background),0_0_6px_var(--background)] {}",
                    side_class(side)
                ),
                &class.get().unwrap_or_default(),
            )
            data-position=if side == MapSide::Top { "top" } else { "bottom" }
            data-slot="map-marker-label"
            style="--map-offset:4px"
        >
            {children()}
        </div>
    }
}

const POPUP: &str = "absolute z-10 flex w-max max-w-72 flex-col gap-2.5 rounded-[10px] bg-card p-2.5 text-sm text-foreground shadow-md outline-none ring-1 ring-foreground/10";

fn close_button(on_close: impl Fn() + 'static) -> impl IntoView {
    view! {
        // Placed by a wrapper: Button's own `relative` would beat an `absolute` passed to it.
        <span class="absolute end-1.5 top-1.5 z-10 flex" data-slot="map-popup-close">
            <Button attr:aria-label="Close" class="opacity-70 hover:opacity-100" on:click=move |_| on_close() size=Size::IconXs variant=Variant::Ghost>
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M18 6 6 18M6 6l12 12" /></svg>
            </Button>
        </span>
    }
}

/// Where a popup goes: over the point when there's room, under it when not,
/// and shifted sideways to stay inside the map.
fn popup_place(map: MapContext, at: (f64, f64), box_size: (f64, f64), gap: f64, prefer: MapSide) -> (MapSide, f64) {
    let (w, h) = map.size.get();
    let (x, y) = at;
    let (pw, ph) = box_size;
    let fits_top = y - gap - ph >= 0.0;
    let fits_bottom = y + gap + ph <= h;
    let side = match prefer {
        MapSide::Top if !fits_top && fits_bottom => MapSide::Bottom,
        MapSide::Bottom if !fits_bottom && fits_top => MapSide::Top,
        s => s,
    };
    let left = x - pw / 2.0;
    let shift = if left < 4.0 { 4.0 - left } else if left + pw > w - 4.0 { (w - 4.0) - (left + pw) } else { 0.0 };
    (side, shift)
}

/// Details that open from the marker on a click or Enter, and close on
/// Escape, a click on the map, or the close button.
#[component]
pub fn MapMarkerPopup(
    /// Shows a close button in the corner.
    #[prop(optional)]
    close_button: bool,
    #[prop(optional)] side: MapSide,
    #[prop(optional, into)] class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let m = expect_context::<MarkerContext>();
    let map = use_map();
    m.has_popup.set(true);
    let panel = NodeRef::<Div>::new();
    let size = RwSignal::new((0.0, 0.0));
    let close = move || {
        if let Some(content) = panel
            .get_untracked()
            .and_then(|p| p.closest("[data-slot=map-marker]").ok().flatten())
            .and_then(|mk| mk.query_selector("[data-slot=map-marker-content]").ok().flatten())
            .and_then(|c| c.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = content.focus();
        }
        m.open.set(false);
    };
    // Opened from the marker, focus follows it in.
    Effect::new(move |_| {
        if !m.open.get() {
            return;
        }
        let Some(p) = panel.get() else { return };
        size.set((p.offset_width() as f64, p.offset_height() as f64));
        let inside = p.closest("[data-slot=map-marker]").ok().flatten().zip(document().active_element()).is_some_and(|(mk, a)| mk.contains(Some(&a)));
        if inside {
            let o = web_sys::FocusOptions::new();
            o.set_prevent_scroll(true);
            let _ = p.focus_with_options(&o);
        }
    });
    let id = m.id.get_value();
    let class = StoredValue::new(class);
    view! {
        <Show when=move || m.open.get()>
            {
                let (place_side, shift) = (
                    Memo::new(move |_| popup_place(map, m.at.get(), size.get(), 12.0, side).0),
                    Memo::new(move |_| popup_place(map, m.at.get(), size.get(), 12.0, side).1),
                );
                view! {
                    <div
                        node_ref=panel
                        aria-label=m.label.get_value()
                        class=move || merge(
                            &format!(
                                "{POPUP} cursor-auto {} {}",
                                side_class(place_side.get()),
                                if close_button { "[&>[data-slot=map-popup-close]+*]:pe-7" } else { "" }
                            ),
                            &class.get_value(),
                        )
                        data-side=move || if place_side.get() == MapSide::Top { "top" } else { "bottom" }
                        data-slot="map-marker-popup"
                        data-state="open"
                        id=format!("{id}-popup")
                        role="dialog"
                        tabindex="-1"
                        style=move || format!("--map-offset:12px;margin-left:{}px", shift.get())
                        on:pointerdown=|ev: ev::PointerEvent| ev.stop_propagation()
                        on:keydown=move |ev: ev::KeyboardEvent| {
                            if ev.key() == "Escape" {
                                ev.stop_propagation();
                                close();
                            }
                        }
                    >
                        {close_button.then(|| close_button_view(close))}
                        {children()}
                    </div>
                }
            }
        </Show>
    }
}

fn close_button_view(close: impl Fn() + Copy + 'static) -> impl IntoView {
    close_button(close)
}

/// A popup on a coordinate of its own, not a marker's. A click on the map
/// (unless `close_on_click` is false), Escape in the map, or the close
/// button close it.
#[component]
pub fn MapPopup(
    #[prop(into)] latitude: Signal<f64>,
    #[prop(into)] longitude: Signal<f64>,
    /// Whether it's open.
    #[prop(into)]
    open: Signal<bool>,
    /// Called when it asks to close.
    #[prop(optional, into)]
    on_open_change: Option<Callback<bool>>,
    #[prop(optional)] close_button: bool,
    #[prop(default = true)] close_on_click: bool,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let map = use_map();
    let at = Memo::new(move |_| map.point((longitude.get(), latitude.get())));
    let size = RwSignal::new((0.0, 0.0));
    let panel = NodeRef::<Div>::new();
    let close = move || {
        if let Some(cb) = on_open_change {
            cb.run(false);
        }
    };
    Effect::new(move |last: Option<u32>| {
        let c = map.clicks.get();
        if close_on_click && last.is_some_and(|l| l != c) && open.get_untracked() {
            close();
        }
        c
    });
    Effect::new(move |_| {
        if let (true, Some(p)) = (open.get(), panel.get()) {
            size.set((p.offset_width() as f64, p.offset_height() as f64));
        }
    });
    let class = StoredValue::new(class);
    let label = StoredValue::new(label);
    view! {
        <Show when=move || open.get()>
            {
                let place = Memo::new(move |_| popup_place(map, at.get(), size.get(), 8.0, MapSide::Top));
                view! {
                    <div class="pointer-events-none absolute left-0 top-0 z-30" style=move || { let (x, y) = at.get(); format!("transform:translate({x}px,{y}px)") }>
                        <div
                            node_ref=panel
                            aria-label=label.get_value()
                            class=move || merge(
                                &format!("{POPUP} pointer-events-auto {} {}", side_class(place.get().0), if close_button { "[&>[data-slot=map-popup-close]+*]:pe-7" } else { "" }),
                                &class.get_value(),
                            )
                            data-slot="map-popup"
                            role="dialog"
                            tabindex="-1"
                            style=move || format!("--map-offset:8px;margin-left:{}px", place.get().1)
                            on:pointerdown=|ev: ev::PointerEvent| ev.stop_propagation()
                        >
                            {close_button.then(|| close_button_view(close))}
                            {children()}
                        </div>
                    </div>
                }
            }
        </Show>
    }
}

/// A corner of the map.
#[allow(dead_code)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum MapCorner {
    #[default]
    BottomEnd,
    BottomStart,
    TopEnd,
    TopStart,
}

/// A corner of buttons over the map. Without children it shows zoom in and
/// zoom out.
#[component]
pub fn MapControls(#[prop(optional)] position: MapCorner, #[prop(optional, into)] class: String, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    let corner = match position {
        MapCorner::BottomEnd => "end-2 bottom-9",
        MapCorner::BottomStart => "start-2 bottom-2",
        MapCorner::TopEnd => "end-2 top-2",
        MapCorner::TopStart => "start-2 top-2",
    };
    view! {
        <div class=merge(&format!("absolute z-40 flex flex-col gap-2 {corner}"), &class) data-slot="map-controls">
            {match children {
                Some(c) => c(),
                None => view! {
                    <MapControlGroup>
                        <MapZoomIn />
                        <MapZoomOut />
                    </MapControlGroup>
                }
                .into_any(),
            }}
        </div>
    }
}

/// A stack of control buttons that read as one.
#[component]
pub fn MapControlGroup(children: Children) -> impl IntoView {
    view! {
        <ButtonGroup attr:aria-label="Map controls" attr:data-slot="map-control-group" class="shadow-xs empty:hidden" orientation=Orientation::Vertical>
            {children()}
        </ButtonGroup>
    }
}

const CONTROL: &str = "bg-background dark:bg-background dark:hover:bg-muted";

fn icon(d: &'static str) -> impl IntoView {
    view! { <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d=d /></svg> }
}

/// Zooms in a level, turned off at the closest zoom.
#[component]
pub fn MapZoomIn() -> impl IntoView {
    let map = use_map();
    view! {
        <Button attr:aria-label="Zoom in" class=CONTROL disabled=Signal::derive(move || map.view.get().zoom >= MAX_ZOOM) on:click=move |_| map.fly_to(map.viewport().center, map.viewport().zoom.floor() + 1.0, 250.0) size=Size::IconSm variant=Variant::Outline>
            {icon("M5 12h14M12 5v14")}
        </Button>
    }
}

/// Zooms out a level, turned off at the farthest.
#[component]
pub fn MapZoomOut() -> impl IntoView {
    let map = use_map();
    view! {
        <Button attr:aria-label="Zoom out" class=CONTROL disabled=Signal::derive(move || map.view.get().zoom <= 0.0) on:click=move |_| map.fly_to(map.viewport().center, map.viewport().zoom.ceil() - 1.0, 250.0) size=Size::IconSm variant=Variant::Outline>
            {icon("M5 12h14")}
        </Button>
    }
}

/// Flies to the device's position and hands it to `on_locate`.
#[component]
pub fn MapLocate(#[prop(optional, into)] on_locate: Option<Callback<LngLat>>) -> impl IntoView {
    let map = use_map();
    let busy = RwSignal::new(false);
    let locate = move |_| {
        let Ok(geo) = Reflect::get(&window().navigator(), &"geolocation".into()) else { return };
        let Ok(get) = Reflect::get(&geo, &"getCurrentPosition".into()).map(|f| f.unchecked_into::<Function>()) else { return };
        busy.set(true);
        let found = Closure::once_into_js(move |pos: JsValue| {
            busy.set(false);
            let coords = Reflect::get(&pos, &"coords".into()).unwrap_or(JsValue::NULL);
            let read = |k: &str| Reflect::get(&coords, &k.into()).ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
            let at = LngLat { longitude: read("longitude"), latitude: read("latitude") };
            map.fly_to((at.longitude, at.latitude), 14.0, 1500.0);
            if let Some(cb) = on_locate {
                cb.run(at);
            }
        });
        let failed = Closure::once_into_js(move |_: JsValue| busy.set(false));
        let _ = get.call2(&geo, &found, &failed);
    };
    view! {
        <Button attr:aria-label="Find my location" class=CONTROL disabled=busy on:click=locate size=Size::IconSm variant=Variant::Outline>
            {icon("M2 12h3M19 12h3M12 2v3M12 19v3M7 12a5 5 0 1 0 10 0a5 5 0 1 0-10 0M10 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0")}
        </Button>
    }
}

/// Fills the screen with the map, and back.
#[component]
pub fn MapFullscreen() -> impl IntoView {
    let map = use_map();
    let full = RwSignal::new(false);
    let listener = window_event_listener(ev::Custom::<ev::Event>::new("fullscreenchange"), move |_| full.set(document().fullscreen_element().is_some()));
    on_cleanup(move || listener.remove());
    let toggle = move |_| {
        if document().fullscreen_element().is_some() {
            document().exit_fullscreen();
        } else if let Some(root) = map.root.get_untracked() {
            let _ = root.request_fullscreen();
        }
    };
    view! {
        <Button attr:aria-label=move || if full.get() { "Exit fullscreen" } else { "Enter fullscreen" } class=CONTROL on:click=toggle size=Size::IconSm variant=Variant::Outline>
            {move || if full.get() { icon("M8 3v3a2 2 0 0 1-2 2H3M21 8h-3a2 2 0 0 1-2-2V3M3 16h3a2 2 0 0 1 2 2v3M16 21v-3a2 2 0 0 1 2-2h3").into_any() } else { icon("M8 3H5a2 2 0 0 0-2 2v3M21 8V5a2 2 0 0 0-2-2h-3M3 16v3a2 2 0 0 0 2 2h3M16 21h3a2 2 0 0 0 2-2v-3").into_any() }}
        </Button>
    }
}

/// Keeps the camera on what you aim it at: `bounds` to frame, or `center`
/// and `zoom`. Each new aim flies there over `duration` milliseconds.
#[component]
pub fn MapCamera(
    #[prop(optional, into)] bounds: Signal<Option<((f64, f64), (f64, f64))>>,
    #[prop(optional, into)] center: Signal<Option<(f64, f64)>>,
    #[prop(optional, into)] zoom: Signal<Option<f64>>,
    /// Pixels kept clear: top, right, bottom, left.
    #[prop(optional)]
    padding: (f64, f64, f64, f64),
    #[prop(default = MAX_ZOOM)] max_zoom: f64,
    #[prop(default = 1200.0)] duration: f64,
) -> impl IntoView {
    let map = use_map();
    Effect::new(move |first: Option<()>| {
        let (b, c, z) = (bounds.get(), center.get(), zoom.get());
        if map.size.get().0 == 0.0 {
            return;
        }
        let time = if first.is_none() { 0.0 } else { duration };
        if let Some((sw, ne)) = b {
            map.fit_bounds(sw, ne, padding, max_zoom, time);
        } else if let Some(c) = c {
            map.fly_to(c, z.unwrap_or(map.viewport().zoom).min(max_zoom), time);
        }
    });
}

#[derive(Clone, Copy)]
struct RouteContext {
    coordinates: StoredValue<Vec<(f64, f64)>>,
    progress: Signal<f64>,
}

/// The points of a line in the map's box, as an SVG path.
fn path_of(map: MapContext, points: &[(f64, f64)]) -> String {
    let mut d = String::new();
    for (i, p) in points.iter().enumerate() {
        let (x, y) = map.point(*p);
        d.push_str(&format!("{}{x:.1} {y:.1}", if i == 0 { "M" } else { "L" }));
    }
    d
}

/// The first `share` of a line, by its length on the map.
fn part_of(points: &[(f64, f64)], share: f64) -> (Vec<(f64, f64)>, (f64, f64)) {
    let flat: Vec<(f64, f64)> = points.iter().map(|p| project(*p, 0.0)).collect();
    let lengths: Vec<f64> = flat.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).collect();
    let mut left = lengths.iter().sum::<f64>() * share.clamp(0.0, 1.0);
    let mut out = vec![points[0]];
    for (i, len) in lengths.iter().enumerate() {
        if left <= *len {
            let t = if *len == 0.0 { 0.0 } else { left / len };
            let (a, b) = (flat[i], flat[i + 1]);
            let tip = unproject((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t), 0.0);
            out.push(tip);
            return (out, tip);
        }
        left -= len;
        out.push(points[i + 1]);
    }
    let tip = *points.last().unwrap_or(&(0.0, 0.0));
    (out, tip)
}

fn line_svg(z: &'static str, path: impl Fn() -> String + Send + Sync + 'static, stroke: Signal<(String, f64, f64, Option<(f64, f64)>)>, hit: Option<Callback<()>>) -> impl IntoView {
    view! {
        <svg aria-hidden="true" class=format!("pointer-events-none absolute inset-0 size-full overflow-visible {z}")>
            <path
                d=path
                fill="none"
                stroke=move || stroke.get().0
                stroke-width=move || stroke.get().1
                stroke-opacity=move || stroke.get().2
                stroke-dasharray=move || stroke.get().3.map(|(d, g)| format!("{} {}", d * stroke.get().1, g * stroke.get().1))
                stroke-linecap="round"
                stroke-linejoin="round"
                class=if hit.is_some() { "pointer-events-[visibleStroke] cursor-pointer" } else { "" }
                on:click=move |ev: ev::MouseEvent| {
                    if let Some(cb) = hit {
                        ev.stop_propagation();
                        cb.run(());
                    }
                }
                on:pointerdown=move |ev: ev::PointerEvent| {
                    if hit.is_some() {
                        ev.stop_propagation();
                    }
                }
            />
        </svg>
    }
}

/// A line along coordinates: a trip, a delivery, a run.
#[component]
pub fn MapRoute(
    /// The route, as `(longitude, latitude)` pairs.
    coordinates: Vec<(f64, f64)>,
    #[prop(into, default = "var(--primary)".to_string())] color: String,
    #[prop(default = 4.0)] width: f64,
    #[prop(default = 1.0)] opacity: f64,
    /// `(dash, gap)`, in line widths.
    #[prop(optional)]
    dash_array: Option<(f64, f64)>,
    /// How much of the route is done, from 0 to 1.
    #[prop(optional, into)]
    progress: Signal<f64>,
    /// Raises the route over its siblings and draws it with the `active_*` styles.
    #[prop(optional, into)]
    active: Signal<bool>,
    #[prop(optional, into)] active_color: Option<String>,
    #[prop(optional)] active_width: Option<f64>,
    #[prop(optional)] active_opacity: Option<f64>,
    /// Called on a click on the line; it answers the pointer only with this.
    #[prop(optional, into)]
    on_route_click: Option<Callback<()>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let map = use_map();
    provide_context(RouteContext { coordinates: StoredValue::new(coordinates.clone()), progress });
    let stroke = Signal::derive(move || {
        if active.get() {
            (active_color.clone().unwrap_or(color.clone()), active_width.unwrap_or(width), active_opacity.unwrap_or(opacity), dash_array)
        } else {
            (color.clone(), width, opacity, dash_array)
        }
    });
    let points = StoredValue::new(coordinates);
    view! {
        <div class=move || if active.get() { "contents [&>svg]:z-[1]" } else { "contents" }>
            {line_svg("", move || points.with_value(|p| path_of(map, p)), stroke, on_route_click)}
        </div>
        {children.map(|c| c())}
    }
}

/// The done part of its route, drawn over it.
#[component]
pub fn MapRouteProgress(#[prop(into, default = "var(--primary)".to_string())] color: String, #[prop(default = 5.0)] width: f64, #[prop(default = 1.0)] opacity: f64) -> impl IntoView {
    let map = use_map();
    let route = expect_context::<RouteContext>();
    let stroke = Signal::derive(move || (color.clone(), width, opacity, None));
    line_svg("", move || route.coordinates.with_value(|p| path_of(map, &part_of(p, route.progress.get()).0)), stroke, None)
}

/// Where on its route a route marker stands.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MapRouteAt {
    Start,
    End,
    Progress,
}

/// A marker on its route: at the start, the end, or the progress tip.
#[component]
pub fn MapRouteMarker(at: MapRouteAt, #[prop(optional, into)] label: Option<String>, children: Children) -> impl IntoView {
    let route = expect_context::<RouteContext>();
    let point = Memo::new(move |_| {
        route.coordinates.with_value(|p| match at {
            MapRouteAt::Start => p[0],
            MapRouteAt::End => *p.last().unwrap_or(&p[0]),
            MapRouteAt::Progress => part_of(p, route.progress.get()).1,
        })
    });
    view! {
        <MapMarker label=label.unwrap_or_default() latitude=Signal::derive(move || point.get().1) longitude=Signal::derive(move || point.get().0)>
            {children()}
        </MapMarker>
    }
}

/// One arc: an id, and where it runs from and to, as `(longitude, latitude)`.
#[derive(Clone, PartialEq, Debug)]
pub struct MapArcDatum {
    pub id: String,
    pub from: (f64, f64),
    pub to: (f64, f64),
}

/// Curved lines between pairs of points, such as flights from a hub.
#[component]
pub fn MapArc(
    data: Vec<MapArcDatum>,
    /// How far the arc bows from a straight line, as a share of its length;
    /// negative bows it the other way.
    #[prop(default = 0.2)]
    curvature: f64,
    #[prop(into, default = "var(--primary)".to_string())] color: String,
    #[prop(default = 1.5)] width: f64,
    #[prop(default = 0.4)] opacity: f64,
    #[prop(default = 3.0)] hover_width: f64,
    #[prop(default = 1.0)] hover_opacity: f64,
    /// Called with the arc's id as the pointer comes onto it, and `None` as it leaves.
    #[prop(optional, into)]
    on_arc_hover: Option<Callback<Option<String>>>,
) -> impl IntoView {
    let map = use_map();
    let hovered = RwSignal::new(None::<String>);
    let curve = move |a: &MapArcDatum| {
        let (ax, ay) = project(a.from, 0.0);
        let (bx, by) = project(a.to, 0.0);
        let (mx, my) = ((ax + bx) / 2.0, (ay + by) / 2.0);
        let (dx, dy) = (bx - ax, by - ay);
        let (cx, cy) = (mx - dy * curvature, my + dx * curvature);
        (0..=48)
            .map(|i| {
                let t = i as f64 / 48.0;
                let u = 1.0 - t;
                unproject((u * u * ax + 2.0 * u * t * cx + t * t * bx, u * u * ay + 2.0 * u * t * cy + t * t * by), 0.0)
            })
            .collect::<Vec<_>>()
    };
    let color = StoredValue::new(color);
    data.into_iter()
        .map(|a| {
            let points = StoredValue::new(curve(&a));
            let id = a.id.clone();
            let on = {
                let id = id.clone();
                Memo::new(move |_| hovered.with(|h| h.as_deref() == Some(id.as_str())))
            };
            let on = move || on.get();
            let enter = {
                let id = id.clone();
                move |_| {
                    hovered.set(Some(id.clone()));
                    if let Some(cb) = on_arc_hover {
                        cb.run(Some(id.clone()));
                    }
                }
            };
            view! {
                <svg aria-hidden="true" class="pointer-events-none absolute inset-0 size-full overflow-visible">
                    <path
                        d=move || points.with_value(|p| path_of(map, p))
                        fill="none"
                        stroke=color.get_value()
                        stroke-width=move || if on() { hover_width } else { width }
                        stroke-opacity=move || if on() { hover_opacity } else { opacity }
                        stroke-linecap="round"
                    />
                    // A wider, unseen line under the pointer, so a thin arc is easy to hover.
                    <path
                        class="pointer-events-[visibleStroke]"
                        d=move || points.with_value(|p| path_of(map, p))
                        fill="none"
                        stroke="transparent"
                        stroke-width="10"
                        on:pointerenter=enter
                        on:pointerleave=move |_| {
                            hovered.set(None);
                            if let Some(cb) = on_arc_hover {
                                cb.run(None);
                            }
                        }
                    />
                </svg>
            }
        })
        .collect_view()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mercator_round_trips() {
        for p in [(0.0, 0.0), (2.3376, 48.8545), (-122.4, 37.79), (151.2, -33.87)] {
            let (lng, lat) = unproject(project(p, 13.0), 13.0);
            assert!((lng - p.0).abs() < 1e-9 && (lat - p.1).abs() < 1e-9);
        }
        assert_eq!(project((0.0, 0.0), 0.0), (256.0, 256.0));
        let (part, tip) = part_of(&[(0.0, 0.0), (10.0, 0.0)], 0.5);
        assert_eq!(part.len(), 2);
        assert!((tip.0 - 5.0).abs() < 1e-9);
    }
}
