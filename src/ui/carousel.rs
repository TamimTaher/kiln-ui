//! A row of slides with Previous and Next buttons, swipe and arrow keys. The
//! track snaps to its slides on its own: no carousel library.

use super::button::{Button, Size, Variant};
use super::class::merge;
use super::sliding_number::SlidingNumber;
use leptos::ev;
use leptos::html::{Div, Section};
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum CarouselOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Where a slide comes to rest in the frame.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum CarouselAlign {
    #[default]
    Center,
    Start,
}

/// The carousel's state, to read or drive it from outside: make one with
/// `CarouselApi::new()` and pass it as `api`.
#[derive(Clone, Copy)]
pub struct CarouselApi {
    selected: RwSignal<usize>,
    /// Where the track can stop, in pixels along it.
    snaps: RwSignal<Vec<f64>>,
    playing: RwSignal<bool>,
    looping: RwSignal<bool>,
    animate: RwSignal<bool>,
}

impl CarouselApi {
    pub fn new() -> Self {
        CarouselApi {
            selected: RwSignal::new(0),
            snaps: RwSignal::new(Vec::new()),
            playing: RwSignal::new(false),
            looping: RwSignal::new(false),
            animate: RwSignal::new(true),
        }
    }

    /// The stop in view, from 0.
    pub fn selected(&self) -> usize {
        self.selected.get()
    }

    /// How many places the carousel can stop.
    pub fn count(&self) -> usize {
        self.snaps.with(Vec::len)
    }

    pub fn can_scroll_prev(&self) -> bool {
        self.count() > 1 && (self.looping.get() || self.selected.get() > 0)
    }

    pub fn can_scroll_next(&self) -> bool {
        let count = self.count();
        count > 1 && (self.looping.get() || self.selected.get() + 1 < count)
    }

    pub fn scroll_to(&self, index: usize) {
        let last = self.snaps.with_untracked(Vec::len).saturating_sub(1);
        self.go_to(index.min(last), true);
    }

    pub fn scroll_prev(&self) {
        self.step(false);
    }

    pub fn scroll_next(&self) {
        self.step(true);
    }

    fn go_to(&self, index: usize, animate: bool) {
        if self.selected.get_untracked() != index {
            self.animate.set(animate);
            self.selected.set(index);
        }
    }

    fn step(&self, next: bool) -> bool {
        let count = self.snaps.with_untracked(Vec::len);
        if count < 2 {
            return false;
        }
        let current = self.selected.get_untracked();
        let target = if next { current.checked_add(1).filter(|n| *n < count) } else { current.checked_sub(1) };
        if let Some(index) = target {
            self.go_to(index, true);
        } else if self.looping.get_untracked() {
            // Jump at the seam rather than animating across every slide.
            self.go_to(if next { 0 } else { count - 1 }, false);
        } else {
            return false;
        }
        true
    }

    /// Whether autoplay is running.
    pub fn is_playing(&self) -> bool {
        self.playing.get()
    }

    /// Whether autoplay is running, read without tracking it.
    pub fn playing_untracked(&self) -> bool {
        self.playing.get_untracked()
    }

    /// Starts autoplay, on a carousel given `autoplay`.
    pub fn play(&self) {
        self.playing.set(true);
    }

    pub fn stop(&self) {
        self.playing.set(false);
    }
}

impl Default for CarouselApi {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
struct Ctx {
    api: CarouselApi,
    orientation: CarouselOrientation,
    align: CarouselAlign,
    rtl: RwSignal<bool>,
    viewport: NodeRef<Div>,
    track: NodeRef<Div>,
    /// Pixels the pointer has dragged the track, while it does.
    drag: RwSignal<Option<f64>>,
    items: StoredValue<usize>,
    total: RwSignal<usize>,
    slide_stops: StoredValue<Vec<usize>>,
    scale: Option<f64>,
    visible: Option<usize>,
}

impl Ctx {
    fn vertical(&self) -> bool {
        self.orientation == CarouselOrientation::Vertical
    }

