//! Examples of Aspect Ratio: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::aspect_ratio::AspectRatio;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "aspect-ratio",
    title: "Aspect Ratio",
    summary: "Frames that hold their proportions at any width: square, photo, widescreen, panoramic, ultrawide and vertical.",
    examples: &[
        ("1-1-aspect-ratio-square", "1:1 Aspect Ratio (Square)", "Standard", "A square frame: as tall as its parent makes it wide."),
        ("16-9-aspect-ratio-widescreen", "16:9 Aspect Ratio (Widescreen)", "Standard", "The shape of video and most screens. The height follows the width."),
        ("2-1-aspect-ratio-panoramic", "2:1 Aspect Ratio (Panoramic)", "Standard", "A frame twice as wide as it is tall, for banners and panoramas."),
        ("21-9-aspect-ratio-ultrawide", "21:9 Aspect Ratio (Ultrawide)", "Standard", "The cinema shape: much wider than it is tall."),
        ("3-2-aspect-ratio-photography", "3:2 Aspect Ratio (Photography)", "Standard", "The proportions of most camera sensors, and of a classic print."),
        ("4-3-aspect-ratio-traditional", "4:3 Aspect Ratio (Traditional)", "Standard", "The older screen shape, taller than widescreen."),
        ("9-16-aspect-ratio-vertical-mobile", "9:16 Aspect Ratio (Vertical/Mobile)", "Standard", "A phone held upright. The width is capped so the frame does not grow too tall."),
    ],
    source: include_str!("aspect_ratio.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "1-1-aspect-ratio-square" => example_1_1_aspect_ratio_square().into_any(),
        "16-9-aspect-ratio-widescreen" => example_16_9_aspect_ratio_widescreen().into_any(),
        "2-1-aspect-ratio-panoramic" => example_2_1_aspect_ratio_panoramic().into_any(),
        "21-9-aspect-ratio-ultrawide" => example_21_9_aspect_ratio_ultrawide().into_any(),
        "3-2-aspect-ratio-photography" => example_3_2_aspect_ratio_photography().into_any(),
        "4-3-aspect-ratio-traditional" => example_4_3_aspect_ratio_traditional().into_any(),
        "9-16-aspect-ratio-vertical-mobile" => example_9_16_aspect_ratio_vertical_mobile().into_any(),
        _ => ().into_any(),
    }
}

// <1-1-aspect-ratio-square>
fn example_1_1_aspect_ratio_square() -> impl IntoView {
    view! {
        <div class="w-full max-w-56">
            <AspectRatio ratio={1.0} class="rounded-lg bg-muted">
                <div class="absolute inset-0 flex items-center justify-center text-sm font-medium text-muted-foreground">"1:1"</div>
            </AspectRatio>
        </div>
    }
}
// </1-1-aspect-ratio-square>

// <16-9-aspect-ratio-widescreen>
fn example_16_9_aspect_ratio_widescreen() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <AspectRatio ratio={16.0 / 9.0} class="rounded-lg bg-muted">
                <div class="absolute inset-0 flex items-center justify-center text-sm font-medium text-muted-foreground">"16:9"</div>
            </AspectRatio>
        </div>
    }
}
// </16-9-aspect-ratio-widescreen>

// <2-1-aspect-ratio-panoramic>
fn example_2_1_aspect_ratio_panoramic() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <AspectRatio ratio={2.0} class="rounded-lg bg-muted">
                <div class="absolute inset-0 flex items-center justify-center text-sm font-medium text-muted-foreground">"2:1"</div>
            </AspectRatio>
        </div>
    }
}
// </2-1-aspect-ratio-panoramic>

// <21-9-aspect-ratio-ultrawide>
fn example_21_9_aspect_ratio_ultrawide() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <AspectRatio ratio={21.0 / 9.0} class="rounded-lg bg-muted">
                <div class="absolute inset-0 flex items-center justify-center text-sm font-medium text-muted-foreground">"21:9"</div>
            </AspectRatio>
        </div>
    }
}
// </21-9-aspect-ratio-ultrawide>

// <3-2-aspect-ratio-photography>
fn example_3_2_aspect_ratio_photography() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <AspectRatio ratio={3.0 / 2.0} class="rounded-lg bg-muted">
                <div class="absolute inset-0 flex items-center justify-center text-sm font-medium text-muted-foreground">"3:2"</div>
            </AspectRatio>
        </div>
    }
}
// </3-2-aspect-ratio-photography>

// <4-3-aspect-ratio-traditional>
fn example_4_3_aspect_ratio_traditional() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <AspectRatio ratio={4.0 / 3.0} class="rounded-lg bg-muted">
                <div class="absolute inset-0 flex items-center justify-center text-sm font-medium text-muted-foreground">"4:3"</div>
            </AspectRatio>
        </div>
    }
}
// </4-3-aspect-ratio-traditional>

// <9-16-aspect-ratio-vertical-mobile>
fn example_9_16_aspect_ratio_vertical_mobile() -> impl IntoView {
    view! {
        <div class="w-full max-w-36">
            <AspectRatio ratio={9.0 / 16.0} class="rounded-lg bg-muted">
                <div class="absolute inset-0 flex items-center justify-center text-sm font-medium text-muted-foreground">"9:16"</div>
            </AspectRatio>
        </div>
    }
}
// </9-16-aspect-ratio-vertical-mobile>
