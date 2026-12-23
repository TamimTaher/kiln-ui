//! Background, typography, and editorial examples.

use crate::site::Gallery;
use crate::ui::beams_background::BeamsBackground;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::charts::{ChartTooltip, Grid, Row, XAxis};
use crate::ui::code_block::{CodeBlock, CodeBlockActions, CodeBlockContent, CodeBlockCopyButton, CodeBlockHeader, CodeBlockTitle};
use crate::ui::cult_effects::{AnimatedImageText, BlurEdge, DotField, EdgeBlur, FeatureHero, LensBlur, LensShape, PixelMotion, PixelText, PixelVariant, Texture, TextureLayer};
use crate::ui::dither_background::DitherBackground;
use crate::ui::dot_matrix_text::DotMatrixText;
use crate::ui::glass_effects::{DistortedGlass, DistortedGlassSettings, FlutedGlass, FlutedGlassSettings};
use crate::ui::gradient_background::GradientBackground;
use crate::ui::heatmap_background::HeatmapBackground;
use crate::ui::line_chart::{Line, LineChart};
use crate::ui::mercury_background::MercuryBackground;
use crate::ui::select::Select;
use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "cult-effects",
    title: "Cult UI Effects",
    summary: "Textures, gradients, type treatments, and composed feature sections.",
    examples: &[
        ("cult-bg-animated-fractal-grid", "Interactive dot background", "Background", "Move the pointer over the grid to see a ripple."),
        ("cult-canvas-fractal-grid", "Dot field hero", "Background", "Put a pointer-reactive dot field behind a hero."),
        ("cult-bg-image-texture", "Textured background", "Background", "Compare paper, dot, and crosshatched textures."),
        ("cult-texture-overlay", "Texture overlay", "Background", "Change the overlay between five patterns."),
        ("cult-stripe-bg-guides", "Guide lines", "Background", "Reveal a sweep of light along the column guides."),
        ("cult-grid-beam", "Grid beams", "Background", "Layer moving light over a reusable grid."),
        ("cult-edge-blur", "Progressive edge blur", "Image", "Scroll a list underneath translucent edge strips."),
        ("cult-distorted-glass", "Distorted Glass", "Image", "Refract a landscape through a frosted band and compare it with the original."),
        ("cult-fluted-glass", "Fluted Glass", "Image", "Bend a landscape through parallel glass ribs."),
        ("cult-shader-lens-blur", "Refractive lens", "Image", "Move the pointer to refract and soften bands of color."),
        ("cult-dither-image", "Dithered image", "Image", "Compare a full image overlay with a partial reveal."),
        ("cult-hero-color-panels", "Color panels hero", "Hero", "Pair split hero copy with moving color panels."),
        ("cult-hero-dithering", "Dither hero", "Hero", "Pair split hero copy with an ordered-dither shader."),
        ("cult-hero-heatmap", "Heatmap hero", "Hero", "Pair split hero copy with a thermal palette."),
        ("cult-hero-liquid-metal", "Liquid metal hero", "Hero", "Pair split hero copy with moving metal."),
        ("cult-hero-static-radial-gradient", "Radial gradient hero", "Hero", "Frame a split hero with a static gradient."),
        ("cult-pixel-heading-character", "Character pixel heading", "Typography", "Hover the heading to move each character in sequence."),
        ("cult-pixel-heading-word", "Word pixel heading", "Typography", "Hover to move the heading one word at a time."),
        ("cult-pixel-paragraph-words", "Pixel paragraph", "Typography", "Use a pixel style on selected words."),
        ("cult-pixel-paragraph-words-inverse", "Inverse pixel paragraph", "Typography", "Set the paragraph in a pixel style and emphasize words in the regular face."),
        ("cult-lightboard", "LED display", "Typography", "Switch between two messages on a dot matrix."),
        ("cult-text-gif", "Animated image text", "Typography", "Start or pause a moving ink texture inside display lettering."),
        ("cult-marketing-feature-code", "Developer feature section", "Hero", "Pair feature copy with a copyable Rust snippet."),
        ("cult-marketing-hero-analytics", "Analytics hero", "Hero", "Use a tooltip chart with referral totals and recent activity."),
        ("cult-analytics-chart", "Analytics chart", "Analytics", "Read print volume by day using the chart tooltip."),
        ("cult-fractal-grid-playground", "Dot grid controls", "Background", "Tune dot density, hover wave, glow, grain, and rendering quality."),
        ("cult-texture-opacity", "Texture opacity and composition", "Background", "Try fabric, grid noise, and paper with adjustable opacity and layering."),
        ("cult-grid-beam-presets", "Grid beam presets", "Background", "Switch palettes and compare a status grid with a task table."),
        ("cult-edge-blur-placement", "Edge blur placement", "Image", "Apply blur above, below, or on both edges of a scrolling card."),
        ("cult-fluted-glass-controls", "Fluted Glass Controls", "Image", "Adjust the direction, width, blur, and opacity of the glass ribs."),
        ("cult-lens-shape-presets", "Lens shape presets", "Image", "Refract a pattern through a square, circle, ring, or triangle."),
        ("cult-dither-image-playground", "Dither image playground", "Image", "Use a local image or HTTPS URL and tune the dither mask and image treatment."),
        ("cult-pixel-character-modes", "Pixel character modes", "Typography", "Compare wave, uniform, multi, and staggered random lettering."),
        ("cult-pixel-word-modes", "Pixel word swap and cycle", "Typography", "Choose the base and hover treatments and inspect word-level animation."),
        ("cult-pixel-paragraph-editor", "Pixel paragraph editor", "Typography", "Edit the copy and choose which words receive or escape the effect."),
        ("cult-lightboard-sketchpad", "LED sketchpad", "Typography", "Draw or erase lit cells with the pointer or keyboard."),
        ("cult-lightboard-styles", "LED display styles", "Typography", "Compare red alert, rainbow, and green matrix displays."),
        ("cult-text-gif-formatting", "Animated image text styles", "Typography", "Change text, type size, weight, and the animated palette."),
        ("cult-analytics-chart-metrics", "Analytics metric tabs", "Analytics", "Switch between Clicks, Signups, and Revenue with gradient lines and tooltips."),
    ],
    source: include_str!("cult_effects.rs"),
    render,
};

