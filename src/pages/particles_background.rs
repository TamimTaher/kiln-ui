use crate::site::Doc;
use crate::ui::background_canvas::Fade;
use crate::ui::particles_background::ParticlesBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "particles-background",
    group: "Particles",
    title: "Particles Background",
    icon: crate::icons::IMAGE,
    summary: "Small dots drift in depth, sharp in focus and soft out of it, in a few hues, when a section needs quiet motion.",
    intro: "Small dots drift across the box in four layers of depth. The far layers hold most of them, small, faint and soft; the near one holds a few that are larger and sharp; and a handful of wide, soft discs float in front of the focus. A share of the dots takes an accent color and its neighbors in hue. It's a GLSL scene on Background Canvas. On a dark surface the dots are points of light with a bloom, on a light one they are pigment in deep tones of the accent, and the pointer parts the dots around it. Use it behind a hero, a feature section or a sign-in page that needs motion without a subject. For points joined by lines, use Constellation; for large out-of-focus lights only, Bokeh; for a night sky with haze, Starfield.",
    file: "src/ui/particles_background.rs",
    source: include_str!("../ui/particles_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::particles_background::ParticlesBackground;

view! {
    <ParticlesBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </ParticlesBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. Nothing flashes: a dot's twinkle is a slow swell.",
    keys: &[],
    demos: &[
        ("colors", "Colors", "Embers on a dark surface: an orange `color`, a red `accent_color` on half the dots, drifting straight up, a little faster and softer, with a stronger twinkle."),
        ("card", "In a Card", "More, slower dots that wander further, in teal and violet, with the bottom edge faded out under the copy."),
    ],
    demo_source: include_str!("particles_background.rs"),
    render,
    api: &[
        (
            "ParticlesBackground",
            &[
                ("accent", "f64", "0.35", "The share of dots that take the accent color, from 0 to 1."),
                ("accent_color", "Option<String>", "#4f7dff", "The accent, any CSS color."),
                ("color", "Option<String>", "var(--foreground)", "The plain dots' color, any CSS color."),
                ("count", "f64", "360.0", "About how many dots a box of 1280 by 576 pixels holds."),
                ("depth", "f64", "0.8", "How different near and far dots are, from 0 (all alike) to 1."),
                ("direction", "f64", "40.0", "The way the dots drift, in degrees: 0 is to the right, 90 upward."),
                ("drift", "f64", "1.0", "How fast the dots drift."),
                ("intensity", "f64", "1.0", "How strongly the dots show."),
                ("repel", "f64", "1.0", "How far the pointer parts the dots, from 0 to 2."),
                ("size", "f64", "4.0", "A dot's width in pixels, in focus."),
                ("softness", "f64", "0.45", "How soft a dot's edge is, from 0 to 1."),
                ("twinkle", "f64", "0.4", "How much each dot swells and dims, from 0 to 1."),
                ("variety", "f64", "0.5", "How far the accent's neighbors stray in hue."),
                ("wander", "f64", "1.0", "How far each dot strays on its own curved path."),
                ("fade", "Fade", "None", "Which edge fades out to the surface: None, Radial, Top, Bottom, Left or Right."),
                ("grain", "f64", "0.0", "Film grain over the scene, from 0 to 1."),
                ("interactive", "bool", "true", "Whether the scene answers the pointer. Touch never moves it."),
                ("opacity", "f64", "1.0", "How strongly the scene shows over the surface, from 0 to 1."),
                ("paused", "Signal<bool>", "false", "Holds the current frame."),
                ("quality", "f64", "1.0", "Render scale, from 0.25 to 1, of the screen's pixels."),
                ("speed", "f64", "1.0", "Animation speed: 1 is normal, 0 holds the frame."),
                ("class", "String", "\"\"", "Extra classes for the root: give it a height, and a background of its own if you like."),
                ("children", "Option<Children>", "None", "What sits on top of the scene, in normal flow."),
            ],
        ),
    ],
};

demos!(hero, colors, card);

// <hero>
fn hero() -> impl IntoView {
    view! { <ParticlesBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <ParticlesBackground accent=0.5 accent_color="#ff4d2e" class="min-h-[26rem] w-full bg-neutral-950" color="#ff9a3d" count=220.0 direction=90.0 drift=1.6 intensity=1.5 softness=0.7 twinkle=0.8 variety=0.3 />
    }
}
// </colors>

// <card>
fn card() -> impl IntoView {
    view! {
        <ParticlesBackground class="flex min-h-80 w-full max-w-sm flex-col justify-end gap-1 rounded-xl border border-border p-6" accent=0.5 accent_color="#a05cff" color="#19d3c5" count=420.0 drift=0.4 fade=Fade::Bottom softness=0.6 wander=1.8>
            <p class="text-lg font-semibold">"Realtime sync"</p>
            <p class="text-sm text-foreground/80">"Every change reaches every device in under 50 ms."</p>
        </ParticlesBackground>
    }
}
// </card>