    fn offset(&self, stops: &[f64]) -> f64 {
        let stop = stops.get(self.api.selected.get()).copied().unwrap_or_default();
        (stop - self.drag.get().unwrap_or_default()).clamp(0.0, stops.last().copied().unwrap_or_default())
    }

    fn fractional_stop(&self, stops: &[f64]) -> f64 {
        let offset = self.offset(stops);
        let next = stops.partition_point(|stop| *stop < offset);
        match (next.checked_sub(1).and_then(|i| stops.get(i)), stops.get(next)) {
            (Some(a), Some(b)) => next as f64 - 1.0 + (offset - a) / (b - a),
            _ => 0.0,
        }
    }

    /// Where the track can stop: each slide lined up with the frame, kept
    /// inside the track's ends, with repeats dropped.
    fn measure(&self) {
        let (Some(view), Some(track)) = (self.viewport.get_untracked(), self.track.get_untracked()) else { return };
        let v = view.get_bounding_client_rect();
        let t = track.get_bounding_client_rect();
        let vertical = self.vertical();
        let rtl = window().get_computed_style(&view).ok().flatten()
            .and_then(|style| style.get_property_value("direction").ok())
            .is_some_and(|direction| direction == "rtl");
        self.rtl.set(rtl);
        // Distances from the frame's start edge, as if the track hadn't moved.
        let shift = |r: &web_sys::DomRect| -> (f64, f64) {
            if vertical {
                (r.top() - t.top(), r.bottom() - t.top())
            } else if rtl {
                (t.right() - r.right(), t.right() - r.left())
            } else {
                (r.left() - t.left(), r.right() - t.left())
            }
        };
        let frame = if vertical { v.height() } else { v.width() };
        let px = |el: &web_sys::Element, prop: &str| {
            window()
                .get_computed_style(el)
                .ok()
                .flatten()
                .and_then(|s| s.get_property_value(prop).ok())
                .and_then(|p| p.trim_end_matches("px").parse::<f64>().ok())
                .unwrap_or(0.0)
        };
        // Where the track starts in the frame before it moves: its negative margin.
        let origin = px(&track, if vertical { "margin-top" } else { "margin-inline-start" });
        let Ok(list) = track.query_selector_all(":scope > [data-slot=carousel-item]") else { return };
        let mut stops = vec![];
        let mut end = 0.0f64;
        for i in 0..list.length() {
            let Some(el) = list.item(i).and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok()) else { continue };
            let (a, b) = shift(&el.get_bounding_client_rect());
            let pad = px(&el, if vertical { "padding-top" } else { "padding-inline-start" });
            // The slide's own box, without the gap its padding makes.
            let (a, b) = (a + origin + pad, b + origin);
            end = end.max(b);
            stops.push(match self.align {
                CarouselAlign::Start => a,
                CarouselAlign::Center => (a + b) / 2.0 - frame / 2.0,
            });
        }
        let max = (end - frame).max(0.0);
        let mut snaps: Vec<f64> = vec![];
        let mut slide_stops = Vec::with_capacity(stops.len());
        for s in stops {
            let s = s.clamp(0.0, max);
            if snaps.last().is_none_or(|l| (l - s).abs() > 1.0) {
                snaps.push(s);
            }
            slide_stops.push(snaps.len() - 1);
        }
        let last = snaps.len().saturating_sub(1);
        self.slide_stops.set_value(slide_stops);
        self.api.snaps.set(snaps);
        if self.api.selected.get_untracked() > last {
            self.api.go_to(last, false);
        }
    }

    fn reveal_focused(&self, index: usize, target: &web_sys::Element) {
        let Some(view) = self.viewport.get_untracked() else { return };
        let frame = view.get_bounding_client_rect();
        let item = target.get_bounding_client_rect();
        let outside = if self.vertical() {
            item.top() < frame.top() - 1.0 || item.bottom() > frame.bottom() + 1.0
        } else {
            item.left() < frame.left() - 1.0 || item.right() > frame.right() + 1.0
        };
        if outside {
            if let Some(stop) = self.slide_stops.with_value(|stops| stops.get(index).copied()) {
                self.api.go_to(stop, false);
            }
        }
    }
}