fn render(id: &str) -> AnyView {
    match id {
        "cult-bg-animated-fractal-grid" => fractal().into_any(),
        "cult-canvas-fractal-grid" => canvas_grid().into_any(),
        "cult-bg-image-texture" => background_texture().into_any(),
        "cult-texture-overlay" => overlay().into_any(),
        "cult-stripe-bg-guides" => guides().into_any(),
        "cult-grid-beam" => grid_beam().into_any(),
        "cult-edge-blur" => edge().into_any(),
        "cult-distorted-glass" => glass().into_any(),
        "cult-fluted-glass" => fluted().into_any(),
        "cult-shader-lens-blur" => lens().into_any(),
        "cult-dither-image" => dither_image().into_any(),
        "cult-hero-color-panels" => colors().into_any(),
        "cult-hero-dithering" => dither().into_any(),
        "cult-hero-heatmap" => heatmap().into_any(),
        "cult-hero-liquid-metal" => metal().into_any(),
        "cult-hero-static-radial-gradient" => radial().into_any(),
        "cult-pixel-heading-character" => pixel_char().into_any(),
        "cult-pixel-heading-word" => pixel_word().into_any(),
        "cult-pixel-paragraph-words" => pixel_paragraph().into_any(),
        "cult-pixel-paragraph-words-inverse" => pixel_inverse().into_any(),
        "cult-lightboard" => lightboard().into_any(),
        "cult-text-gif" => text_gif().into_any(),
        "cult-marketing-feature-code" => marketing_code().into_any(),
        "cult-marketing-hero-analytics" => marketing_analytics().into_any(),
        "cult-analytics-chart" => analytics().into_any(),
        "cult-fractal-grid-playground" => dot_controls().into_any(),
        "cult-texture-opacity" => texture_opacity().into_any(),
        "cult-grid-beam-presets" => grid_presets().into_any(),
        "cult-edge-blur-placement" => edge_placement().into_any(),
        "cult-fluted-glass-controls" => flute_controls().into_any(),
        "cult-lens-shape-presets" => lens_presets().into_any(),
        "cult-dither-image-playground" => dither_playground().into_any(),
        "cult-pixel-character-modes" => pixel_modes().into_any(),
        "cult-pixel-word-modes" => word_modes().into_any(),
        "cult-pixel-paragraph-editor" => paragraph_editor().into_any(),
        "cult-lightboard-sketchpad" => sketchpad().into_any(),
        "cult-lightboard-styles" => board_styles().into_any(),
        "cult-text-gif-formatting" => gif_formatting().into_any(),
        "cult-analytics-chart-metrics" => analytics_metrics().into_any(),
        _ => ().into_any(),
    }
}

// <cult-effects-art>
const ART: &str = "min-h-36 w-full";
// </cult-effects-art>

// <cult-effects-landscape>
#[component]
fn Landscape() -> impl IntoView {
    view! {
        <img class="aspect-video w-full object-cover" loading="lazy"
            src="https://images.unsplash.com/photo-1506905925346-21bda4d32df4?w=800&h=450&fit=crop"
            alt="Mountain peaks above a sea of clouds" />
    }
}

// </cult-effects-landscape>

// <cult-effects-texture>
#[component]
fn TextureSampler(#[prop(optional)] background: bool) -> impl IntoView {
    let patterns = [("Paper", Texture::Paper), ("Dots", Texture::Dots), ("Grid", Texture::Grid), ("Crosshatch", Texture::Crosshatch), ("Halftone", Texture::Halftone)];
    let selected = RwSignal::new(0);
    let style = if background { "grid min-h-28 place-items-center rounded-xl border bg-[#e7dbba] text-[#2e3126]" } else { "grid min-h-28 place-items-center rounded-xl border bg-card" };
    view! {
        <div class="grid w-full max-w-lg gap-3">
            <TextureLayer class=style texture=Signal::derive(move || patterns[selected.get()].1)>
                <p class="relative z-10 rounded-lg border bg-background px-3 py-2 text-sm text-foreground">{move || patterns[selected.get()].0}</p>
            </TextureLayer>
            <div role="group" aria-label="Texture" class="flex flex-wrap gap-1">
                {patterns.into_iter().enumerate().map(|(index, (name, _))| view! {
                    <Button size=Size::Sm variant=Variant::Outline
                        attr:aria-pressed=move || (selected.get() == index).to_string()
                        class="aria-pressed:bg-primary aria-pressed:text-primary-foreground"
                        on:click=move |_| selected.set(index)>{name}</Button>
                }).collect_view()}
            </div>
        </div>
    }
}
// </cult-effects-texture>

// <cult-bg-animated-fractal-grid>
fn fractal() -> impl IntoView {
    view! { <DotField class="min-h-40 w-full min-w-0 rounded-xl border bg-card" /> }
}
// </cult-bg-animated-fractal-grid>

// <cult-canvas-fractal-grid>
// Include demo: cult-effects-art
fn canvas_grid() -> impl IntoView {
    view! { <FeatureHero heading="A grid for the pressroom" description="Map each proof to a print, a color, and an edition." action="See the proof" href="/examples/cult-expandable-screen"><DotField pitch=18.0 class=ART /></FeatureHero> }
}
// </cult-canvas-fractal-grid>

// <cult-bg-image-texture>
// Include demo: cult-effects-texture
fn background_texture() -> impl IntoView {
    view! { <TextureSampler background=true /> }
}
// </cult-bg-image-texture>

// <cult-texture-overlay>
// Include demo: cult-effects-texture
fn overlay() -> impl IntoView {
    view! { <TextureSampler /> }
}
// </cult-texture-overlay>

// <cult-stripe-bg-guides>
fn guides() -> impl IntoView {
    view! { <TextureLayer texture=Texture::Guides class="grid min-h-40 w-full place-items-center rounded-xl border bg-card"><div aria-hidden="true" class="cult-guide-highlight pointer-events-none absolute top-0 h-20 w-px bg-current"></div><p class="relative z-10 rounded-md border bg-background px-3 py-2 text-sm">"Column guides"</p></TextureLayer> }
}
// </cult-stripe-bg-guides>

// <cult-grid-beam>
fn grid_beam() -> impl IntoView {
    view! { <TextureLayer texture=Texture::Grid class="w-full rounded-xl border bg-card"><BeamsBackground class="min-h-44" /></TextureLayer> }
}
// </cult-grid-beam>

// <cult-edge-blur>
fn edge() -> impl IntoView {
    view! { <EdgeBlur class="w-full max-w-sm rounded-xl border bg-card"><ol tabindex="0" aria-label="Print queue" class="grid h-44 snap-y gap-2 overflow-y-auto px-4 py-10 text-sm">{["Route maps", "Field notes", "Cover samples", "Paper index", "Workshop plates", "Color manual"].into_iter().map(|proof| view! { <li class="snap-center rounded border bg-background p-2">{proof}</li> }).collect_view()}</ol></EdgeBlur> }
}
// </cult-edge-blur>

// <cult-effects-glass-photo>
const GLASS_IMAGE: &str = "/cult-media/glass-mountains.webp";
const GLASS_ALT: &str = "Mountain peaks above a sea of clouds";
// </cult-effects-glass-photo>

// <cult-distorted-glass>
// Include demo: cult-effects-glass-photo
fn glass() -> impl IntoView {
    let enabled = RwSignal::new(true);
    let settings = Signal::derive(move || DistortedGlassSettings {
        opacity: if enabled.get() { 1.0 } else { 0.0 },
        ..DistortedGlassSettings::default()
    });
    view! {
        <div class="grid w-full max-w-lg gap-3">
            <DistortedGlass src=GLASS_IMAGE alt=GLASS_ALT settings=settings class="rounded-xl border bg-muted" />
            <label class="flex w-fit items-center gap-2 text-sm">
                <input type="checkbox" class="accent-primary" prop:checked=enabled
                    on:change=move |event| enabled.set(event_target_checked(&event)) />
                "Show refraction"
            </label>
        </div>
    }
}
// </cult-distorted-glass>

