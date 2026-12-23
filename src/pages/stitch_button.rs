use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::stitch_button::StitchButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "stitch-button",
    group: BUTTONS_SECTION,
    title: "Stitch Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A line of stitches sewn just inside the button's edge, like a label on denim, that runs around it on hover.",
    intro: "A dashed line follows the button's edge a few pixels in, the way thread follows the edge of a sewn patch. At rest it's a quiet bit of texture; on hover the stitches run around the button, like a sewing machine at work. Use it where a handmade feel fits: shops for clothes, craft and food, a coupon to clip, a badge to collect. The thread is an SVG rectangle with a dashed stroke that stretches to any button size, and the running is a CSS animation that slides the dashes by one stitch, over and over. With reduced motion the stitches stay put.",
    file: "src/ui/stitch_button.rs",
    source: include_str!("../ui/stitch_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::stitch_button::StitchButton;

view! { <StitchButton>"Add to basket"</StitchButton> }"#,
    a11y: "The stitches are decoration and hidden from assistive tech. They sit in the button's padding, clear of the label, at every size. Keyboard focus runs them as hover does, and the focus ring stays outside them.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("variants", "Variants", "The thread takes the label's color by default: light thread on the default button, dark on the outline and secondary ones. `pill` rounds the ends and the stitches with them."),
        ("thread", "Thread Color", "`stitch_color` sets the thread's color, the way contrast stitching sets off a seam. Here orange thread on dark cloth, and a red coupon edge."),
    ],
    demo_source: include_str!("stitch_button.rs"),
    render,
    api: &[(
        "StitchButton",
        &[
            ("stitch_color", "Option<String>", "currentColor", "The thread's color."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("pill", "bool", "false", "Fully rounded ends."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
        ],
    )],
};

demos!(hero, variants, thread);

// <hero>
fn hero() -> impl IntoView {
    view! { <StitchButton class="px-5!" size=Size::Xl>"Add to basket"</StitchButton> }
}
// </hero>

// <variants>
fn variants() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <StitchButton class="px-4!" size=Size::Lg variant=Variant::Outline>"Outline"</StitchButton>
            <StitchButton class="px-4!" size=Size::Lg variant=Variant::Secondary>"Secondary"</StitchButton>
            <StitchButton class="px-5!" pill=true size=Size::Lg>"Pill"</StitchButton>
        </div>
    }
}
// </variants>

// <thread>
fn thread() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <StitchButton class="px-4!" size=Size::Lg stitch_color="#fb923c">"Raw denim"</StitchButton>
            <StitchButton class="px-4!" size=Size::Lg stitch_color="var(--destructive)" variant=Variant::Outline>"Clip coupon"</StitchButton>
        </div>
    }
}
// </thread>
