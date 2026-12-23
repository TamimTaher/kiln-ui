//! Opt-in playback of named SVG motions from Kiln's two icon collections.

use super::animated_icon_motion::{draw_paths, play_parts, repeats, Choreography, MotionRun};
use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};
use serde::Deserialize;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc, sync::OnceLock, time::Duration};
use web_sys::js_sys::Array;
use web_sys::{Element, Event, EventTarget, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit, KeyboardEvent, PointerEvent};

const SVG_NS: &str = "http://www.w3.org/2000/svg";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IconPack {
    Lucide,
    Hugeicons,
}

#[derive(Deserialize)]
struct SvgPart {
    tag: String,
    #[serde(default)]
    attributes: BTreeMap<String, String>,
    slot: Option<String>,
    #[serde(default)]
    children: Vec<SvgPart>,
}

/// An icon's vector parts, search metadata and named animation variants.
#[derive(Deserialize)]
pub struct AnimatedIconData {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub keywords: Vec<String>,
    svg: SvgPart,
}

// Shared Kiln keyframes keep the icon catalog independent of the animation engine.
fn presets() -> &'static BTreeMap<String, Choreography> {
    static PRESETS: OnceLock<BTreeMap<String, Choreography>> = OnceLock::new();
    PRESETS.get_or_init(|| {
        serde_json::from_value(serde_json::json!({
            "ring": {"glyph": {"animate": {"rotate": [0, -17, 12, -8, 4, 0], "transformOrigin": "50% 18%", "transition": {"duration": 0.56}}}},
            "pulse": {"glyph": {"animate": {"scale": [1, 0.83, 1.13, 1], "transition": {"duration": 0.42}}}},
            "lift": {"glyph": {"animate": {"y": [0, -3, 0, -1, 0], "transition": {"duration": 0.48}}}},
            "spin": {"glyph": {"animate": {"rotate": [0, 360], "transition": {"duration": 0.58, "ease": "easeInOut"}}}},
            "float-loop": {"glyph": {"animate": {"y": [0, -2, 0], "transition": {"duration": 1.4, "repeat": "infinite", "ease": "easeInOut"}}}}
        })).expect("valid Kiln motion presets")
    })
}

impl AnimatedIconData {
    fn default_motion(&self) -> &'static str {
        match self.id.split('-').next() {
            Some("bell" | "notification" | "alarm" | "phone") => "ring",
            Some("settings" | "refresh" | "loader" | "fan" | "rotate") => "spin",
            Some("arrow" | "upload" | "chevron" | "rocket" | "send") => "lift",
            _ => "pulse",
        }
    }

    pub fn variants(&self) -> impl Iterator<Item = &str> {
        std::iter::once("default").chain(presets().keys().map(String::as_str))
            .chain(["path", "path-loop"])
    }

    pub fn repeats(&self, variant: &str) -> bool {
        variant == "path-loop" || presets().get(variant).is_some_and(repeats)
    }
}

#[derive(Deserialize)]
struct Catalog {
    lucide: Vec<AnimatedIconData>,
    hugeicons: Vec<AnimatedIconData>,
}

pub fn animated_icons(pack: IconPack) -> &'static [AnimatedIconData] {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    let catalog = CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!("animated_icon_catalog.json")).expect("valid baked icon catalog")
    });
    match pack {
        IconPack::Lucide => &catalog.lucide,
        IconPack::Hugeicons => &catalog.hugeicons,
    }
}

pub fn animated_icon(pack: IconPack, id: &str) -> Option<&'static AnimatedIconData> {
    animated_icons(pack).iter().find(|icon| icon.id == id)
}

