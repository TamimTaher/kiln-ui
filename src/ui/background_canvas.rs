//! A GLSL fragment shader on WebGL2 behind its children: the container every
//! shader background renders in, and the place to write your own. You write
//! `vec4 scene(vec2 frag)`; this adds the uniforms, a set of helpers and
//! `main`. The scene is transparent and reads the surface behind it, so it
//! glows on a dark page and tints a light one. The canvas exists only while
//! the box is on screen, so a page can hold many; with reduced motion it
//! draws one still frame. `data-state` is `loading`, `live`, `still` or
//! `unsupported`.

use leptos::ev;
use leptos::html::{Canvas, Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast, JsValue};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use web_sys::js_sys::{Array, Object, Reflect};
use web_sys::{WebGl2RenderingContext as Gl, WebGlFramebuffer, WebGlProgram, WebGlTexture, WebGlUniformLocation};

/// Lets a preview pause its decorative backgrounds in one place.
#[derive(Clone, Copy)]
pub struct BackgroundPreviewPause(pub RwSignal<bool>);

pub(super) fn with_preview_pause(paused: Signal<bool>) -> Signal<bool> {
    let Some(BackgroundPreviewPause(preview)) = use_context() else { return paused };
    Signal::derive(move || preview.get() || paused.get())
}

/// A scene's own uniforms by name: one to four numbers each.
pub type Uniforms = Vec<(&'static str, Vec<f32>)>;
/// A scene's color uniforms (`vec3`) by name, each any CSS color.
pub type Colors = Vec<(&'static str, String)>;
/// A scene's color lists (`vec3 name[8]` and `int nameCount`), each up to eight CSS colors.
pub type Palettes = Vec<(&'static str, Vec<String>)>;

/// Which edge fades out to the surface: `Radial` keeps the middle, the
/// others name the side that fades.
// The docs site doesn't use every variant.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Fade {
    #[default]
    None,
    Radial,
    Top,
    Bottom,
    Left,
    Right,
}

/// A second shader the scene reads back as `uState`: GLSL with
/// `vec4 simulate(vec2 frag)`, run `steps` times a frame on last frame's
/// result, in a texture `scale` times the box's size.
#[derive(Clone)]
pub struct Simulation {
    pub source: &'static str,
    pub scale: f64,
    pub steps: u32,
}

/// Glyphs drawn once into a texture the scene samples as `uAtlas`: one
/// square cell each, in a row, `uAtlasCount` of them.
#[derive(Clone)]
pub struct Atlas {
    pub chars: &'static str,
    pub font: &'static str,
    pub weight: u32,
}

/// Stiffness and damping for the pointer's spring, with unit mass.
#[derive(Clone, Copy)]
pub struct PointerSpring {
    pub stiffness: f32,
    pub damping: f32,
}

/// A triangle that covers the box, from the vertex's number alone.
const VERTEX: &str = "#version 300 es\nvoid main(){vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));gl_Position=vec4(p*2.0-1.0,0.0,1.0);}";

/// What every scene is given, and the helpers it can call.
const PRELUDE: &str = r#"#version 300 es
precision highp float;
precision highp int;
uniform vec2 uResolution;   // the canvas, in device pixels
uniform float uTime;        // seconds, already scaled by speed
uniform float uPixelRatio;  // device pixels to a CSS pixel
uniform vec3 uPointer;      // xy in device pixels from the bottom left; z is 1 while it's over the box
uniform vec2 uPointerMove;  // how fast it is moving, in CSS pixels a second
uniform vec4 uPulses[4];    // the last presses: xy where, z seconds ago, w 1 while it counts
uniform float uIntro;       // 0 to 1 as the scene first shows
uniform float uDark;        // 1 on a dark surface
uniform vec3 uSurface;      // the surface's color
uniform float uGrain;
uniform sampler2D uState;   // the simulation's last result
uniform vec2 uStateSize;
uniform sampler2D uAtlas;
uniform float uAtlasCount;
out vec4 outColor;
const float PI = 3.14159265359;
const float TAU = 6.28318530718;

// Coordinates: 0 to 1 across the box; the shorter side spanning 1 around the middle; CSS pixels from the middle.
vec2 uvOf(vec2 frag) { return frag / uResolution; }
vec2 fitted(vec2 frag) { return (frag - 0.5 * uResolution) / min(uResolution.x, uResolution.y); }
vec2 centered(vec2 frag) { return (frag - 0.5 * uResolution) / uPixelRatio; }
mat2 rotate(float a) { float c = cos(a), s = sin(a); return mat2(c, s, -s, c); }
float luma(vec3 c) { return dot(c, vec3(0.2126, 0.7152, 0.0722)); }

// Hashes: a point in, one, two or three numbers from 0 to 1 out.
float hash21(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
vec2 hash22(vec2 p) { return fract(sin(vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)))) * 43758.5453); }
vec3 hash32(vec2 p) { return fract(sin(vec3(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)), dot(p, vec2(419.2, 371.9)))) * 43758.5453); }

