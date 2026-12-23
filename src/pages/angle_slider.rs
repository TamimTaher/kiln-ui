use crate::site::Doc;
use crate::ui::angle_slider::AngleSlider;
use crate::ui::button::{Button, Size, Variant};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "angle-slider",
    group: "Controls",
    title: "Angle Slider",
    icon: crate::icons::NAV_ANGLE,
    summary: "A round dial with one thumb for an angle from 0 to 359 degrees, like a rotation, a compass heading or a gradient's direction.",
    intro: "An angle slider is a round dial with one thumb that sets an angle in degrees, from 0 at the top, clockwise to 359: the rotation of an image or a layer, a compass heading, the direction of a gradient. Drag the thumb, or press anywhere on the dial to move it there. For a value on a straight scale, such as volume or a price, use a Slider. A Circular Slider is a round track with a start and an end, for a timer or a gauge.",
    file: "src/ui/angle_slider.rs",
    source: include_str!("../ui/angle_slider.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::angle_slider::AngleSlider;

view! {
    <AngleSlider label="Rotation" markers=&[0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] />
}"#,
    a11y: "The thumb has the slider role, takes focus with Tab and reports its angle as its value, named by `label`, or by `aria_label` when no label shows. Clicking the label moves focus to the thumb. The thumb's value text adds a degree sign, so a screen reader reads 45° with its unit. The arrow keys stop at 0 and 359 instead of wrapping round, and only a drag crosses the top.",
    keys: &[
        ("Arrow Right / Down", "Increases the angle by `step`."),
        ("Arrow Left / Up", "Decreases the angle by `step`."),
        ("Shift + Arrow", "A larger step, landing on a multiple of ten steps."),
        ("Home", "Sets the angle to 0 degrees."),
        ("End", "Sets the angle to 359 degrees, the largest the dial holds."),
    ],
    demos: &[
        ("context", "Context", "The readout under the dial is written by `value_text`, so it shows 0° and follows the thumb, in a format of your own instead of the default 0deg. The label stays Rotation, since it names the thumb."),
        ("controlled", "Controlled", "The angle starts at 45 in a signal: `value` passes it in, and the dial writes each new angle back. Control the dial when something else shows or uses the same angle, such as a preview that turns with it."),
        ("disabled", "Disabled", "The dial is set to 45 with `default_value` and has `disabled` on it, so it fades, a drag does nothing and the thumb leaves the tab order. Say why it is locked in the label or beside it."),
        ("root_provider", "Root provider", "The angle lives in a signal made outside the dial, so a Set to 90 button below it can set the angle. Use it when a control outside the slider has to read or set the angle."),
        ("step", "Step", "`step` is 15, and the label says so. Dragging and the arrow keys move the thumb in 15 degree jumps, while the markers stay on every 45 degrees. Use a coarse step for a compass or a rotation people think of in chunks."),
    ],
    demo_source: include_str!("angle_slider.rs"),
    render,
    api: &[(
        "AngleSlider",
        &[
            ("default_value", "f64", "0", "The angle at the start."),
            ("value", "Option<RwSignal<f64>>", "None", "The angle, when you keep it."),
            ("on_value_change", "Option<Callback<f64>>", "None", "Runs with each new angle."),
            ("step", "f64", "1", "Degrees per step."),
            ("markers", "&'static [f64]", "&[]", "Ticks at these angles."),
            ("disabled", "MaybeProp<bool>", "false", "Faded, no drag, no focus."),
            ("label", "Option<String>", "None", "A visible label that names the thumb."),
            ("aria_label", "Option<String>", "None", "Names the thumb without a visible label."),
            ("show_value", "bool", "true", "The readout under the dial."),
            ("value_text", "Option<Callback<f64, String>>", "None", "Writes the readout yourself."),
        ],
    )],
};

demos!(hero, context, controlled, disabled, root_provider, step);

const MARKERS: &[f64] = &[0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0];

// <hero>
fn hero() -> impl IntoView {
    view! { <AngleSlider label="Rotation" markers=MARKERS /> }
}
// </hero>

// <context>
fn context() -> impl IntoView {
    view! { <AngleSlider label="Rotation" markers=MARKERS value_text=|angle: f64| format!("{angle}°") /> }
}
// </context>

// <controlled>
fn controlled() -> impl IntoView {
    let angle = RwSignal::new(45.0);
    view! {
        <div class="flex flex-col items-center gap-3">
            <AngleSlider label="Rotation" markers=MARKERS value=angle show_value=false />
            <div class="size-12 rounded-md bg-primary/80" style=move || format!("rotate: {}deg", angle.get()) />
        </div>
    }
}
// </controlled>

// <disabled>
fn disabled() -> impl IntoView {
    view! { <AngleSlider label="Rotation (locked)" markers=MARKERS default_value=45.0 disabled=true /> }
}
// </disabled>

// <root_provider>
fn root_provider() -> impl IntoView {
    let angle = RwSignal::new(0.0);
    view! {
        <div class="flex flex-col items-center gap-3">
            <AngleSlider label="Rotation" markers=MARKERS value=angle />
            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| angle.set(90.0)>"Set to 90"</Button>
        </div>
    }
}
// </root_provider>

// <step>
fn step() -> impl IntoView {
    view! { <AngleSlider label="Rotation (15° steps)" markers=MARKERS step=15.0 /> }
}
// </step>