/// The carousel: a region that holds the track and the buttons.
#[component]
pub fn Carousel(
    #[prop(optional)] orientation: CarouselOrientation,
    #[prop(optional)] align: CarouselAlign,
    /// Set an explicit right-to-left direction. Otherwise inherit it.
    #[prop(optional)]
    rtl: bool,
    /// Wraps previous, next and swipes at the ends when there are multiple stops.
    #[prop(optional)]
    looping: bool,
    /// Spacing between slides, such as `0.5rem` or `8px`.
    #[prop(into, default = "1rem".to_owned())]
    gap: String,
    /// Your handle on the carousel, to read the slide in view or move it.
    #[prop(optional)]
    api: Option<CarouselApi>,
    /// Runs when the selected stop changes. The index starts at zero.
    #[prop(optional, into)]
    on_select: Option<Callback<usize>>,
    /// Moves on a slide every this many milliseconds, from the last back to
    /// the first, until a drag or `api.stop()`.
    #[prop(optional)]
    autoplay: Option<u32>,
    /// Scales neighboring slides during snaps and drags. A typical value is `0.8`.
    #[prop(optional)] scale: Option<f64>,
    /// Keeps this many scaled neighbors in front of the remaining slides.
    #[prop(optional)] visible: Option<usize>,
    /// What the slides hold, such as Customer quotes.
    #[prop(into, default = "Carousel".to_string())]
    label: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let api = api.unwrap_or_default();
    api.looping.set(looping);
    let root = NodeRef::<Section>::new();
    let ctx = Ctx {
        api,
        orientation,
        align,
        rtl: RwSignal::new(rtl),
        viewport: NodeRef::new(),
        track: NodeRef::new(),
        drag: RwSignal::new(None),
        items: StoredValue::new(0),
        total: RwSignal::new(0),
        slide_stops: StoredValue::new(Vec::new()),
        scale: scale.filter(|scale| scale.is_finite() && *scale > 0.0 && *scale < 1.0),
        visible,
    };
    provide_context(ctx);
    if let Some(callback) = on_select {
        Effect::new(move |previous: Option<usize>| {
            let selected = api.selected();
            if previous.is_some_and(|index| index != selected) {
                untrack(|| callback.run(selected));
            }
            selected
        });
    }
    if let Some(delay) = autoplay {
        let reduced_motion = window().match_media("(prefers-reduced-motion: reduce)")
            .ok().flatten().is_some_and(|query| query.matches());
        api.playing.set(!reduced_motion);
        let handle = StoredValue::new_local(None::<IntervalHandle>);
        Effect::new(move |_| {
            handle.update_value(|h| {
                if let Some(h) = h.take() {
                    h.clear();
                }
            });
            if api.playing.get() {
                let h = set_interval_with_handle(
                    move || {
                        let hovering = root.try_get_untracked().flatten()
                            .is_some_and(|root| root.matches(":hover").unwrap_or(false));
                        if api.playing_untracked() && !hovering && !document().hidden() && !api.step(true) {
                            api.go_to(0, false);
                        }
                    },
                    std::time::Duration::from_millis(u64::from(delay.max(1))),
                )
                .ok();
                handle.set_value(h);
            }
        });
        on_cleanup(move || {
            handle.update_value(|h| {
                if let Some(h) = h.take() {
                    h.clear();
                }
            })
        });
    }
    let key = move |ev: ev::KeyboardEvent| {
        if ev.default_prevented() || ev.alt_key() || ev.ctrl_key() || ev.meta_key() || ev.shift_key() {
            return;
        }
        // Text fields and selects inside a slide keep their own arrow keys.
        let field = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()).is_some_and(|t| t.is_content_editable() || matches!(t.tag_name().as_str(), "INPUT" | "SELECT" | "TEXTAREA"));
        if field {
            return;
        }
        let (prev, next) = match (orientation, ctx.rtl.get_untracked()) {
            (CarouselOrientation::Vertical, _) => ("ArrowUp", "ArrowDown"),
            (_, true) => ("ArrowRight", "ArrowLeft"),
            _ => ("ArrowLeft", "ArrowRight"),
        };
        let k = ev.key();
        if (k == prev && api.step(false)) || (k == next && api.step(true)) {
            ev.prevent_default();
        }
    };
    let spacing = if ctx.vertical() {
        "[&:has(>[data-slot=carousel-previous]:not([data-overlay]))>[data-slot=carousel-content]]:mt-10 \
         [&:has(>[data-slot=carousel-next]:not([data-overlay]))>[data-slot=carousel-content]]:mb-10"
    } else {
        "@max-[24rem]/carousel:[&:has(>:is([data-slot=carousel-previous],[data-slot=carousel-next]):not([data-overlay]))>[data-slot=carousel-content]]:mb-10 \
         @min-[24rem]/carousel:[&:has(>[data-slot=carousel-previous]:not([data-overlay]))>[data-slot=carousel-content]]:ms-10 \
         @min-[24rem]/carousel:[&:has(>[data-slot=carousel-next]:not([data-overlay]))>[data-slot=carousel-content]]:me-10"
    };
    view! {
        <section node_ref=root aria-label=label aria-roledescription="carousel" dir=rtl.then_some("rtl")
            class=merge(&format!("@container/carousel relative grid w-full max-w-full min-w-0 {spacing}"), &class)
            style:--carousel-gap=gap
            data-slot="carousel"
            on:keydown=key
            on:focusin=move |_| if autoplay.is_some() { api.stop(); }
        >
            {children()}
        </section>
    }
}