// Value noise, 0 to 1.
float vnoise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash21(i), hash21(i + vec2(1.0, 0.0)), u.x), mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), u.x), u.y);
}
// Simplex noise, about -1 to 1.
vec2 gradientAt(vec2 i) { float a = hash21(i) * TAU; return vec2(cos(a), sin(a)); }
float snoise(vec2 p) {
  const float F = 0.36602540378, G = 0.21132486540;
  vec2 i = floor(p + (p.x + p.y) * F);
  vec2 a = p - i + (i.x + i.y) * G;
  vec2 o = a.x > a.y ? vec2(1.0, 0.0) : vec2(0.0, 1.0);
  vec2 b = a - o + G;
  vec2 c = a - 1.0 + 2.0 * G;
  vec3 w = max(0.5 - vec3(dot(a, a), dot(b, b), dot(c, c)), 0.0);
  w = w * w * w * w;
  return 70.0 * dot(w, vec3(dot(a, gradientAt(i)), dot(b, gradientAt(i + o)), dot(c, gradientAt(i + 1.0))));
}
// Layers of simplex noise, each finer and fainter: about -1 to 1.
float fbm(vec2 p, int octaves) {
  float sum = 0.0, amp = 0.5;
  for (int i = 0; i < 8; i++) {
    if (i >= octaves) break;
    sum += amp * snoise(p);
    p = rotate(0.5) * p * 2.0 + 17.0;
    amp *= 0.5;
  }
  return sum;
}

// Colors are sRGB in and out, and mixed in OKLab, where two distant hues meet in a clean one.
vec3 toLinear(vec3 c) { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c)); }
vec3 toSrgb(vec3 c) { c = max(c, 0.0); return mix(c * 12.92, 1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, step(0.0031308, c)); }
vec3 toOklab(vec3 c) {
  vec3 lms = pow(max(mat3(0.4122214708, 0.2119034982, 0.0883024619, 0.5363325363, 0.6806995451, 0.2817188376, 0.0514459929, 0.1073969566, 0.6299787005) * toLinear(c), 0.0), vec3(1.0 / 3.0));
  return mat3(0.2104542553, 1.9779984951, 0.0259040371, 0.7936177850, -2.4285922050, 0.7827717662, -0.0040720468, 0.4505937099, -0.8086757660) * lms;
}
vec3 fromOklab(vec3 lab) {
  vec3 lms = mat3(1.0, 1.0, 1.0, 0.3963377774, -0.1055613458, -0.0894841775, 0.2158037573, -0.0638541728, -1.2914855480) * lab;
  lms = lms * lms * lms;
  return clamp(toSrgb(mat3(4.0767416621, -1.2684380046, -0.0041960863, -3.3077115913, 2.6097574011, -0.7034186147, 0.2309699292, -0.3413193965, 1.7076147010) * lms), 0.0, 1.0);
}
vec3 mixColor(vec3 a, vec3 b, float t) { return fromOklab(mix(toOklab(a), toOklab(b), clamp(t, 0.0, 1.0))); }
// A palette from its first color at 0 to its last at 1.
vec3 ramp(vec3 colors[8], int count, float t) {
  int last = max(count - 1, 1);
  float x = clamp(t, 0.0, 1.0) * float(last);
  int i = int(min(floor(x), float(last - 1)));
  return mixColor(colors[i], colors[min(i + 1, max(count - 1, 0))], x - float(i));
}
// A palette through its colors and back to the first, again and again.
vec3 loopRamp(vec3 colors[8], int count, float t) {
  int n = max(count, 1);
  float x = fract(t) * float(n);
  int i = int(floor(x)) % n;
  return mixColor(colors[i], colors[(i + 1) % n], x - floor(x));
}

// Results are premultiplied. Paint covers the surface by amount; glow is light, which adds
// to a dark surface and tints a light one; over lays one result on another.
vec4 paint(vec3 color, float amount) { float a = clamp(amount, 0.0, 1.0); return vec4(color * a, a); }
vec4 glow(vec3 color, float amount) {
  float a = max(amount, 0.0);
  float cover = min(a, 1.0) * mix(1.0, 0.1, uDark);
  return vec4(color * mix(cover, a, uDark), cover);
}
vec4 over(vec4 top, vec4 bottom) { return top + bottom * (1.0 - top.a); }
"#;

/// Runs the scene, then lays film grain over it and breaks up banding.
const MAIN: &str = r#"
void main() {
  vec4 c = scene(gl_FragCoord.xy);
  float there = max(clamp(c.a, 0.0, 1.0), min(luma(c.rgb), 1.0));
  float n = hash21(gl_FragCoord.xy + fract(uTime) * 61.7);
  c.rgb = max(c.rgb + (n - 0.5) * (uGrain * 0.3 + 1.0 / 255.0) * there, 0.0);
  outColor = vec4(c.rgb, clamp(c.a, 0.0, 1.0));
}
"#;

/// The simulation's own extra uniform and its `main`.
const SIMULATION_MAIN: &str = "\nvoid main() { outColor = simulate(gl_FragCoord.xy); }\n";

/// A program and the places of the uniforms it has been asked for.
pub(super) struct Program {
    pub(super) program: WebGlProgram,
    places: RefCell<HashMap<String, Option<WebGlUniformLocation>>>,
}

