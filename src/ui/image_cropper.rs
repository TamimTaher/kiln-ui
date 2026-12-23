//! A crop box over a photo that people drag, resize and zoom, with a locked
//! aspect ratio or a circle for avatars. It only marks the region: the file
//! stays as it is until your code exports the crop.

use super::class::merge;
use leptos::ev;
use leptos::html::{Div, Img};
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};

/// A rectangle in the frame, in pixels on screen.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct CropRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Your handle on a cropper, to export the crop from outside it: make one
/// with `CropperApi::new()` and pass it as `api`.
#[derive(Clone, Copy)]
pub struct CropperApi {
    crop: RwSignal<Option<CropRect>>,
    zoom: RwSignal<f64>,
    offset: RwSignal<(f64, f64)>,
    frame: RwSignal<(f64, f64)>,
    image: NodeRef<Img>,
}

impl CropperApi {
    pub fn new() -> Self {
        CropperApi {
            crop: RwSignal::new(None),
            zoom: RwSignal::new(1.0),
            offset: RwSignal::new((0.0, 0.0)),
            frame: RwSignal::new((0.0, 0.0)),
            image: NodeRef::new(),
        }
    }

    /// The crop drawn from the photo's own pixels as a PNG data URL, at most
    /// `max` pixels on its longer side. The photo needs `crossorigin` set
    /// when it's on another site.
    pub fn cropped_data_url(&self, max: f64) -> Option<String> {
        let img = self.image.get_untracked()?;
        let c = self.crop.get_untracked()?;
        let (fw, fh) = self.frame.get_untracked();
        let (z, (ox, oy)) = (self.zoom.get_untracked(), self.offset.get_untracked());
        let (nw, nh) = (img.natural_width() as f64, img.natural_height() as f64);
        if fw <= 0.0 || nw <= 0.0 {
            return None;
        }
        // A frame point back to the photo: undo the pan and the zoom around
        // the frame's middle, then scale the frame to the file.
        let to_file = |x: f64, y: f64| (((x - fw / 2.0 - ox) / z + fw / 2.0) * nw / fw, ((y - fh / 2.0 - oy) / z + fh / 2.0) * nh / fh);
        let (sx, sy) = to_file(c.x, c.y);
        let (ex, ey) = to_file(c.x + c.width, c.y + c.height);
        let (sw, sh) = (ex - sx, ey - sy);
        let scale = (max / sw.max(sh)).min(1.0);
        let canvas = document().create_element("canvas").ok()?.dyn_into::<web_sys::HtmlCanvasElement>().ok()?;
        canvas.set_width((sw * scale).round().max(1.0) as u32);
        canvas.set_height((sh * scale).round().max(1.0) as u32);
        let ctx = canvas.get_context("2d").ok()??.dyn_into::<web_sys::CanvasRenderingContext2d>().ok()?;
        ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(&img, sx, sy, sw, sh, 0.0, 0.0, sw * scale, sh * scale).ok()?;
        canvas.to_data_url().ok()
    }
}

impl Default for CropperApi {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
struct Ctx {
    api: CropperApi,
    circle: bool,
    fixed: bool,
    ratio: Option<f64>,
    min: (f64, f64),
    max: (f64, f64),
    zooms: (f64, f64),
    dragging: RwSignal<bool>,
    initial: Option<CropRect>,
}

impl Ctx {
    fn ratio(&self) -> Option<f64> {
        if self.circle { Some(1.0) } else { self.ratio }
    }

    /// The first box: 80 percent of the frame, centered, in the locked ratio;
    /// a pinned box fills the frame's shorter side.
    fn start(&self) {
        let (fw, fh) = self.api.frame.get_untracked();
        if fw <= 0.0 || self.api.crop.get_untracked().is_some() {
            return;
        }
        let c = self.initial.unwrap_or_else(|| {
            let (share, ratio) = if self.fixed { (1.0, self.ratio().or(Some(1.0))) } else { (0.8, self.ratio()) };
            let (mut w, mut h) = (fw * share, fh * share);
            if let Some(r) = ratio {
                if w / r <= h {
                    h = w / r;
                } else {
                    w = h * r;
                }
            }
            let (w, h) = (w.clamp(self.min.0, self.max.0.min(fw)), h.clamp(self.min.1, self.max.1.min(fh)));
            let (w, h) = match ratio {
                Some(r) if w / r > h => (h * r, h),
                Some(r) => (w, w / r),
                None => (w, h),
            };
            CropRect { x: (fw - w) / 2.0, y: (fh - h) / 2.0, width: w, height: h }
        });
        self.api.crop.set(Some(c));
    }