fn svg_node(document: &web_sys::Document, part: &SvgPart) -> Option<Element> {
    if !matches!(part.tag.as_str(), "svg" | "g" | "path" | "circle" | "line" | "polyline" | "polygon" | "rect" | "ellipse") {
        return None;
    }
    let element = document.create_element_ns(Some(SVG_NS), &part.tag).ok()?;
    for (attribute, value) in &part.attributes {
        if matches!(attribute.as_str(), "d" | "viewBox" | "fill" | "fill-rule" | "clip-rule" | "stroke"
            | "stroke-width" | "stroke-linecap" | "stroke-linejoin" | "stroke-dasharray" | "stroke-dashoffset"
            | "stroke-opacity" | "fill-opacity" | "opacity" | "width" | "height" | "x" | "y" | "x1" | "x2" | "y1"
            | "y2" | "cx" | "cy" | "r" | "rx" | "ry" | "points" | "transform" | "transform-origin"
            | "transform-box" | "style") && !value.contains("url(") {
            let _ = element.set_attribute(attribute, value);
        }
    }
    if let Some(slot) = part.slot.as_deref() {
        let _ = element.set_attribute("data-motion-part", slot);
        if element.get_attribute("style").is_none() {
            let _ = element.set_attribute("style", "transform-box:fill-box;transform-origin:center");
        }
    }
    if matches!(part.tag.as_str(), "path" | "circle" | "line" | "polyline" | "polygon" | "rect" | "ellipse") {
        let _ = element.set_attribute("pathLength", "1");
    }
    for child in &part.children {
        if let Some(child) = svg_node(document, child) {
            let _ = element.append_child(&child);
        }
    }
    Some(element)
}

/// Input modes attach to the icon or its immediate parent. An icon inside a
/// named button can therefore respond anywhere on that button.
#[derive(Clone, Copy, Default)]
pub struct IconTriggers {
    pub hover: bool,
    pub tap: bool,
    pub view: bool,
    pub parent: bool,
}

#[derive(Clone, Copy)]
pub struct IconPlayback {
    pub speed: f64,
    pub delay_ms: u32,
    pub repeat: bool,
    pub repeat_delay_ms: u32,
    pub view_margin: &'static str,
    pub view_once: bool,
    pub persist_on_end: bool,
    pub reset_on_end: bool,
    pub complete_on_stop: bool,
    pub initial: bool,
}

impl Default for IconPlayback {
    fn default() -> Self {
        Self { speed: 1.0, delay_ms: 0, repeat: false, repeat_delay_ms: 0, view_margin: "0px", view_once: true,
            persist_on_end: false, reset_on_end: false, complete_on_stop: false, initial: true }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Idle, Forward, Hold, Return, Between }

struct Player {
    root: Element,
    icon: &'static AnimatedIconData,
    variant: String,
    options: IconPlayback,
    run: MotionRun,
    timer: Option<TimeoutHandle>,
    phase: Phase,
    requested: bool,
    visible: bool,
}

impl Player {
    fn clear(&mut self) {
        self.stop_timer();
        self.cancel_tracks();
        self.phase = Phase::Idle;
        let _ = self.root.remove_attribute("data-icon-playing");
    }

    fn stop_timer(&mut self) {
        if let Some(timer) = self.timer.take() { timer.clear(); }
    }

    fn cancel_tracks(&mut self) {
        self.run.reset_geometry();
        for animation in self.run.animations.drain(..) { animation.cancel(); }
    }

    fn path(&self) -> bool { matches!(self.variant.as_str(), "path" | "path-loop") }

    fn loops(&self) -> bool { self.options.repeat || self.variant == "path-loop" || self.run.continuous }

