//! Decorative patterns and composable editorial effects.

use super::background_canvas::BackgroundCanvas;
use leptos::prelude::*;

#[derive(Clone, Copy, Default)]
pub enum Texture {
    #[default]
    Paper,
    Dots,
    Grid,
    Crosshatch,
    Halftone,
    Guides,
    Dither,
    Fabric,
    GridNoise,
}

impl Texture {
    fn name(self) -> &'static str {
        match self {
            Self::Paper => "paper",
            Self::Dots => "dots",
            Self::Grid => "grid",
            Self::Crosshatch => "crosshatch",
            Self::Halftone => "halftone",
            Self::Guides => "guides",
            Self::Dither => "dither",
            Self::Fabric => "fabric",
            Self::GridNoise => "grid-noise",
        }
    }
}

/// Add a decorative texture over any children. Enable `partial` for an edge fade.
#[component]
pub fn TextureLayer(
    #[prop(into, optional)] texture: Signal<Texture>,
    #[prop(default = Signal::stored(0.35), into)] opacity: Signal<f64>,
    #[prop(optional)] partial: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-slot="texture-layer" class=format!("relative isolate overflow-hidden {class}")>
            {children()}
            <span class="cult-texture pointer-events-none absolute inset-0"
                data-pattern=move || texture.get().name()
                data-partial=partial.then_some("")
                aria-hidden="true"
                style:opacity=move || opacity.get().clamp(0.0, 1.0).to_string()></span>
        </div>
    }
}

const DOTS: &str = r#"
uniform float uPitch;
uniform float uDot;
uniform float uWave;
uniform vec3 uTint;
uniform vec3 uGlow;
vec4 scene(vec2 frag) {
    vec2 css = frag / uPixelRatio;
    vec2 index = floor(css / uPitch);
    vec2 center = (index + 0.5) * uPitch;
    float d = length(center - uPointer.xy / uPixelRatio);
    float wave = 0.5 + 0.5 * cos(d * 0.082 - uTime * 4.0);
    float influence = exp(-d * 0.017) * uPointer.z;
    float drift = 0.5 + 0.5 * sin(index.x * 0.34 + index.y * 0.25 - uTime);
    float radius = uDot + wave * influence * uWave + drift * 0.55;
    float dotAlpha = (1.0 - smoothstep(radius - 0.35, radius + 0.55, length(css - center)));
    return paint(mix(uTint, uGlow, influence), dotAlpha * (0.24 + drift * 0.22 + influence * 0.54));
}
"#;

/// A responsive dot field with foreground content and an interactive glow.
#[component]
pub fn DotField(
    #[prop(default = 13.0)] pitch: f32,
    #[prop(default = 0.75)] quality: f64,
    #[prop(default = 0.85)] dot: f32,
    #[prop(default = 4.0)] wave: f32,
    #[prop(default = "var(--chart-1)".into(), into)] tint: String,
    #[prop(default = "var(--chart-2)".into(), into)] glow: String,
    #[prop(optional)] grain: f64,
    #[prop(default = Signal::stored(false), into)] paused: Signal<bool>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <BackgroundCanvas name="dot-field" class=class scene=DOTS
            uniforms=vec![("uPitch", vec![pitch.max(5.0)]), ("uDot", vec![dot.max(0.2)]), ("uWave", vec![wave.max(0.0)])]
            colors=vec![("uTint", tint), ("uGlow", glow)] quality=quality grain=grain paused=paused
            fallback="radial-gradient(circle, var(--muted-foreground) 1px, transparent 1.4px) 0 0 / 13px 13px">
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}

