use crate::site::Doc;
use crate::ui::dot_pattern_background::{DotFade, DotPatternBackground, DotShape};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "dot-pattern-background",
    group: "Grids",
    title: "Dot Pattern Background",
    icon: crate::icons::IMAGE,
    summary: "A grid of dots, squares or crosses where soft lights come and go, in CSS, when a section needs texture, not motion.",
    intro: "A grid of small dots sits behind your content, like the canvas of a design tool. It's drawn in CSS, with no canvas and no WebGL: the dots are a mask on whole pixels, so they stay sharp at any size and screen ratio, with one centered in the box. A few soft lights take turns under the grid, each turning a handful of dots to the glow color with a halo, and the dots near the pointer light up the same way. `shape` swaps the dots for squares or small crosses. The colors are theme tokens, so it follows light and dark. Use it behind a hero, an empty state, a card or an editor canvas, where a page needs texture and very little motion. For lines in place of dots, use Grid Pattern; for small squares that flicker on their own, Flickering Grid; for dots that drift in depth, Particles. With reduced motion the lights hold still.",
    file: "src/ui/dot_pattern_background.rs",
    source: include_str!("../ui/dot_pattern_background.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::dot_pattern_background::DotPatternBackground;

view! {
    <DotPatternBackground class="flex min-h-96 items-center justify-center">
        <h1 class="text-5xl font-semibold">"Your headline"</h1>
    </DotPatternBackground>
}"#,
    a11y: "The pattern is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion the lights hold still where they are, and the pointer's light moves without gliding. Nothing flashes: a light takes about three seconds to fade in and four to fade out. Keep copy in the foreground color; with large marks or a strong color of your own, check the copy again, or use `fade` to clear the area under it.",
    keys: &[],
    demos: &[
        ("copy", "Hero", "The dots run edge to edge at their default size, with ten lights in emerald. A 2-pixel dot doesn't get in the way of a headline, so the copy sits in the middle."),
        ("crosses", "Crosses", "`shape` set to Cross with `size` at 11 and `gap` at 21: a cross every 32 pixels, each stroke 1 pixel wide. The lights are violet, and a lit cross keeps its shape and gains a round halo."),
        ("card", "In a Card", "A tighter grid (`gap` at 14) in a small card, with the bottom faded so the dots are gone before they reach the copy, and four lights to keep them few in a small box."),
    ],
    demo_source: include_str!("dot_pattern_background.rs"),
    render,
    api: &[(
        "DotPatternBackground",
        &[
            ("color", "Option<String>", "muted foreground at 50%", "The marks' color, any CSS color."),
            ("fade", "DotFade", "None", "Which edges fade out to the surface: None, Radial, Top, Bottom, Left or Right."),
            ("gap", "Option<f64>", "22", "The space between two marks, in pixels."),
            ("glow", "u32", "6", "How many soft lights take turns under the marks, from 0 to 16."),
            ("glow_color", "Option<String>", "var(--foreground)", "The color of the lit marks and of the light under the pointer."),
            ("interactive", "bool", "true", "Whether the marks near the pointer light up. Touch never lights them."),
            ("radius", "Option<f64>", "140", "How far the light under the pointer reaches, in pixels."),
            ("seed", "u32", "0", "Another layout of the lights."),
            ("shape", "DotShape", "Dot", "What each mark is: Dot, Square or Cross."),
            ("size", "Option<f64>", "2", "The size of one mark, in pixels."),
            ("speed", "Option<f64>", "1", "How fast the lights come and go; 0 holds them."),
            ("class", "String", "\"\"", "Extra classes for the root: give it a height."),
            ("children", "Option<Children>", "None", "What sits on top of the pattern, in normal flow."),
        ],
    )],
};

demos!(hero, copy, crosses, card);

// <hero>
fn hero() -> impl IntoView {
    view! { <DotPatternBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <copy>
fn copy() -> impl IntoView {
    view! {
        <DotPatternBackground class="flex min-h-[34rem] w-full flex-col items-center justify-center gap-5 px-6 text-center" glow=10 glow_color="#10b981">
            <p class="rounded-full border border-border bg-background/60 px-3 py-1 text-xs font-medium backdrop-blur">"Realtime canvas"</p>
            <h1 class="max-w-2xl text-balance text-4xl font-semibold tracking-tight sm:text-6xl">"Map the whole system on one board"</h1>
            <p class="max-w-md text-balance text-foreground/80">"Drop services, queues and owners on an endless canvas, and watch it stay in sync with production."</p>
            <div class="flex gap-3">
                <a class="rounded-md bg-foreground px-4 py-2 text-sm font-medium text-background" href="#board">"Start a board"</a>
                <a class="rounded-md border border-border bg-background/60 px-4 py-2 text-sm font-medium backdrop-blur" href="#tour">"Take the tour"</a>
            </div>
        </DotPatternBackground>
    }
}
// </copy>

// <crosses>
fn crosses() -> impl IntoView {
    view! { <DotPatternBackground class="min-h-[26rem] w-full" gap=21.0 glow=8 glow_color="#8b5cf6" shape=DotShape::Cross size=11.0 /> }
}
// </crosses>

// <card>
fn card() -> impl IntoView {
    view! {
        <DotPatternBackground class="flex min-h-80 w-full max-w-sm flex-col justify-end gap-1 rounded-xl border border-border p-6" fade=DotFade::Bottom gap=14.0 glow=4 glow_color="#f59e0b">
            <p class="text-lg font-semibold">"Usage this month"</p>
            <p class="text-sm text-foreground/80">"1.2 million events across 38 projects, 14% under your plan's limit."</p>
        </DotPatternBackground>
    }
}
// </card>
