use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::slider::Slider;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "slider",
    group: "Controls",
    title: "Slider",
    icon: crate::icons::NAV_SLIDER,
    summary: "A track with one or more thumbs for picking a value or a range, like a volume level or a price band in a filter.",
    intro: "A slider picks a number by dragging a thumb along a track, or a range with two thumbs, where the position says more than the digits: volume, brightness, a price band in a search filter. The arrow keys move it one step at a time. When the exact figure matters, such as a quantity or a sum of money, use a Number Input. For an angle, a dial or a knob, see the Angle Slider and the Circular Slider.",
    file: "src/ui/slider.rs",
    source: include_str!("../ui/slider.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::slider::Slider;

view! { <Slider label="Volume" class="mx-auto w-full max-w-xs" default_value=vec![75.0] /> }"#,
    a11y: "Each thumb has the slider role with its value, minimum and maximum, so a screen reader announces it as a slider with its value. A `title` above the track is visible; with no visible label, pass `label`, which goes on every thumb.",
    keys: &[
        ("Arrow Right / Up", "Increases the value by one step. In a right-to-left slider, Arrow Right decreases it."),
        ("Arrow Left / Down", "Decreases the value by one step."),
        ("Page Up / Down", "Increases or decreases the value by `large_step`, 10 unless you set it."),
        ("Shift + Arrow", "Moves by `large_step` too."),
        ("Home", "Sets the value to its minimum, or in a range, to the thumb before it."),
        ("End", "Sets the value to its maximum, or in a range, to the thumb after it."),
    ],
    demos: &[
        ("animated", "Animated", "Click the track to glide to a new value. While dragging, the thumb stretches along the track and follows the pointer."),
        ("animated_range", "Animated range", "Drag either end of the range or click the track to move the nearest thumb."),
        ("animated_vertical", "Animated vertical slider", "The thumb stretches along the vertical track while you drag it."),
        ("range", "Range", "Two thumbs start at 25 and 50 and move in steps of 5, and the filled stretch between them is the selection: a price band, a time window, an age range. Dragging one thumb into the other pushes it along."),
        ("multiple", "Multiple", "Three thumbs at 10, 20 and 70 move in steps of 10, and the fill runs from the first to the last. Use more than two when the track is cut into bands, such as the thresholds between low, medium and high."),
        ("vertical", "Vertical", "Two sliders with `vertical` set and the class h-40, one at 50 and one at 25, fill from the bottom. A vertical slider takes the height it is given. Use it beside something tall, like a mixer channel or a zoom control."),
        ("controlled", "Controlled", "A Temperature slider from 0 to 1 in steps of 0.1 holds two thumbs, at 0.3 and 0.7, in a signal, and the value beside its `title` prints both as they move. Control the value when it shows elsewhere or drives a chart."),
        ("disabled", "Disabled", "`disabled` holds the thumb at 50 and fades the track, and neither dragging nor the arrow keys move it, since the thumb leaves the tab order."),
        ("rtl", "RTL", "One thumb at 75 with `dir` set to `rtl`: the track fills from the right, and the Right arrow lowers the value. Use this on a page in Arabic or Hebrew."),
    ],
    demo_source: include_str!("slider.rs"),
    render,
    api: &[(
        "Slider",
        &[
            ("default_value", "Vec<f64>", "[min]", "One value per thumb at the start."),
            ("value", "Option<RwSignal<Vec<f64>>>", "None", "The values, when you keep them."),
            ("on_value_change", "Option<Callback<Vec<f64>>>", "None", "Runs on every move."),
            ("on_value_commit", "Option<Callback<Vec<f64>>>", "None", "Runs when a drag ends or a key is pressed."),
            ("min / max", "f64", "0 / 100", "The ends of the track."),
            ("step", "f64", "1", "The step the thumbs snap to."),
            ("large_step", "f64", "10", "The step for Page keys and Shift."),
            ("vertical", "bool", "false", "Runs bottom to top."),
            ("animated", "bool", "false", "Glides to track presses and stretches the active thumb."),
            ("disabled", "MaybeProp<bool>", "false", "No dragging, no keys."),
            ("label", "Option<String>", "None", "Names every thumb."),
            ("title", "Option<String>", "None", "A visible label with the values beside it."),
            ("class", "String", "\"\"", "Extra classes."),
        ],
    )],
};

demos!(hero, animated, animated_range, animated_vertical, range, multiple, vertical, controlled, disabled, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! { <Slider label="Volume" class="mx-auto w-full max-w-xs" default_value=vec![75.0] /> }
}
// </hero>

// <range>
fn range() -> impl IntoView {
    view! { <Slider label="Price" class="mx-auto w-full max-w-xs" default_value=vec![25.0, 50.0] step=5.0 /> }
}
// </range>

// <multiple>
fn multiple() -> impl IntoView {
    view! { <Slider label="Thresholds" class="mx-auto w-full max-w-xs" default_value=vec![10.0, 20.0, 70.0] step=10.0 /> }
}
// </multiple>

// <vertical>
fn vertical() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-xs items-center justify-center gap-6">
            <Slider label="Bass" class="h-40" vertical=true default_value=vec![50.0] />
            <Slider label="Treble" class="h-40" vertical=true default_value=vec![25.0] />
        </div>
    }
}
// </vertical>

// <controlled>
fn controlled() -> impl IntoView {
    let temperature = RwSignal::new(vec![0.3, 0.7]);
    view! {
        <Slider
            class="mx-auto w-full max-w-xs"
            title="Temperature"
            label="Temperature"
            value=temperature
            min=0.0
            max=1.0
            step=0.1
        />
    }
}
// </controlled>

// <disabled>
fn disabled() -> impl IntoView {
    view! { <Slider label="Volume" class="mx-auto w-full max-w-xs" default_value=vec![50.0] disabled=true /> }
}
// </disabled>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <div dir="rtl" lang=lang.code() class="mx-auto w-full max-w-xs">
            <Slider label=lang.text("الصوت", "עוצמת הקול") title=lang.text("الصوت", "עוצמת הקול") default_value=vec![75.0] />
        </div>
    }
}
// </rtl>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <Slider animated=true title="Playback volume" default_value=vec![35.0] class="max-w-xs" />
    }
}
// </animated>

// <animated_range>
fn animated_range() -> impl IntoView {
    view! { <Slider animated=true title="Price range" class="max-w-xs" default_value=vec![25.0, 60.0] step=5.0 /> }
}
// </animated_range>

// <animated_vertical>
fn animated_vertical() -> impl IntoView {
    view! { <Slider animated=true vertical=true label="Animated brightness" class="h-40" default_value=vec![55.0] /> }
}
// </animated_vertical>
