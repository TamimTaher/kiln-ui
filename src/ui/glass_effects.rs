//! Image refraction rendered by WebGL2 from Rust. The image serves as the
//! accessible label and as the fallback when the texture cannot be drawn.

use super::background_canvas::Program;
use super::class::merge;
use leptos::{ev, html, prelude::*};
use leptos::wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{HtmlCanvasElement, HtmlImageElement, WebGl2RenderingContext as Gl, WebGlTexture};

/// Settings for the horizontal frosted band, in CSS pixels and fractions.
#[derive(Clone, Copy)]
pub struct DistortedGlassSettings {
    pub strength: f32,
    pub band_height: f32,
    pub blur: f32,
    pub opacity: f32,
}

impl Default for DistortedGlassSettings {
    fn default() -> Self {
        Self { strength: 42.0, band_height: 0.52, blur: 4.0, opacity: 1.0 }
    }
}

/// Settings for the ribs. Angle is in degrees (90 is vertical), width and
/// blur are in CSS pixels, and opacity goes from 0 to 1.
#[derive(Clone, Copy)]
pub struct FlutedGlassSettings {
    pub angle: f32,
    pub width: f32,
    pub blur: f32,
    pub opacity: f32,
}

impl Default for FlutedGlassSettings {
    fn default() -> Self {
        Self { angle: 90.0, width: 18.0, blur: 2.0, opacity: 1.0 }
    }
}

/// Refract an image through a band of irregular frosted glass. Set `cors`
/// for a cross-origin image whose server allows anonymous CORS requests.
#[component]
pub fn DistortedGlass(
    #[prop(into)] src: String,
    #[prop(into)] alt: String,
    #[prop(optional)] cors: bool,
    #[prop(default = Signal::stored(DistortedGlassSettings::default()), into)]
    settings: Signal<DistortedGlassSettings>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let parameters = Signal::derive(move || {
        let s = settings.get();
        [s.strength.max(0.0), s.band_height.clamp(0.0, 1.0), s.blur.max(0.0), s.opacity.clamp(0.0, 1.0)]
    });
    view! { <GlassImage name="distorted-glass" shader=DISTORTED src=src alt=alt cors=cors parameters=parameters class=class /> }
}

/// Refract an image through parallel cylindrical ribs. Set `cors` for a
/// cross-origin image whose server allows anonymous CORS requests.
#[component]
pub fn FlutedGlass(
    #[prop(into)] src: String,
    #[prop(into)] alt: String,
    #[prop(optional)] cors: bool,
    #[prop(default = Signal::stored(FlutedGlassSettings::default()), into)]
    settings: Signal<FlutedGlassSettings>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let parameters = Signal::derive(move || {
        let s = settings.get();
        [s.angle.rem_euclid(360.0).to_radians(), s.width.max(1.0), s.blur.max(0.0), s.opacity.clamp(0.0, 1.0)]
    });
    view! { <GlassImage name="fluted-glass" shader=FLUTED src=src alt=alt cors=cors parameters=parameters class=class /> }
}

const IMAGE_SHADER: &str = r#"#version 300 es
precision highp float;
uniform sampler2D uImage;
uniform vec2 uImageSize;
uniform vec2 uResolution;
uniform vec2 uCssSize;
uniform vec4 uGlass;
out vec4 outColor;

vec4 imageAt(vec2 pixel) {
    // Match the fallback image's centered object-fit: cover crop.
    vec2 scale = uCssSize / uImageSize;
    vec2 visible = scale / max(scale.x, scale.y);
    vec2 uv = 0.5 + (pixel / uCssSize - 0.5) * visible;
    return texture(uImage, uv);
}

vec4 blurredAt(vec2 pixel, float radius) {
    vec4 center = imageAt(pixel);
    if (radius <= 0.0) return center;
    vec2 d = vec2(radius, 0.0);
    return 0.4 * center + 0.15 * (imageAt(pixel + d.xy) + imageAt(pixel - d.xy)
        + imageAt(pixel + d.yx) + imageAt(pixel - d.yx));
}