/// The frame and its track of slides.
#[component]
pub fn CarouselContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let vertical = ctx.vertical();
    // Measure once the slides are in, and again whenever the frame resizes.
    Effect::new(move |_| {
        let (Some(view), Some(track)) = (ctx.viewport.get(), ctx.track.get()) else { return };
        ctx.measure();
        let callback = Closure::<dyn Fn()>::new(move || ctx.measure());
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&view);
            observer.observe(&track);
            let observer = StoredValue::new_local((observer, callback));
            on_cleanup(move || { let _ = observer.try_with_value(|(observer, _)| observer.disconnect()); });
        }
    });
    // Swipe: the track follows the pointer, then settles on the stop nearest
    // where it was let go, one further when it was flung.
    let start = StoredValue::new(None::<(i32, f64, f64, f64)>);
    let pos = move |ev: &ev::PointerEvent| if vertical { ev.client_y() as f64 } else { ev.client_x() as f64 };
    let down = move |ev: ev::PointerEvent| {
        if !ev.is_primary() || ev.button() != 0 || ev.pointer_type() == "mouse" && ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|t| t.closest("button,a,input,select,textarea").ok().flatten().is_some()) {
            return;
        }
        start.set_value(Some((ev.pointer_id(), pos(&ev), web_sys::js_sys::Date::now(), 0.0)));
    };
    let moved = move |ev: ev::PointerEvent| {
        let Some((pointer, x, t, _)) = start.get_value() else { return };
        if ev.pointer_id() != pointer { return; }
        if ev.pointer_type() == "mouse" && ev.buttons() & 1 == 0 {
            start.set_value(None);
            ctx.drag.set(None);
            return;
        }
        let d = pos(&ev) - x;
        if ctx.drag.get_untracked().is_none() && d.abs() < 4.0 {
            return;
        }
        if ctx.drag.get_untracked().is_none() {
            if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                let _ = el.set_pointer_capture(ev.pointer_id());
            }
            ctx.api.stop();
        }
        let d = if ctx.rtl.get_untracked() && !vertical { -d } else { d };
        start.set_value(Some((pointer, x, t, d)));
        ctx.drag.set(Some(d));
    };
    let up = move |ev: ev::PointerEvent| {
        let Some((pointer, _, t, d)) = start.get_value() else { return };
        if ev.pointer_id() != pointer { return; }
        start.set_value(None);
        if ctx.drag.get_untracked().is_none() {
            return;
        }
        ctx.drag.set(None);
        let api = ctx.api;
        api.animate.set(true);
        let fast = d.abs() / (web_sys::js_sys::Date::now() - t).max(1.0) > 0.5;
        let current = api.selected.get_untracked();
        let nearest = api.snaps.with_untracked(|snaps| {
            let here = snaps.get(current).copied().unwrap_or_default() - d;
            snaps.iter().enumerate().min_by(|a, b| (a.1 - here).abs().total_cmp(&(b.1 - here).abs())).map_or(0, |(i, _)| i)
        });
        let last = api.snaps.with_untracked(Vec::len).saturating_sub(1);
        let wraps = api.looping.get_untracked() && d.abs() >= 32.0 &&
            ((d < 0.0 && current == last) || (d > 0.0 && current == 0));
        if wraps || (nearest == current && fast) {
            api.step(d < 0.0);
        } else {
            api.scroll_to(nearest);
        }
    };
    let cancel = move |ev: ev::PointerEvent| {
        if start.get_value().is_some_and(|(pointer, ..)| pointer == ev.pointer_id()) {
            start.set_value(None);
            ctx.drag.set(None);
        }
    };
    let transform = move || {
        let at = ctx.api.snaps.with(|snaps| ctx.offset(snaps));
        let at = if ctx.rtl.get() && !vertical { at } else { -at };
        if vertical { format!("transform:translate3d(0,{at}px,0)") } else { format!("transform:translate3d({at}px,0,0)") }
    };
    view! {
        <div node_ref=ctx.viewport
            class=if vertical {
                "@container/carousel-content flow-root min-w-0 touch-pan-x overflow-clip outline-none focus-visible:ring-2 focus-visible:ring-ring"
            } else {
                "@container/carousel-content flow-root min-w-0 touch-pan-y overflow-clip outline-none focus-visible:ring-2 focus-visible:ring-ring"
            }
            data-slot="carousel-content" role="group" aria-label="Slides" tabindex="0"
            on:pointerdown=down on:pointermove=moved on:pointerup=up on:pointercancel=cancel
            on:lostpointercapture=move |event: ev::PointerEvent| {
                // Touch starts with implicit capture on the touched child.
                // Moving that capture to the viewport can bubble a loss from the child.
                if event.target() == event.current_target() { cancel(event); }
            }
        >
            <div
                node_ref=ctx.track
                class=move || merge(
                    &format!(
                        "flex {} {}",
                        if vertical { "-mt-(--carousel-gap) flex-col" } else { "-ms-(--carousel-gap)" },
                        if ctx.drag.get().is_some() || !ctx.api.animate.get() { "" } else { "transition-transform duration-500 ease-[cubic-bezier(0.25,1,0.5,1)] motion-reduce:transition-none" }
                    ),
                    &class,
                )
                style=transform
            >
                {children()}
            </div>
        </div>
    }
}

