//! Translate Kiln's motion presets into browser keyframes.

use leptos::prelude::{request_animation_frame_with_handle, window, AnimationFrameRequestHandle};
use leptos::wasm_bindgen::JsCast;
use serde_json::{Map, Value};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
use web_sys::js_sys::{Function, Reflect, JSON};
use web_sys::{Animation, Element};

pub(super) type State = Map<String, Value>;

#[derive(serde::Deserialize)]
pub(super) struct PartMotion {
    #[serde(default)]
    initial: State,
    #[serde(default)]
    animate: State,
}

pub(super) type Choreography = BTreeMap<String, PartMotion>;

pub(super) fn repeats(motion: &Choreography) -> bool {
    motion.values().any(|part| part.animate.get("transition").and_then(Value::as_object).is_some_and(|timing| {
        timing.get("repeat").and_then(Value::as_str) == Some("infinite")
            || timing.values().any(|value| value.get("repeat").and_then(Value::as_str) == Some("infinite"))
    }))
}

#[derive(Default)]
pub(super) struct MotionRun {
    pub animations: Vec<Animation>,
    pub duration: f64,
    pub continuous: bool,
    geometry: Option<Rc<RefCell<GeometryRun>>>,
}

impl MotionRun {
    pub fn reset_geometry(&mut self) {
        if let Some(run) = self.geometry.take() {
            let mut run = run.borrow_mut();
            if let Some(frame) = run.frame.take() { frame.cancel(); }
            for track in &run.tracks { let _ = track.node.set_attribute("d", &track.original); }
        }
    }

    pub fn refresh_geometry(&self) {
        if let Some(run) = &self.geometry { GeometryRun::step(run); }
    }
}

struct PathFrame { template: Vec<String>, numbers: Vec<f64>, commands: String }

impl PathFrame {
    fn new(value: &str) -> Self {
        let value = value.strip_prefix("path(\"").and_then(|value| value.strip_suffix("\")")).unwrap_or(value);
        let mut parts = Vec::new();
        let mut numbers = Vec::new();
        let bytes = value.as_bytes();
        let mut cursor = 0;
        let mut end_of_number = 0;
        while cursor < bytes.len() {
            if !matches!(bytes[cursor], b'0'..=b'9' | b'.' | b'+' | b'-') { cursor += 1; continue; }
            let start = cursor;
            if matches!(bytes[cursor], b'+' | b'-') { cursor += 1; }
            while cursor < bytes.len() && bytes[cursor].is_ascii_digit() { cursor += 1; }
            if bytes.get(cursor) == Some(&b'.') {
                cursor += 1;
                while cursor < bytes.len() && bytes[cursor].is_ascii_digit() { cursor += 1; }
            }
            if bytes.get(cursor).is_some_and(|byte| matches!(byte, b'e' | b'E')) {
                cursor += 1;
                if bytes.get(cursor).is_some_and(|byte| matches!(byte, b'+' | b'-')) { cursor += 1; }
                while cursor < bytes.len() && bytes[cursor].is_ascii_digit() { cursor += 1; }
            }
            if let Ok(number) = value[start..cursor].parse::<f64>() {
                parts.push(value[end_of_number..start].to_owned());
                numbers.push(number);
                end_of_number = cursor;
            }
        }
        parts.push(value[end_of_number..].to_owned());
        let commands = parts.iter().flat_map(|part| part.chars().filter(char::is_ascii_alphabetic)).collect();
        Self { template: parts, numbers, commands }
    }

    fn interpolate(&self, to: &Self, ratio: f64) -> String {
        let compatible = self.commands == to.commands && self.numbers.len() == to.numbers.len();
        let frame = if ratio >= 0.5 { to } else { self };
        let mut path = String::new();
        for (index, part) in frame.template.iter().enumerate() {
            path.push_str(part);
            if let Some(value) = frame.numbers.get(index) {
                let value = if compatible { self.numbers[index] + (to.numbers[index] - self.numbers[index]) * ratio } else { *value };
                path.push_str(&format!(" {value}"));
            }
        }
        path
    }
}

struct PathTrack {
    node: Element,
    original: String,
    frames: Vec<PathFrame>,
    offsets: Vec<f64>,
    clock: Animation,
    end_time: f64,
}

