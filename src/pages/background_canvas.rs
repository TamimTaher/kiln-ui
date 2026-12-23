use crate::site::Doc;
use crate::ui::background_canvas::BackgroundCanvas;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "background-canvas",
    group: "Canvas",
    title: "Background Canvas",
    icon: crate::icons::IMAGE,
    summary: "Run your own GLSL fragment shader behind your content, on WebGL2 with no dependency, when you'd rather skip the plumbing.",
    intro: "Background Canvas runs a GLSL fragment shader on WebGL2 behind its children. You write one function, `scene`; it handles the rest. It draws only while it's on screen and the tab is visible, holds one still frame with reduced motion, follows the pointer from the window, turns any CSS color into a uniform and reads it again when the theme changes. Every scene background in this collection is built on it. Use it for an effect of your own: a brand gradient, a pointer light, a pattern. For a finished effect, pick one from the backgrounds, such as Aurora or Mesh Gradient. Define `vec4 scene(vec2 frag)`: `frag` is the pixel in device pixels from the bottom left, and the result is premultiplied color. Don't write `#version`, `precision` or `main`: the canvas adds them. Return `glow(color, amount)` for light, which brightens a dark surface and tints a light one, or `paint(color, amount)` for pigment, which covers any surface by amount. Every scene has `uResolution`, `uTime`, `uPixelRatio`, `uPointer`, `uPointerMove`, `uPulses[4]`, `uIntro`, `uDark` and `uSurface`, and helpers come with it: `uvOf`, `fitted` and `centered` for coordinates, `hash21`, `vnoise`, `snoise` and `fbm` for noise, `mixColor`, `ramp` and `loopRamp` for colors mixed in OKLab, `rotate`, `luma`, `over`.",
    file: "src/ui/background_canvas.rs",
    source: include_str!("../ui/background_canvas.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::FULL_WEB],
    usage: r##"use crate::ui::background_canvas::BackgroundCanvas;

const SCENE: &str = r#"
uniform vec3 uTint;
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag);
  float bands = fbm(vec2(p.x * 1.4 + uTime * 0.05, p.y * 3.0), 4);
  return glow(uTint, smoothstep(-0.2, 0.7, bands) * 0.8);
}
"#;

view! {
    <BackgroundCanvas class="flex min-h-96 items-center justify-center" colors=vec![("uTint", "var(--primary)".to_string())] scene=SCENE>
        <h1 class="text-5xl font-semibold">"Your headline"</h1>
    </BackgroundCanvas>
}"##,
    a11y: "The canvas is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws the frame at `still` seconds and stops, and presses no longer pulse. Keeping flashes under three a second and the copy readable over your scene is up to the shader you write.",
    keys: &[],
    demos: &[
        ("pointer", "Pointer", "`uPointer` follows the pointer, eased, and `uPointer.z` fades the effect in and out as it enters and leaves. Each press lands in `uPulses` with its position and age, here drawn as a ring that opens and fades. Presses on links and buttons over the canvas don't count, and touch never moves it."),
        ("palette", "Palette", "`palettes` takes up to eight CSS colors as one uniform array. `loopRamp` runs through them and back to the first, mixing in OKLab, so two distant hues meet in a clean color. `paint` covers the surface, and `grain` adds film grain on top."),
    ],
    demo_source: include_str!("background_canvas.rs"),
    render,
    api: &[
        (
            "BackgroundCanvas",
            &[
                ("scene", "String", "required", "The GLSL: the scene's own uniforms and `vec4 scene(vec2 frag)`."),
                ("uniforms", "Vec<(&'static str, Vec<f32>)>", "[]", "The scene's own uniforms by name: one to four numbers each."),
                ("colors", "Vec<(&'static str, String)>", "[]", "The scene's color uniforms (`vec3`), each as any CSS color."),
                ("palettes", "Vec<(&'static str, Vec<String>)>", "[]", "The scene's color lists (`vec3 name[8]` and `int nameCount`), each up to eight CSS colors."),
                ("simulation", "Option<Simulation>", "None", "A second shader with `vec4 simulate(vec2 frag)`, run each frame on last frame's result and read back as `uState`."),
                ("atlas", "Option<Atlas>", "None", "Glyphs drawn once into a texture the scene samples as `uAtlas`, `uAtlasCount` square cells in a row."),
                ("fade", "Fade", "None", "Which edge fades out to the surface: None, Radial, Top, Bottom, Left or Right."),
                ("fallback", "Option<String>", "None", "What shows until the first frame and where WebGL2 is missing: a CSS `background` value."),
                ("grain", "f64", "0.0", "Film grain over the scene, from 0 to 1."),
                ("interactive", "bool", "true", "Whether the scene follows the pointer and answers a press. Touch never moves it."),
                ("opacity", "f64", "1.0", "How strongly the scene shows over the surface, from 0 to 1."),
                ("paused", "Signal<bool>", "false", "Holds the current frame."),
                ("quality", "f64", "1.0", "Render scale, from 0.25 to 1, of the screen's pixels (capped at 2x)."),
                ("speed", "f64", "1.0", "Animation speed: 1 is normal, 0 holds the frame."),
                ("still", "f64", "0.0", "The moment, in seconds, drawn first and kept with reduced motion."),
                ("time", "Option<f64>", "None", "A fixed moment, in seconds: draws it and doesn't animate."),
                ("name", "&'static str", "\"background-canvas\"", "The root's `data-slot`."),
                ("class", "String", "\"\"", "Extra classes for the root: give it a height, and a background of its own if you like."),
                ("children", "Option<Children>", "None", "What sits on top of the canvas, in normal flow."),
            ],
        ),
        (
            "Simulation",
            &[
                ("source", "&'static str", "required", "GLSL with `vec4 simulate(vec2 frag)`; `uSeed` is 1 on the first run."),
                ("scale", "f64", "required", "The texture's size as a share of the box."),
                ("steps", "u32", "required", "How many times it runs a frame."),
            ],
        ),
        (
            "Atlas",
            &[
                ("chars", "&'static str", "required", "The glyphs, one cell each."),
                ("font", "&'static str", "required", "The CSS font family they're drawn in."),
                ("weight", "u32", "required", "The font weight."),
            ],
        ),
    ],
};

