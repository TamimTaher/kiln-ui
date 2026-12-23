use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::circular_slider::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "circular-slider",
    group: "Controls",
    title: "Circular Slider",
    icon: crate::icons::NAV_CIRCULAR,
    summary: "A round knob that fills a ring as it turns, with the value in its center and optional ticks, returning 0 to 359 degrees.",
    intro: "A circular slider is a knob: a ring that fills clockwise from the top as its thumb turns, with room in the middle for the value, a unit or an icon. It returns an angle from 0 to 359 degrees, which you map to your own scale, such as a percentage for a volume knob. For a bare dial with a needle and tick marks, use the Angle Slider. A value people compare against a straight scale reads better on a Slider.",
    file: "src/ui/circular_slider.rs",
    source: include_str!("../ui/circular_slider.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::circular_slider::*;

view! {
    <CircularSlider label="Angle" default_value=45.0>
        <CircularSliderValue suffix="°" />
    </CircularSlider>
}"#,
    a11y: "The thumb has the slider role, takes focus with Tab and reports the angle as its value, and `invalid` as `aria-invalid`. Name it with `label`: without one, a screen reader announces a nameless slider. The value is read as a bare number of degrees, whatever scale you map it to, so put the unit in the name, such as Hue in degrees. The ring is drawn for sight only and is hidden from assistive technology.",
    keys: &[
        ("Arrow Right / Down", "Increases the angle by `step`."),
        ("Arrow Left / Up", "Decreases the angle by `step`."),
        ("Shift + Arrow", "A larger step, landing on a multiple of ten steps."),
        ("Home", "Sets the angle to 0 degrees."),
        ("End", "Sets the angle to 359 degrees, the largest the knob holds."),
    ],
    demos: &[
        ("context", "Context", "This heading knob turns its angle into a compass point, so the center reads NE 45° and changes as the thumb turns. Read the value signal in the center when it shows something calculated from the angle, such as a direction or a percentage."),
        ("controlled", "Controlled", "The angle starts at 45 in a signal, goes in as `value`, and a line under the ring prints it with a degree sign. Hold the angle yourself when a caption, a reset button or a save handler reads it."),
        ("custom_markers", "Custom markers", "`markers` set to 0, 90, 180 and 270 draws four ticks, at the top, right, bottom and left, and each lightens once the ring reaches it. The thumb still moves by `step`, one degree here, so it doesn't stop on the ticks."),
        ("disabled", "Disabled", "`disabled` fades the knob at 45 degrees, ignores the pointer and takes the thumb out of the tab order. For a value that is wrong and must be fixed, keep the knob enabled and mark it invalid instead."),
        ("invalid", "Invalid", "`invalid` turns the filled arc and the thumb's outline to the destructive color and marks the thumb with `aria-invalid`. Keep a text message beside the knob, since a color alone doesn't say what is wrong."),
        ("read_only", "Read only", "`read_only` keeps the knob at 90 degrees and refuses drags and keys, while the thumb stays in the tab order so people can still focus it and hear the value."),
        ("root_provider", "Root provider", "The angle lives in a signal made outside the knob, starting at 45. The line above prints it, and the Set to 90 button sets it."),
        ("size", "Size", "`size` is the diameter in pixels, 180 here against the default of 100. The ring grows with it while the thumb keeps its size. Use a large knob when it is the main control on the screen."),
        ("step", "Step", "`step` is 60, so dragging and the arrow keys move in 60 degree jumps from a start of 120, and `markers_at_steps` puts a tick on each stop from 0 to 300."),
        ("thickness", "Thickness", "`thickness` sets the ring's width in pixels, 12 here against the default of 6, for a knob that reads from across a room."),
        ("with_label", "With label", "A CircularSliderLabel over the value in the middle names what the knob sets, Volume here."),
        ("with_markers", "With markers", "Ticks every 30 degrees from `markers`, like the hours on a clock face."),
        ("with_value", "With value", "The knob maps its angle to a percentage in the middle, with a prefix-free value and a % suffix."),
    ],
    demo_source: include_str!("circular_slider.rs"),
    render,
    api: &[
        (
            "CircularSlider",
            &[
                ("default_value", "f64", "0", "The angle at the start."),
                ("value", "Option<RwSignal<f64>>", "None", "The angle, when you keep it."),
                ("on_value_change", "Option<Callback<f64>>", "None", "Runs with each new angle."),
                ("step", "f64", "1", "Degrees per step."),
                ("size", "f64", "100", "The diameter in pixels."),
                ("thickness", "f64", "6", "The ring's width in pixels."),
                ("markers", "&'static [f64]", "&[]", "Ticks at these angles."),
                ("markers_at_steps", "bool", "false", "A tick on every step."),
                ("disabled", "MaybeProp<bool>", "false", "Faded, no drag, no focus."),
                ("invalid", "MaybeProp<bool>", "false", "Red arc and thumb, `aria-invalid`."),
                ("read_only", "bool", "false", "Focusable but fixed."),
                ("label", "Option<String>", "None", "Names the thumb."),
                ("name", "Option<String>", "None", "Posts the angle with a form."),
                ("children", "Option<Children>", "None", "What sits in the middle."),
            ],
        ),
        ("CircularSliderValue", &[("prefix / suffix", "String", "\"\"", "Text around the number.")]),
        ("CircularSliderLabel", &[("children", "Children", "", "A small label over the value.")]),
    ],
};