impl PathTrack {
    fn update(&self) -> bool {
        let progress = |clock: &Animation| {
            let effect = Reflect::get(clock, &"effect".into()).ok()?;
            let get_timing = Reflect::get(&effect, &"getComputedTiming".into()).ok()?.dyn_into::<Function>().ok()?;
            let timing = get_timing.call0(&effect).ok()?;
            Reflect::get(&timing, &"progress".into()).ok()?.as_f64()
        };
        if let Some(progress) = progress(&self.clock) {
            let next = self.offsets.partition_point(|offset| *offset <= progress).clamp(1, self.frames.len() - 1);
            let first = self.offsets[next - 1];
            let last = self.offsets[next];
            let ratio = if last > first { (progress - first) / (last - first) } else { 1.0 };
            let path = self.frames[next - 1].interpolate(&self.frames[next], ratio.clamp(0.0, 1.0));
            let _ = self.node.set_attribute("d", &path);
        }
        self.clock.current_time().is_none_or(|time| {
            if self.clock.playback_rate() < 0.0 { time > 0.0 } else { time < self.end_time }
        })
    }
}

#[derive(Default)]
struct GeometryRun { tracks: Vec<PathTrack>, frame: Option<AnimationFrameRequestHandle> }

impl GeometryRun {
    fn step(run: &Rc<RefCell<Self>>) {
        let mut state = run.borrow_mut();
        if let Some(previous) = state.frame.take() { previous.cancel(); }
        let mut active = false;
        for track in &state.tracks { active |= track.update(); }
        if active {
            let weak = Rc::downgrade(run);
            state.frame = request_animation_frame_with_handle(move || {
                if let Some(run) = weak.upgrade() { Self::step(&run); }
            }).ok();
        }
    }
}

fn css_value(property: &str, value: &Value) -> Option<String> {
    let number = value.as_f64();
    let raw = match value {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        _ => return None,
    };
    Some(match property {
        "x" | "y" | "z" => {
            let axis = property.to_ascii_uppercase();
            let length = if number.is_some() { format!("{raw}px") } else { raw };
            format!("translate{axis}({length})")
        }
        "rotate" | "rotateX" | "rotateY" | "rotateZ" | "skewX" | "skewY" => {
            let angle = if number.is_some() { format!("{raw}deg") } else { raw };
            format!("{property}({angle})")
        }
        "scale" | "scaleX" | "scaleY" => format!("{property}({raw})"),
        "perspective" => if number.is_some() { format!("perspective({raw}px)") } else { format!("perspective({raw})") },
        "d" if !raw.starts_with("path(") && raw != "none" => format!("path(\"{raw}\")"),
        "cx" | "cy" | "r" | "rx" | "ry" | "width" | "height" if number.is_some() => format!("{raw}px"),
        "pathLength" => format!("{raw} 1"),
        "pathOffset" => number.map_or(raw, |number| (-number).to_string()),
        _ => raw,
    })
}

fn css_property(property: &str) -> (&str, bool) {
    match property {
        "x" | "y" | "z" | "rotate" | "rotateX" | "rotateY" | "rotateZ" | "skewX" | "skewY"
        | "scale" | "scaleX" | "scaleY" | "perspective" => ("transform", true),
        "pathLength" => ("strokeDasharray", false),
        "pathOffset" => ("strokeDashoffset", false),
        name => (name, false),
    }
}

fn default_value(node: &Element, property: &str) -> String {
    let (name, additive) = css_property(property);
    match property {
        "pathLength" => "1 1".into(),
        "scale" | "scaleX" | "scaleY" => css_value(property, &Value::from(1)).unwrap_or_default(),
        _ if additive => css_value(property, &Value::from(0)).unwrap_or_default(),
        _ => {
            let kebab = name.chars().flat_map(|letter| {
                if letter.is_ascii_uppercase() { vec!['-', letter.to_ascii_lowercase()] } else { vec![letter] }
            }).collect::<String>();
            window().get_computed_style(node).ok().flatten()
                .and_then(|style| style.get_property_value(&kebab).ok()).unwrap_or_default()
        }
    }
}

fn easing(value: Option<&Value>, spring: bool) -> String {
    match value {
        Some(Value::String(value)) => match value.as_str() {
            "easeIn" => "ease-in".into(),
            "easeOut" => "ease-out".into(),
            "easeInOut" => "ease-in-out".into(),
            "backIn" => "cubic-bezier(.36,0,.66,-.56)".into(),
            "backOut" => "cubic-bezier(.34,1.56,.64,1)".into(),
            "backInOut" => "cubic-bezier(.68,-.6,.32,1.6)".into(),
            "circIn" => "cubic-bezier(.55,0,1,.45)".into(),
            "circOut" => "cubic-bezier(0,.55,.45,1)".into(),
            "circInOut" => "cubic-bezier(.85,0,.15,1)".into(),
            known @ ("linear" | "ease" | "ease-in" | "ease-out" | "ease-in-out") => known.into(),
            _ => "ease-out".into(),
        },
        Some(Value::Array(values)) if values.len() == 4 && values.iter().all(Value::is_number) => {
            format!("cubic-bezier({},{},{},{})", values[0], values[1], values[2], values[3])
        }
        _ if spring => "cubic-bezier(.23,1.34,.58,1)".into(),
        _ => "ease-out".into(),
    }
}

