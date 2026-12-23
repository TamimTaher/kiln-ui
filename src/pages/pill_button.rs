use crate::icons::{ARROW_RIGHT, DOWNLOAD, PLUS};
use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::pill_button::PillButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "pill-button",
    group: BUTTONS_SECTION,
    title: "Pill Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A pill with its icon in a filled circle at the end; on hover the circle grows to fill the whole pill.",
    intro: "The button is a rounded pill with a label and, at its end, an icon sitting in a small filled circle. Hovering grows that circle until it covers the pill, the label changes color to stay readable on it, and the icon turns an eighth, so an up-right arrow ends up pointing ahead. Use it for the link-like call to action in a hero or a card: learn more, view the case study, get the app. It's a Button with a circle scaled by one CSS transition. With reduced motion the fill is instant.",
    file: "src/ui/pill_button.rs",
    source: include_str!("../ui/pill_button.rs"),
    depends: &["button"],
    extra_files: &[
        ("src/icons.rs", include_str!("../icons.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::pill_button::PillButton;

view! { <PillButton>"Learn more"</PillButton> }"#,
    a11y: "The circle and its icon are decoration and hidden from assistive tech, so the label has to say what the button does on its own. The label takes the primary foreground color when the fill is behind it, the same pair the default Button uses. Keyboard focus fills the pill as hover does.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("icons", "Icons", "`icon` takes any path from `icons`. It turns 45 degrees on hover, which suits arrows and a plus; pick icons that still read at an angle."),
        ("sizes", "Sizes and Variants", "The circle stays the same size and the pill grows around it. The fill covers pills up to about 15rem wide. The variant is the Button's own: Outline by default."),
    ],
    demo_source: include_str!("pill_button.rs"),
    render,
    api: &[(
        "PillButton",
        &[
            ("icon", "&'static str", "ARROW_UP_RIGHT", "The icon in the circle."),
            ("variant", "Variant", "Outline", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
            ("children", "Children", "required", "The label."),
        ],
    )],
};

demos!(hero, icons, sizes);

// <hero>
fn hero() -> impl IntoView {
    view! { <PillButton size=Size::Lg>"Learn more"</PillButton> }
}
// </hero>

// <icons>
fn icons() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <PillButton icon=ARROW_RIGHT>"Continue"</PillButton>
            <PillButton icon=PLUS>"New project"</PillButton>
            <PillButton icon=DOWNLOAD>"Get the app"</PillButton>
        </div>
    }
}
// </icons>

// <sizes>
fn sizes() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <PillButton variant=Variant::Secondary>"Secondary"</PillButton>
            <PillButton size=Size::Lg>"Large"</PillButton>
            <PillButton size=Size::Xl variant=Variant::Ghost>"Extra large"</PillButton>
        </div>
    }
}
// </sizes>