/// One slide, a group named by its place, such as 2 of 5.
#[component]
pub fn CarouselItem(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let index = ctx.items.get_value();
    ctx.items.set_value(index + 1);
    ctx.total.set(index + 1);
    let content = children();
    let motion = Memo::new(move |_| ctx.scale.map(|factor| ctx.api.snaps.with(|stops| {
        let center = ctx.offset(stops);
        let index = ctx.slide_stops.with_value(|slides| slides.get(index).copied()).unwrap_or(index);
        let displacement = stops.get(index).copied().unwrap_or(center) - center;
        let distance = (index as f64 - ctx.fractional_stop(stops)).abs();
        let step = if distance == 0.0 { 0.0 } else { displacement.abs() / distance };
        let mut scale_distance = distance.min(3.0);
        let translate = ctx.visible.map_or(0.0, |visible| {
            let visible = visible as f64;
            let front = distance.min(visible);
            let behind = (distance - visible).min(1.0);
            scale_distance = front + behind;
            // Keep the gap small between each pair of scaled slides. Slides
            // beyond the visible range stack just behind the last one.
            let compact = step * (1.0 + factor) / 2.0 * (1.0 - factor.powf(front)) / (1.0 - factor);
            let stacked = compact + step * behind * factor.powf(visible) * 0.16;
            displacement.signum() * (stacked - displacement.abs())
        });
        let offset = if ctx.rtl.get() && !ctx.vertical() { -translate } else { translate };
        (factor.powf(scale_distance), offset, (8.0 - distance).max(0.0).round() as u8)
    })));
    view! {
        <div
            aria-label=move || format!("{} of {}", index + 1, ctx.total.get())
            aria-roledescription="slide"
            class=merge(&format!("min-w-0 shrink-0 grow-0 basis-full {}", if ctx.vertical() { "pt-(--carousel-gap)" } else { "ps-(--carousel-gap)" }), &class)
            data-slot="carousel-item"
            role="group"
            style:z-index=move || ctx.visible.and_then(|_| motion.get().map(|(_, _, layer)| layer.to_string()))
            class:relative=ctx.visible.is_some() && ctx.scale.is_some()
            on:focusin=move |event: ev::FocusEvent| {
                if let Some(target) = event.target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()) {
                    ctx.reveal_focused(index, &target);
                }
            }
        >
            {if ctx.scale.is_some() {
                view! {
                    <div data-slot="carousel-slide-motion"
                        style:--slide-scale=move || motion.get().map(|(scale, _, _)| scale.to_string())
                        style:--slide-shift=move || motion.get().map(|(_, shift, _)| if ctx.vertical() { format!("0 {shift}px") } else { format!("{shift}px 0") })
                        class=move || if ctx.drag.get().is_some() || !ctx.api.animate.get() {
                        "motion-safe:[scale:var(--slide-scale)] motion-safe:[translate:var(--slide-shift)]"
                    } else {
                        "motion-safe:[scale:var(--slide-scale)] motion-safe:[translate:var(--slide-shift)] motion-safe:transition-[scale,translate] motion-safe:duration-500 motion-safe:ease-[cubic-bezier(.25,1,.5,1)]"
                    }>{content}</div>
                }.into_any()
            } else { content.into_any() }}
        </div>
    }
}

