use crate::site::Doc;
use crate::ui::fog_background::FogBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "fog-background",
    group: "Weather",
    title: "Fog Background",
    icon: crate::icons::IMAGE,
    summary: "Layers of mist slide past at different depths around a low sun or moon, when a hero needs atmosphere and calm.",
    intro: "Layers of mist slide sideways one behind the other, thick along the bottom of the box and thinning into wisps and gaps above it. It's a GLSL scene on Background Canvas: each layer is a flat field of simplex noise that billows as it moves, far layers paler and slower, near ones denser and faster, around a low light. On a light surface it's grey-blue morning mist with a warm sun, on a dark one night mist under a cool moon, and the pointer clears a soft patch. Use it behind a hero, a quiet launch section or a card that needs atmosphere. For curls that rise instead of banks that slide, use Smoke; for lit cumulus crossing a sky, Clouds; for ridgelines standing in haze, Dunes.",
    file: "src/ui/fog_background.rs",
    source: include_str!("../ui/fog_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::fog_background::FogBackground;

view! {
    <FogBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </FogBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. The mist lies along one edge and thins out by the middle of the box: put the copy at the other, where the surface is plain.",
    keys: &[],
    demos: &[
        ("copy", "Hero", "The mist lies along the bottom edge and thins out by the middle of the box, so the copy sits at the top, where the surface is plain. No prop is set."),
        ("colors", "Colors", "`colors` runs from the farthest layer to the nearest and `light_color` tints the mist around the low light: here apricot, rose and violet with an amber light at full strength. A palette you pass is used on light and dark surfaces alike."),
        ("card", "In a Card", "A taller bank and three layers in a small box, with the copy at the top."),
    ],
    demo_source: include_str!("fog_background.rs"),
    render,
    api: &[
        (
            "FogBackground",
            &[
                ("density", "f64", "1.0", "How thick the mist is."),
                ("detail", "f64", "0.5", "How much of the thin wisps shows, from 0 to 1."),
                ("drift", "f64", "1.0", "How fast the banks slide."),
                ("height", "f64", "0.62", "How far up the box the mist reaches, from 0 to 1."),
                ("holes", "f64", "0.5", "How much the near layers open into gaps, from 0 to 1."),
                ("layers", "f64", "4.0", "How many layers of mist there are, from 2 to 6."),
                ("light", "f64", "0.6", "How strong the low sun or moon is, from 0 to 1."),
                ("placement", "FogPlacement", "Bottom", "Which edge the mist lies along. Bottom, Top, Full."),
                ("scale", "f64", "1.0", "The size of the banks: higher is finer."),
                ("colors", "Vec<&'static str>", "day and night blues", "Two to eight CSS colors, from the farthest layer to the nearest."),
                ("light_color", "Option<String>", "a warm sun, a cool moon", "The color of the low light."),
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
    view! { <FogBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <copy>
fn copy() -> impl IntoView {
    view! {
        <FogBackground class="flex min-h-[34rem] w-full flex-col items-center gap-5 px-6 pt-20 text-center">
            <p class="rounded-full border border-border bg-background/60 px-3 py-1 text-xs font-medium backdrop-blur">"Trail maps for 2027"</p>
            <h1 class="max-w-2xl text-balance text-4xl font-semibold tracking-tight sm:text-6xl">"Know the ridge before the weather does"</h1>
            <p class="max-w-md text-balance text-foreground/80">"Hourly visibility, wind and cloud base for every summit on your route."</p>
            <div class="flex gap-3">
                <a class="rounded-md bg-foreground px-4 py-2 text-sm font-medium text-background" href="#start">"Plan a route"</a>
                <a class="rounded-md border border-border bg-background/60 px-4 py-2 text-sm font-medium backdrop-blur" href="#more">"See a forecast"</a>
            </div>
        </FogBackground>
    }
}
// </copy>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <FogBackground class="min-h-[26rem] w-full" colors=vec!["#fbc4a0", "#e58aa4", "#8f6fc8"] light=1.0 light_color="#ffb347" />
    }
}
// </colors>

// <card>
fn card() -> impl IntoView {
    view! {
        <FogBackground class="flex min-h-80 w-full max-w-sm flex-col justify-start gap-1 rounded-xl border border-border p-6" height=0.7 layers=3.0>
            <p class="text-lg font-semibold">"Morning report"</p>
            <p class="text-sm text-foreground/80">"Visibility 400 m in the valley, clearing above 1,200 m by ten."</p>
        </FogBackground>
    }
}
// </card>
