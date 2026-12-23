//! A sheaf of fine curved paths sweeps across the box and fans out, and beams
//! of light run along them: a bright head, a halo, and a tail that fades
//! through `colors`. A second, softer sheaf sits behind for depth. The beams
//! glow on a dark surface and turn to colored ink on a light one; the paths
//! near the pointer light up a little.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#67e8f9", "#6d5cff", "#d946ef"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uAngle;
uniform float uCount;
uniform float uCurve;
uniform float uFan;
uniform float uFrequency;
uniform float uGlow;
uniform float uIntensity;
uniform float uLength;
uniform float uSeed;
uniform float uSpread;
uniform float uTracks;
uniform float uWidth;
// The sheaf at s (-1 to 1 along the way): where its middle runs, and its half width.
vec2 pathAt(float s, float layer) {
  float bend = uCurve * (0.26 * sin(s * 1.5 + 0.5 + layer * 2.1) + 0.07 * sin(s * 3.4 - 1.2 + layer));
  float open = mix(1.0, 0.22 + 1.25 * smoothstep(-1.6, 1.4, s), uFan);
  float wide = 0.85 * uSpread * open * (1.0 + 0.28 * uCurve * sin(s * 2.2 - 0.8 + layer * 1.7));
  return vec2(bend, max(wide, 0.01));
}
// One sheaf: rgb is the beams' light (premultiplied by its amount, in a), and the fixed paths in track.
vec4 sheaf(vec2 st, vec2 extent, float layer, float count, float blur, out float track) {
  vec2 here = pathAt(st.x, layer);
  // Which path this pixel is on, 0 to count across the sheaf, and how fast that changes a pixel.
  float lane = ((st.y - here.x) / here.y * 0.5 + 0.5) * count;
  float slope = max(length(vec2(dFdx(lane), dFdy(lane))), 1e-5);
  float thick = 0.5 * uWidth * uPixelRatio * blur;
  float soft = 0.5 + (blur - 1.0) * uPixelRatio;
  float reach = 2.0 * max(uLength, 0.02);
  float share = clamp(0.5 * uFrequency, 0.0, 1.0);
  vec4 sum = vec4(0);
  track = 0.0;
  for (int i = -2; i <= 2; i++) {
    float id = floor(lane) + float(i);
    if (id < 0.0 || id >= count) continue;
    vec3 r = hash32(vec2(id + 0.5, uSeed * 7.3 + layer * 31.7 + 1.0));
    float at = id + 0.5 + (r.x - 0.5) * 0.55;
    float away = abs(lane - at);
    // A path shows two lanes around, and the sheaf thins out toward its two sides.
    float near = smoothstep(2.5, 1.5, away) * smoothstep(0.0, 0.16, min(at, count - at) / count);
    float d = away / slope;
    float line = smoothstep(thick + soft, thick - soft, d);
    track += line * near * (0.4 + 0.6 * r.y);
    // The beam: its head runs from before the box to past it, then the path rests or runs again.
    float turn = uTime * mix(0.05, 0.11, r.z) + r.y * 41.0;
    float lit = step(hash21(vec2(id + layer * 13.0, floor(turn) + uSeed * 3.1)), share) * near;
    float head = mix(-1.2, 1.2 + reach, fract(turn));
    float back = (head - st.x) / reach;
    // The tail starts over the beam's own thickness, so its tip is round, and fades to its end.
    float tail = smoothstep(0.0, 2.0 * (thick + soft) / (extent.x * reach), back) * pow(clamp(1.0 - back, 0.0, 1.0), 1.4);
    float halo = exp(-d / (2.5 * thick + 2.0 * uPixelRatio)) * 0.28 * uGlow;
    float body = (line + halo) * tail * lit;
    // The head: a brighter bead no wider than the beam, and a soft glow around it.
    vec2 end = pathAt(head, layer);
    vec2 to = vec2(st.x - head, st.y - end.x - ((at / count) * 2.0 - 1.0) * end.y) * extent;
    float far = length(to) / (uPixelRatio * blur);
    float bead = (exp(-far * far / pow(0.8 * uWidth + 0.5, 2.0)) + exp(-far / (3.0 * uWidth + 5.0)) * mix(0.16, 0.3, uDark) * uGlow) / blur * lit;
    if (body + bead < 0.002) continue;
    vec3 color = ramp(uColors, uColorsCount, pow(clamp(back, 0.0, 1.0), 0.65) + (r.x - 0.5) * 0.2);
    sum += vec4(color * body + uColors[0] * bead, body + bead);
  }
  return sum;
}
vec4 scene(vec2 frag) {
  vec2 p = frag - 0.5 * uResolution;
  vec2 dir = vec2(cos(uAngle), sin(uAngle));
  // Half the box's span along the way and across it, so the sheaf fills any shape.
  vec2 extent = 0.5 * vec2(abs(dir.x) * uResolution.x + abs(dir.y) * uResolution.y, abs(dir.y) * uResolution.x + abs(dir.x) * uResolution.y);
  vec2 st = vec2(dot(p, dir), dot(p, vec2(-dir.y, dir.x))) / extent;
  float trackFront, trackBack;
  vec4 front = sheaf(st, extent, 0.0, uCount, 1.0, trackFront);
  // A second, softer sheaf behind: fewer paths, out of focus.
  vec4 back = sheaf(st * vec2(1.0, 0.9) + vec2(0.0, 0.12), extent, 1.0, floor(uCount * 0.5), 2.5, trackBack);
  vec4 light = front + back * 0.45;
  vec3 color = light.a > 0.0 ? light.rgb / light.a : vec3(0);
  // On a light surface the light becomes ink: the same hues, deeper, and pale ones most.
  vec3 lab = toOklab(color);
  float pale = smoothstep(0.7, 0.95, lab.x);
  float rich = 1.1 + 0.9 * pale * smoothstep(0.12, 0.03, length(lab.yz));
  color = mix(fromOklab(lab * vec3(mix(0.8, 0.62, pale), rich, rich)), color, uDark);
  // The paths draw themselves along the way as they first show, and catch the pointer's light.
  float reveal = smoothstep(0.0, 0.3, uIntro * 1.3 - (st.x * 0.5 + 0.5));
  vec2 away = (frag - uPointer.xy) / (220.0 * uPixelRatio);
  float lamp = 1.0 + 2.5 * exp(-dot(away, away)) * uPointer.z;
  vec3 ink = mixColor(vec3(1.0 - uDark), ramp(uColors, uColorsCount, 0.5), mix(0.5, 0.7, uDark));
  float lines = (trackFront + trackBack * 0.3) * uTracks * reveal * lamp * mix(0.42, 0.6, uDark);
  return over(glow(color, light.a * uIntensity * uIntro * mix(1.0, 1.3, uDark)), paint(ink, lines));
}
"#;