impl Program {
    pub(super) fn new(gl: &Gl, fragment: &str) -> Result<Program, String> {
        let shader = |kind: u32, source: &str| -> Result<web_sys::WebGlShader, String> {
            let shader = gl.create_shader(kind).ok_or("WebGL2 could not create a shader")?;
            gl.shader_source(&shader, source);
            gl.compile_shader(&shader);
            if gl.get_shader_parameter(&shader, Gl::COMPILE_STATUS).as_bool().unwrap_or(false) {
                Ok(shader)
            } else {
                let log = gl.get_shader_info_log(&shader).unwrap_or_default();
                gl.delete_shader(Some(&shader));
                Err(log)
            }
        };
        let vertex = shader(Gl::VERTEX_SHADER, VERTEX)?;
        let fragment = shader(Gl::FRAGMENT_SHADER, fragment).inspect_err(|_| gl.delete_shader(Some(&vertex)))?;
        let Some(program) = gl.create_program() else {
            gl.delete_shader(Some(&vertex));
            gl.delete_shader(Some(&fragment));
            return Err("WebGL2 could not create a program".into());
        };
        gl.attach_shader(&program, &vertex);
        gl.attach_shader(&program, &fragment);
        gl.link_program(&program);
        gl.detach_shader(&program, &vertex);
        gl.detach_shader(&program, &fragment);
        gl.delete_shader(Some(&vertex));
        gl.delete_shader(Some(&fragment));
        if gl.get_program_parameter(&program, Gl::LINK_STATUS).as_bool().unwrap_or(false) {
            Ok(Program { program, places: RefCell::new(HashMap::new()) })
        } else {
            let log = gl.get_program_info_log(&program).unwrap_or_default();
            gl.delete_program(Some(&program));
            Err(log)
        }
    }

    fn place(&self, gl: &Gl, name: &str) -> Option<WebGlUniformLocation> {
        self.places.borrow_mut().entry(name.to_string()).or_insert_with(|| gl.get_uniform_location(&self.program, name)).clone()
    }

    /// Sets a uniform of one to four numbers, or a list of vec3 when there are more.
    pub(super) fn set(&self, gl: &Gl, name: &str, value: &[f32]) {
        let place = self.place(gl, name);
        match value.len() {
            1 => gl.uniform1f(place.as_ref(), value[0]),
            2 => gl.uniform2f(place.as_ref(), value[0], value[1]),
            3 => gl.uniform3f(place.as_ref(), value[0], value[1], value[2]),
            4 => gl.uniform4f(place.as_ref(), value[0], value[1], value[2], value[3]),
            _ => gl.uniform3fv_with_f32_array(place.as_ref(), value),
        }
    }
}

/// Reads any CSS color as sRGB by asking the page: a hidden element inside
/// the box resolves the value (so `var(--primary)` means what it means
/// there), and a one-pixel canvas turns the result into numbers.
struct Reader {
    probe: web_sys::HtmlElement,
    pixel: web_sys::CanvasRenderingContext2d,
}

impl Reader {
    fn new(probe: web_sys::HtmlElement) -> Option<Reader> {
        let canvas: web_sys::HtmlCanvasElement = document().create_element("canvas").ok()?.dyn_into().ok()?;
        canvas.set_width(1);
        canvas.set_height(1);
        let pixel = canvas.get_context("2d").ok()??.dyn_into().ok()?;
        Some(Reader { probe, pixel })
    }

    /// A resolved color string as red, green, blue and alpha, each 0 to 1.
    fn rgba(&self, resolved: &str) -> [f32; 4] {
        self.pixel.clear_rect(0.0, 0.0, 1.0, 1.0);
        self.pixel.set_fill_style_str("#000");
        self.pixel.set_fill_style_str(resolved);
        self.pixel.fill_rect(0.0, 0.0, 1.0, 1.0);
        let data = self.pixel.get_image_data(0.0, 0.0, 1.0, 1.0).map(|image| image.data().0).unwrap_or_default();
        let channel = |index: usize| f32::from(data.get(index).copied().unwrap_or(0)) / 255.0;
        [channel(0), channel(1), channel(2), channel(3)]
    }

    fn color(&self, css: &str) -> [f32; 3] {
        let style = web_sys::HtmlElement::style(&self.probe);
        let _ = style.set_property("color", css);
        let resolved = computed(&self.probe, "color");
        let [r, g, b, _] = self.rgba(&resolved);
        [r, g, b]
    }

    /// The color behind the scene: the box's own background, or the page's when it has none.
    fn surface(&self, root: &web_sys::Element) -> [f32; 3] {
        let [r, g, b, a] = self.rgba(&computed(root, "background-color"));
        if a > 0.04 { [r, g, b] } else { self.color("var(--background, #fff)") }
    }
}

fn computed(element: &web_sys::Element, property: &str) -> String {
    window().get_computed_style(element).ok().flatten().and_then(|style| style.get_property_value(property).ok()).unwrap_or_default()
}

/// The two textures a simulation flips between, and the program that fills them.
struct State {
    program: Program,
    targets: RefCell<Vec<(WebGlTexture, WebGlFramebuffer)>>,
    size: Cell<(i32, i32)>,
    front: Cell<usize>,
    seeded: Cell<bool>,
    scale: f64,
    steps: u32,
}

/// What the pointer is doing, in device pixels from the canvas's bottom left.
#[derive(Clone, Copy, Default)]
struct Pointer {
    target: (f32, f32),
    at: (f32, f32),
    inside: bool,
    presence: f32,
    speed: (f32, f32),
}

