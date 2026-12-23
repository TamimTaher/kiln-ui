use crate::site::Doc;
use crate::ui::aurora_background::{AuroraBackground, AuroraPlacement};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "aurora-background",
    group: "Space",
    title: "Aurora Background",
    icon: crate::icons::IMAGE,
    summary: "Curtains of northern lights with rays, folds and your own colors, when a hero needs color and slow motion.",
    intro: "Curtains of light hang across the box like the northern lights: each one's lower edge waves on slow noise, fine vertical rays gather in its folds, and the color runs from the edge to the tips through a palette you choose. It's a GLSL scene on Background Canvas. The scene is transparent and reads the surface behind it, so it glows on a dark page and tints a light one, and the curtains lean a little toward the pointer. Use it behind a hero, a sign-up section or a launch card. For calm blobs of color instead of curtains, use Mesh Gradient; for one soft light behind a headline, Glow; for a night sky to pair it with, Starfield.",
    file: "src/ui/aurora_background.rs",
    source: include_str!("../ui/aurora_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::aurora_background::AuroraBackground;

view! {
    <AuroraBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </AuroraBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. Nothing flashes. Put copy where the light is thin, or lower `intensity`: on a dark surface the brightest fold can wash out small text.",
    keys: &[],
    demos: &[
        ("copy", "Hero", "The light fills the top of the box and thins out toward its lower edge, so the copy sits at the bottom, where the surface is plain."),
        ("colors", "Colors", "`colors` runs from the lower edge of the curtains to their tips: here ember, rose and violet on a dark surface, with three layers, taller folds and the rays at full strength."),
        ("card", "In a Card", "`placement` set to Bottom turns it over, so the light falls from the top of the card, and `height` and `reach` set where it starts and how far it gets. `grain` adds film grain over it."),
    ],
    demo_source: include_str!("aurora_background.rs"),
    render,
    api: &[
        (
            "AuroraBackground",
            &[
                ("amplitude", "f64", "1.0", "How far the lower edge of the curtains waves up and down."),
                ("colors", "Vec<&'static str>", "#22e584, #19d3c5, #4f7dff, #a05cff", "Two to eight CSS colors, from the lower edge of the curtains to their tips."),
                ("height", "f64", "0.42", "Where the lower edge sits, from 0 (the bottom of the box) to 1 (the top)."),
                ("intensity", "f64", "1.0", "How bright the light is."),
                ("layers", "f64", "2.0", "How many curtains hang one behind the other, from 1 to 3."),
                ("placement", "AuroraPlacement", "Top", "Which side the light fills. Top, Bottom."),
                ("rays", "f64", "0.7", "How strongly the fine vertical rays show in the curtains, from 0 to 1."),
                ("reach", "f64", "0.5", "How far the light reaches past the lower edge, as a share of the box."),
                ("scale", "f64", "1.0", "The size of the folds: higher packs more of them across the box."),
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

demos!(hero, copy, colors, card);

// <hero>
fn hero() -> impl IntoView {
    view! { <AuroraBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <copy>
fn copy() -> impl IntoView {
    view! {
        <AuroraBackground class="flex min-h-[34rem] w-full flex-col items-center justify-end gap-5 px-6 pb-16 text-center">
            <p class="rounded-full border border-border bg-background/60 px-3 py-1 text-xs font-medium backdrop-blur">"Now in public beta"</p>
            <h1 class="max-w-2xl text-balance text-4xl font-semibold tracking-tight sm:text-6xl">"Deploys that finish before your coffee does"</h1>
            <p class="max-w-md text-balance text-foreground/80">"Push to main and it's live in every region in under a minute."</p>
            <div class="flex gap-3">
                <a class="rounded-md bg-foreground px-4 py-2 text-sm font-medium text-background" href="#start">"Start deploying"</a>
                <a class="rounded-md border border-border bg-background/60 px-4 py-2 text-sm font-medium backdrop-blur" href="#more">"Read the docs"</a>
            </div>
        </AuroraBackground>
    }
}
// </copy>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <AuroraBackground amplitude=1.5 class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#ffb35c", "#ff5c8a", "#8a5cff"] layers=3.0 rays=1.0 />
    }
}
// </colors>

// <card>
fn card() -> impl IntoView {
    view! {
        <AuroraBackground class="flex min-h-80 w-full max-w-sm flex-col justify-end gap-1 rounded-xl border border-border p-6" colors=vec!["var(--primary)", "#22d3ee"] grain=0.25 height=0.15 placement=AuroraPlacement::Bottom reach=0.8>
            <p class="text-lg font-semibold">"Pro plan"</p>
            <p class="text-sm text-foreground/80">"Unlimited projects, priority builds and a private region."</p>
        </AuroraBackground>
    }
}
// </card>
