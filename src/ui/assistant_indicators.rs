//! State-driven illustrations for assistant activity and identity.

use leptos::html::Canvas;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::f64::consts::TAU;
use web_sys::{CanvasRenderingContext2d as Pen, HtmlCanvasElement, Path2d};

const MOTION: &str = r#"
@media (prefers-reduced-motion: no-preference) {
    [data-slot="thinking-orb"] canvas, [data-slot="bot-avatar"] canvas {
        animation: var(--indicator-motion) var(--indicator-duration) ease-in-out infinite;
    }
    [data-slot="thinking-orb"][data-paused="true"] canvas,
    [data-slot="bot-avatar"][data-paused="true"] canvas { animation-play-state: paused; }
}
@keyframes kiln-indicator-sway {
    25% { transform: rotate(-13deg); }
    75% { transform: rotate(13deg); }
}
@keyframes kiln-indicator-breathe {
    50% { transform: scale(1.08); }
}
@keyframes kiln-indicator-hop {
    30% { transform: translateY(-7%) rotate(-7deg); }
    55% { transform: translateY(-2%) rotate(4deg); }
    65% { transform: scale(1.04, .96); }
}
"#;

fn paint_canvas(canvas: &HtmlCanvasElement, size: u32, paint: impl FnOnce(&Pen)) {
    let pixels = (f64::from(size) * window().device_pixel_ratio().clamp(1.0, 3.0)).round() as u32;
    if canvas.width() != pixels || canvas.height() != pixels {
        canvas.set_width(pixels);
        canvas.set_height(pixels);
    }
    let Some(pen) = canvas.get_context("2d").ok().flatten().and_then(|context| context.dyn_into::<Pen>().ok()) else { return };
    let scale = f64::from(pixels) / 100.0;
    let _ = pen.set_transform(scale, 0.0, 0.0, scale, 0.0, 0.0);
    pen.clear_rect(0.0, 0.0, 100.0, 100.0);
    paint(&pen);
}

fn ellipse(pen: &Pen, x: f64, y: f64, rx: f64, ry: f64, angle: f64) {
    pen.begin_path();
    let _ = pen.ellipse(x, y, rx, ry, angle, 0.0, TAU);
}

fn dot(pen: &Pen, color: &str, x: f64, y: f64, radius: f64) {
    pen.set_fill_style_str(color);
    ellipse(pen, x, y, radius, radius, 0.0);
    pen.fill();
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum ThinkingState {
    #[default]
    Working,
    Searching,
    Solving,
    Listening,
    Connecting,
    Weaving,
    Composing,
    Breathing,
    Shaping,
}

impl ThinkingState {
    pub const ALL: [Self; 9] = [Self::Working, Self::Searching, Self::Solving, Self::Listening,
        Self::Connecting, Self::Weaving, Self::Composing, Self::Breathing, Self::Shaping];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Working => "Working", Self::Searching => "Searching", Self::Solving => "Solving",
            Self::Listening => "Listening", Self::Connecting => "Connecting", Self::Weaving => "Weaving",
            Self::Composing => "Composing", Self::Breathing => "Breathing", Self::Shaping => "Shaping",
        }
    }

    fn design(self) -> OrbDesign {
        match self {
            Self::Working => OrbDesign { color: "#7964ce", ink: "#30214f", path: "M31 50H69", nodes: &[(31., 50.), (50., 50.), (69., 50.)], motion: "breathe", duration: 2.1 },
            Self::Searching => OrbDesign { color: "#398eb0", ink: "#18394b", path: "M55 55L68 68 M59 45A14 14 0 1 1 31 45A14 14 0 1 1 59 45", nodes: &[(68., 68.)], motion: "sway", duration: 2.9 },
            Self::Solving => OrbDesign { color: "#5c7ad5", ink: "#202d67", path: "M33 63L50 34L67 63Z", nodes: &[(33., 63.), (50., 34.), (67., 63.)], motion: "sway", duration: 2.4 },
            Self::Listening => OrbDesign { color: "#329787", ink: "#174340", path: "M30 50H37L43 37L51 63L57 41L62 50H70", nodes: &[], motion: "breathe", duration: 1.7 },
            Self::Connecting => OrbDesign { color: "#428d69", ink: "#153e33", path: "M33 58L67 42", nodes: &[(33., 58.), (67., 42.)], motion: "sway", duration: 3.2 },
            Self::Weaving => OrbDesign { color: "#b4619c", ink: "#51264b", path: "M32 60C44 60 56 40 68 40M32 40C44 40 56 60 68 60", nodes: &[(32., 40.), (32., 60.), (68., 40.), (68., 60.)], motion: "sway", duration: 3.5 },
            Self::Composing => OrbDesign { color: "#bf7351", ink: "#572e25", path: "M34 39H64M34 50H64M34 61H53", nodes: &[(64., 61.)], motion: "breathe", duration: 2.6 },
            Self::Breathing => OrbDesign { color: "#707bad", ink: "#323b5d", path: "M67 50A17 17 0 1 1 33 50A17 17 0 1 1 67 50", nodes: &[(50., 50.)], motion: "breathe", duration: 4.2 },
            Self::Shaping => OrbDesign { color: "#ac8649", ink: "#553f22", path: "M47 35Q50 31 53 35L65 47Q69 50 65 53L53 65Q50 69 47 65L35 53Q31 50 35 47Z", nodes: &[(50., 50.)], motion: "sway", duration: 3.0 },
        }
    }
}