// <cult-fluted-glass>
// Include demo: cult-effects-glass-photo
fn fluted() -> impl IntoView {
    view! { <FlutedGlass src=GLASS_IMAGE alt=GLASS_ALT class="w-full max-w-lg rounded-xl border bg-muted" /> }
}
// </cult-fluted-glass>

// <cult-shader-lens-blur>
fn lens() -> impl IntoView {
    view! { <LensBlur class="min-h-48 w-full rounded-xl border bg-card" /> }
}
// </cult-shader-lens-blur>

// <cult-dither-image>
// Include demo: cult-effects-landscape
fn dither_image() -> impl IntoView {
    view! { <div class="grid w-full gap-2 sm:grid-cols-2"><TextureLayer texture=Texture::Dither opacity=0.45 class="rounded-xl border bg-muted"><Landscape /></TextureLayer><TextureLayer texture=Texture::Dither opacity=0.5 partial=true class="rounded-xl border bg-muted"><Landscape /></TextureLayer></div> }
}
// </cult-dither-image>

// <cult-hero-color-panels>
// Include demo: cult-effects-art
fn colors() -> impl IntoView {
    view! { <FeatureHero heading="Spot colors, side by side" description="Explore a palette before committing to ink." action="Open the color picker" href="/color-picker"><GradientBackground colors=vec!["#cb785b", "#928d62", "#476a75", "#dbc798"] softness=0.1 warp=0.18 class=ART /></FeatureHero> }
}
// </cult-hero-color-panels>

// <cult-hero-dithering>
// Include demo: cult-effects-art
fn dither() -> impl IntoView {
    view! { <FeatureHero heading="One ink, many tones" description="See how a repeating pattern turns black ink into shades." action="Explore the shader" href="/dither-background"><DitherBackground color="#718877" size=5.0 class=ART /></FeatureHero> }
}
// </cult-hero-dithering>

// <cult-hero-heatmap>
// Include demo: cult-effects-art
fn heatmap() -> impl IntoView {
    view! { <FeatureHero heading="Read the heat" description="See where the print process runs warmest." action="Explore the shader" href="/heatmap-background"><HeatmapBackground bands=8.0 class=ART /></FeatureHero> }
}
// </cult-hero-heatmap>

// <cult-hero-liquid-metal>
// Include demo: cult-effects-art
fn metal() -> impl IntoView {
    view! { <FeatureHero heading="Build with reflected light" description="Preview metal finishes for a new edition." action="Explore the shader" href="/mercury-background"><MercuryBackground color="#a5b5a4" class=ART /></FeatureHero> }
}
// </cult-hero-liquid-metal>

// <cult-hero-static-radial-gradient>
fn radial() -> impl IntoView {
    view! { <FeatureHero heading="Proof in natural light" description="View your colors under a soft, even light before printing." action="See gradients" href="/gradient-background"><div class="min-h-32 bg-[radial-gradient(circle_at_68%_31%,#f8dc9a,#be7569_35%,#475d71_83%)]"></div></FeatureHero> }
}
// </cult-hero-static-radial-gradient>

// <cult-pixel-heading-character>
fn pixel_char() -> impl IntoView {
    view! { <h2 class="text-center text-3xl"><PixelText text="Set in pixels" /></h2> }
}
// </cult-pixel-heading-character>

// <cult-pixel-heading-word>
fn pixel_word() -> impl IntoView {
    view! { <h2 class="text-center text-3xl"><PixelText text="Printed in pieces" variant=PixelVariant::Word /></h2> }
}
// </cult-pixel-heading-word>

// <cult-pixel-paragraph-words>
fn pixel_paragraph() -> impl IntoView {
    view! { <p class="max-w-xs text-lg"><PixelText text="Compose type with grain and ink on the same sheet." variant=PixelVariant::Highlight emphasis=&["grain", "ink"] /></p> }
}
// </cult-pixel-paragraph-words>

// <cult-pixel-paragraph-words-inverse>
fn pixel_inverse() -> impl IntoView {
    view! { <p class="max-w-xs text-lg"><PixelText text="Leave room for margins and keep the grid visible." variant=PixelVariant::Inverse emphasis=&["margins", "grid"] /></p> }
}
// </cult-pixel-paragraph-words-inverse>

// <cult-lightboard>
fn lightboard() -> impl IntoView {
    let running = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <output class="rounded-lg border bg-[#223120] p-4 text-center text-2xl" aria-live="polite">
                <Show when=move || running.get() fallback=|| view! { <DotMatrixText text="READY" color="#d6ed8f" /> }>
                    <DotMatrixText text="RUNNING" color="#d6ed8f" />
                </Show>
            </output>
            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| running.update(|running| *running = !*running)>
                {move || if running.get() { "Stop press" } else { "Start press" }}
            </Button>
        </div>
    }
}
// </cult-lightboard>

// <cult-text-gif>
fn text_gif() -> impl IntoView {
    let playing = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-sm justify-items-center gap-3 rounded-xl bg-[#222d26] px-4 py-5 text-[#fcf2ca]">
            <h2 class="text-4xl font-black tracking-tight sm:text-5xl">
                <AnimatedImageText text="INK STUDY" src="/cult-media/letterpress-ink.gif" playing=playing />
            </h2>
            <Button variant=Variant::Secondary size=Size::Sm class="motion-reduce:hidden"
                on:click=move |_| playing.update(|playing| *playing = !*playing)>
                {move || if playing.get() { "Pause texture" } else { "Play texture" }}
            </Button>
        </div>
    }
}
// </cult-text-gif>

// <cult-marketing-feature-code>
fn marketing_code() -> impl IntoView {
    let code = "let editions = [\"Atlas\", \"Field Notes\"];\nfor edition in editions {\n    println!(\"{edition}\");\n}";
    view! {
        <FeatureHero heading="A small example to get started" description="List each printed edition from a single Rust array." action="Explore code blocks" href="/code-block">
            <CodeBlock class="h-full rounded-none border-0">
                <CodeBlockHeader>
                    <CodeBlockTitle>"main.rs"</CodeBlockTitle>
                    <CodeBlockActions><CodeBlockCopyButton value=code /></CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent code=code />
            </CodeBlock>
        </FeatureHero>
    }
}
// </cult-marketing-feature-code>

// <cult-analytics-chart>
// Include demo: cult-effects-chart
fn analytics() -> impl IntoView {
    view! { <PrintProofChart /> }
}
// </cult-analytics-chart>

// <cult-effects-chart>
#[component]
fn PrintProofChart() -> impl IntoView {
    let rows = Row::daily((2026, 11, 1), &[("proofs", &[36.0, 39.0, 38.0, 52.0, 46.0, 56.0, 64.0])]);
    view! {
        <div class="w-full max-w-xl rounded-lg border bg-card p-3">
            <p class="mb-2 text-sm font-semibold">"Proofs per day"</p>
            <LineChart data=rows aria_label="Proofs per day, November 1 to 7" animation_duration=0.0>
                <Grid horizontal=true />
                <Line data_key="proofs" label="Proofs" stroke_width=2.5 />
                <XAxis />
                <ChartTooltip />
            </LineChart>
        </div>
    }
}
// </cult-effects-chart>