/// Everything a mounted scene holds between frames.
struct Stage {
    gl: Gl,
    canvas: web_sys::HtmlCanvasElement,
    root: web_sys::Element,
    scene: Program,
    state: Option<State>,
    reader: Reader,
    uniforms: Uniforms,
    colors: Colors,
    palettes: Palettes,
    /// The colors as numbers, read again when the theme changes.
    resolved: RefCell<Vec<(String, Vec<f32>)>>,
    surface: Cell<[f32; 3]>,
    stale: Cell<bool>,
    pointer: Cell<Pointer>,
    pointer_spring: Option<PointerSpring>,
    pulses: RefCell<Vec<(f32, f32, f64)>>,
    clock: Rc<Cell<f64>>,
    last: Cell<Option<f64>>,
    born: Cell<Option<f64>>,
    quality: f64,
    grain: f64,
    intro_duration: f64,
}

impl Stage {
    /// Device pixels to a CSS pixel, as the canvas is drawn.
    fn ratio(&self) -> f64 {
        window().device_pixel_ratio().min(2.0) * self.quality.clamp(0.25, 1.0)
    }

    fn read_colors(&self) {
        let mut resolved: Vec<(String, Vec<f32>)> = self.colors.iter().map(|(name, css)| (name.to_string(), self.reader.color(css).to_vec())).collect();
        for (name, list) in &self.palettes {
            let mut flat: Vec<f32> = list.iter().take(8).flat_map(|css| self.reader.color(css)).collect();
            let count = flat.len() / 3;
            flat.resize(24, 0.0);
            resolved.push((name.to_string(), flat));
            resolved.push((format!("{name}Count"), vec![count as f32]));
        }
        *self.resolved.borrow_mut() = resolved;
        self.surface.set(self.reader.surface(&self.root));
        self.stale.set(false);
    }

    /// The uniforms every pass shares. `scale` shrinks pixel positions for a simulation's smaller texture.
    fn share(&self, program: &Program, size: (i32, i32), scale: f32, now: f64, intro: f32) {
        let gl = &self.gl;
        let pointer = self.pointer.get();
        let ratio = self.ratio() as f32;
        program.set(gl, "uResolution", &[size.0 as f32, size.1 as f32]);
        program.set(gl, "uTime", &[self.clock.get() as f32]);
        program.set(gl, "uPixelRatio", &[ratio * scale]);
        program.set(gl, "uPointer", &[pointer.at.0 * scale, pointer.at.1 * scale, pointer.presence]);
        program.set(gl, "uPointerMove", &[pointer.speed.0, pointer.speed.1]);
        let pulses = self.pulses.borrow();
        for slot in 0..4 {
            let pulse = pulses.get(slot).map_or([0.0; 4], |&(x, y, at)| {
                let age = ((now - at) / 1000.0) as f32;
                [x * scale, y * scale, age, if age < 6.0 { 1.0 } else { 0.0 }]
            });
            program.set(gl, &format!("uPulses[{slot}]"), &pulse);
        }
        program.set(gl, "uIntro", &[intro]);
        let surface = self.surface.get();
        program.set(gl, "uSurface", &surface);
        program.set(gl, "uDark", &[if 0.2126 * surface[0] + 0.7152 * surface[1] + 0.0722 * surface[2] < 0.5 { 1.0 } else { 0.0 }]);
        program.set(gl, "uGrain", &[self.grain as f32]);
        for (name, value) in &self.uniforms {
            program.set(gl, name, value);
        }
        for (name, value) in self.resolved.borrow().iter() {
            // A palette's count is an int; everything else is floats.
            if name.ends_with("Count") && value.len() == 1 {
                gl.uniform1i(program.place(gl, name).as_ref(), value[0] as i32);
            } else {
                program.set(gl, name, value);
            }
        }
    }