/// Slide jump controls with a single pill that stretches toward the next stop.
#[component]
pub fn CarouselDots(#[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let api = ctx.api;
    let direction = Memo::new(move |previous: Option<&(usize, bool)>| {
        let current = api.selected();
        (current, previous.is_none_or(|(old, _)| current >= *old))
    });
    let position = Memo::new(move |_| api.snaps.with(|stops| ctx.fractional_stop(stops)));
    let edge = move |end: bool| {
        let position = position.get();
        let fraction = position.fract();
        let spread = if end { (fraction * 2.0).min(1.0) } else { (2.0 * fraction - 1.0).max(0.0) };
        let dot = position.floor() + spread;
        let index = if end { api.count().saturating_sub(1) as f64 - dot } else { dot };
        format!("calc({index} * 1.5rem + 0.5rem)")
    };
    view! {
        <div class=merge("max-w-full overflow-x-auto rounded-full", &class)
            data-slot="carousel-dots" role="group" aria-label="Choose a slide">
            <div class="relative inline-flex">
              <div class="pointer-events-none absolute z-10 top-2 h-2 min-w-2 rounded-full bg-foreground motion-reduce:hidden"
                data-slot="carousel-dot-motion"
                style:inset-inline-start=move || edge(false)
                style:inset-inline-end=move || edge(true)
                style:transition=move || if ctx.drag.get().is_some() {
                    "none"
                } else if direction.get().1 {
                    "inset-inline-start 270ms ease-out 110ms, inset-inline-end 270ms ease-out"
                } else {
                    "inset-inline-start 270ms ease-out, inset-inline-end 270ms ease-out 110ms"
                }
              />
              <For each=move || 0..api.count() key=|index| *index children=move |index| view! {
                <button type="button"
                    data-slot="carousel-dot"
                    aria-current=move || (api.selected() == index).then_some("true")
                    aria-label=format!("Go to slide {}", index + 1)
                    class="relative grid size-6 shrink-0 cursor-pointer place-items-center rounded-full focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring [&[aria-current=true]>span]:motion-reduce:bg-foreground"
                    on:click=move |_| api.scroll_to(index)
                ><span aria-hidden="true" class="size-2 rounded-full bg-muted-foreground/35" /></button>
              } />
            </div>
        </div>
    }
}

