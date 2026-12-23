use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::depth_button::DepthButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "depth-button",
    group: BUTTONS_SECTION,
    title: "Depth Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A button with a solid edge under it that sinks when pressed, like a key on a keyboard, when a press should feel physical.",
    intro: "The face sits a few pixels above a hard edge in a darker shade. Pressing pushes the face down onto it and letting go lets it up again. Use it where pressing should feel like pressing: games, quizzes, playful sign-up pages, a big primary action. It's a Button with a hard shadow for the edge and two short CSS transitions, so it takes any variant and size. The lifted face stays inside the button's own box, so nothing around it shifts. With reduced motion the press is instant.",
    file: "src/ui/depth_button.rs",
    source: include_str!("../ui/depth_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::depth_button::DepthButton;

view! { <DepthButton>"Play"</DepthButton> }"#,
    a11y: "It's announced and pressed as any Button, and it sinks for Enter and Space as it does for a pointer. The edge is a shadow, so it adds nothing for assistive tech to read. A disabled button lies flat.",
    keys: &[("Enter", "Presses the button."), ("Space", "Presses the button.")],
    demos: &[
        ("variants", "Variants", "Each variant gets an edge to match its face: the face's own color, a step toward the page. `edge_color` sets it yourself, here a deep orange under an accent face."),
        ("depth", "Depth", "`depth` is how far the face sits above the edge, in pixels; the default is 4. Two reads as a soft key, eight as an arcade button."),
    ],
    demo_source: include_str!("depth_button.rs"),
    render,
    api: &[(
        "DepthButton",
        &[
            ("depth", "u32", "4", "The face's height above the edge, in pixels."),
            ("edge_color", "Option<String>", "by variant", "The edge's color."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses and lays the face flat."),
        ],
    )],
};

demos!(hero, variants, depth);

// <hero>
fn hero() -> impl IntoView {
    view! { <DepthButton size=Size::Lg>"Press me"</DepthButton> }
}
// </hero>

// <variants>
fn variants() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <DepthButton variant=Variant::Outline>"Outline"</DepthButton>
            <DepthButton variant=Variant::Secondary>"Secondary"</DepthButton>
            <DepthButton variant=Variant::Destructive>"Delete"</DepthButton>
            <DepthButton class="bg-accent! text-white!" edge_color="oklch(0.45 0.15 45)">"Custom"</DepthButton>
        </div>
    }
}
// </variants>

// <depth>
fn depth() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-end justify-center gap-4">
            <DepthButton depth=2>"Soft"</DepthButton>
            <DepthButton depth=8 size=Size::Lg>"Arcade"</DepthButton>
        </div>
    }
}
// </depth>
