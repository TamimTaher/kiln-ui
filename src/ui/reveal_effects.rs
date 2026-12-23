//! A procedural image reveal and a wave transition between live panels.

use leptos::html::{Canvas, Div, Img};
use leptos::prelude::*;
use leptos::svg::Svg;
use leptos::wasm_bindgen::{closure::Closure, JsCast};
use std::f64::consts::{PI, TAU};
use std::fmt::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use web_sys::CanvasRenderingContext2d;

fn reduced_motion() -> bool {
    window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches())
}

/// Properties interpolated on entry. A reduced-motion preference removes travel and scale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EntranceMotion {
    #[default]
    Fade,
    Blur,
    Slide,
    Zoom,
    Combined,
}

impl EntranceMotion {
    fn classes(self) -> &'static str {
        match self {
            Self::Fade => "data-closed:opacity-0",
            Self::Blur => "motion-safe:data-closed:blur-[8px] motion-reduce:data-closed:opacity-0",
            Self::Slide => "motion-safe:data-closed:translate-y-8 motion-reduce:data-closed:opacity-0",
            Self::Zoom => "motion-safe:data-closed:scale-90 motion-reduce:data-closed:opacity-0",
            Self::Combined => "data-closed:opacity-0 motion-safe:data-closed:blur-sm motion-safe:data-closed:translate-y-6 motion-safe:data-closed:scale-95",
        }
    }
}

/// Reveals content on mount, when it enters the viewport, or when a caller switches `shown` on.
#[component]
pub fn Entrance(
    #[prop(optional)] motion: EntranceMotion,
    #[prop(optional)] in_view: bool,
    #[prop(optional, into)] shown: Option<Signal<bool>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let entered = RwSignal::new(false);
    if shown.is_none() {
        Effect::new(move |_| {
            let Some(el) = node.get() else { return };
            if !in_view {
                request_animation_frame(move || request_animation_frame(move || { let _ = entered.try_set(true); }));
                return;
            }
            let callback = Closure::<dyn FnMut(web_sys::js_sys::Array)>::new(move |entries: web_sys::js_sys::Array| {
                if entries.iter().filter_map(|entry| entry.dyn_into::<web_sys::IntersectionObserverEntry>().ok()).any(|entry| entry.is_intersecting()) {
                    let _ = entered.try_set(true);
                }
            });
            let Ok(observer) = web_sys::IntersectionObserver::new(callback.as_ref().unchecked_ref()) else {
                entered.set(true);
                return;
            };
            observer.observe(&el);
            let resources = StoredValue::new_local((observer, callback));
            on_cleanup(move || resources.with_value(|(observer, _)| observer.disconnect()));
        });
    }
    view! {
        <div data-slot="entrance" node_ref=node
            data-closed=move || (!shown.map_or_else(|| entered.get(), |shown| shown.get())).then_some("")
            class=format!("transition-[opacity,filter,translate,scale] duration-300 ease-out motion-reduce:transition-opacity {} {class}", motion.classes())>
            {children()}
        </div>
    }
}

/// Animates to the current content height after it reflows or changes.
#[component]
pub fn AutoHeight(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let content = NodeRef::<Div>::new();
    let measured = RwSignal::new(None::<i32>);
    Effect::new(move |_| {
        let Some(el) = content.get() else { return };
        measured.set(Some(el.offset_height()));
        let callback = Closure::<dyn FnMut()>::new({
            let el = el.clone();
            move || { let _ = measured.try_set(Some(el.offset_height())); }
        });
        let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) else { return };
        observer.observe(&el);
        let resources = StoredValue::new_local((observer, callback));
        on_cleanup(move || resources.with_value(|(observer, _)| observer.disconnect()));
    });
    view! {
        <div data-slot="auto-height" class=class>
            <div class="overflow-hidden motion-safe:transition-[height] motion-safe:duration-300 motion-safe:ease-out"
                style:height=move || measured.get().map(|height| format!("{height}px")).unwrap_or_else(|| "auto".into())>
                <div class="flow-root" node_ref=content>{children()}</div>
            </div>
        </div>
    }
}

/// A pointer-relative transform, applied only to the element inside the tracking area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PointerMotionKind {
    #[default]
    Magnetic,
    Tilt,
}