    /// Keeps the photo over the crop box as it zooms and pans.
    fn pan_to(&self, (x, y): (f64, f64)) {
        let (fw, fh) = self.api.frame.get_untracked();
        let z = self.api.zoom.get_untracked();
        let Some(c) = self.api.crop.get_untracked() else { return };
        // The photo's edges are the frame's middle ± half its zoomed size,
        // plus the pan: keep them outside the box.
        let half_w = fw * z / 2.0;
        let half_h = fh * z / 2.0;
        let x = x.clamp((c.x + c.width) - fw / 2.0 - half_w, c.x - fw / 2.0 + half_w);
        let y = y.clamp((c.y + c.height) - fh / 2.0 - half_h, c.y - fh / 2.0 + half_h);
        if z >= 1.0 {
            self.api.offset.set((x, y));
        } else {
            self.api.offset.set((0.0, 0.0));
        }
    }

    fn zoom_by(&self, by: f64) {
        let z = (self.api.zoom.get_untracked() + by).clamp(self.zooms.0, self.zooms.1);
        self.api.zoom.set(z);
        self.pan_to(self.api.offset.get_untracked());
    }

    /// Moves the box, kept inside the frame.
    fn move_by(&self, dx: f64, dy: f64) {
        let (fw, fh) = self.api.frame.get_untracked();
        self.api.crop.update(|c| {
            if let Some(c) = c {
                c.x = (c.x + dx).clamp(0.0, (fw - c.width).max(0.0));
                c.y = (c.y + dy).clamp(0.0, (fh - c.height).max(0.0));
            }
        });
    }