// <cult-marketing-hero-analytics>
// Include demo: cult-effects-chart
fn marketing_analytics() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-2xl gap-3 rounded-xl border bg-card p-3 @container sm:p-5">
            <h2 class="text-xl font-semibold">"Print activity"</h2>
            <div class="grid gap-3 @md:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
                <PrintProofChart />
                <div class="grid content-start gap-3 text-sm">
                    <section class="rounded-lg border p-3">
                        <h3 class="font-semibold">"Top sources"</h3>
                        <dl class="mt-1 grid grid-cols-[1fr_auto] gap-1 text-muted-foreground">
                            <dt>"Studio requests"</dt><dd>"175"</dd>
                            <dt>"Public orders"</dt><dd>"98"</dd>
                        </dl>
                    </section>
                    <section class="rounded-lg border p-3">
                        <h3 class="font-semibold">"Latest activity"</h3>
                        <p class="text-muted-foreground">"Proof 64 approved"</p>
                    </section>
                </div>
            </div>
        </div>
    }
}
// </cult-marketing-hero-analytics>

// <cult-settings-range>
#[component]
fn RangeField(label: &'static str, value: RwSignal<u16>, min: u16, max: u16) -> impl IntoView {
    view! {
        <label class="grid min-w-0 gap-1 text-sm">
            <span class="flex justify-between gap-2"><span>{label}</span><span aria-hidden="true" class="font-mono text-xs text-muted-foreground">{value}</span></span>
            <input class="w-full accent-primary" type="range" min=min max=max
                prop:value=value on:input=move |event| {
                    if let Ok(n) = event_target_value(&event).parse::<u16>() {
                        value.set(n.clamp(min, max));
                    }
                } />
        </label>
    }
}
// </cult-settings-range>

// <cult-fractal-grid-playground>
// Include demo: cult-settings-range
fn dot_controls() -> impl IntoView {
    let pitch = RwSignal::new(13);
    let dot = RwSignal::new(2);
    let wave = RwSignal::new(4);
    let grain = RwSignal::new(0);
    let quality = RwSignal::new(1usize);
    let color = RwSignal::new("#a7b89a".to_string());
    let glow = RwSignal::new("#eab582".to_string());
    let pause = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-lg min-w-0 gap-4 rounded-xl border bg-card p-3">
            {move || view! {
                <DotField pitch=pitch.get() as f32 dot=dot.get() as f32 * 0.5 wave=wave.get() as f32
                    grain=f64::from(grain.get()) / 100.0 quality=[0.40, 0.7, 1.0][quality.get()]
                    tint=color.get() glow=glow.get() paused=pause class="h-40 w-full rounded-lg bg-background" />
            }}
            <fieldset class="grid gap-3 sm:grid-cols-2">
                <legend class="mb-2 text-sm font-semibold">"Grid settings"</legend>
                <RangeField label="Dot spacing" value=pitch min=8 max=28 />
                <RangeField label="Dot radius" value=dot min=1 max=8 />
                <RangeField label="Hover wave" value=wave min=0 max=10 />
                <RangeField label="Film grain" value=grain min=0 max=100 />
                <label class="flex items-center gap-2 text-sm">"Dot color"
                    <input aria-label="Dot color" type="color" prop:value=color on:input=move |e| color.set(event_target_value(&e)) />
                </label>
                <label class="flex items-center gap-2 text-sm">"Glow color"
                    <input aria-label="Glow color" type="color" prop:value=glow on:input=move |e| glow.set(event_target_value(&e)) />
                </label>
                <div class="grid gap-1 text-sm">
                    <span>"Render quality"</span>
                    <Select label="Render quality" class="w-full min-w-0 bg-background" value=Signal::derive(move || quality.get().to_string())
                        on_change=move |value: String| quality.set(value.parse::<usize>().unwrap_or(1).min(2))>
                        <option value="0">"Low"</option><option value="1">"Medium"</option><option value="2">"High"</option>
                    </Select>
                </div>
                <label class="flex items-center gap-2 text-sm">
                    <input type="checkbox" prop:checked=pause on:change=move |_| pause.update(|on| *on = !*on) /> "Pause motion"
                </label>
            </fieldset>
        </div>
    }
}
// </cult-fractal-grid-playground>

// <cult-texture-opacity>
// Include demo: cult-settings-range
fn texture_opacity() -> impl IntoView {
    let opacity = RwSignal::new(45);
    let selected = RwSignal::new(0usize);
    let layered = RwSignal::new(false);
    let textures = [Texture::GridNoise, Texture::Fabric, Texture::Paper];
    view! {
        <div class="grid w-full max-w-lg min-w-0 gap-3 rounded-xl border bg-card p-3">
            <TextureLayer texture=Signal::derive(move || textures[selected.get()])
                opacity=Signal::derive(move || f64::from(opacity.get()) / 100.0)
                class="rounded-lg bg-[#e7dbba] text-[#2e3126]">
                <TextureLayer texture=Texture::Crosshatch opacity=Signal::derive(move || if layered.get() { 0.24 } else { 0.0 }) class="z-10 grid min-h-32 place-items-center">
                    <p class="relative z-10 rounded bg-background px-3 py-2 text-foreground">"Print supply notes"</p>
                </TextureLayer>
            </TextureLayer>
            <div role="group" aria-label="Background texture" class="flex flex-wrap gap-2">
                {["Grid noise", "Woven fabric", "Paper"].into_iter().enumerate().map(|(i, label)| view! {
                    <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || (selected.get() == i).to_string()
                        class="aria-pressed:bg-primary aria-pressed:text-primary-foreground" on:click=move |_| selected.set(i)>{label}</Button>
                }).collect_view()}
            </div>
            <RangeField label="Texture opacity" value=opacity min=0 max=100 />
            <label class="flex items-center gap-2 text-sm">
                <input type="checkbox" prop:checked=layered on:change=move |_| layered.update(|on| *on = !*on) /> "Layer crosshatch"
            </label>
        </div>
    }
}
// </cult-texture-opacity>