#[component]
pub fn PointerMotion(
    #[prop(optional)] kind: PointerMotionKind,
    #[prop(default = 12.0)] strength: f64,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let set = move |event: leptos::ev::PointerEvent, reset| {
        if event.pointer_type() == "touch" {
            return;
        }
        let Some(el) = event.current_target().and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
        let rect = el.get_bounding_client_rect();
        let point = |coordinate: f64, start: f64, length: f64| {
            if reset || length == 0.0 { 0.0 } else { ((coordinate - start) / length * 2.0 - 1.0).clamp(-1.0, 1.0) * strength }
        };
        let x = point(f64::from(event.client_x()), rect.left(), rect.width());
        let y = point(f64::from(event.client_y()), rect.top(), rect.height());
        let style = el.style();
        let _ = style.set_property("--pointer-x", &x.to_string());
        let _ = style.set_property("--pointer-y", &y.to_string());
    };
    let transform = match kind {
        PointerMotionKind::Magnetic => "motion-safe:[transform:translate(calc(var(--pointer-x,0)*1px),calc(var(--pointer-y,0)*1px))]",
        PointerMotionKind::Tilt => "motion-safe:[transform:perspective(650px)_rotateX(calc(var(--pointer-y,0)*-1deg))_rotateY(calc(var(--pointer-x,0)*1deg))]",
    };
    view! {
        <div data-slot="pointer-motion" class=class on:pointermove=move |event| set(event, false) on:pointerleave=move |event| set(event, true)>
            <div data-slot="pointer-motion-content" class=format!("motion-safe:transition-transform motion-safe:duration-250 motion-safe:ease-out {transform}")>
                {children()}
            </div>
        </div>
    }
}

/// The shape of a pointer effect. Each click creates an independent burst.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BurstShape {
    #[default]
    Ring,
    Ripple,
    Crosshair,
    Burst,
    Particles,
}

#[derive(Clone, Copy)]
struct BurstPoint {
    id: u32,
    x: f64,
    y: f64,
    shape: BurstShape,
}

const BURST_KEYFRAMES: &str = "@keyframes kiln-pointer-burst { from { opacity: 1; transform: translate(-50%, -50%) scale(.3); } to { opacity: 0; transform: translate(-50%, -50%) scale(1.6); } }
@keyframes kiln-particle-burst { from { opacity: 1; transform: translate(-50%, -50%) scale(1); } to { opacity: 0; transform: translate(var(--burst-x), var(--burst-y)) scale(.15); } }";

#[component]
pub fn PointerBurst(
    #[prop(optional, into)] shape: MaybeProp<BurstShape>,
    /// Starts at the center when the contents are activated from the keyboard.
    #[prop(optional)] center: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let bursts = RwSignal::new(Vec::<BurstPoint>::new());
    let next = StoredValue::new(0_u32);
    let burst = move |event: leptos::ev::MouseEvent| {
        if reduced_motion() {
            return;
        }
        let Some(el) = event.current_target().and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
        let rect = el.get_bounding_client_rect();
        let (x, y) = if center || event.detail() == 0 {
            (rect.width() / 2.0, rect.height() / 2.0)
        } else {
            (f64::from(event.client_x()) - rect.left(), f64::from(event.client_y()) - rect.top())
        };
        let id = next.get_value();
        next.set_value(id.wrapping_add(1));
        let point = BurstPoint { id, x, y, shape: shape.get_untracked().unwrap_or_default() };
        bursts.update(|points| points.push(point));
        set_timeout(move || { let _ = bursts.try_update(|points| points.retain(|point| point.id != id)); }, Duration::from_millis(620));
    };
    view! {
        <div data-slot="pointer-burst" class=format!("relative isolate {class}") on:click=burst>
            <style>{BURST_KEYFRAMES}</style>
            {children()}
            <div aria-hidden="true" class="pointer-events-none absolute inset-0 overflow-hidden rounded-[inherit] text-primary motion-reduce:hidden">
                <For each=move || bursts.get() key=|point| point.id children=move |point| {
                    let shape = match point.shape {
                        BurstShape::Ring => "rounded-full border-2 border-current",
                        BurstShape::Ripple => "rounded-full bg-current/40",
                        BurstShape::Crosshair => "before:absolute before:top-1/2 before:h-0.5 before:w-full before:bg-current after:absolute after:left-1/2 after:h-full after:w-0.5 after:bg-current",
                        BurstShape::Burst | BurstShape::Particles => "",
                    };
                    let pieces = match point.shape {
                        BurstShape::Burst => 8,
                        BurstShape::Particles => 12,
                        _ => 0,
                    };
                    view! {
                        <span data-slot="burst-instance" style=format!("left:{}px;top:{}px", point.x, point.y) class="absolute">
                            {(pieces == 0).then(|| view! {
                                <span class=format!("absolute size-10 {shape} [animation:kiln-pointer-burst_.5s_ease-out_both]")></span>
                            })}
                            {(0..pieces).map(|i| {
                                let angle = i as f64 * TAU / f64::from(pieces);
                                let distance = 26.0 + f64::from(i % 3) * 8.0;
                                view! {
                                    <span class="absolute size-1.5 rounded-full bg-current [animation:kiln-particle-burst_.48s_ease-out_both]"
                                        style=format!("--burst-x:{}px;--burst-y:{}px;animation-delay:{}ms", angle.cos() * distance, angle.sin() * distance, i * 9)></span>
                                }
                            }).collect_view()}
                        </span>
                    }
                } />
            </div>
        </div>
    }
}