#[component]
pub fn BeamsBackground(
    /// The direction the beams travel, in degrees from -180 to 180: 0 runs left to right, 90 runs upward.
    #[prop(default = 28.0)]
    angle: f64,
    /// Two to eight CSS colors, from a beam's head to the end of its tail.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many paths the sheaf has, from 6 to 48.
    #[prop(default = 30.0)]
    count: f64,
    /// How much the paths bend on their way across, from 0 (straight lines) to 2.
    #[prop(default = 1.0)]
    curve: f64,
    /// How much the sheaf opens along the way, from 0 (side by side) to 1 (a tight bundle that fans out).
    #[prop(default = 0.7)]
    fan: f64,
    /// How often a beam runs down each path, from 0.2 to 2.
    #[prop(default = 1.0)]
    frequency: f64,
    /// The halo around each beam and its head, from 0 to 2.
    #[prop(default = 1.0)]
    glow: f64,
    /// How bright the beams are, from 0 to 2.
    #[prop(default = 1.0)]
    intensity: f64,
    /// How long a beam's tail is, as a share of the box, from 0.05 to 1.
    #[prop(default = 0.4)]
    length: f64,
    /// Another layout of the same look, from 0 to 20.
    #[prop(default = 0.0)]
    seed: f64,
    /// How wide the sheaf is across the box, from 0.2 to 2.
    #[prop(default = 0.9)]
    spread: f64,
    /// How strongly the fixed paths show under the beams, from 0 to 1.
    #[prop(default = 0.6)]
    tracks: f64,
    /// The thickness of a beam and of its path, in pixels, from 0.5 to 4.
    #[prop(default = 1.25)]
    width: f64,
    #[prop(optional)] fade: Fade,
    /// Film grain over the scene, from 0 to 1.
    #[prop(optional)]
    grain: f64,
    /// Whether the scene answers the pointer.
    #[prop(default = true)]
    interactive: bool,
    /// How strongly the scene shows over the surface, from 0 to 1.
    #[prop(default = 1.0)]
    opacity: f64,
    /// Holds the current frame.
    #[prop(default = Signal::stored(false), into)]
    paused: Signal<bool>,
    /// Render scale, from 0.25 to 1, of the screen's pixels.
    #[prop(default = 1.0)]
    quality: f64,
    /// Animation speed: 1 is normal, 0 holds the frame.
    #[prop(default = 1.0)]
    speed: f64,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let colors = if colors.is_empty() { COLORS.to_vec() } else { colors };
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
            ]
            fade=fade
            grain=grain
            interactive=interactive
            opacity=opacity
            palettes=vec![
                ("uColors", colors.iter().map(|color| color.to_string()).collect()),
            ]
            paused=paused
            quality=quality
            scene=SCENE
            name="beams-background"
            speed=speed
            still=9.0
            uniforms=vec![
                ("uAngle", vec![angle.to_radians() as f32]),
                ("uCount", vec![count as f32]),
                ("uCurve", vec![curve as f32]),
                ("uFan", vec![fan as f32]),
                ("uFrequency", vec![frequency as f32]),
                ("uGlow", vec![glow as f32]),
                ("uIntensity", vec![intensity as f32]),
                ("uLength", vec![length as f32]),
                ("uSeed", vec![seed as f32]),
                ("uSpread", vec![spread as f32]),
                ("uTracks", vec![tracks as f32]),
                ("uWidth", vec![width as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