// <cult-grid-beam-presets>
fn grid_presets() -> impl IntoView {
    let palette = RwSignal::new(0usize);
    let paused = RwSignal::new(false);
    let table = RwSignal::new(false);
    let breathing = RwSignal::new(true);
    let palettes = [
        ["#c4f48c", "#a183fa", "#eb9e74"],
        ["#f1f1ee", "#b1b1b1", "#858585"],
        ["#c3fff5", "#3eedda", "#508fee"],
        ["#fbe4a5", "#f4a3a6", "#dc79d1"],
    ];
    view! {
        <div class="grid w-full max-w-lg min-w-0 gap-3">
            <TextureLayer texture=Texture::Grid class="relative min-h-40 w-full rounded-xl border bg-card">
                {move || view! {
                    <BeamsBackground class="absolute! inset-0" colors=palettes[palette.get()].to_vec()
                        paused=paused angle=0.0 curve=0.0 fan=0.0 glow=if breathing.get() {1.5} else {0.5} />
                }}
                <div class="relative p-4">
                    <Show when=move || table.get() fallback=|| view! {
                        <dl class="grid grid-cols-2 gap-2 sm:grid-cols-3">
                            {[( "Latency", "12 ms"), ("Delivery", "98.8%"), ("Queue", "4 jobs")].into_iter().map(|(k,v)| view! {
                                <div class="grid gap-1 rounded border bg-background/90 p-2"><dt class="text-xs text-muted-foreground">{k}</dt><dd class="font-semibold">{v}</dd></div>
                            }).collect_view()}
                        </dl>
                    }>
                        <table class="w-full rounded border bg-background/95 text-sm">
                            <thead><tr><th scope="col" class="p-1 text-left">"Proof"</th><th scope="col" class="p-1 text-left">"Status"</th></tr></thead>
                            <tbody>
                                <tr class="border-t"><td class="p-1">"Cover plates"</td><td>"Review"</td></tr>
                                <tr class="border-t"><td class="p-1">"Endpapers"</td><td>"Ready"</td></tr>
                            </tbody>
                        </table>
                    </Show>
                </div>
            </TextureLayer>
            <div role="group" aria-label="Beam palette" class="flex flex-wrap gap-2">
                {["Colorful", "Mono", "Ocean", "Sunset"].into_iter().enumerate().map(|(i,label)| view! {
                    <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || (palette.get() == i).to_string()
                        class="aria-pressed:bg-primary aria-pressed:text-primary-foreground" on:click=move |_| palette.set(i)>{label}</Button>
                }).collect_view()}
            </div>
            <div class="flex flex-wrap gap-3 text-sm">
                <label><input type="checkbox" prop:checked=table on:change=move |_| table.update(|on| *on = !*on) /> " Show task table"</label>
                <label><input type="checkbox" prop:checked=breathing on:change=move |_| breathing.update(|on| *on = !*on) /> " Highlight beams"</label>
                <label><input type="checkbox" prop:checked=paused on:change=move |_| paused.update(|on| *on = !*on) /> " Pause beams"</label>
            </div>
        </div>
    }
}
// </cult-grid-beam-presets>

// <cult-edge-blur-placement>
// Include demo: cult-settings-range
fn edge_placement() -> impl IntoView {
    let position = RwSignal::new(BlurEdge::Bottom);
    let height = RwSignal::new(36);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <EdgeBlur edge=position height=height class="rounded-xl border bg-card">
                <ol tabindex="0" aria-label="Proof schedule" class="grid h-44 gap-2 overflow-y-auto p-3">
                    {["Color key", "Paper samples", "Cover stock", "Imposition", "Binding check", "Archive proofs"].into_iter().map(|item| view! {
                        <li class="rounded border bg-background p-2 text-sm">{item}</li>
                    }).collect_view()}
                </ol>
            </EdgeBlur>
            <div role="group" aria-label="Blur placement" class="flex flex-wrap gap-2">
                {[(BlurEdge::Top,"Top"), (BlurEdge::Bottom,"Bottom"), (BlurEdge::Both,"Both")].into_iter().map(|(edge,label)| view! {
                    <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || (position.get() == edge).to_string()
                        class="aria-pressed:bg-primary aria-pressed:text-primary-foreground" on:click=move |_| position.set(edge)>{label}</Button>
                }).collect_view()}
            </div>
            <RangeField label="Blur height" value=height min=16 max=64 />
        </div>
    }
}
// </cult-edge-blur-placement>

// <cult-fluted-glass-controls>
// Include demo: cult-effects-glass-photo
// Include demo: cult-settings-range
fn flute_controls() -> impl IntoView {
    let defaults = FlutedGlassSettings::default();
    let angle = RwSignal::new(defaults.angle as u16);
    let stripe = RwSignal::new(defaults.width as u16);
    let blur = RwSignal::new(defaults.blur as u16);
    let opacity = RwSignal::new((defaults.opacity * 100.0) as u16);
    let settings = Signal::derive(move || FlutedGlassSettings {
        angle: f32::from(angle.get()),
        width: f32::from(stripe.get()),
        blur: f32::from(blur.get()),
        opacity: f32::from(opacity.get()) / 100.0,
    });
    view! {
        <div class="grid w-full max-w-lg gap-3">
            <FlutedGlass src=GLASS_IMAGE alt=GLASS_ALT settings=settings class="rounded-xl border bg-muted" />
            <div class="grid gap-3 sm:grid-cols-2">
                <RangeField label="Stripe angle" value=angle min=0 max=180 />
                <RangeField label="Stripe width" value=stripe min=5 max=30 />
                <RangeField label="Blur" value=blur min=0 max=12 />
                <RangeField label="Opacity" value=opacity min=0 max=100 />
            </div>
        </div>
    }
}
// </cult-fluted-glass-controls>

// <cult-lens-shape-presets>
// Include demo: cult-settings-range
fn lens_presets() -> impl IntoView {
    let lens = RwSignal::new(LensShape::Circle);
    let radius = RwSignal::new(23);
    let blur = RwSignal::new(4);
    let warm = RwSignal::new(true);
    view! {
        <div class="grid w-full max-w-md gap-3">
            {move || view! {
                <LensBlur shape=lens.get() radius=f32::from(radius.get()) / 100.0 blur=f32::from(blur.get()) / 100.0
                    colors=if warm.get() { ["#2b524a".into(),"#e89e61".into(),"#eddc94".into()] }
                        else { ["#233560".into(),"#438caa".into(),"#b2efcc".into()] }
                    class="h-44 w-full rounded-lg border" />
            }}
            <div role="group" aria-label="Lens shape" class="flex flex-wrap gap-2">
                {[(LensShape::Square, "Square"), (LensShape::Circle, "Solid circle"), (LensShape::Ring, "Hollow circle"), (LensShape::Triangle, "Triangle")].into_iter().map(|(shape, label)| view! {
                    <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || (lens.get() == shape).to_string()
                        class="aria-pressed:bg-primary aria-pressed:text-primary-foreground" on:click=move |_| lens.set(shape)>{label}</Button>
                }).collect_view()}
            </div>
            <div class="grid gap-3 sm:grid-cols-2">
                <RangeField label="Lens radius" value=radius min=10 max=35 />
                <RangeField label="Lens blur" value=blur min=0 max=15 />
            </div>
            <label class="flex items-center gap-2 text-sm">
                <input type="checkbox" prop:checked=warm on:change=move |_| warm.update(|on| *on = !*on) /> "Warm palette"
            </label>
        </div>
    }
}
// </cult-lens-shape-presets>

