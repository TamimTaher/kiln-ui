use crate::site::Doc;
use crate::ui::pixel_image::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "pixel-image",
    group: "Media",
    title: "Pixel Image",
    icon: crate::icons::NAV_PIXEL_IMAGE,
    summary: "An image reveal: the picture arrives as a grid of pieces that fade in at scattered times, gray first, then in color.",
    intro: "Pixel Image reveals a picture as a grid of pieces that fade in at scattered times, gray at first and then in color. The motion is CSS keyframes, with no animation library underneath. Use it once on a page, where the picture is the moment: a hero shot, a portfolio piece, an album cover. A photo that only needs to load is a plain img, and a gallery of reveals mostly competes with itself.",
    file: "src/ui/pixel_image.rs",
    source: include_str!("../ui/pixel_image.rs"),
    depends: &["button"],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::pixel_image::*;

view! { <PixelImage alt="Mountain peaks above a sea of clouds" grid=PixelGrid::G6x4 show_replay_button=true src="/peaks.jpg" /> }"#,
    a11y: "Assistive tech gets the picture as one image: a wrapper with role=\"img\" named by `alt`, while the pieces are copies of it with empty alt text. Write `alt` as you would for any img, saying what the picture shows. Under reduced motion there is no reveal: the picture shows at once, in color, and the Replay button is hidden, since there is nothing to replay. Elsewhere, Replay is a regular button with a visible label.",
    keys: &[],
    demos: &[
        ("grids", "Grids", "The same lake photo in three of the five named grids, columns by rows: 8x8 for a fine mosaic, 3x8 for wide, short pieces and 8x3 for tall, narrow ones. The other two are 6x4, the default, and 4x6. Each has its own Replay button, so you can play them side by side and pick the rhythm that suits your picture."),
        ("color", "Colour", "A misty forest in an 8 by 8 grid with `grayscale_animation` set to false, so the pieces arrive in color and the only motion is the fade. Use it when the gray step would fight the picture, such as a photo that is already muted, or a brand image that has to keep its colors from the first frame."),
        ("custom_grid", "Custom grid", "A Custom grid splits a 16:9 frame into 16 columns and 9 rows, and the timing is stretched for a slower reveal. Each piece fades in over 500ms (`pixel_fade_in_duration`), the start times spread across 2.4 seconds (`max_animation_delay`), and color arrives at 2.6 seconds (`color_reveal_delay`). Pick it for a wide hero image that deserves a longer entrance."),
    ],
    demo_source: include_str!("pixel_image.rs"),
    render,
    api: &[(
        "PixelImage",
        &[
            ("src", "String", "—", "The image's URL."),
            ("alt", "String", "—", "What the picture shows, for assistive tech."),
            ("grid", "PixelGrid", "G6x4", "G6x4, G8x8, G8x3, G4x6, G3x8, or Custom(cols, rows) from 1 to 16 each way."),
            ("grayscale_animation", "bool", "true", "Whether the pieces arrive gray and turn to color."),
            ("color_reveal_delay", "u32", "1300", "When the color arrives, in milliseconds."),
            ("max_animation_delay", "u32", "1200", "The spread of the pieces' start times, in milliseconds."),
            ("pixel_fade_in_duration", "u32", "1000", "How long each piece fades in, in milliseconds."),
            ("show_replay_button", "bool", "false", "A Replay button in the top end corner."),
            ("class", "String", "\"\"", "Extra classes, such as an aspect ratio or a width."),
        ],
    )],
};

demos!(hero, grids, color, custom_grid);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <PixelImage
            alt="Mountain peaks above a sea of clouds"
            grid=PixelGrid::G6x4
            show_replay_button=true
            src="https://images.unsplash.com/photo-1506905925346-21bda4d32df4?w=800&h=800&fit=crop"
        />
    }
}
// </hero>

// <grids>
fn grids() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-xl grid-cols-1 gap-4 sm:grid-cols-3">
            {[(PixelGrid::G8x8, "8x8"), (PixelGrid::G3x8, "3x8"), (PixelGrid::G8x3, "8x3")]
                .map(|(grid, name)| view! {
                    <figure class="flex flex-col gap-2">
                        <PixelImage
                            alt="A lake below forested mountains"
                            grid=grid
                            show_replay_button=true
                            src="https://images.unsplash.com/photo-1501785888041-af3ef285b470?w=600&h=600&fit=crop"
                        />
                        <figcaption class="text-center font-mono text-xs text-muted-foreground">{name}</figcaption>
                    </figure>
                })
                .collect_view()}
        </div>
    }
}
// </grids>

// <color>
fn color() -> impl IntoView {
    view! {
        <PixelImage
            alt="Sunlight through a misty pine forest"
            grayscale_animation=false
            grid=PixelGrid::G8x8
            show_replay_button=true
            src="https://images.unsplash.com/photo-1441974231531-c6227db76b6e?w=800&h=800&fit=crop"
        />
    }
}
// </color>

// <custom_grid>
fn custom_grid() -> impl IntoView {
    view! {
        <PixelImage
            alt="Mountain peaks above a sea of clouds"
            class="aspect-video max-w-xl"
            color_reveal_delay=2600
            grid=PixelGrid::Custom(16, 9)
            max_animation_delay=2400
            pixel_fade_in_duration=500
            show_replay_button=true
            src="https://images.unsplash.com/photo-1506905925346-21bda4d32df4?w=1200&h=675&fit=crop"
        />
    }
}
// </custom_grid>