const SHINE_KEYFRAMES: &str = "@keyframes kiln-shine { from { transform: translateX(-110%) skewX(-18deg); } to { transform: translateX(410%) skewX(-18deg); } }";

/// A light sweep started by the caller. Change `run` to replay it.
#[component]
pub fn Shine(
    #[prop(into)] run: Signal<u32>,
    #[prop(default = 1000)] duration_ms: u32,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-slot="shine" class=format!("relative isolate overflow-hidden {class}")>
            <style>{SHINE_KEYFRAMES}</style>
            {children()}
            <For each=move || Some(run.get()).filter(|epoch| *epoch != 0) key=|epoch| *epoch children=move |_| view! {
                <span aria-hidden="true" class="pointer-events-none absolute inset-y-0 start-0 w-1/3 bg-linear-to-r from-transparent via-primary/35 to-transparent motion-safe:[animation:kiln-shine_var(--shine-duration)_ease-in-out_both] motion-reduce:hidden"
                    style=format!("--shine-duration:{duration_ms}ms")></span>
            } />
        </div>
    }
}

/// A small frame animation. Each bit is the state of one dot, starting at the top left.
#[component]
pub fn MotionGrid(
    #[prop(default = 5)] columns: usize,
    #[prop(default = 5)] rows: usize,
    frames: &'static [u64],
    #[prop(default = 150)] frame_ms: u64,
    #[prop(into)] playing: Signal<bool>,
    #[prop(into)] label: String,
) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let visible = RwSignal::new(false);
    let index = RwSignal::new(0_usize);
    Effect::new(move |_| {
        let Some(el) = node.get() else { return };
        let callback = Closure::<dyn FnMut(web_sys::js_sys::Array)>::new(move |entries: web_sys::js_sys::Array| {
            let is_visible = entries.iter().filter_map(|entry| entry.dyn_into::<web_sys::IntersectionObserverEntry>().ok()).any(|entry| entry.is_intersecting());
            let _ = visible.try_set(is_visible);
        });
        let Ok(observer) = web_sys::IntersectionObserver::new(callback.as_ref().unchecked_ref()) else {
            visible.set(true);
            return;
        };
        observer.observe(&el);
        let resources = StoredValue::new_local((observer, callback));
        on_cleanup(move || resources.with_value(|(observer, _)| observer.disconnect()));
    });
    Effect::new(move |_| {
        if !playing.get() || !visible.get() || frames.len() < 2 {
            return;
        }
        if let Ok(timer) = set_interval_with_handle(move || {
            if !document().hidden() && !reduced_motion() {
                let _ = index.try_update(|current| *current = (*current + 1) % frames.len());
            }
        }, Duration::from_millis(frame_ms.max(60))) {
            on_cleanup(move || timer.clear());
        }
    });
    let cells = columns.saturating_mul(rows).min(64);
    view! {
        <div node_ref=node data-slot="motion-grid" role="img" aria-label=label class="grid w-fit gap-1"
            style=format!("grid-template-columns:repeat({},minmax(0,1fr))", columns.clamp(1,64))>
            {(0..cells).map(|bit| view! {
                <span aria-hidden="true" data-active=move || frames.get(index.get()).is_some_and(|frame| frame & (1_u64 << bit) != 0).then_some("")
                    class="size-2 rounded-full bg-muted motion-safe:transition-colors motion-safe:duration-100 data-active:bg-primary"></span>
            }).collect_view()}
        </div>
    }
}