vec4 lightGlass(vec4 color, float light) {
    return vec4(clamp(color.rgb + light * color.a, vec3(0.0), vec3(color.a)), color.a);
}
"#;

const DISTORTED: &str = r#"
float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    vec2 t = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), t.x),
        mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), t.x), t.y);
}

float frost(vec2 p) {
    return 0.58 * noise(p) + 0.27 * noise(p * 2.23) + 0.15 * noise(p * 5.11);
}

void main() {
    vec2 pixel = gl_FragCoord.xy * uCssSize / uResolution;
    vec4 original = imageAt(pixel);
    float edge = 0.5 * uCssSize.y * uGlass.y - abs(pixel.y - 0.5 * uCssSize.y);
    float cover = smoothstep(0.0, 1.5, edge) * uGlass.w;
    if (cover <= 0.0) {
        outColor = original;
        return;
    }
    vec2 grain = pixel / vec2(36.0, 25.0);
    vec2 warp = vec2(frost(grain), frost(grain + vec2(13.7, 19.1))) - 0.5;
    vec4 refracted = blurredAt(pixel + warp * uGlass.x, uGlass.z);
    float rim = 1.0 - smoothstep(0.0, 2.3, edge);
    float light = 0.045 + 0.21 * rim + 0.027 * (hash(pixel) - 0.5);
    outColor = mix(original, lightGlass(refracted, light), cover);
}
"#;

const FLUTED: &str = r#"
void main() {
    vec2 pixel = gl_FragCoord.xy * uCssSize / uResolution;
    vec4 original = imageAt(pixel);
    if (uGlass.w <= 0.0) {
        outColor = original;
        return;
    }
    vec2 normal = vec2(sin(uGlass.x), cos(uGlass.x));
    float rib = 6.2831853 * dot(pixel, normal) / uGlass.y;
    // The profile bends the sample across each rib, compressing and repeating
    // details as the surface curves back toward the groove.
    float bend = (sin(rib) + 0.19 * sin(2.0 * rib)) * 0.53 * uGlass.y;
    vec4 refracted = blurredAt(pixel + normal * bend, uGlass.z);
    float light = 0.075 * cos(rib) + 0.045 * cos(2.0 * rib - 0.4);
    outColor = mix(original, lightGlass(refracted, light), uGlass.w);
}
"#;

struct Renderer {
    gl: Gl,
    program: Program,
    texture: WebGlTexture,
}

impl Renderer {
    fn new(canvas: &HtmlCanvasElement, image: &HtmlImageElement, shader: &str) -> Option<Self> {
        let gl = canvas.get_context("webgl2").ok()??.dyn_into::<Gl>().ok()?;
        let program = match Program::new(&gl, &format!("{IMAGE_SHADER}{shader}")) {
            Ok(program) => program,
            Err(error) => {
                leptos::logging::error!("Glass shader: {error}");
                return None;
            }
        };
        let Some(texture) = gl.create_texture() else {
            gl.delete_program(Some(&program.program));
            return None;
        };
        let renderer = Self { gl, program, texture };
        let gl = &renderer.gl;
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&renderer.texture));
        gl.pixel_storei(Gl::UNPACK_FLIP_Y_WEBGL, 1);
        gl.pixel_storei(Gl::UNPACK_PREMULTIPLY_ALPHA_WEBGL, 1);
        gl.tex_image_2d_with_u32_and_u32_and_html_image_element(
            Gl::TEXTURE_2D, 0, Gl::RGBA as i32, Gl::RGBA, Gl::UNSIGNED_BYTE, image,
        ).ok()?;
        if gl.get_error() != Gl::NO_ERROR {
            return None;
        }
        for (parameter, value) in [
            (Gl::TEXTURE_MIN_FILTER, Gl::LINEAR), (Gl::TEXTURE_MAG_FILTER, Gl::LINEAR),
            (Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE), (Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE),
        ] {
            gl.tex_parameteri(Gl::TEXTURE_2D, parameter, value as i32);
        }
        gl.use_program(Some(&renderer.program.program));
        renderer.program.set(gl, "uImageSize", &[image.natural_width() as f32, image.natural_height() as f32]);
        Some(renderer)
    }

    fn draw(&self, canvas: &HtmlCanvasElement, css_size: (i32, i32), parameters: [f32; 4]) {
        let ratio = window().device_pixel_ratio().min(2.0);
        let (width, height) = css_size;
        let width_px = (f64::from(width) * ratio).round().max(1.0) as u32;
        let height_px = (f64::from(height) * ratio).round().max(1.0) as u32;
        if canvas.width() != width_px { canvas.set_width(width_px); }
        if canvas.height() != height_px { canvas.set_height(height_px); }

        let gl = &self.gl;
        gl.viewport(0, 0, width_px as i32, height_px as i32);
        self.program.set(gl, "uResolution", &[width_px as f32, height_px as f32]);
        self.program.set(gl, "uCssSize", &[width as f32, height as f32]);
        self.program.set(gl, "uGlass", &parameters);
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        self.gl.use_program(None);
        self.gl.delete_program(Some(&self.program.program));
        self.gl.delete_texture(Some(&self.texture));
    }
}