    /// Moves the edges a handle holds, within the sizes and the frame, the
    /// ratio kept from the opposite edge or corner.
    fn resize(&self, from: CropRect, handle: &str, dx: f64, dy: f64) {
        let (fw, fh) = self.api.frame.get_untracked();
        let (left, top, right, bottom) = (from.x, from.y, from.x + from.width, from.y + from.height);
        let (mut l, mut t, mut r, mut b) = (left, top, right, bottom);
        if handle.contains('w') {
            l = (left + dx).clamp(0.0, right - self.min.0);
        }
        if handle.contains('e') {
            r = (right + dx).clamp(left + self.min.0, fw);
        }
        if handle.contains('n') {
            t = (top + dy).clamp(0.0, bottom - self.min.1);
        }
        if handle.contains('s') {
            b = (bottom + dy).clamp(top + self.min.1, fh);
        }
        let mut w = (r - l).clamp(self.min.0, self.max.0);
        let mut h = (b - t).clamp(self.min.1, self.max.1);
        if let Some(ratio) = self.ratio() {
            // The axis the handle moves leads; a corner follows the larger change.
            let lead_w = match handle {
                "n" | "s" => false,
                "e" | "w" => true,
                _ => (w - from.width).abs() / from.width >= (h - from.height).abs() / from.height,
            };
            if lead_w {
                h = w / ratio;
            } else {
                w = h * ratio;
            }
            // Room left in the frame from the fixed side.
            let room_w = if handle.contains('w') { right } else if handle.contains('e') { fw - left } else { fw };
            let room_h = if handle.contains('n') { bottom } else if handle.contains('s') { fh - top } else { fh };
            let fit = (room_w / w).min(room_h / h).min(1.0);
            w *= fit;
            h *= fit;
        }
        let x = if handle.contains('w') { right - w } else if handle.contains('e') { left } else { left + (from.width - w) / 2.0 };
        let y = if handle.contains('n') { bottom - h } else if handle.contains('s') { top } else { top + (from.height - h) / 2.0 };
        self.api.crop.set(Some(CropRect { x: x.clamp(0.0, (fw - w).max(0.0)), y: y.clamp(0.0, (fh - h).max(0.0)), width: w, height: h }));
    }
}

/// The frame: it fills the width it's given and takes the photo's own
/// proportions once the photo loads.
#[component]
pub fn ImageCropper(
    /// Your handle, to export the crop.
    #[prop(optional)]
    api: Option<CropperApi>,
    /// Width over height, held through every drag.
    #[prop(optional)]
    aspect_ratio: Option<f64>,
    /// A round crop, held at one to one. The export is the square around it.
    #[prop(optional)]
    circle: bool,
    /// Pins the box: a drag pans the photo under it instead.
    #[prop(optional)]
    fixed_crop_area: bool,
    /// The first box, in pixels on screen from the frame's top-left corner.
    #[prop(optional)]
    initial_crop: Option<CropRect>,
    #[prop(default = 40.0)] min_width: f64,
    #[prop(default = 40.0)] min_height: f64,
    #[prop(default = f64::INFINITY)] max_width: f64,
    #[prop(default = f64::INFINITY)] max_height: f64,
    #[prop(default = 1.0)] min_zoom: f64,
    #[prop(default = 5.0)] max_zoom: f64,
    /// The zoom, held in your signal.
    #[prop(optional)]
    zoom: Option<RwSignal<f64>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let mut api = api.unwrap_or_default();
    if let Some(z) = zoom {
        api.zoom = z;
    }
    let ctx = Ctx {
        api,
        circle,
        fixed: fixed_crop_area,
        ratio: aspect_ratio,
        min: (min_width, min_height),
        max: (max_width, max_height),
        zooms: (min_zoom, max_zoom),
        dragging: RwSignal::new(false),
        initial: initial_crop,
    };
    provide_context(ctx);
    // A zoom set from outside keeps the photo over the box too.
    Effect::new(move |_| {
        api.zoom.track();
        ctx.pan_to(api.offset.get_untracked());
    });
    let root = NodeRef::<Div>::new();
    let aspect = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        let Some(el) = root.get() else { return };
        let measure = {
            let el = el.clone();
            move || {
                let size = (el.client_width() as f64, el.client_height() as f64);
                if size != api.frame.get_untracked() && size.1 > 0.0 {
                    // A resize rescales the box with the frame.
                    let (ow, oh) = api.frame.get_untracked();
                    if ow > 0.0 {
                        api.crop.update(|c| {
                            if let Some(c) = c {
                                let (sx, sy) = (size.0 / ow, size.1 / oh);
                                *c = CropRect { x: c.x * sx, y: c.y * sy, width: c.width * sx, height: c.height * sy };
                            }
                        });
                    }
                    api.frame.set(size);
                    ctx.start();
                }
            }
        };
        let callback = Closure::<dyn Fn()>::new(measure);
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&el);
            let observer = StoredValue::new_local(observer);
            on_cleanup(move || observer.with_value(|o| o.disconnect()));
        }
        callback.forget();
        // The wheel zooms; not passive, so the page stays put.
        let wheel = Closure::<dyn Fn(web_sys::WheelEvent)>::new(move |ev: web_sys::WheelEvent| {
            ev.prevent_default();
            ctx.zoom_by(-ev.delta_y() / 500.0);
        });
        let options = web_sys::AddEventListenerOptions::new();
        options.set_passive(false);
        let _ = el.add_event_listener_with_callback_and_add_event_listener_options("wheel", wheel.as_ref().unchecked_ref(), &options);
        wheel.forget();
        // The frame takes the photo's proportions once it loads (16 / 9 if it fails).
        let fit = move |img: &web_sys::HtmlImageElement| {
            if img.natural_width() > 0 {
                aspect.set(Some(format!("{} / {}", img.natural_width(), img.natural_height())));
            } else if aspect.get_untracked().is_none() {
                aspect.set(Some("16 / 9".into()));
            }
        };
        if let Some(img) = api.image.get_untracked() {
            if img.complete() {
                fit(&img);
            }
        }
        let on = Closure::<dyn Fn(web_sys::Event)>::new(move |ev: web_sys::Event| {
            if let Some(img) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlImageElement>().ok()) {
                fit(&img);
            }
        });
        let _ = el.add_event_listener_with_callback_and_bool("load", on.as_ref().unchecked_ref(), true);
        let _ = el.add_event_listener_with_callback_and_bool("error", on.as_ref().unchecked_ref(), true);
        on.forget();
    });
    let description = move || {
        let c = api.crop.get().unwrap_or_default();
        format!(
            "Image cropper preview, {:.2}x zoom, 0 degrees rotation. Crop positioned at {}px from the left and {}px from the top with a size of {}px by {}px.",
            api.zoom.get(),
            c.x.round(),
            c.y.round(),
            c.width.round(),
            c.height.round()
        )
    };
    let crop_vars = move || {
        let c = api.crop.get().unwrap_or_default();
        format!(
            "--crop-width:{}px;--crop-height:{}px;--crop-x:{}px;--crop-y:{}px;--image-zoom:{};{}",
            c.width,
            c.height,
            c.x,
            c.y,
            api.zoom.get(),
            aspect.get().map(|a| format!("--cropper-aspect:{a}")).unwrap_or_default()
        )
    };
    view! {
        <div
            node_ref=root
            aria-description=description
            aria-label="Image cropper"
            aria-roledescription="Image cropper"
            class=merge(
                "relative aspect-(--cropper-aspect) w-full [--cropper-accent:var(--color-white)] [--cropper-handler-size:--spacing(2)] [--cropper-handler-width:--spacing(1)]",
                &class,
            )
            data-shape=if circle { "circle" } else { "rectangle" }
            data-slot="image-cropper"
            role="group"
            style=crop_vars
        >
            <div class="size-full overflow-hidden" data-slot="image-cropper-viewport">
                {children()}
            </div>
        </div>
    }
}