/// Measure the scroll position in a labeled container and let its indicator catch up.
#[component]
pub fn ScrollProgress(
    #[prop(optional)] horizontal: bool,
    #[prop(default = "Scrollable contents".to_string(), into)] label: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let progress = RwSignal::new(0.0);
    let scroll = move |event: leptos::ev::Event| {
        let Some(el) = event.current_target().and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
        let (offset, range) = if horizontal {
            (f64::from(el.scroll_left()).abs(), el.scroll_width() - el.client_width())
        } else {
            (f64::from(el.scroll_top()), el.scroll_height() - el.client_height())
        };
        progress.set(if range > 0 { (offset / f64::from(range)).clamp(0.0, 1.0) } else { 0.0 });
    };
    view! {
        <div data-slot="scroll-progress" class=format!("relative {class}")>
            <div role="region" aria-label=label tabindex="0" on:scroll=scroll data-slot="scroll-progress-viewport"
                class=if horizontal { "overflow-x-auto" } else { "max-h-52 overflow-y-auto" }>{children()}</div>
            <div role="progressbar" aria-label="Scroll progress" aria-valuemin="0" aria-valuemax="100"
                aria-valuenow=move || (progress.get() * 100.0).round().to_string()
                class=if horizontal { "pointer-events-none absolute inset-x-0 top-0 h-1 overflow-hidden rounded-full bg-muted" } else { "pointer-events-none absolute inset-y-0 end-1 w-1 overflow-hidden rounded-full bg-muted" }>
                <div data-slot="scroll-progress-indicator" class=if horizontal {
                    "size-full rounded-full bg-primary ltr:origin-left rtl:origin-right motion-safe:transition-transform motion-safe:duration-200 motion-safe:ease-out"
                } else {
                    "size-full origin-top rounded-full bg-primary motion-safe:transition-transform motion-safe:duration-200 motion-safe:ease-out"
                }
                style:transform=move || format!("scale{}({})", if horizontal { "X" } else { "Y" }, progress.get())></div>
            </div>
        </div>
    }
}

/// Shrinks and blurs marked rows that approach an edge with more content to scroll.
#[component]
pub fn ScrollFadeItems(
    #[prop(default = "Scrollable items".to_string(), into)] label: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let scheduled = StoredValue::new(false);
    let schedule = move || {
        if scheduled.get_value() { return; }
        scheduled.set_value(true);
        request_animation_frame(move || {
            let _ = scheduled.try_update_value(|pending| *pending = false);
            let Some(el) = node.try_get_untracked().flatten() else { return };
            let Ok(children) = el.query_selector_all("[data-scroll-fade-item]") else { return };
            let bounds = el.get_bounding_client_rect();
            let top = el.scroll_top() > 0;
            let bottom = el.scroll_top() < el.scroll_height() - el.client_height();
            let updates: Vec<_> = (0..children.length()).filter_map(|index| {
                let row = children.item(index)?.dyn_into::<web_sys::HtmlElement>().ok()?;
                let rect = row.get_bounding_client_rect();
                // Read every row before writing any styles.
                let center = rect.top() + rect.height() / 2.0;
                let strength = |distance: f64| 1.0 - (distance / 56.0).clamp(0.0, 1.0);
                let intensity = (if top { strength(center - bounds.top()) } else { 0.0 })
                    .max(if bottom { strength(bounds.bottom() - center) } else { 0.0 });
                Some((row, intensity))
            }).collect();
            for (row, amount) in updates {
                let style = row.style();
                let _ = style.set_property("--row-shrink", &format!("{}", 1.0 - amount * 0.03));
                let _ = style.set_property("--row-blur", &format!("{}px", amount * 4.0));
            }
        });
    };
    Effect::new(move |_| {
        let Some(el) = node.get() else { return };
        schedule();
        let callback = Closure::<dyn FnMut()>::new(schedule);
        let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) else { return };
        observer.observe(&el);
        if let Some(contents) = el.first_element_child() { observer.observe(&contents); }
        let resources = StoredValue::new_local((observer, callback));
        on_cleanup(move || resources.with_value(|(observer, _)| observer.disconnect()));
    });
    view! {
        <div node_ref=node role="region" aria-label=label tabindex="0" data-slot="scroll-fade-items"
            class=format!("scroll-fade scroll-fade-8 [--scroll-fade-reveal:16px] overflow-y-auto motion-safe:[&_[data-scroll-fade-item]]:scale-(--row-shrink) motion-safe:[&_[data-scroll-fade-item]]:blur-(--row-blur) {class}")
            on:scroll=move |_| schedule()>
            {children()}
        </div>
    }
}