struct OrbDesign {
    color: &'static str,
    ink: &'static str,
    path: &'static str,
    nodes: &'static [(f64, f64)],
    motion: &'static str,
    duration: f64,
}

fn paint_orb(pen: &Pen, state: ThinkingState, inline: bool) {
    let design = state.design();
    pen.set_global_alpha(0.12);
    dot(pen, design.color, 50.0, 50.0, 46.0);
    pen.set_global_alpha(1.0);
    dot(pen, design.ink, 50.0, 50.0, 40.0);
    pen.save();
    ellipse(pen, 50.0, 50.0, 38.0, 38.0, 0.0);
    pen.clip();
    for band in 0..16 {
        let offset = f64::from(band);
        pen.set_global_alpha(0.07);
        dot(pen, design.color, 36.0, 31.0, 56.0 - offset * 2.3);
    }
    pen.restore();
    if !inline {
        pen.set_stroke_style_str(design.color);
        pen.set_line_width(1.2);
        ellipse(pen, 50.0, 50.0, 43.0, 30.0, -0.42);
        pen.stroke();
    }
    if let Ok(path) = Path2d::new_with_path_string(design.path) {
        pen.set_stroke_style_str("#f7f4ff");
        pen.set_line_width(if inline { 5.0 } else { 2.6 });
        pen.set_line_cap("round");
        pen.set_line_join("round");
        pen.stroke_with_path(&path);
    }
    for &(x, y) in design.nodes {
        dot(pen, "#f7f4ff", x, y, if inline { 5.0 } else { 3.1 });
    }
}

