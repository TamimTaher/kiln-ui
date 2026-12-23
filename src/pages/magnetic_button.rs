use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::magnetic_button::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "magnetic-button",
    group: BUTTONS_SECTION,
    title: "Magnetic Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Leans toward the pointer while it's over it and springs back when it leaves, when a hero call to action should invite the click.",
    intro: "As the pointer moves over the button, the button leans toward it, following it across its face. When the pointer leaves, it springs back into place with a small overshoot. Use it for one call to action on a landing page or a hero, where a little motion earns a second look. Don't use it in forms, toolbars or dense layouts, where a moving target is harder to hit. Each pointer move writes the offset into two CSS variables that translate the button, and a CSS transition makes the release springy, so nothing re-renders while it moves. It stays still on touch screens, while disabled, and under reduced motion.",
    file: "src/ui/magnetic_button.rs",
    source: include_str!("../ui/magnetic_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::magnetic_button::MagneticButton;

view! { <MagneticButton>"Get started"</MagneticButton> }"#,
    a11y: "The movement is visual only: the button is announced and activated as any Button, and focus, Enter and Space work as usual. The pull follows a mouse or a pen, never a touch, and it's off under reduced motion, so the button stays where it was laid out.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[(
        "intensity",
        "Intensity",
        "`intensity` is how strongly the button follows the pointer: Subtle travels a sixth of the pointer's distance from its center, Medium (the default) a third and Strong a half. Keep Strong for a large button with room around it, since it slides well out of its place.",
    )],
    demo_source: include_str!("magnetic_button.rs"),
    render,
    api: &[(
        "MagneticButton",
        &[
            ("intensity", "MagneticIntensity", "Medium", "Subtle, Medium or Strong."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses, and the pull."),
            ("class", "String", "\"\"", "Extra classes."),
            ("--magnetic-button-x / -y", "CSS variable", "0px", "How far the button is pulled, set as the pointer moves."),
        ],
    )],
};

demos!(hero, intensity);

// <hero>
fn hero() -> impl IntoView {
    view! { <MagneticButton class="px-6" size=Size::Xl>"Get started"</MagneticButton> }
}
// </hero>

// <intensity>
fn intensity() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-10">
            <MagneticButton intensity=MagneticIntensity::Subtle variant=Variant::Outline>"Subtle"</MagneticButton>
            <MagneticButton intensity=MagneticIntensity::Medium variant=Variant::Secondary>"Medium"</MagneticButton>
            <MagneticButton intensity=MagneticIntensity::Strong>"Strong"</MagneticButton>
        </div>
    }
}
// </intensity>