/// Drag the handle to stretch the coil. Releasing returns it to its anchor.
#[component]
pub fn Spring(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let position = RwSignal::new((0.0_f64, 0.0_f64));
    let pointer = StoredValue::new(None::<(i32, f64, f64)>);
    let turn = StoredValue::new(0_u32);
    let return_handle = move |(x, y): (f64, f64)| {
        animate(turn, if reduced_motion() { 0.0 } else { 720.0 }, move |step| {
            let distance = if step >= 1.0 { 0.0 } else { (-6.0 * step).exp() * (3.75 * PI * step).cos() };
            let _ = position.try_set((x * distance, y * distance));
        });
    };
    let start = move |event: leptos::ev::PointerEvent| {
        if !event.is_primary() || event.button() != 0 { return; }
        let Some(el) = event.current_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()) else { return };
        let _ = el.set_pointer_capture(event.pointer_id());
        turn.update_value(|run| *run = run.wrapping_add(1));
        let (x, y) = position.get_untracked();
        pointer.set_value(Some((event.pointer_id(), f64::from(event.client_x()) - x, f64::from(event.client_y()) - y)));
    };
    let drag = move |event: leptos::ev::PointerEvent| {
        let Some((id, x, y)) = pointer.get_value() else { return };
        if id == event.pointer_id() {
            position.set(((f64::from(event.client_x()) - x).clamp(-120.0, 120.0), (f64::from(event.client_y()) - y).clamp(-78.0, 78.0)));
        }
    };
    let release = move |event: leptos::ev::PointerEvent| {
        if pointer.get_value().is_some_and(|(id, _, _)| id == event.pointer_id()) {
            pointer.set_value(None);
            return_handle(position.get_untracked());
        }
    };
    let coil = move || {
        let (x, y) = position.get();
        let length = x.hypot(y);
        if length < 1.0 { return "0,0".to_string(); }
        let mut path = String::new();
        for i in 0..=32 {
            let fraction = f64::from(i) / 32.0;
            let offset = (fraction * 7.0 * TAU).sin() * (1.0 - length / 160.0).clamp(0.15, 1.0) * 9.0;
            let _ = write!(&mut path, "{:.1},{:.1} ", x * fraction - y / length * offset, y * fraction + x / length * offset);
        }
        path
    };
    view! {
        <div data-slot="spring" class=format!("relative isolate min-h-44 overflow-hidden {class}")>
            <svg aria-hidden="true" class="pointer-events-none absolute start-1/2 top-1/2 size-px overflow-visible text-muted-foreground">
                <polyline points=coil fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/>
            </svg>
            <button type="button" data-slot="spring-handle" aria-label="Drag the spring, or press Enter to bounce"
                class="absolute left-1/2 top-1/2 touch-none rounded-lg border bg-background px-4 py-2 text-sm font-medium shadow-sm outline-none focus-visible:ring-2 focus-visible:ring-ring active:cursor-grabbing cursor-grab"
                style:transform=move || { let (x,y) = position.get(); format!("translate(calc(-50% + {x}px), calc(-50% + {y}px))") }
                on:pointerdown=start on:pointermove=drag on:pointerup=release on:pointercancel=release on:lostpointercapture=release
                on:click=move |event: leptos::ev::MouseEvent| {
                    if event.detail() == 0 && !reduced_motion() {
                        position.set((72.0, -36.0));
                        return_handle((72.0, -36.0));
                    }
                }>{children()}</button>
        </div>
    }
}

/// Starts a view transition inside one element. The state update still runs on
/// browsers that lack scoped view transitions.
pub fn scoped_transition(root: &web_sys::Element, change: impl FnOnce() + 'static) {
    use leptos::wasm_bindgen::JsValue;
    use std::{cell::RefCell, rc::Rc};
    use web_sys::js_sys::{Function, Promise, Reflect};

    if reduced_motion() {
        change();
        return;
    }
    let Some(start) = Reflect::get(root.as_ref(), &"startViewTransition".into())
        .ok().and_then(|value| value.dyn_into::<Function>().ok()) else {
        change();
        return;
    };
    let pending = Rc::new(RefCell::new(Some(change)));
    let callback = Closure::once_into_js({
        let pending = pending.clone();
        move || {
            if let Some(change) = pending.borrow_mut().take() { change(); }
            Promise::resolve(&JsValue::UNDEFINED)
        }
    });
    if let Ok(transition) = start.call1(root.as_ref(), &callback) {
        for field in ["ready", "finished", "updateCallbackDone"] {
            if let Ok(promise) = Reflect::get(&transition, &field.into()).and_then(|value| value.dyn_into::<Promise>()) {
                leptos::task::spawn_local(async move { let _ = wasm_bindgen_futures::JsFuture::from(promise).await; });
            }
        }
    } else if let Some(change) = pending.borrow_mut().take() {
        change();
    }
}

/// Gives the same visual element a stable name in both views of a scoped transition.
#[component]
pub fn PageTransitionShared(
    #[prop(into)] name: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-slot="page-transition-shared" class=class style:view-transition-name=name>
            {children()}
        </div>
    }
}

