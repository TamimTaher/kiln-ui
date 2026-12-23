use crate::site::Doc;
use crate::ui::background_canvas::Fade;
use crate::ui::beams_background::BeamsBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "beams-background",
    group: "Light",
    title: "Beams Background",
    icon: crate::icons::IMAGE,
    summary: "Beams of light run along a fanned sheaf of fine curved paths, when a hero needs motion that stays behind the copy.",
    intro: "A sheaf of fine curved paths sweeps across the box and fans out, and beams of light run along them: a bright head, a small halo and a tail that fades through a palette you choose. A second, softer sheaf sits behind for depth. It's a GLSL scene on Background Canvas. The scene is transparent and reads the surface behind it, so the beams glow on a dark page and turn to colored ink on a light one, and the paths near the pointer light up. Use it behind a hero, a feature section or a card. For beams that fall and burst on a floor, use Beams Collision; for a bundle of single-color curves that draw themselves, Paths; for streaks that rush out of a vanishing point, Warp.",
    file: "src/ui/beams_background.rs",
    source: include_str!("../ui/beams_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::beams_background::BeamsBackground;

view! {
    <BeamsBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </BeamsBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. Nothing flashes: a beam takes 5 to 12 seconds to cross the box. The paths are hairlines and the surface between them is untouched, so copy in the foreground color reads over them.",
    keys: &[],
    demos: &[
        ("copy", "Hero", "The paths are 1.25 pixels wide and the beams are sparse, so the copy sits in the middle of the box, right over them."),
        ("fountain", "Fountain", "`angle` at 90 sends the beams upward and `fan` at 1 gathers the paths into a point at the bottom edge, so they open like a fountain. Here the colors are peach, orange and crimson on a dark surface."),
        ("card", "In a Card", "`fan` at 0 keeps the 40 paths side by side and `spread` narrows them into a band that crosses the card. The colors are the theme's foreground and muted foreground, and the fade clears the lower half for the copy."),
    ],
    demo_source: include_str!("beams_background.rs"),
    render,
    api: &[
        (
            "BeamsBackground",
            &[
                ("angle", "f64", "28.0", "The direction the beams travel, in degrees from -180 to 180: 0 runs left to right, 90 runs upward."),
                ("colors", "Vec<&'static str>", "#67e8f9, #6d5cff, #d946ef", "Two to eight CSS colors, from a beam's head to the end of its tail."),
                ("count", "f64", "30.0", "How many paths the sheaf has, from 6 to 48."),
                ("curve", "f64", "1.0", "How much the paths bend on their way across, from 0 (straight lines) to 2."),
                ("fan", "f64", "0.7", "How much the sheaf opens along the way, from 0 (side by side) to 1 (a tight bundle that fans out)."),
                ("frequency", "f64", "1.0", "How often a beam runs down each path, from 0.2 to 2."),
                ("glow", "f64", "1.0", "The halo around each beam and its head, from 0 to 2."),
                ("intensity", "f64", "1.0", "How bright the beams are, from 0 to 2."),
                ("length", "f64", "0.4", "How long a beam's tail is, as a share of the box, from 0.05 to 1."),
                ("seed", "f64", "0.0", "Another layout of the same look, from 0 to 20."),
                ("spread", "f64", "0.9", "How wide the sheaf is across the box, from 0.2 to 2."),
                ("tracks", "f64", "0.6", "How strongly the fixed paths show under the beams, from 0 to 1."),
                ("width", "f64", "1.25", "The thickness of a beam and of its path, in pixels, from 0.5 to 4."),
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

demos!(hero, copy, fountain, card);

// <hero>
fn hero() -> impl IntoView {
    view! { <BeamsBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <copy>
fn copy() -> impl IntoView {
    view! {
        <BeamsBackground class="flex min-h-[34rem] w-full flex-col items-center justify-center gap-5 px-6 text-center">
            <p class="rounded-full border border-border bg-background/60 px-3 py-1 text-xs font-medium backdrop-blur">"Realtime sync, now on every plan"</p>
            <h1 class="max-w-2xl text-balance text-4xl font-semibold tracking-tight sm:text-6xl">"Every change reaches every screen in 40 ms"</h1>
            <p class="max-w-md text-balance text-foreground/80">"One websocket, conflict-free merges, and an offline queue that replays itself."</p>
            <div class="flex gap-3">
                <a class="rounded-md bg-foreground px-4 py-2 text-sm font-medium text-background" href="#start">"Start syncing"</a>
                <a class="rounded-md border border-border bg-background/60 px-4 py-2 text-sm font-medium backdrop-blur" href="#more">"Read the protocol"</a>
            </div>
        </BeamsBackground>
    }
}
// </copy>

// <fountain>
fn fountain() -> impl IntoView {
    view! {
        <BeamsBackground angle=90.0 class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#fdba74", "#f97316", "#e11d48"] curve=0.3 fan=1.0 />
    }
}
// </fountain>

// <card>
fn card() -> impl IntoView {
    view! {
        <BeamsBackground class="flex min-h-80 w-full max-w-sm flex-col justify-end gap-1 rounded-xl border border-border p-6" angle={-32.0} colors=vec!["var(--foreground)", "var(--muted-foreground)"] count=40.0 curve=0.4 fade=Fade::Bottom fan=0.0 glow=0.3 spread=0.6 tracks=0.9>
            <p class="text-lg font-semibold">"Edge network"</p>
            <p class="text-sm text-foreground/80">"38 regions, with every request routed to the closest one that's healthy."</p>
        </BeamsBackground>
    }
}
// </card>