const LENS: &str = r#"
uniform float uShape;
uniform float uRadius;
uniform float uBlur;
uniform vec3 uBase;
uniform vec3 uMiddle;
uniform vec3 uHighlight;
vec3 bands(vec2 p) {
    float v = sin(p.x * 9.2 + p.y * 7.3 + sin(p.y * 4.9 + p.x * 2.4));
    vec3 ink = mix(uBase, uMiddle, smoothstep(-0.7, 0.6, v));
    return mix(ink, uHighlight, smoothstep(0.55, 1.0, v));
}
float shapeDist(vec2 p) {
    if (uShape < 0.5) return max(abs(p.x), abs(p.y));
    if (uShape < 2.5) return length(p);
    return max(-p.y, abs(p.x) * .866025 + p.y * .5);
}
vec4 scene(vec2 frag) {
    vec2 p = fitted(frag);
    vec2 center = mix(vec2(0.05, -0.02), fitted(uPointer.xy), uPointer.z);
    vec2 ray = p - center;
    float dist = shapeDist(ray);
    float lens = 1.0 - smoothstep(0.87 * uRadius, uRadius, dist);
    if (uShape > 1.5 && uShape < 2.5) lens *= smoothstep(0.57 * uRadius, 0.65 * uRadius, dist);
    vec2 sampleAt = mix(p, center + ray * (0.55 + 0.4 * pow(dist / uRadius, 2.0)), lens);
    vec3 color = bands(sampleAt);
    float spread = max(0.0, lens) * uBlur;
    color = (color + bands(sampleAt + vec2(spread, 0.0)) + bands(sampleAt - vec2(spread, 0.0))) / 3.0;
    float rim = 1.0 - smoothstep(0.001, 0.012, abs(dist - uRadius * 0.96));
    return paint(mix(color, vec3(0.98, 0.95, 0.81), 0.53 * rim), 1.0);
}
"#;

/// Refract and blur an abstract band pattern inside a pointer-tracked lens.
#[component]
pub fn LensBlur(
    #[prop(default = LensShape::Circle)] shape: LensShape,
    #[prop(default = 0.23)] radius: f32,
    #[prop(default = 0.035)] blur: f32,
    #[prop(default = ["#2b524a".into(), "#e89e61".into(), "#eddc94".into()])] colors: [String; 3],
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let [base, middle, highlight] = colors;
    view! {
        <BackgroundCanvas name="lens-blur" scene=LENS class=class quality=0.8
            uniforms=vec![("uShape", vec![shape as u8 as f32]), ("uRadius", vec![radius.clamp(0.1, 0.35)]), ("uBlur", vec![blur.max(0.0)])]
            colors=vec![("uBase", base), ("uMiddle", middle), ("uHighlight", highlight)]
            fallback="conic-gradient(from 25deg, #72948b, #d2845e, #bbac68, #375c55, #72948b)" />
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LensShape { Square, Circle, Ring, Triangle }

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum BlurEdge { Top, Bottom, #[default] Both }

/// Translucent, masked blur strips along either edge of a scrolling viewport.
#[component]
pub fn EdgeBlur(
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] edge: Signal<BlurEdge>,
    #[prop(default = Signal::stored(40), into)] height: Signal<u16>,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-slot="edge-blur" class=format!("relative isolate overflow-hidden {class}")
            style:--cult-edge-height=move || format!("{}px", height.get())>
            {children()}
            <span aria-hidden="true" hidden=move || edge.get() == BlurEdge::Bottom class="cult-edge-blur absolute inset-x-0 top-0"></span>
            <span aria-hidden="true" hidden=move || edge.get() == BlurEdge::Top class="cult-edge-blur absolute inset-x-0 bottom-0 rotate-180"></span>
        </div>
    }
}

/// Split hero composition with a named heading, action, and caller-provided art.
#[component]
pub fn FeatureHero(
    #[prop(into)] heading: String,
    #[prop(into)] description: String,
    #[prop(into)] action: String,
    #[prop(into)] href: String,
    children: Children,
) -> impl IntoView {
    view! {
        <section data-slot="feature-hero" class="w-full max-w-3xl overflow-hidden rounded-xl border bg-card @container">
            <div class="grid @md:grid-cols-2">
                <div class="grid content-center items-start gap-3 px-4 py-6 sm:px-6">
                    <h2 class="text-2xl font-semibold tracking-tight">{heading}</h2>
                    <p class="text-sm leading-relaxed text-muted-foreground">{description}</p>
                    <a class="w-fit rounded-control bg-primary px-3 py-1.5 text-sm text-primary-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2" href=href>{action}</a>
                </div>
                <div class="min-h-30 min-w-0 bg-muted [&>*]:h-full">{children()}</div>
            </div>
        </section>
    }
}

#[derive(Clone, Copy, Default)]
pub enum PixelVariant {
    #[default]
    Character,
    Word,
    Highlight,
    Inverse,
}

#[derive(Clone, Copy, Default)]
pub enum PixelMotion {
    #[default] Wave,
    Uniform,
    Multi,
    Random,
    Swap,
    Cycle,
}

impl PixelMotion {
    fn name(self) -> &'static str {
        match self {
            Self::Wave => "wave", Self::Uniform => "uniform", Self::Multi => "multi",
            Self::Random => "random", Self::Swap => "swap", Self::Cycle => "cycle",
        }
    }
}

