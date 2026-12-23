//! A small canvas particle simulation for the Starfield gallery.

use super::background_canvas::observed_background;
use leptos::html::{Canvas, Div};
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};
use std::cell::{Cell, RefCell};
use std::f64::consts::TAU;
use std::rc::Rc;
use web_sys::js_sys::Math::random;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

#[derive(Clone, Copy, Default)]
pub enum StarGravity {
    #[default]
    Attract,
    Repel,
}

#[derive(Clone, Copy, Default)]
pub enum StarGlow {
    Instant,
    #[default]
    Ease,
    Spring,
}

#[derive(Clone, Copy, Default)]
pub enum StarCollision {
    #[default]
    None,
    Bounce,
    Merge,
}

struct Star {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    radius: f64,
    light: f64,
    glow_speed: f64,
}

#[derive(Default)]
struct Field {
    stars: Vec<Star>,
    width: f64,
    height: f64,
    pointer: (f64, f64),
}

#[derive(Clone, Copy)]
struct Options {
    count: usize,
    size: f64,
    opacity: f64,
    glow: f64,
    response: StarGlow,
    speed: f64,
    influence: f64,
    gravity: f64,
    collision: StarCollision,
}

impl Field {
    fn resize(&mut self, width: f64, height: f64, options: Options) {
        if (self.width, self.height) == (width, height) {
            return;
        }
        self.width = width;
        self.height = height;
        self.stars = (0..options.count)
            .map(|_| {
                let angle = random() * TAU;
                let speed = options.speed * (0.4 + random());
                Star {
                    x: random() * width,
                    y: random() * height,
                    vx: angle.cos() * speed,
                    vy: angle.sin() * speed,
                    radius: options.size * (0.34 + 0.5 * random()),
                    light: 0.25,
                    glow_speed: 0.0,
                }
            })
            .collect();
    }

    fn step(&mut self, step: f64, options: Options) {
        for star in &mut self.stars {
            let dx = self.pointer.0 - star.x;
            let dy = self.pointer.1 - star.y;
            let distance = dx.hypot(dy).max(1.0);
            let influence = (1.0 - distance / options.influence).max(0.0);
            let strength = influence * options.gravity * step;
            let friction = 0.989_f64.powf(step);
            star.vx = (star.vx * friction + dx / distance * strength).clamp(-11.0, 11.0);
            star.vy = (star.vy * friction + dy / distance * strength).clamp(-11.0, 11.0);
            if influence == 0.0 && star.vx.hypot(star.vy) < options.speed * 0.24 {
                star.vx += (random() - 0.5) * options.speed * 0.22;
                star.vy += (random() - 0.5) * options.speed * 0.22;
            }
            star.x = (star.x + star.vx * step).rem_euclid(self.width);
            star.y = (star.y + star.vy * step).rem_euclid(self.height);
            let target = 0.22 + 0.78 * influence;
            match options.response {
                StarGlow::Instant => star.light = target,
                StarGlow::Ease => star.light += (target - star.light) * (0.11 * step).min(1.0),
                StarGlow::Spring => {
                    star.glow_speed = (star.glow_speed + (target - star.light) * 0.09 * step) * 0.74_f64.powf(step);
                    star.light = (star.light + star.glow_speed * step).clamp(0.0, 1.0);
                }
            }
        }
        match options.collision {
            StarCollision::None => (),
            StarCollision::Bounce => self.collide(false),
            StarCollision::Merge => self.collide(true),
        }
    }

    fn collide(&mut self, merge: bool) {
        for index in 0..self.stars.len() {
            let Some((star, rest)) = self.stars.get_mut(index..).and_then(|tail| tail.split_first_mut()) else { break };
            for other in rest {
                if other.radius == 0.0 {
                    continue;
                }
                let dx = other.x - star.x;
                let dy = other.y - star.y;
                let gap = dx.hypot(dy);
                let overlap = star.radius + other.radius - gap;
                if overlap <= 0.0 {
                    continue;
                }
                if merge {
                    let a = star.radius * star.radius;
                    let b = other.radius * other.radius;
                    let amount = b / (a + b);
                    star.vx += (other.vx - star.vx) * amount;
                    star.vy += (other.vy - star.vy) * amount;
                    star.x += dx * amount;
                    star.y += dy * amount;
                    star.radius = (a + b).sqrt().min(12.0);
                    other.radius = 0.0;
                } else {
                    let (nx, ny) = if gap < 0.00001 { (1.0, 0.0) } else { (dx / gap, dy / gap) };
                    let approach = (star.vx - other.vx) * nx + (star.vy - other.vy) * ny;
                    if approach > 0.0 {
                        star.vx -= approach * nx;
                        star.vy -= approach * ny;
                        other.vx += approach * nx;
                        other.vy += approach * ny;
                    }
                    star.x -= nx * overlap * 0.5;
                    star.y -= ny * overlap * 0.5;
                    other.x += nx * overlap * 0.5;
                    other.y += ny * overlap * 0.5;
                }
            }
        }
        if merge {
            self.stars.retain(|star| star.radius > 0.0);
        }
    }

    fn draw(&self, context: &CanvasRenderingContext2d, options: Options) {
        context.clear_rect(0.0, 0.0, self.width, self.height);
        for star in &self.stars {
            context.set_shadow_blur(options.glow * star.light);
            context.set_global_alpha((0.57 + 0.43 * star.light) * options.opacity);
            context.begin_path();
            let _ = context.arc(star.x, star.y, star.radius, 0.0, TAU);
            context.fill();
        }
        context.set_global_alpha(1.0);
    }
}

