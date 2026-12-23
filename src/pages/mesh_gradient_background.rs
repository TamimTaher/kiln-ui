use crate::site::Doc;
use crate::ui::mesh_gradient_background::MeshGradientBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "mesh-gradient-background",
    group: "Gradients",
    title: "Mesh Gradient Background",
    icon: crate::icons::IMAGE,
    summary: "Color points drift and blend into one soft field, interpolated in OKLab, when a hero needs color behind its copy.",
    intro: "Mesh Gradient fills its box with one soft field of color that never quite sits still. It's a GLSL scene on Background Canvas: six color points rest across the box and drift on slow orbits, every pixel takes the colors around it by inverse-distance weights, mixed in OKLab so no blend turns grey, and a slow flow bends the result. On a light surface the colors are held light enough for dark copy, on a dark one deep enough for light copy. Points near the pointer lean toward it. Use it behind a hero, a pricing section or a card when the color itself is the design. For bands of color that flow along one direction, use Gradient; for separate blobs that float, Gradient Animation; for a single color lit like cloth, Silk.",
    file: "src/ui/mesh_gradient_background.rs",
    source: include_str!("../ui/mesh_gradient_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::mesh_gradient_background::MeshGradientBackground;

view! {
    <MeshGradientBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </MeshGradientBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. The colors are held light enough for dark copy on a light surface and deep enough for light copy on a dark one.",
    keys: &[],
    demos: &[
        ("copy", "Hero", "A badge, a headline, one line of copy and two links over the default look. The colors are held to a tone the foreground color reads on."),
        ("colors", "Colors", "A lagoon palette on five points, with a finer flow (`scale` at 1.4), the curl at full `detail` and a crisper blend."),
        ("card", "In a Card", "Four points and a broader flow suit a small box; `grain` adds film grain over the field."),
    ],
    demo_source: include_str!("mesh_gradient_background.rs"),
    render,
    api: &[
        (
            "MeshGradientBackground",
            &[
                ("angle", "f64", "-45.0", "Where the light falls from, in degrees."),
                ("colors", "Vec<&'static str>", "#2f6bff, #7c4dff, #ff4f9a, #ff7448", "Two to eight CSS colors, given to the points in turn."),
                ("contrast", "f64", "1.0", "How much the points differ in shade, and how deep the folds are lit."),
                ("detail", "f64", "0.5", "How much fine curl rides on the slow flow, from 0 to 1."),
                ("drift", "f64", "1.0", "How far the points wander from where they rest."),
                ("intensity", "f64", "1.0", "How strongly the color covers the surface; past 1 the colors run at their own tone."),
                ("points", "f64", "6.0", "How many color points there are, from 2 to 8."),
                ("scale", "f64", "1.0", "The size of the flow that bends the field: higher is finer."),
                ("seed", "f64", "0.0", "Another layout of the same look."),
                ("softness", "f64", "0.7", "How softly the areas blend, from 0 (each point owns its ground) to 1."),
                ("spread", "f64", "1.0", "How far from the middle the points rest."),
                ("warp", "f64", "1.0", "How far the flow bends the field."),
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
    view! { <MeshGradientBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <copy>
fn copy() -> impl IntoView {
    view! {
        <MeshGradientBackground class="flex min-h-[34rem] w-full flex-col items-center justify-center gap-5 px-6 text-center">
            <p class="rounded-full border border-border bg-background/60 px-3 py-1 text-xs font-medium backdrop-blur">"New: invoices in 135 currencies"</p>
            <h1 class="max-w-2xl text-balance text-4xl font-semibold tracking-tight sm:text-6xl">"Get paid the day you send the invoice"</h1>
            <p class="max-w-md text-balance text-foreground/80">"Send a link, take cards and bank transfers, and see the money land the same afternoon."</p>
            <div class="flex gap-3">
                <a class="rounded-md bg-foreground px-4 py-2 text-sm font-medium text-background" href="#start">"Create an invoice"</a>
                <a class="rounded-md border border-border bg-background/60 px-4 py-2 text-sm font-medium backdrop-blur" href="#more">"See pricing"</a>
            </div>
        </MeshGradientBackground>
    }
}
// </copy>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <MeshGradientBackground class="min-h-[26rem] w-full" colors=vec!["#0ea5e9", "#22d3c5", "#2f5bff", "#7ef0c1"] detail=1.0 points=5.0 scale=1.4 softness=0.5 warp=1.2 />
    }
}
// </colors>

// <card>
fn card() -> impl IntoView {
    view! {
        <MeshGradientBackground class="flex min-h-80 w-full max-w-sm flex-col justify-end gap-1 rounded-xl border border-border p-6" grain=0.3 points=4.0 scale=0.7>
            <p class="text-lg font-semibold">"Team plan"</p>
            <p class="text-sm text-foreground/80">"Shared workspaces, roles and a single invoice for everyone."</p>
        </MeshGradientBackground>
    }
}
// </card>