#[derive(Default)]
enum Rendering {
    #[default]
    Waiting,
    Unavailable,
    Active(Renderer),
}

#[component]
fn GlassImage(
    name: &'static str,
    shader: &'static str,
    src: String,
    alt: String,
    cors: bool,
    parameters: Signal<[f32; 4]>,
    class: String,
) -> impl IntoView {
    let image = NodeRef::<html::Img>::new();
    let canvas = NodeRef::<html::Canvas>::new();
    let size = RwSignal::new((0, 0));
    let loaded = RwSignal::new(false);
    let lost = RwSignal::new(false);
    let state = RwSignal::new("loading");

    Effect::new(move |_| {
        let Some(canvas) = canvas.get() else { return };
        let element = canvas.clone();
        let measure = move || { let _ = size.try_set((element.client_width(), element.client_height())); };
        measure();
        let callback = Closure::<dyn Fn()>::new(measure);
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&canvas);
            // Disconnect before releasing the callback on teardown.
            let watch = StoredValue::new_local((observer, callback));
            on_cleanup(move || { let _ = watch.try_with_value(|(observer, _)| observer.disconnect()); });
        }
    });

    Effect::new(move |previous: Option<Rendering>| {
        let (Some(canvas), Some(image)) = (canvas.get(), image.get()) else { return Rendering::Waiting };
        let ready = loaded.get() || (image.complete() && image.natural_width() > 0);
        let size = size.get();
        if lost.get() || !ready {
            return Rendering::Waiting;
        }
        let previous = previous.unwrap_or_default();
        if size.0 == 0 || size.1 == 0 {
            return previous;
        }
        let rendering = match previous {
            Rendering::Waiting => Renderer::new(&canvas, &image, shader).map_or(Rendering::Unavailable, Rendering::Active),
            other => other,
        };
        if let Rendering::Active(renderer) = &rendering {
            renderer.draw(&canvas, size, parameters.get());
            state.set("ready");
        } else {
            state.set("fallback");
        }
        rendering
    });

    let effect = html::canvas()
        .node_ref(canvas)
        .aria_hidden("true")
        .class("pointer-events-none absolute inset-0 size-full")
        .style(("visibility", move || if state.get() == "ready" { "visible" } else { "hidden" }))
        .on(ev::Custom::<web_sys::Event>::new("webglcontextlost"), move |event| {
            event.prevent_default();
            state.set("fallback");
            lost.set(true);
        })
        .on(ev::Custom::<web_sys::Event>::new("webglcontextrestored"), move |_| lost.set(false));

    view! {
        <div data-slot=name data-state=state class=merge("relative aspect-video overflow-hidden", &class)>
            <img node_ref=image alt=alt crossorigin=cors.then_some("anonymous") src=src loading="lazy"
                class="absolute inset-0 size-full object-cover"
                style:opacity=move || if state.get() == "ready" { "0" } else { "1" }
                on:load=move |_| loaded.set(true) on:error=move |_| state.set("fallback") />
            {effect}
        </div>
    }
}