fn frames_for(
    property: &str,
    start: Option<&Value>,
    end: &Value,
    fallback: &str,
    reverse: bool,
) -> Vec<String> {
    if reverse {
        let last = end.as_array().and_then(|values| values.last()).unwrap_or(end);
        let first = start.and_then(|first| css_value(property, first)).unwrap_or_else(|| fallback.to_owned());
        return vec![css_value(property, last).unwrap_or_else(|| fallback.to_owned()), first];
    }
    if let Some(values) = end.as_array().filter(|values| values.len() >= 2) {
        values.iter().map(|value| css_value(property, value).unwrap_or_else(|| fallback.to_owned())).collect()
    } else {
        let end = end.as_array().and_then(|values| values.last()).unwrap_or(end);
        let from = start.and_then(|first| css_value(property, first)).unwrap_or_else(|| fallback.to_owned());
        vec![from, css_value(property, end).unwrap_or_else(|| fallback.to_owned())]
    }
}

fn native_track(node: &Element, settings: &Value, keyframes: Value) -> Option<Animation> {
    // Older engines can decline an unsupported property without losing the glyph.
    let method = Reflect::get(node, &"animate".into()).ok()?.dyn_into::<Function>().ok()?;
    let keyframes = JSON::parse(&keyframes.to_string()).ok()?;
    let settings = JSON::parse(&settings.to_string()).ok()?;
    method.call2(node, &keyframes, &settings).ok()?.dyn_into().ok()
}

fn style(node: &Element, property: &str, value: &str) {
    if let Ok(style) = Reflect::get(node, &"style".into()).and_then(|style| style.dyn_into::<web_sys::CssStyleDeclaration>()) {
        let _ = style.set_property(property, value);
    }
}

fn native_path_support() -> bool {
    let Ok(css) = Reflect::get(&window(), &"CSS".into()) else { return false };
    let Ok(supports) = Reflect::get(&css, &"supports".into()).and_then(|method| method.dyn_into::<Function>()) else { return false };
    supports.call2(&css, &"d".into(), &"path(\"M0 0L1 1\")".into()).ok().and_then(|value| value.as_bool()).unwrap_or(false)
}

fn stagger_for(node: &Element, motion: &Choreography) -> f64 {
    let Some(parent) = node.parent_element() else { return 0.0 };
    let Some(slot) = parent.get_attribute("data-motion-part") else { return 0.0 };
    let delay = motion.get(&slot).and_then(|part| part.animate.get("transition"))
        .and_then(|timing| timing.get("staggerChildren")).and_then(Value::as_f64).unwrap_or_default();
    if delay == 0.0 { return 0.0; }
    let mut previous = node.previous_element_sibling();
    let mut index = 0_u32;
    while let Some(part) = previous {
        if part.has_attribute("data-motion-part") { index += 1; }
        previous = part.previous_element_sibling();
    }
    f64::from(index) * delay
}