/// The photo. Hidden from assistive tech, so its alt is never read.
#[component]
pub fn ImageCropperImage(
    #[prop(into)] src: String,
    #[prop(into)] alt: String,
    /// `anonymous` for a photo on another site that you'll export.
    #[prop(optional, into)]
    cross_origin: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let api = ctx.api;
    view! {
        <img
            node_ref=api.image
            alt=alt
            aria-hidden="true"
            class=merge("pointer-events-none absolute left-0 top-0 size-full origin-center select-none object-fill backface-hidden", &class)
            crossorigin=cross_origin
            data-slot="image-cropper-image"
            draggable="false"
            role="presentation"
            src=src
            style=move || {
                let (x, y) = api.offset.get();
                format!("transform:translate({x}px,{y}px) scale({})", api.zoom.get())
            }
        />
    }
}

const HANDLES: [&str; 8] = ["n", "e", "s", "w", "ne", "se", "sw", "nw"];

/// The box, with its grid and its eight handles: a focusable slider.
#[component]
pub fn ImageCropperSelection(#[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let api = ctx.api;
    // A press: where it started, the handle (or none for a move), the box then.
    let press = StoredValue::new(None::<(f64, f64, Option<&'static str>, CropRect, (f64, f64))>);
    let begin = move |ev: &ev::PointerEvent, handle: Option<&'static str>| {
        if ev.button() != 0 {
            return;
        }
        ev.stop_propagation();
        let Some(c) = api.crop.get_untracked() else { return };
        if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
            let _ = el.set_pointer_capture(ev.pointer_id());
        }
        press.set_value(Some((ev.client_x() as f64, ev.client_y() as f64, handle, c, api.offset.get_untracked())));
        ctx.dragging.set(true);
    };
    let track = move |ev: ev::PointerEvent| {
        let Some((x, y, handle, from, offset)) = press.get_value() else { return };
        let (dx, dy) = (ev.client_x() as f64 - x, ev.client_y() as f64 - y);
        match handle {
            Some(h) => ctx.resize(from, h, dx, dy),
            None if ctx.fixed => ctx.pan_to((offset.0 + dx, offset.1 + dy)),
            None => {
                api.crop.set(Some(from));
                ctx.move_by(dx, dy);
            }
        }
    };
    let end = move |_| {
        press.set_value(None);
        ctx.dragging.set(false);
    };
    let key = move |ev: ev::KeyboardEvent| {
        let step = if ev.shift_key() { 10.0 } else if ev.ctrl_key() || ev.meta_key() { 50.0 } else { 1.0 };
        let (dx, dy) = match ev.key().as_str() {
            "ArrowUp" => (0.0, -step),
            "ArrowDown" => (0.0, step),
            "ArrowLeft" => (-step, 0.0),
            "ArrowRight" => (step, 0.0),
            "+" | "=" => {
                ev.prevent_default();
                ctx.zoom_by(0.1);
                return;
            }
            "-" | "_" => {
                ev.prevent_default();
                ctx.zoom_by(-0.1);
                return;
            }
            _ => return,
        };
        ev.prevent_default();
        let Some(c) = api.crop.get_untracked() else { return };
        if ctx.fixed {
            if !ev.alt_key() {
                let (ox, oy) = api.offset.get_untracked();
                ctx.pan_to((ox - dx, oy - dy));
            }
        } else if ev.alt_key() {
            ctx.resize(c, if dx != 0.0 { "e" } else { "s" }, dx, dy);
        } else {
            ctx.move_by(dx, dy);
        }
    };
    let shape = if ctx.circle { "circle" } else { "rectangle" };
    view! {
        <div
            aria-description="Use arrow keys to move the crop. Hold Alt with arrow keys to resize width or height. Press plus or minus to zoom."
            aria-label=format!("Crop selection area ({shape})")
            aria-roledescription="2d slider"
            aria-valuemax=move || (api.frame.get().0 - api.crop.get().unwrap_or_default().width).round()
            aria-valuemin="0"
            aria-valuenow=move || api.crop.get().unwrap_or_default().x.round()
            aria-valuetext=move || {
                let c = api.crop.get().unwrap_or_default();
                format!("Position X {}px, Y {}px. Size {}px by {}px.", c.x.round(), c.y.round(), c.width.round(), c.height.round())
            }
            class=merge(
                "absolute left-(--crop-x) top-(--crop-y) h-(--crop-height) w-(--crop-width) cursor-move touch-none border-2 border-white/64 shadow-[0_0_0_9999px_rgb(0_0_0/0.5)] outline-none backface-hidden focus-visible:border-(--cropper-accent) focus-visible:ring-[3px] focus-visible:ring-(--cropper-accent)/50 data-dragging:cursor-grabbing data-dragging:border-white/84 data-[shape=circle]:rounded-full",
                &class,
            )
            class:invisible=move || api.crop.get().is_none()
            data-dragging=move || ctx.dragging.get().then_some("")
            data-shape=shape
            data-slot="image-cropper-selection"
            role="slider"
            tabindex="0"
            on:keydown=key
            on:pointerdown=move |ev| begin(&ev, None)
            on:pointermove=track
            on:pointerup=end
            on:pointercancel=end
        >
            {["horizontal", "vertical"]
                .map(|axis| view! {
                    <div
                        class="pointer-events-none absolute border-white/40 opacity-0 transition-opacity duration-200 data-dragging:opacity-100 data-[axis=horizontal]:inset-x-0 data-[axis=horizontal]:inset-y-[33.33%] data-[axis=horizontal]:border-y data-[axis=vertical]:inset-x-[33.33%] data-[axis=vertical]:inset-y-0 data-[axis=vertical]:border-x motion-reduce:transition-none!"
                        data-axis=axis
                        data-dragging=move || ctx.dragging.get().then_some("")
                        data-slot="image-cropper-grid"
                    ></div>
                })
                .collect_view()}
            {(!ctx.fixed).then(|| {
                HANDLES
                    .map(|h| {
                        let (place, cursor, mark) = match h {
                            "n" => ("left-1/2 top-0 w-[96%]", "cursor-ns-resize", "size-1.5 opacity-0 hover:opacity-100"),
                            "s" => ("left-1/2 top-full w-[96%]", "cursor-ns-resize", "size-1.5 opacity-0 hover:opacity-100"),
                            "e" => ("left-full top-1/2 h-[96%]", "cursor-ew-resize", "size-1.5 opacity-0 hover:opacity-100"),
                            "w" => ("left-0 top-1/2 h-[96%]", "cursor-ew-resize", "size-1.5 opacity-0 hover:opacity-100"),
                            "ne" => ("left-full top-0", "cursor-nesw-resize", "size-(--cropper-handler-size) translate-x-[-2px] translate-y-[2px] border-t-4 border-r-4"),
                            "se" => ("left-full top-full", "cursor-nwse-resize", "size-(--cropper-handler-size) translate-x-[-2px] translate-y-[-2px] border-b-4 border-r-4"),
                            "sw" => ("left-0 top-full", "cursor-nesw-resize", "size-(--cropper-handler-size) translate-x-[2px] translate-y-[-2px] border-b-4 border-l-4"),
                            _ => ("left-0 top-0", "cursor-nwse-resize", "size-(--cropper-handler-size) translate-x-[2px] translate-y-[2px] border-l-4 border-t-4"),
                        };
                        view! {
                            <div
                                aria-hidden="true"
                                class=format!("absolute flex h-[calc(var(--cropper-handler-size)+8px)] min-w-[calc(var(--cropper-handler-size)+8px)] -translate-x-1/2 -translate-y-1/2 touch-none items-center justify-center {place} {cursor}")
                                data-position=h
                                data-slot="image-cropper-handle"
                                role="presentation"
                                on:pointerdown=move |ev| begin(&ev, Some(h))
                                on:pointermove=track
                                on:pointerup=end
                                on:pointercancel=end
                            >
                                <span class=format!("block border-(--cropper-accent) bg-(--cropper-accent) shadow-[0_1px_3px_rgb(0_0_0/0.3)] transition-transform hover:scale-110 {mark}")></span>
                            </div>
                        }
                    })
                    .collect_view()
            })}
        </div>
    }
}