// <cult-dither-image-playground>
// Include demo: cult-settings-range
fn dither_playground() -> impl IntoView {
    let original = "https://images.unsplash.com/photo-1506905925346-21bda4d32df4?w=800&h=450&fit=crop";
    let src = RwSignal::new(original.to_string());
    let submitted = RwSignal::new(String::new());
    let message = RwSignal::new("");
    let object_url = std::sync::Arc::new(std::sync::Mutex::new(None::<String>));
    let replace_url = {
        let object_url = object_url.clone();
        move |new: Option<String>| {
            if let Some(old) = std::mem::replace(&mut *object_url.lock().unwrap(), new) {
                let _ = web_sys::Url::revoke_object_url(&old);
            }
        }
    };
    let drop_url = replace_url.clone();
    on_cleanup(move || drop_url(None));
    let remote = replace_url.clone();
    let partial = RwSignal::new(true);
    let inverse = RwSignal::new(false);
    let gray = RwSignal::new(75);
    let contrast = RwSignal::new(115);
    let brightness = RwSignal::new(100);
    let blur = RwSignal::new(0);
    let dots = RwSignal::new(38);
    let cell = RwSignal::new(4);
    let start = RwSignal::new(20);
    let end = RwSignal::new(85);
    let opacity = Signal::derive(move || f64::from(dots.get()) / 100.0);
    view! {
        <div class="grid min-w-0 w-full max-w-lg gap-3">
            <div class="rounded-xl border p-2" data-dither-invert=move || inverse.get().then_some("")
                style:--cult-dither-cell=move || format!("{}px", cell.get())
                style:--cult-dither-from=move || format!("{}%", start.get().min(end.get()))
                style:--cult-dither-to=move || format!("{}%", end.get())>
                {move || view! {
                    <TextureLayer texture=Texture::Dither opacity=opacity partial=partial.get() class="rounded-lg">
                        <img src=src alt="Selected image with ordered texture approximation" class="aspect-video w-full object-cover"
                            on:error=move |_| message.set("Image could not be loaded.")
                            style:--cult-dither-filter=move || format!("grayscale({}%) contrast({}%) brightness({}%) blur({}px)", gray.get(), contrast.get(), brightness.get(), blur.get()) />
                    </TextureLayer>
                }}
            </div>
            <div class="grid gap-2">
                <form class="flex flex-wrap items-end gap-2" on:submit=move |event| {
                    event.prevent_default();
                    let value = submitted.get_untracked();
                    if value.trim().is_empty() {
                        remote(None);
                        src.set(original.into());
                        message.set("");
                    } else if web_sys::Url::new(value.trim()).is_ok_and(|url| url.protocol() == "https:") {
                        remote(None);
                        src.set(value.trim().to_string());
                        message.set("");
                    } else {
                        message.set("Enter a valid HTTPS image URL.");
                    }
                }>
                    <label class="grid grow gap-1 text-sm">"Image URL"
                        <input type="url" class="min-w-0 rounded-control border bg-background p-2" placeholder="https://…"
                            on:input=move |e| submitted.set(event_target_value(&e)) />
                    </label>
                    <Button size=Size::Sm attr:r#type="submit">"Load image"</Button>
                </form>
                <label class="grid gap-1 text-sm">"Upload image"
                    <input type="file" accept="image/*" class="max-w-full"
                        on:change=move |event| {
                            let input = event_target::<web_sys::HtmlInputElement>(&event);
                            let Some(file) = input.files().and_then(|files| files.item(0)) else { return; };
                            if !file.type_().starts_with("image/") {
                                message.set("Choose an image file.");
                                return;
                            }
                            match web_sys::Url::create_object_url_with_blob(&file) {
                                Ok(url) => { replace_url(Some(url.clone())); src.set(url); message.set(""); }
                                Err(_) => message.set("Image could not be opened."),
                            }
                        } />
                </label>
                <p role="status" class="text-sm text-muted-foreground">{message}</p>
            </div>
            <div class="grid gap-2 sm:grid-cols-2">
                <label class="text-sm"><input type="checkbox" prop:checked=partial on:change=move |_| partial.update(|on| *on = !*on) /> " Partial reveal"</label>
                <label class="text-sm"><input type="checkbox" prop:checked=inverse on:change=move |_| inverse.update(|on| *on = !*on) /> " Invert in dark mode"</label>
                <RangeField label="Mask start" value=start min=0 max=100 />
                <RangeField label="Mask end" value=end min=0 max=100 />
                <RangeField label="Grayscale" value=gray min=0 max=100 />
                <RangeField label="Contrast" value=contrast min=70 max=180 />
                <RangeField label="Brightness" value=brightness min=50 max=150 />
                <RangeField label="Blur" value=blur min=0 max=6 />
                <RangeField label="Dot opacity" value=dots min=0 max=100 />
                <RangeField label="Dot size" value=cell min=2 max=12 />
            </div>
        </div>
    }
}
// </cult-dither-image-playground>

// <cult-pixel-character-modes>
// Include demo: cult-settings-range
fn pixel_modes() -> impl IntoView {
    let text = RwSignal::new("Type & paper".to_string());
    let prefix = RwSignal::new(String::new());
    let isolate = RwSignal::new(String::new());
    let interval = RwSignal::new(350);
    let stagger = RwSignal::new(25);
    let mode = RwSignal::new(0usize);
    let epoch = RwSignal::new(0u32);
    let playing = RwSignal::new(false);
    let modes = [(PixelMotion::Wave, "Wave"), (PixelMotion::Uniform, "Uniform"), (PixelMotion::Multi, "Multi"), (PixelMotion::Random, "Random")];
    view! {
        <div class="grid w-full max-w-lg gap-3 rounded-xl border bg-card p-3">
            <h3 class="grid min-h-24 place-content-center rounded-lg bg-muted p-3 text-center text-3xl font-semibold break-all">
                <span>
                    {prefix}
                    {move || {
                        epoch.track();
                        view! { <PixelText text=text.get() isolate=isolate.get() motion=modes[mode.get()].0
                            interval=interval.get() stagger=stagger.get() playing=playing.get() /> }
                    }}
                </span>
            </h3>
            <div role="group" aria-label="Character animation" class="flex flex-wrap gap-2">
                {modes.into_iter().enumerate().map(|(i, (_, label))| view! {
                    <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || (mode.get() == i).to_string()
                        class="aria-pressed:bg-primary aria-pressed:text-primary-foreground" on:click=move |_| mode.set(i)>{label}</Button>
                }).collect_view()}
            </div>
            <div class="grid gap-2 sm:grid-cols-2">
                <label class="grid gap-1 text-sm">"Heading text"
                    <input class="min-w-0 rounded-control border bg-background p-1.5" maxlength="80" prop:value=text on:input=move |e| text.set(event_target_value(&e)) />
                </label>
                <label class="grid gap-1 text-sm">"Prefix"
                    <input class="min-w-0 rounded-control border bg-background p-1.5" maxlength="20" on:input=move |e| prefix.set(event_target_value(&e)) />
                </label>
                <label class="grid gap-1 text-sm">"Isolated characters"
                    <input class="min-w-0 rounded-control border bg-background p-1.5" maxlength="20" on:input=move |e| isolate.set(event_target_value(&e)) />
                </label>
                <RangeField label="Cycle duration" value=interval min=200 max=800 />
                <RangeField label="Character stagger" value=stagger min=0 max=100 />
                <label class="flex items-center gap-2 text-sm motion-reduce:hidden">
                    <input type="checkbox" prop:checked=playing on:change=move |_| playing.update(|on| *on = !*on) /> "Play on change"
                </label>
            </div>
            <p class="text-xs text-muted-foreground" aria-live="polite">{move || format!("{} · Square face", modes[mode.get()].1)}</p>
            <Button size=Size::Sm variant=Variant::Outline class="w-fit motion-reduce:hidden"
                on:click=move |_| { playing.set(true); epoch.update(|n| *n = n.wrapping_add(1)); }>"Replay character animation"</Button>
        </div>
    }
}
// </cult-pixel-character-modes>

