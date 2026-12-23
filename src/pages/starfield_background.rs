use crate::site::Doc;
use crate::ui::starfield_background::{GravityStarsBackground, ParallaxStarsBackground, StarCollision, StarGlow, StarGravity, StarfieldBackground};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "starfield-background",
    group: "Space",
    title: "Starfield Background",
    icon: crate::icons::IMAGE,
    summary: "A night sky in depth: layers of stars drift and twinkle over soft haze, when a hero needs a calm sky behind it.",
    intro: "Five layers of stars drift across the box at their own pace. They twinkle and vary in size, brightness and warmth, the brightest carry a thin cross of light, and slow clouds of haze sit behind them. It's a GLSL scene on Background Canvas. The scene is transparent and reads the surface behind it, so the stars are light on a dark page and dark on a light one, and the layers lean with the pointer, near ones further than far ones. Use it behind a hero, a launch page or a card that should feel like night; `warp` turns the drift into a slow flight through the stars. For streaks rushing out of a vanishing point, use Warp; for a quiet sky crossed now and then by one long trail, Shooting Stars; for clouds of glowing gas with stars in front, Nebula.",
    file: "src/ui/starfield_background.rs",
    source: include_str!("../ui/starfield_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[("src/ui/gravity_stars_background.rs", include_str!("../ui/gravity_stars_background.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::FULL_WEB],
    usage: "use crate::ui::starfield_background::StarfieldBackground;

view! {
    <StarfieldBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </StarfieldBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. A star's twinkle is a slow swell, never a flash.",
    keys: &[],
    demos: &[
        ("upward_parallax", "Upward Parallax", "Three layers drift upward at different speeds and shift away from the pointer."),
        ("gravity_stars", "Gravity Stars", "Move across the field to attract nearby stars."),
        ("repelling_stars", "Repelling Stars", "Push stars away and watch neighboring stars bounce."),
        ("merging_stars", "Merging Stars", "Attract nearby stars so touching points combine their mass and glow."),
        ("warp", "Warp", "`warp` at 1 turns the drift into a flight: the stars stream out of the center. Here the sky is denser, the brightest stars carry more light and the haze is thinner, on a dark surface."),
        ("card", "In a Card", "The stars drift upward under orchid clouds that turn indigo, with the full spread of warm and cool stars."),
    ],
    demo_source: include_str!("starfield_background.rs"),
    render,
    api: &[
        (
            "StarfieldBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The stars' color, any CSS color. The default follows your theme."),
                ("density", "f64", "1.0", "How many stars there are: 2 packs twice as many into the same box."),
                ("depth", "f64", "0.7", "How far apart the layers feel, from 0 (a flat sky) to 1."),
                ("direction", "f64", "160.0", "The way the stars drift, in degrees: 0 is to the right, 90 up."),
                ("glow", "f64", "0.5", "How much of a halo and how long a cross of light the brightest stars carry, from 0 to 1."),
                ("haze", "f64", "0.5", "How strongly the clouds of haze behind the stars show, from 0 to 1."),
                ("haze_colors", "Vec<&'static str>", "#5a4dff, #1f8fff", "One to four CSS colors the haze runs through, from one cloud to the next."),
                ("intensity", "f64", "1.0", "How bright the stars and the haze are."),
                ("size", "f64", "1.0", "The stars' size, as a multiplier: 1 keeps the smallest about a pixel wide."),
                ("twinkle", "f64", "0.5", "How much the stars twinkle, from 0 (steady) to 1."),
                ("warmth", "f64", "0.6", "How much the stars vary in color, from 0 to 1 (blue and amber ones among them)."),
                ("warp", "f64", "0.0", "How much you fly through the stars instead of watching them drift, from 0 to 1."),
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
        (
            "ParallaxStarsBackground",
            &[
                ("color", "Option<String>", "currentColor", "Color of all three star layers."),
                ("factor", "f64", "0.05", "How far each layer shifts away from the pointer."),
                ("duration", "f64", "50.0", "Seconds for the fastest layer to travel 2000 pixels."),
                ("spring", "PointerSpring", "50 stiffness, 20 damping", "Controls parallax movement toward its target."),
                ("pointer_events", "bool", "true", "Enables parallax on pointer moves and taps."),
                ("paused", "Signal<bool>", "false", "Holds the current frame."),
                ("class", "String", "empty", "Give the background size or change its surface."),
                ("children", "Option<Children>", "None", "Foreground content."),
            ],
        ),
        (
            "GravityStarsBackground",
            &[
                ("count", "usize", "75", "Number of stars at rest."),
                ("size", "f64", "2.0", "Scale of the star bodies."),
                ("opacity", "f64", "0.75", "Peak opacity of the stars."),
                ("glow", "f64", "15.0", "Maximum glow radius."),
                ("glow_response", "StarGlow", "Ease", "Use Instant, Ease or Spring as stars enter and leave the pointer's influence."),
                ("movement_speed", "f64", "0.3", "Starting drift speed."),
                ("influence", "f64", "100.0", "Radius of pointer gravity in pixels."),
                ("gravity", "StarGravity", "Attract", "Pull stars closer or push them away."),
                ("gravity_strength", "f64", "75.0", "Strength of the pointer's pull or push."),
                ("collision", "StarCollision", "None", "Allows stars to Bounce or Merge when they touch."),
                ("paused", "Signal<bool>", "false", "Holds the current frame."),
                ("class", "String", "empty", "Give the background size or change its surface."),
                ("children", "Option<Children>", "None", "Foreground content."),
            ],
        ),
    ],
};

demos!(hero, warp, card, upward_parallax, gravity_stars, repelling_stars, merging_stars);

// <hero>
fn hero() -> impl IntoView {
    view! { <StarfieldBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <warp>
fn warp() -> impl IntoView {
    view! {
        <StarfieldBackground class="min-h-[26rem] w-full bg-slate-950" density=1.3 glow=0.9 haze=0.25 warp=1.0 />
    }
}
// </warp>

// <card>
fn card() -> impl IntoView {
    view! {
        <StarfieldBackground class="flex min-h-80 w-full max-w-sm flex-col justify-end gap-1 rounded-xl border border-border p-6" direction=90.0 haze=0.7 haze_colors=vec!["#d857ff", "#5a5cff"] warmth=1.0>
            <p class="text-lg font-semibold">"Night mode"</p>
            <p class="text-sm text-foreground/80">"Dims the interface after sunset and brings it back at dawn."</p>
        </StarfieldBackground>
    }
}
// </card>

// <upward_parallax>
fn upward_parallax() -> impl IntoView {
    view! { <ParallaxStarsBackground class="min-h-72 w-full text-foreground" factor=0.09 /> }
}
// </upward_parallax>

// <gravity_stars>
fn gravity_stars() -> impl IntoView {
    view! { <GravityStarsBackground class="min-h-72 w-full text-foreground" /> }
}
// </gravity_stars>

// <repelling_stars>
fn repelling_stars() -> impl IntoView {
    view! { <GravityStarsBackground class="min-h-72 w-full text-chart-2" gravity=StarGravity::Repel collision=StarCollision::Bounce glow_response=StarGlow::Spring influence=130.0 /> }
}
// </repelling_stars>

// <merging_stars>
fn merging_stars() -> impl IntoView {
    view! { <GravityStarsBackground class="min-h-72 w-full text-chart-1" size=2.8 collision=StarCollision::Merge glow_response=StarGlow::Instant /> }
}
// </merging_stars>