// Use the current owner as the lifetime of each run. When a new target
// supersedes it, the next frame exits before it can draw stale content.
fn animate(turn: StoredValue<u32>, duration: f64, draw: impl Fn(f64) + 'static) {
    fn frame(
        turn: StoredValue<u32>,
        run: u32,
        start: f64,
        duration: f64,
        draw: impl Fn(f64) + 'static,
    ) {
        if turn.try_get_value() != Some(run) {
            return;
        }
        let progress = ((web_sys::js_sys::Date::now() - start) / duration).clamp(0.0, 1.0);
        draw(progress);
        if progress < 1.0 {
            request_animation_frame(move || frame(turn, run, start, duration, draw));
        }
    }

    let run = turn.get_value().wrapping_add(1);
    turn.set_value(run);
    if duration <= 0.0 {
        draw(1.0);
    } else {
        frame(turn, run, web_sys::js_sys::Date::now(), duration, draw);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageRevealPreset {
    #[default]
    OrganicPixels,
    MechanicPixels,
    GradientSweep,
}

impl ImageRevealPreset {
    pub fn name(self) -> &'static str {
        match self {
            Self::OrganicPixels => "organic-pixels",
            Self::MechanicPixels => "mechanic-pixels",
            Self::GradientSweep => "gradient-sweep",
        }
    }
}

const CANVAS_WIDTH: u32 = 768;
const CANVAS_HEIGHT: u32 = 432;
const PIXEL_COLORS: [&str; 8] = [
    "#152536", "#21364c", "#2e4c63", "#396979", "#508d91", "#76a6a0", "#b1c1aa", "#d9cfaf",
];

fn draw_veil(pen: &CanvasRenderingContext2d, preset: ImageRevealPreset, progress: f64, phase: f64) {
    let (width, height) = (f64::from(CANVAS_WIDTH), f64::from(CANVAS_HEIGHT));
    pen.clear_rect(0.0, 0.0, width, height);
    if progress >= 1.0 {
        return;
    }

    if preset == ImageRevealPreset::GradientSweep {
        let head = progress * 1.28 - 0.12;
        for x in 0..96 {
            let offset = f64::from(x) / 96.0;
            let from_head = offset - head;
            let alpha = (0.5 + from_head * 12.0).clamp(0.0, 1.0);
            let glow = (-30.0 * (from_head - 0.09).powi(2)).exp();
            let tone = ((glow * 5.5 + ((offset * 5.0 - phase).sin() + 1.0) * 0.55) as usize).min(7);
            pen.set_global_alpha(alpha);
            pen.set_fill_style_str(PIXEL_COLORS[tone]);
            pen.fill_rect(f64::from(x) * 8.0, 0.0, 8.0, height);
        }
    } else {
        let columns = 32u32;
        let rows = 18u32;
        let cell = width / f64::from(columns);
        for row in 0..rows {
            for column in 0..columns {
                let x = f64::from(column) / f64::from(columns - 1);
                let y = f64::from(row) / f64::from(rows - 1);
                let seed = column.wrapping_mul(2246822519).wrapping_add(row.wrapping_mul(3266489917));
                let seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let noise = f64::from(seed ^ (seed >> 15)) / f64::from(u32::MAX);
                let (pattern, threshold) = match preset {
                    ImageRevealPreset::OrganicPixels => {
                        let distance = ((x - 0.39).powi(2) + (y - 0.53).powi(2)).sqrt();
                        (8.0 * x + 5.0 * y + noise, (0.78 * distance + 0.2 * noise).clamp(0.05, 0.9))
                    }
                    ImageRevealPreset::MechanicPixels => {
                        let block = f64::from(row / 3) * 0.038;
                        (12.0 * x + f64::from(row % 3), 0.06 + 0.65 * x + block)
                    }
                    ImageRevealPreset::GradientSweep => unreachable!(),
                };
                let alpha = ((threshold + 0.09 - progress) / 0.09).clamp(0.0, 1.0);
                let bright = (0.47 + 0.29 * (pattern - phase).sin() + noise * 0.24).clamp(0.0, 1.0);
                let tone = (bright * 7.9) as usize;
                pen.set_global_alpha(alpha);
                pen.set_fill_style_str(PIXEL_COLORS[tone]);
                pen.fill_rect(f64::from(column) * cell, f64::from(row) * cell, cell, cell);
            }
        }
    }
    pen.set_global_alpha(1.0);
}

/// Cover an image with an animated placeholder until the image loads and
/// `pending` becomes false. The source is a normal image, including its alt
/// text, cache behavior, and support for remote URLs.
#[component]
pub fn ImageGenerationReveal(
    #[prop(into)] src: String,
    #[prop(into)] alt: String,
    #[prop(default = Signal::stored(false), into)] pending: Signal<bool>,
    #[prop(default = Signal::stored(ImageRevealPreset::default()), into)]
    preset: Signal<ImageRevealPreset>,
    #[prop(default = 820)] duration_ms: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let image = NodeRef::<Img>::new();
    let canvas = NodeRef::<Canvas>::new();
    let loaded = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let progress = RwSignal::new(0.0);
    let turn = StoredValue::new(0u32);

    Effect::new(move |_| {
        if let Some(image) = image.get() {
            if image.complete() {
                let valid = image.natural_width() > 0;
                loaded.set(valid);
                failed.set(!valid);
            }
        }
    });

    Effect::new(move |last: Option<bool>| {
        let preset = preset.get();
        let ready = loaded.get() && !pending.get();
        let failed = failed.get();
        let Some(canvas) = canvas.get() else { return ready };
        let pen = canvas.get_context("2d").ok().flatten().and_then(|ctx| ctx.dyn_into::<CanvasRenderingContext2d>().ok());
        if failed || ready && (pen.is_none() || last == Some(true)) {
            animate(turn, 0.0, move |_| progress.set(1.0));
            return ready;
        }
        let duration = if reduced_motion() { 0.0 } else if ready { f64::from(duration_ms) } else { 1500.0 };
        animate(turn, duration, move |step| {
            let amount = if ready { step } else { 0.0 };
            if let Some(pen) = &pen {
                draw_veil(pen, preset, amount, step * TAU);
            }
            progress.set(amount);
        });
        ready
    });

    let waiting = move || !failed.get() && (pending.get() || !loaded.get());
    view! {
        <div data-slot="image-generation-reveal" data-preset=move || preset.get().name()
            data-state=move || { if failed.get() { "error" } else if waiting() { "pending" } else if progress.get() >= 1.0 { "ready" } else { "revealing" } }
            class=format!("relative isolate aspect-video w-full overflow-hidden bg-muted {class}")>
            <div class="absolute inset-0" aria-busy=move || waiting().to_string()>
                <img node_ref=image src=src alt=alt class="absolute inset-0 size-full object-cover"
                    style:visibility=move || if waiting() || failed.get() { "hidden" } else { "visible" }
                    on:load=move |_| { loaded.set(true); failed.set(false); }
                    on:error=move |_| { failed.set(true); loaded.set(false); } />
                <canvas node_ref=canvas width=CANVAS_WIDTH height=CANVAS_HEIGHT aria-hidden="true"
                    class="pointer-events-none absolute inset-0 size-full"
                    style:visibility=move || { if failed.get() || progress.get() >= 1.0 { "hidden" } else { "visible" } } />
            </div>
            <span role="status" class="sr-only">{move || if waiting() { "Preparing image" } else { "" }}</span>
            <Show when=move || failed.get()>
                <div role="status" class="absolute inset-0 grid place-items-center p-4 text-center text-sm text-muted-foreground">
                    "Image unavailable"
                </div>
            </Show>
        </div>
    }
}

static NEXT_FILTER: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WaveDirection {
    #[default]
    Vertical,
    Horizontal,
    Center,
}

impl WaveDirection {
    pub fn name(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
            Self::Center => "center",
        }
    }
}