    fn new_run(&self, reverse: bool) -> MotionRun {
        let speed = if self.options.speed.is_finite() { self.options.speed.clamp(0.05, 20.0) } else { 1.0 };
        let delay = if reverse { 0.0 } else { self.options.delay_ms as f64 };
        if self.path() {
            return if reverse { MotionRun::default() } else { draw_paths(&self.root, speed, delay) };
        }
        let motion = presets().get(&self.variant).or_else(|| presets().get(self.icon.default_motion()));
        motion.map_or_else(MotionRun::default, |motion| play_parts(&self.root, motion, speed, delay, reverse))
    }
}

fn after(player: &Rc<RefCell<Player>>, milliseconds: f64, next: fn(&Rc<RefCell<Player>>)) {
    let weak = Rc::downgrade(player);
    let timer = set_timeout_with_handle(move || {
        if let Some(player) = weak.upgrade() {
            player.borrow_mut().timer = None;
            next(&player);
        }
    }, Duration::from_secs_f64(milliseconds.max(0.0) / 1000.0 + 0.032));
    player.borrow_mut().timer = timer.ok();
}

fn new_iteration(player: &Rc<RefCell<Player>>) {
    if player.borrow().visible && player.borrow().requested { start(player, false); }
    else { player.borrow_mut().clear(); }
}

fn at_rest(player: &Rc<RefCell<Player>>) { player.borrow_mut().clear(); }

fn return_to_rest(player: &Rc<RefCell<Player>>) {
    let duration = {
        let mut state = player.borrow_mut();
        state.stop_timer();
        state.cancel_tracks();
        state.phase = Phase::Return;
        state.run = state.new_run(true);
        state.run.duration
    };
    if duration > 0.0 { after(player, duration, at_rest); }
    else { at_rest(player); }
}

fn forward_ended(player: &Rc<RefCell<Player>>) {
    let (looping, parked, abrupt, gap) = {
        let state = player.borrow();
        (state.loops() && state.requested,
            state.options.persist_on_end && (state.requested || state.phase == Phase::Forward),
            state.options.reset_on_end || state.path(), state.options.repeat_delay_ms as f64)
    };
    if looping {
        player.borrow_mut().phase = Phase::Between;
        after(player, gap, new_iteration);
    } else if parked {
        let mut state = player.borrow_mut();
        state.phase = Phase::Hold;
        let _ = state.root.remove_attribute("data-icon-playing");
    } else if abrupt {
        at_rest(player);
    } else {
        return_to_rest(player);
    }
}

fn start(player: &Rc<RefCell<Player>>, settle_immediately: bool) {
    let duration = {
        let mut state = player.borrow_mut();
        state.clear();
        state.run = state.new_run(false);
        if state.run.animations.is_empty() { return; }
        if settle_immediately {
            for animation in &state.run.animations { let _ = animation.finish(); }
            state.run.refresh_geometry();
            state.phase = Phase::Hold;
            return;
        }
        state.phase = Phase::Forward;
        let _ = state.root.set_attribute("data-icon-playing", "");
        state.run.duration
    };
    after(player, duration, forward_ended);
}

fn stop(player: &Rc<RefCell<Player>>) {
    let (phase, complete) = { let state = player.borrow(); (state.phase, state.options.complete_on_stop) };
    match phase {
        Phase::Idle | Phase::Return => {}
        Phase::Forward if complete => {}
        Phase::Forward => {
            if player.borrow().path() { at_rest(player); return; }
            let duration = {
                let mut state = player.borrow_mut();
                state.stop_timer();
                state.phase = Phase::Return;
                for animation in &state.run.animations {
                    if animation.current_time().is_some_and(|time| time > 0.0) { let _ = animation.reverse(); }
                    else { animation.cancel(); }
                }
                state.run.refresh_geometry();
                state.run.duration.min(600.0)
            };
            after(player, duration, at_rest);
        }
        Phase::Hold | Phase::Between => return_to_rest(player),
    }
}

type Listener = (EventTarget, &'static str, Closure<dyn FnMut(Event)>);

fn listen(listeners: &mut Vec<Listener>, target: &EventTarget, name: &'static str, handler: impl FnMut(Event) + 'static) {
    let handler = Closure::<dyn FnMut(Event)>::new(handler);
    if target.add_event_listener_with_callback(name, handler.as_ref().unchecked_ref()).is_ok() {
        listeners.push((target.clone(), name, handler));
    }
}

#[derive(Clone, Copy)]
struct Inputs {
    hovered: RwSignal<bool>,
    focused: RwSignal<bool>,
    held: RwSignal<bool>,
    press: RwSignal<u32>,
    visible: RwSignal<bool>,
    seen: RwSignal<bool>,
    reduced: RwSignal<bool>,
}

impl Inputs {
    fn new() -> Self {
        Self { hovered: RwSignal::new(false), focused: RwSignal::new(false), held: RwSignal::new(false),
            press: RwSignal::new(0), visible: RwSignal::new(true),
            seen: RwSignal::new(false), reduced: RwSignal::new(false) }
    }

    fn bind(self, target: &Element, root: &Element, triggers: IconTriggers, observe: bool, margin: &str) {
        let target: &EventTarget = target.as_ref();
        let mut events = Vec::new();
        if triggers.hover {
            listen(&mut events, target, "pointerenter", move |event| {
                if event.dyn_ref::<PointerEvent>().is_some_and(|pointer| pointer.pointer_type() != "touch") {
                    let _ = self.hovered.try_set(true);
                }
            });
            listen(&mut events, target, "focusin", move |event| {
                if event.target().and_then(|target| target.dyn_into::<Element>().ok())
                    .is_some_and(|element| element.matches(":focus-visible").unwrap_or(false)) {
                    let _ = self.focused.try_set(true);
                }
            });
            listen(&mut events, target, "focusout", move |_| { let _ = self.focused.try_set(false); });
        }
        if triggers.tap {
            listen(&mut events, target, "pointerdown", move |event| {
                if event.dyn_ref::<PointerEvent>().is_some_and(|pointer| pointer.button() == 0) {
                    let _ = self.held.try_set(true);
                    let _ = self.press.try_update(|press| *press = press.wrapping_add(1));
                }
            });
            for name in ["pointerup", "pointercancel", "lostpointercapture", "focusout"] {
                listen(&mut events, target, name, move |_| { let _ = self.held.try_set(false); });
            }
            listen(&mut events, target, "keydown", move |event| {
                if event.dyn_ref::<KeyboardEvent>().is_some_and(|key| !key.repeat() && matches!(key.key().as_str(), " " | "Enter")) {
                    let _ = self.held.try_set(true);
                    let _ = self.press.try_update(|press| *press = press.wrapping_add(1));
                }
            });
            listen(&mut events, target, "keyup", move |event| {
                if event.dyn_ref::<KeyboardEvent>().is_some_and(|key| matches!(key.key().as_str(), " " | "Enter")) {
                    let _ = self.held.try_set(false);
                }
            });
        }
        if triggers.hover || triggers.tap {
            listen(&mut events, target, "pointerleave", move |_| {
                let _ = self.hovered.try_set(false);
                let _ = self.held.try_set(false);
            });
        }
        if let Ok(Some(media)) = window().match_media("(prefers-reduced-motion: reduce)") {
            self.reduced.set(media.matches());
            let query = media.clone();
            listen(&mut events, media.as_ref(), "change", move |_| { let _ = self.reduced.try_set(query.matches()); });
        }
        let events = StoredValue::new_local(events);
        on_cleanup(move || {
            let _ = events.try_update_value(|events| for (target, name, handler) in events.drain(..) {
                let _ = target.remove_event_listener_with_callback(name, handler.as_ref().unchecked_ref());
            });
        });

        if observe {
            let callback = Closure::<dyn FnMut(Array)>::new(move |entries: Array| {
                let Some(entry) = entries.get(0).dyn_into::<IntersectionObserverEntry>().ok() else { return };
                let visible = entry.is_intersecting();
                let _ = self.visible.try_set(visible);
                if visible { let _ = self.seen.try_set(true); }
            });
            let options = IntersectionObserverInit::new();
            options.set_root_margin(margin);
            if let Ok(observer) = IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &options) {
                self.visible.set(false);
                observer.observe(root);
                let watcher = StoredValue::new_local((observer, callback));
                on_cleanup(move || { let _ = watcher.try_with_value(|(observer, _)| observer.disconnect()); });
            } else if triggers.view {
                self.seen.set(true);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct TriggerState { requested: bool, visible: bool, reduced: bool, replay: u32, press: u32, played: bool }

/// An inline SVG. It stays static until a supplied trigger is active or the
/// replay signal changes. With no label the icon is decorative.
#[component]
pub fn AnimatedIcon(
    #[prop(into)] icon: Signal<&'static AnimatedIconData>,
    #[prop(into, default = Signal::stored(String::from("default")))] animation: Signal<String>,
    #[prop(into, default = Signal::stored(false))] active: Signal<bool>,
    #[prop(into, default = Signal::stored(0_u32))] replay: Signal<u32>,
    #[prop(optional)] triggers: IconTriggers,
    #[prop(optional)] playback: IconPlayback,
    #[prop(default = 28)] size: u16,
    #[prop(optional, into)] label: Option<String>,
) -> impl IntoView {
    let host = NodeRef::<Span>::new();
    let inputs = Inputs::new();
    let started_active = active.get_untracked();
    let player = StoredValue::new_local(None::<Rc<RefCell<Player>>>);

    Effect::new(move |_| {
        let Some(host) = host.get() else { return };
        let icon = icon.get();
        let variant = animation.get();
        host.set_text_content(None);
        let Some(root) = svg_node(&document(), &icon.svg) else { return };
        let _ = root.set_attribute("width", &size.to_string());
        let _ = root.set_attribute("height", &size.to_string());
        let _ = root.set_attribute("focusable", "false");
        let _ = root.set_attribute("aria-hidden", "true");
        let _ = root.set_attribute("class", "block overflow-visible");
        let _ = host.append_child(&root);
        let _ = host.set_attribute("data-icon-name", &icon.id);
        let _ = host.set_attribute("data-icon-variant", &variant);
        let runtime = Rc::new(RefCell::new(Player { root, icon, variant, options: playback, run: MotionRun::default(),
            timer: None, phase: Phase::Idle, requested: false, visible: true }));
        player.update_value(|slot| *slot = Some(runtime));
        on_cleanup(move || { let _ = player.try_update_value(|slot| if let Some(runtime) = slot.take() { runtime.borrow_mut().clear(); }); });

        let host: Element = (*host).clone().into();
        let target = if triggers.parent {
            host.closest("button,a[href],summary,[role=button],[tabindex]").ok().flatten()
                .or_else(|| host.parent_element()).unwrap_or(host)
        } else { host };
        // The host remains mounted when the inspected icon changes.
        let can_loop = playback.repeat || icon.repeats(&animation.get_untracked());
        inputs.bind(&target, &target, triggers, triggers.view || can_loop, playback.view_margin);
        Effect::new(move |before: Option<TriggerState>| {
            let visible = inputs.visible.get();
            let requested = active.get() || inputs.hovered.get() || inputs.focused.get() || inputs.held.get() || (triggers.view &&
                if playback.view_once { inputs.seen.get() } else { visible });
            let mut state = TriggerState { requested, visible, replay: replay.get(), press: inputs.press.get(), reduced: inputs.reduced.get(),
                played: requested && before.is_some_and(|before| before.played && !before.reduced) };
            let Some(runtime) = player.try_with_value(Clone::clone).flatten() else { return state };
            { let mut runtime = runtime.borrow_mut(); runtime.requested = requested; runtime.visible = visible; }
            if state.reduced { at_rest(&runtime); }
            else if before.map_or(state.replay != 0, |previous| previous.replay != state.replay)
                || ((requested || playback.complete_on_stop) && before.is_some_and(|before| before.press != state.press)) {
                start(&runtime, false);
                state.played = requested;
            } else if requested && visible && (!state.played || before.is_some_and(|previous| !previous.visible && can_loop
                && runtime.borrow().phase == Phase::Idle)) {
                start(&runtime, !playback.initial && started_active && before.is_none_or(|previous| !previous.played && previous.requested));
                state.played = true;
            } else if !requested && before.is_some_and(|previous| previous.requested) { stop(&runtime); }
            state
        });
    });

    let role = label.as_ref().map(|_| "img");
    let hidden = label.is_none().then_some("true");
    view! {
        <span node_ref=host class="inline-flex shrink-0 align-middle" data-slot="animated-icon"
            aria-hidden=hidden role=role aria-label=label />
    }
}