    /// Draws one frame at `now` (milliseconds). `advance` is false for a still frame.
    fn draw(&self, now: f64, speed: f64, paused: bool, advance: bool) {
        let gl = &self.gl;
        let ratio = self.ratio();
        let size = (
            ((f64::from(self.canvas.client_width()) * ratio).round() as i32).max(1),
            ((f64::from(self.canvas.client_height()) * ratio).round() as i32).max(1),
        );
        if (self.canvas.width() as i32, self.canvas.height() as i32) != size {
            self.canvas.set_width(size.0 as u32);
            self.canvas.set_height(size.1 as u32);
        }
        if self.stale.get() {
            self.read_colors();
        }
        let step = self.last.replace(Some(now)).map_or(0.0, |last| ((now - last) / 1000.0).min(0.1));
        if advance && !paused {
            self.clock.set(self.clock.get() + step * speed);
        }
        // The pointer eases to where it is, and its light fades in and out with it.
        let mut pointer = self.pointer.get();
        let before = pointer.at;
        if let Some(spring) = self.pointer_spring {
            let steps = (step * 120.0).ceil().max(1.0);
            let dt = (step / steps) as f32;
            let stiffness = spring.stiffness.clamp(1.0, 600.0);
            let damping = spring.damping.clamp(1.0, 60.0);
            let scale = ratio as f32;
            for _ in 0..steps as usize {
                pointer.speed.0 += ((pointer.target.0 - pointer.at.0) / scale * stiffness - pointer.speed.0 * damping) * dt;
                pointer.speed.1 += ((pointer.target.1 - pointer.at.1) / scale * stiffness - pointer.speed.1 * damping) * dt;
                pointer.at.0 += pointer.speed.0 * scale * dt;
                pointer.at.1 += pointer.speed.1 * scale * dt;
            }
        } else {
            let ease = (step * 9.0).min(1.0) as f32;
            pointer.at = (pointer.at.0 + (pointer.target.0 - pointer.at.0) * ease, pointer.at.1 + (pointer.target.1 - pointer.at.1) * ease);
            if step > 0.0 {
                let per_second = 1.0 / (step as f32 * ratio as f32);
                pointer.speed = ((pointer.at.0 - before.0) * per_second, (pointer.at.1 - before.1) * per_second);
            }
        }
        pointer.presence += ((if pointer.inside { 1.0 } else { 0.0 }) - pointer.presence) * (step * 5.0).min(1.0) as f32;
        self.pointer.set(pointer);
        let born = self.born.get().unwrap_or(now);
        self.born.set(Some(born));
        let shown = (((now - born) / self.intro_duration).clamp(0.0, 1.0)) as f32;
        let intro = if advance { shown * shown * (3.0 - 2.0 * shown) } else { 1.0 };

        if let Some(state) = &self.state {
            let wanted = (((f64::from(size.0) * state.scale) as i32).max(2), ((f64::from(size.1) * state.scale) as i32).max(2));
            if state.size.get() != wanted {
                state.resize(gl, wanted);
            }
            gl.use_program(Some(&state.program.program));
            gl.viewport(0, 0, wanted.0, wanted.1);
            // A still frame has no time for a simulation to grow in: it is run ahead once instead.
            let runs = if advance { state.steps.max(1) } else if state.seeded.get() { 0 } else { 240 };
            for _ in 0..runs {
                let targets = state.targets.borrow();
                let (from, to) = (state.front.get(), 1 - state.front.get());
                gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&targets[to].1));
                gl.active_texture(Gl::TEXTURE0);
                gl.bind_texture(Gl::TEXTURE_2D, Some(&targets[from].0));
                self.share(&state.program, wanted, state.scale as f32, now, intro);
                gl.uniform1i(state.program.place(gl, "uState").as_ref(), 0);
                state.program.set(gl, "uStateSize", &[wanted.0 as f32, wanted.1 as f32]);
                state.program.set(gl, "uSeed", &[if state.seeded.replace(true) { 0.0 } else { 1.0 }]);
                gl.draw_arrays(Gl::TRIANGLES, 0, 3);
                state.front.set(to);
            }
            gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        }

        gl.viewport(0, 0, size.0, size.1);
        gl.use_program(Some(&self.scene.program));
        self.share(&self.scene, size, 1.0, now, intro);
        if let Some(state) = &self.state {
            gl.active_texture(Gl::TEXTURE0);
            gl.bind_texture(Gl::TEXTURE_2D, Some(&state.targets.borrow()[state.front.get()].0));
            gl.uniform1i(self.scene.place(gl, "uState").as_ref(), 0);
            let (width, height) = state.size.get();
            self.scene.set(gl, "uStateSize", &[width as f32, height as f32]);
        }
        gl.uniform1i(self.scene.place(gl, "uAtlas").as_ref(), 1);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(Gl::COLOR_BUFFER_BIT);
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);
    }
}

impl State {
    /// Two fresh textures of the new size; the simulation starts over.
    fn resize(&self, gl: &Gl, size: (i32, i32)) {
        // Half floats where the browser can render to them, bytes where it can't.
        let float = gl.get_extension("EXT_color_buffer_float").ok().flatten().is_some();
        let (internal, kind) = if float { (Gl::RGBA16F, Gl::HALF_FLOAT) } else { (Gl::RGBA8, Gl::UNSIGNED_BYTE) };
        let mut targets = Vec::new();
        for _ in 0..2 {
            let (Some(texture), Some(frame)) = (gl.create_texture(), gl.create_framebuffer()) else { return };
            gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
            let _ = gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(Gl::TEXTURE_2D, 0, internal as i32, size.0, size.1, 0, Gl::RGBA, kind, None);
            for (name, value) in [(Gl::TEXTURE_MIN_FILTER, Gl::LINEAR), (Gl::TEXTURE_MAG_FILTER, Gl::LINEAR), (Gl::TEXTURE_WRAP_S, Gl::REPEAT), (Gl::TEXTURE_WRAP_T, Gl::REPEAT)] {
                gl.tex_parameteri(Gl::TEXTURE_2D, name, value as i32);
            }
            gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&frame));
            gl.framebuffer_texture_2d(Gl::FRAMEBUFFER, Gl::COLOR_ATTACHMENT0, Gl::TEXTURE_2D, Some(&texture), 0);
            targets.push((texture, frame));
        }
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        *self.targets.borrow_mut() = targets;
        self.size.set(size);
        self.front.set(0);
        self.seeded.set(false);
    }
}