// The two renderings share the same contour: the panel clip uses percentages
// and the visible rim uses an SVG view box with the same dimensions.
fn wave_edge(direction: WaveDirection, amount: f64) -> (String, String) {
    let swell = (PI * amount).sin() * 8.0;
    let (mut clip, mut rim) = (String::from("polygon("), String::new());
    for i in 0..=32 {
        let across = f64::from(i) / 32.0;
        let bend = swell * (across * TAU * 1.1 + amount * 5.0).sin();
        let (x, y) = match direction {
            WaveDirection::Vertical => (across * 100.0, 105.0 - 110.0 * amount + bend),
            WaveDirection::Horizontal => (-5.0 + 110.0 * amount + bend, across * 100.0),
            WaveDirection::Center => {
                let angle = across * TAU;
                let radius = (78.0 * amount + bend).max(0.0);
                (50.0 + radius * angle.cos(), 50.0 + radius * angle.sin())
            }
        };
        let _ = write!(clip, "{x:.2}% {y:.2}%,");
        let _ = write!(rim, "{x:.2},{y:.2} ");
    }
    match direction {
        WaveDirection::Vertical => clip.push_str("100% 105%,0% 105%)"),
        WaveDirection::Horizontal => clip.push_str("-5% 100%,-5% 0%)"),
        WaveDirection::Center => { clip.pop(); clip.push(')'); }
    }
    (clip, rim)
}