/// Stars with pointer gravity, optional collisions, and theme-colored glows.
#[component]
pub fn GravityStarsBackground(
    #[prop(default = 75)] count: usize,
    #[prop(default = 2.0)] size: f64,
    #[prop(default = 0.75)] opacity: f64,
    #[prop(default = 15.0)] glow: f64,
    #[prop(optional)] glow_response: StarGlow,
    #[prop(default = 0.3)] movement_speed: f64,
    #[prop(default = 100.0)] influence: f64,
    #[prop(optional)] gravity: StarGravity,
    #[prop(default = 75.0)] gravity_strength: f64,
    #[prop(optional)] collision: StarCollision,
    #[prop(default = Signal::stored(false), into)] paused: Signal<bool>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let paused = crate::ui::background_canvas::with_preview_pause(paused);
    let root = NodeRef::<Div>::new();
    let canvas = NodeRef::<Canvas>::new();
    let visible = observed_background(root, "0px");
    let field = StoredValue::new_local(Rc::new(RefCell::new(Field::default())));
    let options = Options {
        count: count.clamp(1, 180),
        size: size.clamp(0.5, 8.0),
        opacity: opacity.clamp(0.0, 1.0),
        glow: glow.clamp(0.0, 30.0),
        response: glow_response,
        speed: movement_speed.clamp(0.0, 3.0),
        influence: influence.clamp(10.0, 450.0),
        gravity: gravity_strength.clamp(0.0, 260.0) / 125.0 * match gravity {
            StarGravity::Attract => 1.0,
            StarGravity::Repel => -1.0,
        },
        collision,
    };

    Effect::new(move |_| {
        if !visible.get() {
            return;
        }
        let (Some(root), Some(canvas)) = (root.get(), canvas.get()) else { return };
        let canvas: HtmlCanvasElement = canvas.into();
        let Some(context) = canvas.get_context("2d").ok().flatten().and_then(|context| context.dyn_into::<CanvasRenderingContext2d>().ok()) else { return };
        let field = field.get_value();
        let preference = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten();
        let frame = Rc::new(RefCell::new(None::<Closure<dyn FnMut(f64)>>));
        let ticket = Rc::new(Cell::new(0));
        let schedule = {
            let (frame, ticket) = (frame.clone(), ticket.clone());
            move || {
                if let Some(frame) = &*frame.borrow() {
                    ticket.set(window().request_animation_frame(frame.as_ref().unchecked_ref()).unwrap_or(0));
                }
            }
        };
        let next = schedule.clone();
        let mut last = None;
        let mut checked = None;
        let mut still = false;
        *frame.borrow_mut() = Some(Closure::new(move |now: f64| {
            if document().hidden() {
                last = None;
                next();
                return;
            }
            let step = last.replace(now).map_or(0.0, |then| ((now - then) * 0.06).clamp(0.0, 2.0));
            let mut field = field.borrow_mut();
            let refresh = checked.is_none_or(|then| now - then > 250.0);
            if refresh {
                checked = Some(now);
                let w = f64::from(root.client_width()).max(1.0);
                let h = f64::from(root.client_height()).max(1.0);
                let dpr = window().device_pixel_ratio().clamp(1.0, 2.0);
                let raster = ((w * dpr).round() as u32, (h * dpr).round() as u32);
                if (canvas.width(), canvas.height()) != raster {
                    canvas.set_width(raster.0);
                    canvas.set_height(raster.1);
                    let _ = context.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
                }
                field.resize(w, h, options);
                let color = window().get_computed_style(&root).ok().flatten()
                    .and_then(|style| style.get_property_value("color").ok()).unwrap_or_else(|| "#627186".to_string());
                context.set_fill_style_str(&color);
                context.set_shadow_color(&color);
            }
            let reduced = preference.as_ref().is_some_and(|query| query.matches());
            let holding = reduced || paused.try_get_untracked().unwrap_or(true);
            if !holding && step > 0.0 {
                field.step(step, options);
            }
            if refresh || still != holding || !holding {
                field.draw(&context, options);
            }
            still = holding;
            next();
        }));
        schedule();
        let running = StoredValue::new_local((frame, ticket));
        on_cleanup(move || {
            let _ = running.try_with_value(|(frame, ticket)| {
                let _ = window().cancel_animation_frame(ticket.get());
                frame.borrow_mut().take();
            });
        });
    });

    view! {
        <div
            node_ref=root
            data-slot="gravity-stars-background"
            class=format!("relative isolate overflow-hidden bg-background {class}")
            on:pointermove=move |event: web_sys::PointerEvent| {
                if event.pointer_type() == "touch" || !visible.try_get_untracked().unwrap_or(false) {
                    return;
                }
                if let Some(root) = root.try_get_untracked().flatten() {
                    let rect = root.get_bounding_client_rect();
                    let _ = field.try_with_value(|field| {
                        field.borrow_mut().pointer = (f64::from(event.client_x()) - rect.left(), f64::from(event.client_y()) - rect.top());
                    });
                }
            }
        >
            <canvas node_ref=canvas class="pointer-events-none absolute inset-0 -z-10 block size-full" aria-hidden="true"></canvas>
            {children.map(|children| children())}
        </div>
    }
}