/// The glyphs, white on nothing, one 64-pixel cell each, as a texture on unit 1.
fn upload_atlas(gl: &Gl, atlas: &Atlas) {
    const CELL: u32 = 64;
    let glyphs: Vec<char> = atlas.chars.chars().collect();
    let Some(canvas) = document().create_element("canvas").ok().and_then(|canvas| canvas.dyn_into::<web_sys::HtmlCanvasElement>().ok()) else { return };
    canvas.set_width(CELL * glyphs.len().max(1) as u32);
    canvas.set_height(CELL);
    let Some(pen) = canvas.get_context("2d").ok().flatten().and_then(|pen| pen.dyn_into::<web_sys::CanvasRenderingContext2d>().ok()) else { return };
    pen.set_font(&format!("{} {}px {}", atlas.weight, CELL * 3 / 4, atlas.font));
    pen.set_text_align("center");
    pen.set_text_baseline("middle");
    pen.set_fill_style_str("#fff");
    for (index, glyph) in glyphs.iter().enumerate() {
        let _ = pen.fill_text(&glyph.to_string(), f64::from(CELL) * (index as f64 + 0.5), f64::from(CELL) * 0.54);
    }
    let texture = gl.create_texture();
    gl.active_texture(Gl::TEXTURE1);
    gl.bind_texture(Gl::TEXTURE_2D, texture.as_ref());
    gl.pixel_storei(Gl::UNPACK_FLIP_Y_WEBGL, 1);
    let _ = gl.tex_image_2d_with_u32_and_u32_and_html_canvas_element(Gl::TEXTURE_2D, 0, Gl::RGBA as i32, Gl::RGBA, Gl::UNSIGNED_BYTE, &canvas);
    gl.pixel_storei(Gl::UNPACK_FLIP_Y_WEBGL, 0);
    for (name, value) in [(Gl::TEXTURE_MIN_FILTER, Gl::LINEAR), (Gl::TEXTURE_MAG_FILTER, Gl::LINEAR), (Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE), (Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE)] {
        gl.tex_parameteri(Gl::TEXTURE_2D, name, value as i32);
    }
    gl.active_texture(Gl::TEXTURE0);
}

/// Whether the reader asked for less motion.
pub(super) fn observed_background(root: NodeRef<Div>, margin: &'static str) -> RwSignal<bool> {
    let visible = RwSignal::new(false);
    Effect::new(move |_| {
        let Some(root) = root.get() else { return };
        let seen = Closure::<dyn Fn(Array)>::new(move |entries: Array| {
            if let Some(entry) = entries.iter().last() {
                let _ = visible.try_set(entry.unchecked_into::<web_sys::IntersectionObserverEntry>().is_intersecting());
            }
        });
        let options = web_sys::IntersectionObserverInit::new();
        options.set_root_margin(margin);
        if let Ok(observer) = web_sys::IntersectionObserver::new_with_options(seen.as_ref().unchecked_ref(), &options) {
            observer.observe(&root);
            let watched = StoredValue::new_local((observer, seen));
            on_cleanup(move || {
                let _ = watched.try_with_value(|(observer, _)| observer.disconnect());
            });
        } else {
            visible.set(true);
        }
    });
    visible
}