/// Pixel-set lettering with intact spoken text and optional word emphasis.
#[component]
pub fn PixelText(
    #[prop(into)] text: String,
    #[prop(optional)] variant: PixelVariant,
    #[prop(optional)] emphasis: &'static [&'static str],
    #[prop(optional, into)] words: String,
    #[prop(optional, into)] isolate: String,
    #[prop(optional)] motion: PixelMotion,
    #[prop(default = 350)] interval: u16,
    #[prop(default = 25)] stagger: u16,
    #[prop(optional)] playing: bool,
    #[prop(default = "square")] face: &'static str,
    #[prop(default = "square")] hover_face: &'static str,
    #[prop(optional)] mono: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let units = match variant {
        PixelVariant::Character => text.chars().map(|ch| ch.to_string()).collect::<Vec<_>>(),
        _ => text.split_inclusive(' ').map(str::to_owned).collect(),
    };
    let body = units.into_iter().enumerate().map(|(index, unit)| {
        let word = unit.trim().trim_matches(|ch: char| !ch.is_alphanumeric());
        let selected = emphasis.contains(&word) || words.split(',').any(|part| !word.is_empty() && part.trim().eq_ignore_ascii_case(word));
        let is_isolated = matches!(variant, PixelVariant::Character) && unit.chars().any(|ch| isolate.contains(ch));
        let style = match variant {
            PixelVariant::Character if is_isolated => "cult-pixel-isolated",
            PixelVariant::Character | PixelVariant::Word => "cult-pixel cult-pixel-interactive",
            PixelVariant::Highlight if selected => "cult-pixel",
            PixelVariant::Inverse if !selected => "cult-pixel",
            _ if mono => "font-mono",
            _ => "",
        };
        let delay = match motion {
            PixelMotion::Uniform | PixelMotion::Swap | PixelMotion::Cycle => 0,
            PixelMotion::Multi => index % 4,
            PixelMotion::Random => index.wrapping_mul(17) % 13,
            PixelMotion::Wave => index.min(24),
        } * usize::from(stagger);
        view! { <span class=style style=format!("--cult-pixel-delay: {delay}ms")>{unit}</span> }
    }).collect_view();
    view! {
        <span data-slot="pixel-text" class=class data-motion=motion.name() data-face=face data-hover-face=hover_face
            data-playing=playing.then_some("") style:--cult-pixel-interval=format!("{}ms", interval.max(120))>
            <span class="sr-only">{text}</span>
            <span aria-hidden="true">{body}</span>
        </span>
    }
}

/// Clip an animated image to text and keep a legible static fallback.
#[component]
pub fn AnimatedImageText(
    #[prop(into)] text: String,
    #[prop(into)] src: String,
    #[prop(default = Signal::stored(false), into)] playing: Signal<bool>,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] filter: String,
) -> impl IntoView {
    let image = StoredValue::new(format!("url({src:?})"));
    view! {
        <span class=format!("cult-image-text {class}") data-slot="animated-image-text"
            data-playing=move || playing.get().then_some("")
            style:--cult-image-text=move || playing.get().then(|| image.get_value())
            style:--cult-image-filter=filter>
            {text}
        </span>
    }
}