// <cult-pixel-faces>
const PIXEL_FACES: [(&str, &str); 5] = [("square","Square"),("grid","Grid"),("circle","Circle"),("triangle","Triangle"),("line","Line")];
// </cult-pixel-faces>

// <cult-pixel-word-modes>
// Include demo: cult-settings-range
// Include demo: cult-pixel-faces
fn word_modes() -> impl IntoView {
    let text = RwSignal::new("Set words in motion".to_string());
    let initial = RwSignal::new(0usize);
    let hover = RwSignal::new(3usize);
    let cycle = RwSignal::new(false);
    let animate = RwSignal::new(false);
    let speed = RwSignal::new(440);
    view! {
        <div class="grid w-full max-w-lg gap-3 rounded-xl border bg-card p-3">
            <h3 class="grid min-h-24 place-content-center rounded-lg bg-muted p-3 text-center text-3xl font-semibold">
                {move || view! {
                    <PixelText text=text.get() variant=PixelVariant::Word
                        face=PIXEL_FACES[initial.get()].0 hover_face=PIXEL_FACES[hover.get()].0
                        motion=if cycle.get() { PixelMotion::Cycle } else { PixelMotion::Swap }
                        interval=speed.get() playing=cycle.get() && animate.get() />
                }}
            </h3>
            <label class="grid gap-1 text-sm">"Heading text"
                <input class="min-w-0 rounded-control border bg-background p-1.5" maxlength="80" prop:value=text on:input=move |e| text.set(event_target_value(&e)) />
            </label>
            <div class="grid gap-2 sm:grid-cols-2">
                {[("Initial face", initial), ("Hover face", hover)].into_iter().map(|(label, signal)| view! {
                    <div class="grid gap-1 text-sm">
                        <span>{label}</span>
                        <Select label=label class="w-full min-w-0 bg-background" value=Signal::derive(move || signal.get().to_string())
                            on_change=move |value: String| signal.set(value.parse::<usize>().unwrap_or(0).min(4))>
                            {PIXEL_FACES.into_iter().enumerate().map(|(index, (_, name))| view! { <option value=index.to_string()>{name}</option> }).collect_view()}
                        </Select>
                    </div>
                }).collect_view()}
                <label class="flex gap-2 text-sm">
                    <input type="checkbox" prop:checked=cycle on:change=move |_| cycle.update(|on| *on = !*on) /> "Cycle on hover"
                </label>
                <label class="flex gap-2 text-sm motion-reduce:hidden">
                    <input type="checkbox" prop:checked=animate on:change=move |_| animate.update(|on| *on = !*on) /> "Loop animation"
                </label>
                <RangeField label="Cycle duration" value=speed min=150 max=1200 />
            </div>
        </div>
    }
}
// </cult-pixel-word-modes>

// <cult-pixel-paragraph-editor>
// Include demo: cult-pixel-faces
fn paragraph_editor() -> impl IntoView {
    let paragraph = RwSignal::new("Print ink on paper and leave space in the margins.".to_string());
    let words = RwSignal::new("ink, paper, margins".to_string());
    let face = RwSignal::new(0usize);
    let inverse = RwSignal::new(false);
    let mono = RwSignal::new(false);
    let inline = RwSignal::new(false);
    let text = move || view! {
        <PixelText text=paragraph.get() words=words.get() face=PIXEL_FACES[face.get()].0
            variant=if inverse.get() { PixelVariant::Inverse } else { PixelVariant::Highlight } mono=mono.get() />
    };
    view! {
        <div class="grid w-full max-w-lg gap-3 rounded-xl border bg-card p-3">
            <div class="grid min-h-20 rounded-lg bg-muted p-3 text-lg">
                {move || if inline.get() { view! { <span>{text()}</span> }.into_any() }
                    else { view! { <p>{text()}</p> }.into_any() }}
            </div>
            <label class="grid gap-1 text-sm">"Paragraph text"
                <textarea class="min-w-0 rounded-control border bg-background p-2" rows="2" maxlength="180"
                    prop:value=paragraph on:input=move |e| paragraph.set(event_target_value(&e))></textarea>
            </label>
            <label class="grid gap-1 text-sm">"Selected words"
                <input class="min-w-0 rounded-control border bg-background p-1.5" maxlength="100" prop:value=words on:input=move |e| words.set(event_target_value(&e)) />
            </label>
            <div class="grid gap-2 sm:grid-cols-2">
                <div class="grid gap-1 text-sm">
                    <span>"Pixel face"</span>
                    <Select label="Pixel face" class="w-full min-w-0 bg-background" value=Signal::derive(move || face.get().to_string())
                        on_change=move |value: String| face.set(value.parse::<usize>().unwrap_or(0).min(4))>
                        {PIXEL_FACES.into_iter().enumerate().map(|(index, (_, name))| view! { <option value=index.to_string()>{name}</option> }).collect_view()}
                    </Select>
                </div>
                <label class="flex gap-2 text-sm"><input type="checkbox" prop:checked=inverse on:change=move |_| inverse.update(|on| *on = !*on) /> "Invert selected words"</label>
                <label class="flex gap-2 text-sm"><input type="checkbox" prop:checked=mono on:change=move |_| mono.update(|on| *on = !*on) /> "Monospace plain words"</label>
                <label class="flex gap-2 text-sm"><input type="checkbox" prop:checked=inline on:change=move |_| inline.update(|on| *on = !*on) /> "Inline wrapper"</label>
            </div>
        </div>
    }
}
// </cult-pixel-paragraph-editor>

// <cult-lightboard-sketchpad>
fn sketchpad() -> impl IntoView {
    const ROWS: usize = 6;
    const COLS: usize = 10;
    let cells = RwSignal::new([false; ROWS * COLS]);
    let focused = RwSignal::new(0usize);
    let erase = RwSignal::new(false);
    let board = NodeRef::<leptos::html::Div>::new();
    view! {
        <div class="grid w-full max-w-xs gap-3">
            <p class="text-sm text-muted-foreground">"Use the arrow keys to move and Space to change a light."</p>
            <div node_ref=board role="group" aria-label="LED drawing grid" class="grid grid-cols-10 gap-1 rounded-xl border bg-[#152b21] p-2">
                {(0..ROWS * COLS).map(|index| view! {
                    <button type="button" class="aspect-square rounded-sm border border-[#64786b] bg-[#294336] focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-white aria-pressed:border-[#e2efa5] aria-pressed:bg-[#d8f182]"
                        data-led=index tabindex=move || if focused.get() == index { 0 } else { -1 }
                        aria-label=format!("Row {}, column {}",index / COLS + 1,index % COLS + 1)
                        aria-pressed=move || cells.with(|bits| bits[index]).to_string()
                        on:focus=move |_| focused.set(index)
                        on:pointerenter=move |e: leptos::ev::PointerEvent| {
                            if e.buttons() & 1 != 0 { cells.update(|bits| bits[index] = !erase.get_untracked()); }
                        }
                        on:click=move |_| cells.update(|bits| bits[index] = !erase.get_untracked() && !bits[index])
                        on:keydown=move |e: leptos::ev::KeyboardEvent| {
                            let next = match e.key().as_str() {
                                "ArrowLeft" if index % COLS != 0 => index - 1,
                                "ArrowRight" if index % COLS < COLS - 1 => index + 1,
                                "ArrowUp" if index >= COLS => index - COLS,
                                "ArrowDown" if index + COLS < ROWS * COLS => index + COLS,
                                _ => return,
                            };
                            e.prevent_default();
                            if let Some(el) = board.get_untracked()
                                .and_then(|node| node.query_selector(&format!("[data-led='{next}']")).ok().flatten()) {
                                use leptos::wasm_bindgen::JsCast;
                                let _ = el.unchecked_into::<web_sys::HtmlElement>().focus();
                            }
                        }></button>
                }).collect_view()}
            </div>
            <div class="flex flex-wrap gap-2">
                <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || erase.get().to_string()
                    on:click=move |_| erase.update(|on| *on = !*on)>"Erase mode"</Button>
                <Button size=Size::Sm variant=Variant::Outline on:click=move |_| cells.set([false; ROWS * COLS])>"Clear board"</Button>
            </div>
        </div>
    }
}
// </cult-lightboard-sketchpad>

