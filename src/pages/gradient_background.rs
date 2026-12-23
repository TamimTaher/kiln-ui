use crate::site::Doc;
use crate::ui::gradient_background::{GradientBackground, GradientOrigin, GradientKind};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "gradient-background",
    group: "Gradients",
    title: "Gradient Background",
    icon: crate::icons::IMAGE,
    summary: "Wide bands of color flow along an angle and bend into soft folds, when a hero needs color that moves.",
    intro: "Gradient runs your palette across the box in wide bands, the way a CSS gradient does, then sets it moving: slow noise bends the bands into folds, and they travel along the angle. It's a GLSL scene on Background Canvas. Colors are mixed in OKLab, and light rides with the bands: on a light surface its crests thin toward the surface, on a dark one the troughs between them sink into it. The bands bow toward the pointer. Use it behind a hero, a sign-in page or a pricing band, where you'd reach for a CSS gradient and want it to move; add `grain` for the grainy gradient look. For color that sits in areas instead of bands, use Mesh Gradient; for separate blobs that float, Gradient Animation; for one color lit like satin, Silk.",
    file: "src/ui/gradient_background.rs",
    source: include_str!("../ui/gradient_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::gradient_background::GradientBackground;

view! {
    <GradientBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </GradientBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. The scene holds every color to a tone copy can sit on, so a headline in the foreground color reads in both themes.",
    keys: &[],
    demos: &[
        ("copy", "Hero", "A badge, a headline, one line of copy and two links, centered over the default look with no props. The scene holds every color to a tone copy can sit on, so the headline reads in both themes."),
        ("grain", "Grain", "Orange, pink and indigo under film grain: the grainy gradient. `warp` at 1.6 bends the bands further."),
        ("card", "In a Card", "A radial gradient from the top edge: pale yellow at the origin, through orange and rose, to violet. `flow` at 0 holds the rings in place while they still bend."),
    ],
    demo_source: include_str!("gradient_background.rs"),
    render,
    api: &[
        (
            "GradientBackground",
            &[
                ("angle", "f64", "135.0", "The direction the bands run along, in degrees."),
                ("colors", "Vec<&'static str>", "#fb923c, #f472b6, #6366f1, #38bdf8", "Two to eight CSS colors, in the order the bands run."),
                ("contrast", "f64", "1.0", "How much light and shade ride with the bands."),
                ("detail", "f64", "0.5", "How much fine bending rides on the broad folds, from 0 to 1."),
                ("flow", "f64", "1.0", "How fast the bands travel; 0 holds them in place while they still bend."),
                ("intensity", "f64", "1.0", "How strongly the color covers the surface; past 1 the colors run at their own tone."),
                ("origin", "GradientOrigin", "Center", "Where a radial or conic gradient starts from. Center, Top, Bottom, Left, Right."),
                ("scale", "f64", "1.0", "How many runs of the palette cross the box."),
                ("seed", "f64", "0.0", "Another layout of the same look."),
                ("softness", "f64", "1.0", "How softly one band blends into the next, from 0 (hard edges) to 1."),
                ("kind", "GradientKind", "Linear", "The shape the bands take. Linear, Radial, Conic."),
                ("warp", "f64", "1.0", "How far the bands bend out of line."),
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

demos!(hero, copy, grain, card);

// <hero>
fn hero() -> impl IntoView {
    view! { <GradientBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <copy>
fn copy() -> impl IntoView {
    view! {
        <GradientBackground class="flex min-h-[34rem] w-full flex-col items-center justify-center gap-5 px-6 text-center">
            <p class="rounded-full border border-border bg-background/60 px-3 py-1 text-xs font-medium backdrop-blur">"Workflows 2.0 is out"</p>
            <h1 class="max-w-2xl text-balance text-4xl font-semibold tracking-tight sm:text-6xl">"Automate the work between your tools"</h1>
            <p class="max-w-md text-balance text-foreground/80">"Connect your stack once, then let triggers, approvals and retries run on their own."</p>
            <div class="flex gap-3">
                <a class="rounded-md bg-foreground px-4 py-2 text-sm font-medium text-background" href="#start">"Start building"</a>
                <a class="rounded-md border border-border bg-background/60 px-4 py-2 text-sm font-medium backdrop-blur" href="#more">"Watch the demo"</a>
            </div>
        </GradientBackground>
    }
}
// </copy>

// <grain>
fn grain() -> impl IntoView {
    view! {
        <GradientBackground class="min-h-[26rem] w-full" colors=vec!["#fb923c", "#f472b6", "#6366f1"] grain=0.55 warp=1.6 />
    }
}
// </grain>

// <card>
fn card() -> impl IntoView {
    view! {
        <GradientBackground class="flex min-h-80 w-full max-w-sm flex-col justify-end gap-1 rounded-xl border border-border p-6" colors=vec!["#fde68a", "#fb923c", "#f43f5e", "#7c3aed"] flow=0.0 kind=GradientKind::Radial origin=GradientOrigin::Top warp=0.6>
            <p class="text-lg font-semibold">"Morning digest"</p>
            <p class="text-sm text-foreground/80">"Yesterday's signups, churn and revenue in your inbox at 8:00."</p>
        </GradientBackground>
    }
}
// </card>