/// An assistant activity indicator. A small size increases the glyph's weight for inline use.
#[component]
pub fn ThinkingOrb(
    #[prop(default = Signal::stored(ThinkingState::Working), into)] state: Signal<ThinkingState>,
    #[prop(default = 64)] size: u32,
    #[prop(default = 1.0)] speed: f64,
    #[prop(default = Signal::stored(false), into)] paused: Signal<bool>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let size = size.clamp(12, 512);
    let canvas = NodeRef::<Canvas>::new();
    Effect::new(move |_| {
        if let Some(canvas) = canvas.get() {
            let state = state.get();
            paint_canvas(&canvas, size, |pen| paint_orb(pen, state, size <= 24));
        }
    });
    view! {
        <span role="img" aria-label=move || format!("Assistant {}", state.get().label().to_lowercase())
            data-slot="thinking-orb" data-state=move || state.get().label().to_lowercase()
            data-paused=move || paused.get().to_string()
            style:--indicator-motion=move || format!("kiln-indicator-{}", state.get().design().motion)
            style:--indicator-duration=move || format!("{}s", state.get().design().duration / speed.clamp(0.25, 4.0))
            class=format!("inline-grid shrink-0 place-items-center align-middle {class}")>
            <style>{MOTION}</style>
            <canvas node_ref=canvas aria-hidden="true" style=format!("width:{size}px;height:{size}px") />
        </span>
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum BotShape {
    #[default]
    Clover,
    Flower,
    Triangle,
    Square,
    Blob,
    Ghost,
    Circle,
    Drop,
    Star,
    Droid,
    Mech,
    Alien,
    Hexagon,
    Cat,
    Cloud,
    Pill,
    Pebble,
    Puddle,
}

impl BotShape {
    pub const ALL: [Self; 18] = [Self::Clover, Self::Flower, Self::Triangle, Self::Square, Self::Blob,
        Self::Ghost, Self::Circle, Self::Drop, Self::Star, Self::Droid, Self::Mech, Self::Alien,
        Self::Hexagon, Self::Cat, Self::Cloud, Self::Pill, Self::Pebble, Self::Puddle];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Clover => "Clover", Self::Flower => "Flower", Self::Triangle => "Triangle", Self::Square => "Square",
            Self::Blob => "Blob", Self::Ghost => "Ghost", Self::Circle => "Circle", Self::Drop => "Drop", Self::Star => "Star",
            Self::Droid => "Droid", Self::Mech => "Mech", Self::Alien => "Alien", Self::Hexagon => "Hexagon", Self::Cat => "Cat",
            Self::Cloud => "Cloud", Self::Pill => "Pill", Self::Pebble => "Pebble", Self::Puddle => "Puddle",
        }
    }

    fn design(self) -> (&'static str, &'static str) {
        match self {
            Self::Clover => ("#77a083", "M50 29C25 5 12 29 28 44C5 57 23 81 46 68C64 90 92 72 73 52C94 31 69 14 50 29Z"),
            Self::Flower => ("#c98caa", "M50 20C61 11 73 20 72 31C89 32 91 49 79 57C88 70 77 82 64 78C57 91 41 91 35 77C21 82 10 69 20 57C8 46 14 32 29 32C28 19 41 14 50 20Z"),
            Self::Triangle => ("#c38d55", "M44 20Q50 11 56 20L85 66Q92 79 78 81H22Q8 79 15 66Z"),
            Self::Square => ("#8499cb", "M34 17H66Q84 17 84 36V65Q84 83 66 83H34Q16 83 16 65V36Q16 17 34 17Z"),
            Self::Blob => ("#947fbd", "M24 22C38 12 73 17 83 33C97 60 76 85 46 84C19 83 8 68 14 45C16 35 15 29 24 22Z"),
            Self::Ghost => ("#b0a8ce", "M18 48C18 6 82 6 82 48L83 76Q81 87 71 82L61 76Q50 87 40 76L30 82Q19 88 17 77Z"),
            Self::Circle => ("#8cb4a0", "M50 15A35 35 0 1 1 50 85A35 35 0 1 1 50 15Z"),
            Self::Drop => ("#76a9c2", "M53 16C70 33 84 50 81 64C78 89 27 92 20 66C16 52 30 37 45 16Q49 11 53 16Z"),
            Self::Star => ("#d7aa60", "M45 17Q50 8 55 17L63 34L83 38Q93 40 86 48L72 62L75 79Q76 89 67 85L50 76L33 85Q24 89 25 79L28 62L14 48Q7 40 17 38L37 34Z"),
            Self::Droid => ("#9daaba", "M40 23L44 16H57L62 23Q84 26 84 45V65Q84 83 66 83H34Q16 83 16 65V45Q16 26 40 23Z"),
            Self::Mech => ("#83a3a6", "M26 24H74L78 35H86V64L77 66L68 80H32L23 66L14 64V35H22Z"),
            Self::Alien => ("#9fb963", "M50 18C78 15 89 39 79 59C69 78 56 85 50 85C43 85 31 78 21 59C11 39 22 15 50 18Z"),
            Self::Hexagon => ("#ca8b72", "M34 19Q50 12 66 19L82 36Q87 50 81 65L66 80Q50 87 34 80L19 65Q13 50 18 36Z"),
            Self::Cat => ("#cd9475", "M21 41L19 19Q18 13 24 16L43 27Q51 25 58 27L77 16Q83 13 82 20L80 41C94 65 75 85 50 85C25 85 6 65 21 41Z"),
            Self::Cloud => ("#95a9c9", "M27 41C28 21 53 13 64 33C80 28 91 41 86 53C101 71 85 82 70 82H29C7 82 4 56 20 51Q22 45 27 41Z"),
            Self::Pill => ("#a68fbe", "M35 23H65A27 27 0 0 1 65 77H35A27 27 0 0 1 35 23Z"),
            Self::Pebble => ("#b7a289", "M24 38C37 24 53 10 71 22C93 35 88 64 76 76C61 90 25 87 16 70C10 58 13 48 24 38Z"),
            Self::Puddle => ("#80a5b1", "M28 44C35 43 34 31 45 30C59 28 64 44 73 43C95 38 100 64 84 71C69 77 59 73 48 77C24 84 9 73 9 63C9 53 18 45 28 44Z"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum BotState {
    #[default]
    Idle,
    Working,
    Sleeping,
}

impl BotState {
    pub const ALL: [Self; 3] = [Self::Idle, Self::Working, Self::Sleeping];

    pub const fn label(self) -> &'static str {
        match self { Self::Idle => "Idle", Self::Working => "Working", Self::Sleeping => "Sleeping" }
    }
}

fn paint_bot(pen: &Pen, shape: BotShape, state: BotState, look: (f64, f64), mouth: bool, custom_color: Option<&str>) {
    let (default_color, outline) = shape.design();
    let Ok(body) = Path2d::new_with_path_string(outline) else { return };
    pen.set_global_alpha(0.2);
    pen.set_fill_style_str("#292638");
    ellipse(pen, 50.0, 90.0, 31.0, 5.0, 0.0);
    pen.fill();
    pen.set_global_alpha(1.0);
    pen.set_fill_style_str(default_color);
    if let Some(color) = custom_color { pen.set_fill_style_str(color); }
    pen.fill_with_path_2d(&body);
    pen.save();
    pen.clip_with_path_2d(&body);
    for band in 0..20 {
        let offset = f64::from(band);
        pen.set_global_alpha(0.045);
        pen.set_fill_style_str("#fff9f1");
        ellipse(pen, 36.0, 32.0, 59.0 - offset * 2.1, 50.0 - offset * 1.8, -0.35);
        pen.fill();
    }
    pen.set_global_alpha(0.15);
    pen.set_stroke_style_str("#3a2634");
    pen.set_line_width(4.0);
    pen.stroke_with_path(&body);
    pen.restore();

    let (dx, dy) = look;
    let face_y = if matches!(shape, BotShape::Drop | BotShape::Triangle | BotShape::Puddle) { 57.0 } else { 49.0 };
    pen.save();
    let _ = pen.translate(dx, dy);
    pen.set_line_cap("round");
    pen.set_stroke_style_str("#252537");
    pen.set_line_width(2.5);
    for x in [40.0, 60.0] {
        if state == BotState::Sleeping {
            pen.begin_path();
            pen.move_to(x - 4.0, face_y);
            pen.quadratic_curve_to(x, face_y + 6.0, x + 4.0, face_y);
            pen.stroke();
        } else {
            let height = if state == BotState::Working { 5.8 } else { 4.8 };
            pen.set_fill_style_str("#252537");
            ellipse(pen, x, face_y, 3.8, height, 0.0);
            pen.fill();
            dot(pen, "#fff9f1", x - 1.0, face_y - 2.0, 1.3);
        }
    }
    if mouth {
        pen.begin_path();
        pen.move_to(46.0, face_y + 11.0);
        pen.quadratic_curve_to(50.0, face_y + if state == BotState::Working { 18.0 } else { 14.5 }, 54.0, face_y + 11.0);
        pen.stroke();
    }
    pen.restore();
}

/// A stateful canvas-drawn avatar with an optional pointer-following expression.
#[component]
pub fn BotAvatar(
    #[prop(default = Signal::stored(BotShape::Clover), into)] shape: Signal<BotShape>,
    #[prop(default = Signal::stored(BotState::Idle), into)] state: Signal<BotState>,
    #[prop(default = 64)] size: u32,
    #[prop(optional, into)] color: Option<String>,
    #[prop(optional)] mouth: bool,
    #[prop(default = true)] interactive: bool,
    #[prop(default = Signal::stored(false), into)] paused: Signal<bool>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let size = size.clamp(20, 512);
    let canvas = NodeRef::<Canvas>::new();
    let look = RwSignal::new((0.0, 0.0));
    Effect::new(move |_| {
        if let Some(canvas) = canvas.get() {
            let state = state.get();
            let shape = shape.get();
            let position = if paused.get() || state == BotState::Sleeping { (0.0, 0.0) } else { look.get() };
            paint_canvas(&canvas, size, |pen| paint_bot(pen, shape, state, position, mouth, color.as_deref()));
        }
    });

    view! {
        <span role="img" aria-label=move || format!("{} bot, {}", shape.get().label(), state.get().label().to_lowercase())
            data-slot="bot-avatar" data-shape=move || shape.get().label().to_lowercase()
            data-state=move || state.get().label().to_lowercase() data-paused=move || paused.get().to_string()
            style:--indicator-motion=move || match state.get() {
                BotState::Idle => "kiln-indicator-sway", BotState::Working => "kiln-indicator-hop", BotState::Sleeping => "kiln-indicator-breathe",
            }
            style:--indicator-duration=move || match state.get() {
                BotState::Idle => "6s", BotState::Working => "1.7s", BotState::Sleeping => "4s",
            }
            class=format!("inline-grid shrink-0 place-items-center align-middle {class}")
            on:pointerleave=move |_| look.set((0.0, 0.0))
            on:pointermove=move |event| {
                if !interactive || paused.get_untracked() || event.pointer_type() == "touch" { return }
                if window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|query| query.matches()) { return }
                let Some(canvas) = canvas.get_untracked() else { return };
                let bounds = canvas.get_bounding_client_rect();
                let x = (f64::from(event.client_x()) - bounds.left()) / bounds.width() - 0.5;
                let y = (f64::from(event.client_y()) - bounds.top()) / bounds.height() - 0.5;
                look.set((x.clamp(-0.5, 0.5) * 10.0, y.clamp(-0.5, 0.5) * 8.0));
            }>
            <style>{MOTION}</style>
            <canvas node_ref=canvas aria-hidden="true" style=format!("width:{size}px;height:{size}px") />
        </span>
    }
}
