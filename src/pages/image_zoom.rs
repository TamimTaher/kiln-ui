use crate::site::Doc;
use crate::ui::image_zoom::{ImageZoom, InlineImageZoom};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "image-zoom",
    group: "Media",
    title: "Image Zoom",
    icon: crate::icons::NAV_IMAGE_ZOOM,
    summary: "Click a photo, a screenshot or an SVG diagram to see it enlarged over the page, then click or press Escape to return.",
    intro: "Image Zoom lets people click a photo, a screenshot or a diagram to see it enlarged over the page, then click again or press Escape to go back. It suits a product photo, a chart in an article or an architecture diagram that is too detailed at column width. It is a viewer, so nothing is cropped or saved. To let people choose the part of a photo to keep, use an Image Cropper, and for a set of photos people page through, a Carousel.",
    file: "src/ui/image_zoom.rs",
    source: include_str!("../ui/image_zoom.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::image_zoom::ImageZoom;

view! {
    <ImageZoom
        alt="A desk by a window"
        class="max-w-sm rounded-[14px]"
        height=450
        src="https://images.unsplash.com/photo-1497366216548-37526070297c?auto=format&fit=crop&w=800&q=80"
        width=800
    />
}"#,
    a11y: "A click or tap on the image opens a modal dialog, named after the photo's alt, and locks the page behind it from scrolling. For the keyboard, a transparent button lies over the image, named Expand image followed by the alt, and it draws a ring on focus. Focus moves to the Minimize image button in the dialog's corner when it opens, and back to the image when it closes. `alt` is empty unless you set it, which marks the photo as decorative.",
    keys: &[
        ("Tab", "Moves focus to the button over the image, which draws a ring around it."),
        ("Enter", "On the image, opens the enlarged view. On Minimize image, closes it."),
        ("Space", "Does the same as Enter."),
        ("Esc", "While the image is enlarged, closes it and returns to the page."),
    ],
    demos: &[
        ("inline", "Inline magnifier", "Hover the first photo to inspect detail under the pointer. Click, tap, or press Space on either photo to toggle its zoom. Escape resets it."),
        ("high_resolution", "High resolution", "A 480 pixel thumbnail of a mountain range sits on the page, and `zoom_src` points the enlarged view at a 2400 pixel copy of the same photo. Only the thumbnail loads with the page. The large file downloads when someone opens it, so use this for a gallery or a product photo where the detail matters."),
        ("svg", "SVG", "An inline SVG diagram passed as the child instead of `src`. The zoom finds the svg, clones it into the enlarged view and scales it to the window, where it stays sharp at any size. The aria-label on the svg names it, since there is no img to carry an alt. Pick this for diagrams and charts drawn in code rather than shipped as files."),
    ],
    demo_source: include_str!("image_zoom.rs"),
    render,
    api: &[(
        "InlineImageZoom",
        &[
            ("src / alt", "String", "required", "The photo and its equivalent description."),
            ("hover", "bool", "false", "Also magnifies under a mouse or hover-capable pen."),
            ("zoom_scale", "f64", "2.0", "Magnification from 1× to 5×."),
        ],
    ),(
        "ImageZoom",
        &[
            ("src", "Option<String>", "None", "The photo, rendered as an `<img>` when there are no children."),
            ("alt", "String", "\"\"", "Its description; empty marks it decorative."),
            ("width / height", "Option<u32>", "None", "Reserve its space before the file arrives."),
            ("zoom_src", "Option<String>", "None", "A larger file for the enlarged view, fetched when it opens."),
            ("class", "String", "\"\"", "Classes for the image."),
            ("children", "Option<Children>", "None", "An svg or img to enlarge in place of `src`."),
        ],
    )],
};

demos!(hero, inline, high_resolution, svg);

// <inline>
fn inline() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-lg gap-3 sm:grid-cols-2">
            <InlineImageZoom src="/cult-media/glass-mountains.webp" alt="mountain skyline" hover=true />
            <InlineImageZoom src="/cult-media/glass-mountains.webp" alt="snowy mountain ridges" zoom_scale=2.5 />
        </div>
    }
}
// </inline>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <ImageZoom
            alt="A desk by a window"
            class="max-w-sm rounded-[14px]"
            height=450
            src="https://images.unsplash.com/photo-1497366216548-37526070297c?auto=format&fit=crop&w=800&q=80"
            width=800
        />
    }
}
// </hero>

// <high_resolution>
fn high_resolution() -> impl IntoView {
    view! {
        <ImageZoom
            alt="Snowy peaks above a sea of clouds at dusk"
            class="max-w-sm rounded-[14px]"
            height=320
            src="https://images.unsplash.com/photo-1506905925346-21bda4d32df4?auto=format&fit=crop&w=480&q=60"
            width=480
            zoom_src="https://images.unsplash.com/photo-1506905925346-21bda4d32df4?auto=format&fit=crop&w=2400&q=80"
        />
    }
}
// </high_resolution>

// <svg>
fn svg() -> impl IntoView {
    view! {
        <ImageZoom>
            <svg aria-label="Rounded stage with a labeled block" class="h-auto w-full max-w-sm rounded-[14px]" role="img" viewBox="0 0 320 180">
                <rect fill="var(--muted)" height="180" rx="16" width="320" />
                <rect fill="var(--primary)" height="64" rx="10" width="140" x="90" y="58" />
                <text fill="var(--primary-foreground)" font-size="14" text-anchor="middle" x="160" y="96">"Root"</text>
            </svg>
        </ImageZoom>
    }
}
// </svg>