/// The current slide number, with digits that roll as the selected stop changes.
#[component]
pub fn CarouselCounter(#[prop(optional, into)] class: String) -> impl IntoView {
    let api = expect_context::<Ctx>().api;
    view! {
        <div data-slot="carousel-counter" class=merge("text-xs text-muted-foreground tabular-nums", &class)>
            "Slide " <SlidingNumber value=Signal::derive(move || if api.count() == 0 { 0.0 } else { (api.selected() + 1) as f64 }) duration=350_u32 />
            " of " {move || api.count()}
        </div>
    }
}

fn arrow(next: bool, overlay: bool, label: Option<String>, class: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let api = ctx.api;
    // Placed by a wrapper: Button's own `relative` would beat an `absolute` passed to it.
    let place = match (ctx.vertical(), overlay, next) {
        (false, true, false) => "top-1/2 start-2 -translate-y-1/2",
        (false, true, true) => "top-1/2 end-2 -translate-y-1/2",
        (false, false, false) => "@max-[24rem]/carousel:bottom-0 @max-[24rem]/carousel:end-[calc(50%+0.25rem)] @min-[24rem]/carousel:top-1/2 @min-[24rem]/carousel:start-0 @min-[24rem]/carousel:-translate-y-1/2",
        (false, false, true) => "@max-[24rem]/carousel:bottom-0 @max-[24rem]/carousel:start-[calc(50%+0.25rem)] @min-[24rem]/carousel:top-1/2 @min-[24rem]/carousel:end-0 @min-[24rem]/carousel:-translate-y-1/2",
        (true, _, false) => "top-0 left-1/2 -translate-x-1/2",
        (true, _, true) => "bottom-0 left-1/2 -translate-x-1/2",
    };
    let turn = if ctx.vertical() { "rotate-90" } else { "" };
    let flip = if ctx.vertical() { "" } else { "rtl:rotate-180" };
    view! {
        <span class=merge(&format!("absolute z-10 flex {place}"), &class) data-slot=if next { "carousel-next" } else { "carousel-previous" }
            data-overlay=overlay.then_some("")>
            <Button
                class=format!("touch-manipulation aria-disabled:opacity-50 {turn}")
                attr:aria-disabled=move || (if next { !api.can_scroll_next() } else { !api.can_scroll_prev() }).to_string()
                attr:aria-label=label.unwrap_or_else(|| (if next { "Next slide" } else { "Previous slide" }).to_owned())
                on:click=move |_| if next { api.scroll_next() } else { api.scroll_prev() }
                pill=true
                size=Size::IconSm
                variant=Variant::Outline
            >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class=flip>
                    <path d=if next { "m9 18 6-6-6-6" } else { "m15 18-6-6 6-6" } />
                </svg>
            </Button>
        </span>
    }
}

/// Moves one slide back; off at the first.
#[component]
pub fn CarouselPrevious(
    #[prop(optional)] overlay: bool,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    arrow(false, overlay, label, class)
}

/// Moves one slide on; off at the last.
#[component]
pub fn CarouselNext(
    #[prop(optional)] overlay: bool,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    arrow(true, overlay, label, class)
}