// <cult-lightboard-styles>
fn board_styles() -> impl IntoView {
    let playing = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-md gap-3">
            <div class="grid gap-2 rounded-xl border bg-[#1c241a] p-3 text-center text-2xl">
                <div><DotMatrixText text="RED ALERT" color="#ffa5aa" dot=0.14 /></div>
                <div class="overflow-hidden"><div class="cult-board-scroll" data-playing=move || playing.get().then_some("")>
                    <DotMatrixText text="COLOR RUN" color="#ffd29c" dot=0.12 />
                </div></div>
                <div><DotMatrixText text="READY 06:00" color="#baffab" dot=0.10 /></div>
            </div>
            <Button size=Size::Sm variant=Variant::Outline class="w-fit motion-reduce:hidden"
                on:click=move |_| playing.update(|on| *on = !*on)>
                {move || if playing.get() { "Pause marquee" } else { "Play marquee" }}
            </Button>
        </div>
    }
}
// </cult-lightboard-styles>

// <cult-text-gif-formatting>
fn gif_formatting() -> impl IntoView {
    let text = RwSignal::new("INK STUDY".to_string());
    let size = RwSignal::new(3usize);
    let weight = RwSignal::new(2usize);
    let palette = RwSignal::new(0usize);
    let playing = RwSignal::new(false);
    let sizes = ["text-xl", "text-2xl", "text-3xl", "text-4xl", "text-5xl"];
    let weights = ["font-normal", "font-semibold", "font-black"];
    let filters = ["none", "hue-rotate(75deg)", "hue-rotate(170deg) saturate(1.6)"];
    view! {
        <div class="grid w-full max-w-lg gap-3 rounded-xl border bg-card p-3">
            <div class="grid min-h-24 place-content-center break-all rounded-lg bg-[#222d26] p-3 text-center text-[#fcf2ca]">
                {move || view! {
                    <AnimatedImageText text=text.get() src="/cult-media/letterpress-ink.gif" playing=playing
                        class=format!("{} {} tracking-tight", sizes[size.get()], weights[weight.get()]) filter=filters[palette.get()] />
                }}
            </div>
            <label class="grid gap-1 text-sm">"Display text"
                <input class="rounded-control border bg-background p-1.5" maxlength="40" prop:value=text on:input=move |e| text.set(event_target_value(&e)) />
            </label>
            <div class="grid gap-2 sm:grid-cols-3">
                {[("Text size", size, ["Small","Medium","Large","Extra large","Display"].as_slice()),
                  ("Font weight", weight, ["Normal","Semibold","Heavy"].as_slice()),
                  ("Ink palette", palette, ["Natural","Cool","Ultraviolet"].as_slice())].into_iter().map(|(label, selection, options)| view! {
                    <div class="grid gap-1 text-sm">
                        <span>{label}</span>
                        <Select label=label class="w-full min-w-0 bg-background" value=Signal::derive(move || selection.get().to_string())
                            on_change=move |value: String| selection.set(value.parse::<usize>().unwrap_or(0).min(options.len()-1))>
                            {options.iter().enumerate().map(|(i, name)| view! { <option value=i.to_string()>{*name}</option> }).collect_view()}
                        </Select>
                    </div>
                }).collect_view()}
            </div>
            <Button size=Size::Sm variant=Variant::Outline class="w-fit motion-reduce:hidden"
                on:click=move |_| playing.update(|on| *on = !*on)>
                {move || if playing.get() { "Pause texture" } else { "Play texture" }}
            </Button>
        </div>
    }
}
// </cult-text-gif-formatting>

// <cult-analytics-chart-metrics>
fn analytics_metrics() -> impl IntoView {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT_GRADIENT: AtomicUsize = AtomicUsize::new(0);
    let metric = RwSignal::new("Clicks".to_string());
    let replay = RwSignal::new(0u32);
    let sets: [(&str, &str, &[f64], [&str; 2]); 3] = [
        ("Clicks", "Campaign interest", &[54.0, 62.0, 49.0, 95.0, 97.0, 120.0], ["#59bb9a", "#e5a977"]),
        ("Signups", "Organic acquisition", &[16.0, 22.0, 18.0, 27.0, 32.0, 43.0], ["#5f99dc", "#9adcff"]),
        ("Revenue", "Subscriptions in USD", &[1420.0, 1680.0, 1590.0, 2130.0, 2470.0, 2810.0], ["#dc83cb", "#8884f6"]),
    ];
    view! {
        <div class="grid w-full max-w-xl min-w-0 gap-2 rounded-xl border p-3">
            <Tabs value=metric>
                <TabsList attr:aria-label="Analytics metric">
                    {sets.iter().map(|&(label, ..)| view! { <TabsTrigger value=label>{label}</TabsTrigger> }).collect_view()}
                </TabsList>
                {sets.into_iter().map(|(label, sub, values, colors)| {
                    let id = format!("kiln-metric-{}", NEXT_GRADIENT.fetch_add(1, Ordering::Relaxed));
                    let stroke = format!("url(#{id})");
                    view! {
                        <TabsContent value=label>
                            <p class="mt-2 text-xs text-muted-foreground">{sub}</p>
                            <LineChart data=Row::daily((2026,11,1), &[("metric", values)]) aria_label=label
                                reveal_signature=Signal::derive(move || replay.get().to_string())>
                                <defs><linearGradient id=id x1="0" y1="0" x2="1" y2="0">
                                    <stop offset="0" stop-color=colors[0] /><stop offset="1" stop-color=colors[1] />
                                </linearGradient></defs>
                                <Grid horizontal=true />
                                <Line data_key="metric" label=label stroke=stroke stroke_width=2.5 show_markers=true />
                                <XAxis />
                                <ChartTooltip />
                            </LineChart>
                        </TabsContent>
                    }
                }).collect_view()}
            </Tabs>
            <Button size=Size::Sm variant=Variant::Outline class="w-fit motion-reduce:hidden"
                on:click=move |_| replay.update(|n| *n = n.wrapping_add(1))>"Replay chart entrance"</Button>
        </div>
    }
}
// </cult-analytics-chart-metrics>