#[component]
pub fn BackgroundCanvas(
    /// The GLSL: the scene's own uniforms and `vec4 scene(vec2 frag)`.
    #[prop(into)]
    scene: String,
    /// The scene's own uniforms: one to four numbers each.
    #[prop(optional)]
    uniforms: Uniforms,
    /// The scene's color uniforms (`vec3`), each as any CSS color.
    #[prop(optional)]
    colors: Colors,
    /// The scene's color lists (`vec3 name[8]` and `int nameCount`), each up to eight CSS colors.
    #[prop(optional)]
    palettes: Palettes,
    /// A simulation the scene reads back as `uState`.
    #[prop(optional)]
    simulation: Option<Simulation>,
    /// Glyphs drawn once into a texture the scene samples as `uAtlas`.
    #[prop(optional)]
    atlas: Option<Atlas>,
    #[prop(optional)] fade: Fade,
    /// What shows until the first frame and where WebGL2 is missing: a CSS `background` value.
    #[prop(optional, into)]
    fallback: Option<String>,
    /// Optional decorative fallback content for browsers without WebGL2.
    #[prop(optional)]
    fallback_content: Option<Children>,
    /// Film grain over the scene, from 0 to 1.
    #[prop(optional)]
    grain: f64,
    /// Whether the scene follows the pointer and answers a press. Touch never moves it.
    #[prop(default = true)]
    interactive: bool,
    /// A spring for pointer movement. By default the pointer eases toward its target.
    #[prop(optional_no_strip)]
    pointer_spring: Option<PointerSpring>,
    /// Whether a touch press can move the pointer and send a ripple.
    #[prop(optional)]
    touch_press: bool,
    /// Seconds for the introduction to reach its full effect.
    #[prop(default = 0.9)]
    intro_duration: f64,
    /// How strongly the scene shows over the surface, from 0 to 1.
    #[prop(default = 1.0)]
    opacity: f64,
    /// Holds the current frame.
    #[prop(default = Signal::stored(false), into)]
    paused: Signal<bool>,
    /// Render scale, from 0.25 to 1, of the screen's pixels (capped at 2x).
    #[prop(default = 1.0)]
    quality: f64,
    /// Animation speed: 1 is normal, 0 holds the frame.
    #[prop(default = 1.0)]
    speed: f64,
    /// The moment, in seconds, drawn first and kept with reduced motion.
    #[prop(optional)]
    still: f64,
    /// A fixed moment, in seconds: draws it and doesn't animate.
    #[prop(optional, into)]
    time: Option<f64>,
    /// The root's `data-slot`: the name a background built on this goes by.
    #[prop(default = "background-canvas")]
    name: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let paused = with_preview_pause(paused);
    let root = NodeRef::<Div>::new();
    let canvas = NodeRef::<Canvas>::new();
    let probe = NodeRef::<Span>::new();
    let state = RwSignal::new("loading");
    let clock = StoredValue::new_local(Rc::new(Cell::new(time.unwrap_or(still))));
    // A page can hold many backgrounds, and a browser only a few WebGL contexts.
    let on_screen = observed_background(root, "0px");

    let fragment = format!("{PRELUDE}{scene}{MAIN}");
    let setup = StoredValue::new_local((fragment, uniforms, colors, palettes, simulation, atlas));
    Effect::new(move |_| {
        if !on_screen.get() {
            state.set("loading");
            return;
        }
        let (Some(canvas), Some(root), Some(probe)) = (canvas.get(), root.get(), probe.get()) else { return };
        let (fragment, uniforms, colors, palettes, simulation, atlas) = setup.get_value();
        let fail = move |why: &str| {
            if !why.is_empty() {
                leptos::logging::error!("{name}: the scene didn't compile
{why}");
            }
            state.set("unsupported");
        };
        let attributes = Object::new();
        let _ = Reflect::set(&attributes, &"antialias".into(), &JsValue::FALSE);
        let _ = Reflect::set(&attributes, &"premultipliedAlpha".into(), &JsValue::TRUE);
        let Some(gl) = canvas.get_context_with_context_options("webgl2", &attributes).ok().flatten().and_then(|gl| gl.dyn_into::<Gl>().ok()) else { return fail("") };
        let scene = match Program::new(&gl, &fragment) {
            Ok(scene) => scene,
            Err(why) => return fail(&why),
        };
        let state_pass = match simulation {
            None => None,
            Some(simulation) => match Program::new(&gl, &format!("{PRELUDE}uniform float uSeed;\n{}{SIMULATION_MAIN}", simulation.source)) {
                Ok(program) => Some(State {
                    program,
                    targets: RefCell::new(Vec::new()),
                    size: Cell::new((0, 0)),
                    front: Cell::new(0),
                    seeded: Cell::new(false),
                    scale: simulation.scale.clamp(0.05, 1.0),
                    steps: simulation.steps,
                }),
                Err(why) => return fail(&why),
            },
        };
        if let Some(atlas) = &atlas {
            upload_atlas(&gl, atlas);
            gl.use_program(Some(&scene.program));
            scene.set(&gl, "uAtlasCount", &[atlas.chars.chars().count() as f32]);
        }
        let Some(reader) = Reader::new(probe.into()) else { return fail("") };
        let clock = if state_pass.is_some() { Rc::new(Cell::new(time.unwrap_or(still))) } else { clock.get_value() };
        let stage = Rc::new(Stage {
            gl,
            canvas: canvas.into(),
            root: root.into(),
            scene,
            state: state_pass,
            reader,
            uniforms,
            colors,
            palettes,
            resolved: RefCell::new(Vec::new()),
            surface: Cell::new([1.0; 3]),
            stale: Cell::new(true),
            pointer: Cell::new(Pointer::default()),
            pointer_spring,
            pulses: RefCell::new(Vec::new()),
            clock,
            last: Cell::new(None),
            born: Cell::new(None),
            quality,
            grain,
            intro_duration: intro_duration.clamp(0.001, 10.0) * 1000.0,
        });

        // The theme changing means every color may have: read them again.
        let themed = {
            let stage = stage.clone();
            Closure::<dyn Fn()>::new(move || stage.stale.set(true))
        };
        let theme = web_sys::MutationObserver::new(themed.as_ref().unchecked_ref()).ok();
        if let (Some(theme), Some(page)) = (&theme, document().document_element()) {
            let watch = web_sys::MutationObserverInit::new();
            watch.set_attributes(true);
            let _ = theme.observe_with_options(&page, &watch);
        }
        let motion_query = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten();
        let may_animate = move || time.is_none() && !motion_query.as_ref().is_some_and(|query| query.matches());
        let moving = may_animate();
        state.set(if moving { "live" } else { "still" });

        // One loop a canvas. With nothing to animate it only redraws when the box or the theme changes.
        // ponytail: a loop each, not one shared by every background; share it if a page shows dozens at once.
        let frame = Rc::new(RefCell::new(None::<Closure<dyn FnMut(f64)>>));
        let ticket = Rc::new(Cell::new(0));
        let again = {
            let (frame, ticket) = (frame.clone(), ticket.clone());
            move || {
                if let Some(next) = frame.borrow().as_ref() {
                    ticket.set(window().request_animation_frame(next.as_ref().unchecked_ref()).unwrap_or(0));
                }
            }
        };
        *frame.borrow_mut() = Some(Closure::new({
            let (stage, again) = (stage.clone(), again.clone());
            let size = Cell::new((0, 0));
            let motion = Cell::new(moving);
            let may_animate = may_animate.clone();
            move |now: f64| {
                if document().hidden() {
                    stage.last.set(None);
                    again();
                    return;
                }
                let moving = may_animate();
                let preference_changed = motion.replace(moving) != moving;
                if preference_changed {
                    stage.pointer.set(Pointer::default());
                    stage.pulses.borrow_mut().clear();
                    stage.clock.set(time.unwrap_or(still));
                    let _ = state.try_set(if moving { "live" } else { "still" });
                }
                let box_size = (stage.canvas.client_width(), stage.canvas.client_height());
                let resized = size.replace(box_size) != box_size;
                let paused = paused.try_get_untracked().unwrap_or(true);
                if (moving && !paused) || preference_changed || stage.stale.get() || resized {
                    stage.draw(now, speed, paused, moving && !paused);
                } else if paused {
                    stage.last.set(Some(now));
                }
                again();
            }
        }));
        again();

        let listeners = (interactive && time.is_none()).then(|| {
            let aim = {
                let stage = stage.clone();
                move |ev: &web_sys::PointerEvent| {
                    let (rect, ratio) = (stage.canvas.get_bounding_client_rect(), stage.ratio());
                    let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
                    let mut pointer = stage.pointer.get();
                    pointer.target = (((x - rect.left()) * ratio) as f32, ((rect.bottom() - y) * ratio) as f32);
                    pointer.inside = x >= rect.left() && x <= rect.right() && y >= rect.top() && y <= rect.bottom();
                    stage.pointer.set(pointer);
                }
            };
            let press = {
                let (stage, aim, may_animate) = (stage.clone(), aim.clone(), may_animate.clone());
                move |ev: web_sys::PointerEvent| {
                    if !may_animate() || paused.try_get_untracked().unwrap_or(true) || (ev.pointer_type() == "touch" && !touch_press) {
                        return;
                    }
                    // A press on a link or a control over the canvas is theirs, not the scene's.
                    let on_control = ev.target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()).is_some_and(|target| target.closest("a,button,input,select,textarea,label").ok().flatten().is_some());
                    if on_control {
                        return;
                    }
                    aim(&ev);
                    let pointer = stage.pointer.get();
                    if pointer.inside {
                        let mut pulses = stage.pulses.borrow_mut();
                        // Stamped with the last frame's time, the clock the frames themselves run on.
                        pulses.insert(0, (pointer.target.0, pointer.target.1, stage.last.get().unwrap_or(0.0)));
                        pulses.truncate(4);
                    }
                }
            };
            let moves = window_event_listener(ev::pointermove, move |event| {
                if event.pointer_type() != "touch" && may_animate() && !paused.try_get_untracked().unwrap_or(true) { aim(&event) }
            });
            (moves, window_event_listener(ev::pointerdown, press))
        });

        let held = StoredValue::new_local((stage, frame, ticket, theme, themed, listeners));
        on_cleanup(move || {
            let _ = held.try_update_value(|(stage, frame, ticket, theme, _, listeners)| {
                let _ = window().cancel_animation_frame(ticket.get());
                frame.borrow_mut().take();
                if let Some(theme) = theme {
                    theme.disconnect();
                }
                if let Some((moves, presses)) = listeners.take() {
                    moves.remove();
                    presses.remove();
                }
                // A page can hold only a few contexts: give this one back at once.
                if let Some(lose) = stage.gl.get_extension("WEBGL_lose_context").ok().flatten() {
                    if let Ok(lose_context) = Reflect::get(&lose, &"loseContext".into()).and_then(|f| f.dyn_into::<web_sys::js_sys::Function>()) {
                        let _ = lose_context.call0(&lose);
                    }
                }
            });
        });
    });

    let mask = match fade {
        Fade::None => "",
        Fade::Radial => "[mask-image:radial-gradient(farthest-side,black_45%,transparent)]",
        Fade::Top => "[mask-image:linear-gradient(to_top,black_45%,transparent)]",
        Fade::Bottom => "[mask-image:linear-gradient(to_bottom,black_45%,transparent)]",
        Fade::Left => "[mask-image:linear-gradient(to_left,black_45%,transparent)]",
        Fade::Right => "[mask-image:linear-gradient(to_right,black_45%,transparent)]",
    };
    view! {
        <div class=format!("group/background relative isolate overflow-hidden bg-background {class}") data-slot=name data-state=move || state.get() node_ref=root>
            <div
                aria-hidden="true"
                class=format!("pointer-events-none absolute inset-0 -z-10 {mask}")
                data-slot="background-canvas-layer"
                style=format!("opacity:{opacity}")
            >
                <span class="hidden" node_ref=probe></span>
                {fallback.map(|fallback| view! {
                    <div
                        class="absolute inset-0 motion-safe:transition-opacity duration-300 group-data-[state=live]/background:opacity-0 group-data-[state=still]/background:opacity-0"
                        data-slot="background-canvas-fallback"
                        style=format!("background:{fallback}")
                    ></div>
                })}
                {fallback_content.map(|content| view! {
                    <div class="absolute inset-0 motion-safe:transition-opacity duration-300 group-data-[state=live]/background:opacity-0 group-data-[state=still]/background:opacity-0" data-slot="background-canvas-fallback">
                        {content()}
                    </div>
                })}
                {move || on_screen.get().then(|| view! {
                    <canvas
                        class="absolute inset-0 block size-full opacity-0 motion-safe:transition-opacity duration-300 group-data-[state=live]/background:opacity-100 group-data-[state=still]/background:opacity-100"
                        data-slot="background-canvas-canvas"
                        node_ref=canvas
                    ></canvas>
                })}
            </div>
            {children.map(|children| children())}
        </div>
    }
}