demos!(
    hero, context, controlled, custom_markers, disabled, invalid, read_only, root_provider, size, step,
    thickness, with_label, with_markers, with_value,
);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <CircularSlider label="Angle" default_value=45.0>
            <CircularSliderValue suffix="°" />
        </CircularSlider>
    }
}
// </hero>

// <context>
fn context() -> impl IntoView {
    let heading = RwSignal::new(45.0);
    let point = move || {
        let names = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
        let a = heading.get();
        format!("{} {a}°", names[(((a + 22.5) / 45.0) as usize) % 8])
    };
    view! {
        <CircularSlider label="Heading in degrees" value=heading>
            <span>{point}</span>
        </CircularSlider>
    }
}
// </context>

// <controlled>
fn controlled() -> impl IntoView {
    let angle = RwSignal::new(45.0);
    view! {
        <div class="flex flex-col items-center gap-3">
            <CircularSlider label="Angle" value=angle>
                <CircularSliderValue suffix="°" />
            </CircularSlider>
            <p class="text-sm text-muted-foreground">"Angle: " {move || angle.get()} "°"</p>
        </div>
    }
}
// </controlled>

// <custom_markers>
fn custom_markers() -> impl IntoView {
    view! {
        <CircularSlider label="Angle" default_value=120.0 markers=&[0.0, 90.0, 180.0, 270.0]>
            <CircularSliderValue suffix="°" />
        </CircularSlider>
    }
}
// </custom_markers>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <CircularSlider label="Angle" default_value=45.0 disabled=true>
            <CircularSliderValue suffix="°" />
        </CircularSlider>
    }
}
// </disabled>

// <invalid>
fn invalid() -> impl IntoView {
    view! {
        <CircularSlider label="Angle" default_value=300.0 invalid=true>
            <CircularSliderValue suffix="°" />
        </CircularSlider>
    }
}
// </invalid>

// <read_only>
fn read_only() -> impl IntoView {
    view! {
        <CircularSlider label="Angle" default_value=90.0 read_only=true>
            <CircularSliderValue suffix="°" />
        </CircularSlider>
    }
}
// </read_only>

// <root_provider>
fn root_provider() -> impl IntoView {
    let angle = RwSignal::new(45.0);
    view! {
        <div class="flex flex-col items-center gap-3">
            <p class="text-sm text-muted-foreground">"Value: " {move || angle.get()}</p>
            <CircularSlider label="Angle" value=angle>
                <CircularSliderValue suffix="°" />
            </CircularSlider>
            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| angle.set(90.0)>"Set to 90"</Button>
        </div>
    }
}
// </root_provider>

// <size>
fn size() -> impl IntoView {
    view! {
        <CircularSlider label="Angle" default_value=45.0 size=180.0>
            <CircularSliderValue suffix="°" />
        </CircularSlider>
    }
}
// </size>

// <step>
fn step() -> impl IntoView {
    view! {
        <CircularSlider label="Angle" default_value=120.0 step=60.0 markers_at_steps=true>
            <CircularSliderValue suffix="°" />
        </CircularSlider>
    }
}
// </step>

// <thickness>
fn thickness() -> impl IntoView {
    view! {
        <CircularSlider label="Angle" default_value=45.0 thickness=12.0>
            <CircularSliderValue suffix="°" />
        </CircularSlider>
    }
}
// </thickness>

// <with_label>
fn with_label() -> impl IntoView {
    view! {
        <CircularSlider label="Volume in degrees" default_value=200.0 size=120.0>
            <CircularSliderLabel>"Volume"</CircularSliderLabel>
            <CircularSliderValue suffix="°" />
        </CircularSlider>
    }
}
// </with_label>

// <with_markers>
fn with_markers() -> impl IntoView {
    let hours: &'static [f64] = &[0.0, 30.0, 60.0, 90.0, 120.0, 150.0, 180.0, 210.0, 240.0, 270.0, 300.0, 330.0];
    view! {
        <CircularSlider label="Angle" default_value=150.0 markers=hours>
            <CircularSliderValue suffix="°" />
        </CircularSlider>
    }
}
// </with_markers>

// <with_value>
fn with_value() -> impl IntoView {
    let angle = RwSignal::new(180.0_f64);
    let percent = move || ((angle.get() / 359.0) * 100.0).round();
    view! {
        <CircularSlider label="Volume in degrees" value=angle>
            <span>{percent} "%"</span>
        </CircularSlider>
    }
}
// </with_value>