pub(super) fn play_parts(
    root: &Element,
    motion: &Choreography,
    speed: f64,
    delay: f64,
    reverse: bool,
) -> MotionRun {
    let mut run = MotionRun::default();
    let native_d = native_path_support();
    for (slot, part) in motion {
        let Some(node) = root.query_selector(&format!("[data-motion-part=\"{slot}\"]")).ok().flatten()
            .or_else(|| (root.get_attribute("data-motion-part").as_ref() == Some(slot)).then(|| root.clone())) else { continue };
        let (target, source) = if reverse { (&part.initial, &part.animate) } else { (&part.animate, &part.initial) };
        let transition = target.get("transition");
        if let Some(origin) = target.get("transformOrigin").or_else(|| source.get("transformOrigin")).and_then(Value::as_str) {
            style(&node, "transform-origin", origin);
        } else {
            let origin = |key| target.get(key).or_else(|| source.get(key)).and_then(|value| {
                value.as_str().map(str::to_owned).or_else(|| value.as_f64().map(|number| format!("{}%", number * 100.0)))
            });
            let (x, y) = (origin("originX"), origin("originY"));
            if x.is_some() || y.is_some() {
                style(&node, "transform-origin", &format!("{} {}", x.as_deref().unwrap_or("50%"), y.as_deref().unwrap_or("50%")));
            }
        }
        let stagger = if reverse { 0.0 } else { stagger_for(&node, motion) };
        for (property, end) in &part.animate {
            if matches!(property.as_str(), "transition" | "transitionEnd" | "transformOrigin" | "originX" | "originY" | "originZ") {
                continue;
            }
            let (name, additive) = css_property(property);
            let fallback = if property == "d" && !native_d { node.get_attribute("d").unwrap_or_default() } else { default_value(&node, property) };
            let values = frames_for(property, part.initial.get(property), end, &fallback, reverse);
            if property != "perspective" && values.windows(2).all(|pair| pair[0] == pair[1]) { continue; }
            let setting = |key: &str| transition.and_then(|transition| {
                transition.get(property).and_then(|specific| specific.get(key))
                    .or_else(|| transition.get("default").and_then(|specific| specific.get(key)))
                    .or_else(|| transition.get(key))
            });
            let spring = setting("type").and_then(Value::as_str) == Some("spring");
            let duration = setting("duration").or_else(|| setting("visualDuration")).and_then(Value::as_f64)
                .unwrap_or(if reverse { 0.18 } else if spring { 0.48 } else { 0.30 }) * 1000.0 / speed;
            let delay = (delay + (setting("delay").and_then(Value::as_f64).unwrap_or_default() + stagger) * 1000.0 / speed).max(0.0);
            let repeat = setting("repeat");
            let repetitions = repeat.and_then(Value::as_f64).unwrap_or_default().clamp(0.0, 24.0) + 1.0;
            let direction = match setting("repeatType").and_then(Value::as_str) {
                Some("reverse" | "mirror") => "alternate",
                _ => "normal",
            };
            let times = setting("times").and_then(Value::as_array).filter(|times| times.len() == values.len());
            let ease = setting("ease");
            let segmented = ease.and_then(Value::as_array).filter(|parts| !parts.iter().all(Value::is_number));
            let mut frames = Vec::with_capacity(values.len());
            for (index, value) in values.iter().enumerate() {
                let mut frame = Map::new();
                frame.insert(name.into(), Value::from(value.as_str()));
                if additive { frame.insert("composite".into(), Value::from("add")); }
                if let Some(offset) = times.and_then(|times| times[index].as_f64()) {
                    frame.insert("offset".into(), Value::from(offset.clamp(0.0, 1.0)));
                }
                if let Some(piece) = segmented.and_then(|parts| parts.get(index)) {
                    frame.insert("easing".into(), Value::from(easing(Some(piece), false)));
                }
                frames.push(Value::Object(frame));
            }
            let settings = serde_json::json!({
                "duration": duration.max(0.0), "delay": delay, "direction": direction,
                "iterations": repetitions, "fill": "both",
                "easing": if segmented.is_some() {"linear".to_owned()} else {easing(ease, spring)},
            });
            let geometry = property == "d" && !native_d;
            let keyframes = if geometry { Value::Array(Vec::new()) } else { Value::Array(frames) };
            if let Some(animation) = native_track(&node, &settings, keyframes) {
                let end_time = duration * repetitions + delay;
                if let Some(original) = geometry.then(|| node.get_attribute("d")).flatten() {
                    let offsets = (0..values.len()).map(|index| times.and_then(|times| times[index].as_f64())
                        .unwrap_or(index as f64 / (values.len() - 1) as f64)).collect();
                    let frames = values.iter().map(|value| PathFrame::new(value)).collect();
                    let playback = run.geometry.get_or_insert_with(|| Rc::new(RefCell::new(GeometryRun::default())));
                    playback.borrow_mut().tracks.push(PathTrack { node: node.clone(), original, frames, offsets, clock: animation.clone(), end_time });
                }
                run.duration = run.duration.max(end_time);
                run.animations.push(animation);
                run.continuous |= repeat.and_then(Value::as_str) == Some("infinite");
            }
        }
    }
    run.refresh_geometry();
    run
}

/// All outline shapes share a normalized SVG length of one.
pub(super) fn draw_paths(root: &Element, speed: f64, delay: f64) -> MotionRun {
    let mut run = MotionRun::default();
    let Ok(paths) = root.query_selector_all("[pathLength='1']") else { return run };
    for i in 0..paths.length() {
        let Some(node) = paths.item(i).and_then(|node| node.dyn_into::<Element>().ok()) else { continue };
        let duration = 520.0 / speed;
        let delay = delay + (i as f64 * 38.0 / speed);
        let frames = serde_json::json!([
            {"strokeDasharray": "1 1", "strokeDashoffset": "1"},
            {"strokeDasharray": "1 1", "strokeDashoffset": "0"},
        ]);
        let settings = serde_json::json!({"duration": duration, "delay": delay, "easing": "ease-out", "fill": "both"});
        if let Some(animation) = native_track(&node, &settings, frames) {
            run.duration = run.duration.max(duration + delay);
            run.animations.push(animation);
        }
    }
    run
}