demos!(hero, pointer, palette);

// <hero>
// Soft bands of the theme's primary color drift across the box.
const BANDS: &str = r#"
uniform vec3 uTint;
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag);
  float bands = fbm(vec2(p.x * 1.4 + uTime * 0.05, p.y * 3.0 - uTime * 0.03), 4);
  return glow(uTint, smoothstep(-0.2, 0.7, bands) * 0.8 * uIntro);
}
"#;

fn hero() -> impl IntoView {
    view! { <BackgroundCanvas class="min-h-[26rem] w-full" colors=vec![("uTint", "var(--primary)".to_string())] scene=BANDS still=6.0 /> }
}
// </hero>

// <pointer>
// A soft light follows the pointer, and each press sends out a ring.
const LIGHT: &str = r#"
uniform vec3 uTint;
vec4 scene(vec2 frag) {
  vec2 away = (frag - uPointer.xy) / uPixelRatio;
  float light = exp(-dot(away, away) / 30000.0) * uPointer.z;
  for (int i = 0; i < 4; i++) {
    vec4 press = uPulses[i];
    float ring = length(frag - press.xy) / uPixelRatio - press.z * 260.0;
    light += press.w * exp(-ring * ring / 300.0) * exp(-press.z * 2.0);
  }
  float haze = 0.12 + 0.08 * fbm(fitted(frag) * 2.0 + uTime * 0.04, 3);
  return glow(uTint, (haze + light) * uIntro);
}
"#;

fn pointer() -> impl IntoView {
    view! {
        <BackgroundCanvas class="flex min-h-[26rem] w-full items-center justify-center" colors=vec![("uTint", "oklch(0.72 0.19 250)".to_string())] scene=LIGHT>
            <p class="text-sm font-medium text-foreground/80">"Move the pointer, then press"</p>
        </BackgroundCanvas>
    }
}
// </pointer>

// <palette>
// Diagonal bands of a palette, mixed in OKLab, with film grain over them.
const RIBBON: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag);
  float t = p.x * 0.7 + p.y * 0.5 + fbm(p * 1.3 + uTime * 0.05, 4) * 0.35;
  return paint(loopRamp(uColors, uColorsCount, t + uTime * 0.02), uIntro);
}
"#;

fn palette() -> impl IntoView {
    let colors = ["#4f46e5", "#db2777", "#f59e0b", "#0ea5e9"].map(String::from).to_vec();
    view! { <BackgroundCanvas class="min-h-[26rem] w-full" grain=0.35 palettes=vec![("uColors", colors)] scene=RIBBON still=4.0 /> }
}
// </palette>