/// Transition between two live views with a traveling colored rim and
/// momentary pixel displacement. Use opaque panel backgrounds and keep the
/// control that switches views outside the panels so its focus stays put.
#[component]
pub fn DistortionWave(
    #[prop(into)] revealed: Signal<bool>,
    #[prop(default = Signal::stored(WaveDirection::default()), into)] direction: Signal<WaveDirection>,
    #[prop(default = 760)] duration_ms: u32,
    #[prop(optional, into)] class: String,
    revealed_content: Children,
    children: Children,
) -> impl IntoView {
    let amount = RwSignal::new(if revealed.get_untracked() { 1.0_f64 } else { 0.0 });
    let turn = StoredValue::new(0u32);
    let crossfade = RwSignal::new(false);
    let filter_node = NodeRef::<Svg>::new();
    let filter_id = format!("transition-wave-{}", NEXT_FILTER.fetch_add(1, Ordering::Relaxed));
    let filter_url = format!("url(#{filter_id})");
    let filter = format!(r#"<defs><filter id="{filter_id}" x="-10%" y="-10%" width="120%" height="120%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency=".018 .035" numOctaves="2" seed="3" result="ripples"/><feDisplacementMap in="SourceGraphic" in2="ripples" scale="0" xChannelSelector="R" yChannelSelector="G"/></filter></defs>"#);

    Effect::new(move |_| {
        let target = if revealed.get() { 1.0 } else { 0.0 };
        let from = amount.get_untracked();
        let reduced = reduced_motion() || !web_sys::js_sys::Reflect::has(window().as_ref(), &"SVGFEDisplacementMapElement".into()).unwrap_or(false);
        crossfade.set(reduced);
        let duration = if reduced { f64::from(duration_ms.min(140)) } else { f64::from(duration_ms) };
        let distance = (target - from).abs();
        animate(turn, duration * distance, move |time| {
            let eased = time * time * (3.0 - 2.0 * time);
            amount.set(from + (target - from) * eased);
        });
    });

    let moving = move || amount.get() > 0.0 && amount.get() < 1.0;
    let traveling = move || moving() && !crossfade.get();
    let contour = Memo::new(move |_| wave_edge(direction.get(), amount.get()));
    Effect::new(move |_| {
        let scale = if traveling() { 22.0 * (PI * amount.get()).sin() } else { 0.0 };
        if let Some(filter) = filter_node.get().and_then(|node| node.query_selector("feDisplacementMap").ok().flatten()) {
            let _ = filter.set_attribute("scale", &format!("{scale:.2}"));
        }
    });

    view! {
        <div data-slot="distortion-wave" data-direction=move || direction.get().name()
            data-state=move || { if moving() { "transitioning" } else if amount.get() >= 1.0 { "revealed" } else { "initial" } }
            data-motion=move || if crossfade.get() { "fade" } else { "wave" }
            class=format!("relative isolate grid overflow-hidden {class}")>
            <svg node_ref=filter_node class="pointer-events-none absolute size-0" aria-hidden="true" inner_html=filter></svg>
            <div class="col-start-1 row-start-1 min-w-0 [&>*]:h-full" data-wave-panel="original"
                inert=move || { revealed.get() || amount.get() > 0.0 }
                style:visibility=move || { if amount.get() >= 1.0 { "hidden" } else { "visible" } }>
                {children()}
            </div>
            <div class="col-start-1 row-start-1 min-w-0 [&>*]:h-full" data-wave-panel="revealed"
                inert=move || { !revealed.get() || amount.get() < 1.0 }
                style:visibility=move || { if amount.get() <= 0.0 { "hidden" } else { "visible" } }
                style:opacity=move || if crossfade.get() { amount.get().to_string() } else { "1".to_string() }
                style:clip-path=move || if traveling() { contour.with(|shape| shape.0.clone()) } else { "none".into() }>
                <div class="h-full [&>*]:h-full" style:filter=move || if traveling() { filter_url.clone() } else { "none".into() }>
                    {revealed_content()}
                </div>
            </div>
            <svg class="pointer-events-none absolute inset-0 size-full" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true"
                style:visibility=move || if traveling() { "visible" } else { "hidden" }
                style:opacity=move || (PI * amount.get()).sin().to_string()>
                <polyline points=move || contour.with(|shape| shape.1.clone()) fill="none" stroke="#7878f2" stroke-opacity="0.44" stroke-width="9" vector-effect="non-scaling-stroke" />
                <polyline points=move || contour.with(|shape| shape.1.clone()) fill="none" stroke="#9bf2e1" stroke-width="2" vector-effect="non-scaling-stroke" />
            </svg>
        </div>
    }
}
