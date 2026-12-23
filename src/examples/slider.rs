//! Examples of Slider: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, MINUS, PLUS, SUN, VOLUME_2};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use crate::ui::slider::Slider;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "slider",
    title: "Slider",
    summary: "Thumbs on a track: one value or a range, with labels, marks and readouts, upright, restyled, and wired to buttons, a field and a live preview.",
    examples: &[
        ("basic-range-slider", "Basic Range Slider", "Range", "Two thumbs on one track, with the stretch between them filled."),
        ("slider-brightness-control", "Brightness Control", "Settings", "A brightness setting with a sun before its label, an amber fill, and the percentage at the end of the row."),
        ("colored-slider", "Colored Slider", "Styled", "A slider in the success color: the fill, and the thumb's border."),
        ("slider-height-selector", "Height Selector", "Vertical", "An upright slider for a height in centimeters, with the reading under it."),
        ("large-thick-slider", "Large/Thick Slider", "Styled", "A thicker track and a larger thumb, for touch or for emphasis."),
        ("slider-minimal-style", "Minimal Style", "Styled", "An outlined track with no fill color of its own, and a thumb with a heavier border."),
        ("slider-percentage-range", "Percentage Range", "Range", "A range in steps of five, with the ends of the scale written under the track."),
        ("price-range-slider", "Price Range Slider", "Range", "A lowest and a highest price on a scale to a thousand dollars, with both written under the track."),
        ("slider-range-with-constraints", "Range with Constraints", "Range", "A range whose thumbs are kept at least ten apart: a change that would bring them closer is refused."),
        ("slider-range-with-value-display", "Range with Value Display", "Range", "Two thumbs, with the span they mark written beside the label."),
        ("simple-slider", "Simple Slider", "Standard", "One thumb on a track and nothing else. `label` names it for screen readers."),
        ("slider-with-label", "Slider with Label", "Standard", "A label above the track and no number."),
        ("slider-with-min-max-labels", "Slider with Min/Max Labels", "Standard", "The ends of the scale written under the ends of the track."),
        ("slider-with-step-indicators", "Slider with Step Indicators", "Standard", "A slider that moves in steps of 25, with each stop numbered under the track."),
        ("slider-with-value-display", "Slider with Value Display", "Standard", "The value beside the label, changing as the thumb moves."),
        ("slider-speed-control", "Speed Control", "Settings", "Four named speeds in place of numbers, with the names under the track."),
        ("slider-synced-with-input-field", "Synced with Input Field", "Interactive", "A slider and a number field that hold the same value. Drag one or type in the other."),
        ("slider-temperature-control", "Temperature Control", "Settings", "A thermostat from 16 to 30 degrees on a track that runs from a cool color to a hot one."),
        ("slider-vertical-range", "Vertical Range", "Vertical", "An upright range with two thumbs, and its two values stacked under it."),
        ("slider-vertical-with-indicators", "Vertical with Indicators", "Vertical", "An upright slider in steps of 25, with a word beside each stop."),
        ("slider-vertical-with-labels", "Vertical with Labels", "Vertical", "An upright slider with the scale down one side and the reading on the other."),
        ("slider-volume-control", "Volume Control", "Settings", "A volume setting with a speaker before its label and the percentage at the end of the row."),
        ("slider-volume-control-style", "Volume Control Style", "Vertical", "An upright volume fader, with its label above and its percentage below."),
        ("slider-with-gradient-track", "With Gradient Track", "Styled", "A track painted from a cool color to a hot one, with a clear fill so the whole gradient shows."),
        ("slider-with-increment-decrement-buttons", "With Increment/Decrement Buttons", "Interactive", "A slider between a minus and a plus button that each move it by ten."),
        ("slider-with-live-preview", "With Live Preview", "Interactive", "A slider for a corner radius, with a box under it that takes the radius as you drag."),
        ("slider-with-preset-values", "With Preset Values", "Interactive", "Five buttons under the track that jump straight to a value."),
        ("slider-with-reset-button", "With Reset Button", "Interactive", "The value and a Reset button beside the label. Reset puts it back to where it started."),
        ("slider-with-tooltip", "With Tooltip", "Styled", "A bubble above the thumb that stays visible and follows it, showing the value."),
    ],
    source: include_str!("slider.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "basic-range-slider" => basic_range_slider().into_any(),
        "slider-brightness-control" => slider_brightness_control().into_any(),
        "colored-slider" => colored_slider().into_any(),
        "slider-height-selector" => slider_height_selector().into_any(),
        "large-thick-slider" => large_thick_slider().into_any(),
        "slider-minimal-style" => slider_minimal_style().into_any(),
        "slider-percentage-range" => slider_percentage_range().into_any(),
        "price-range-slider" => price_range_slider().into_any(),
        "slider-range-with-constraints" => slider_range_with_constraints().into_any(),
        "slider-range-with-value-display" => slider_range_with_value_display().into_any(),
        "simple-slider" => simple_slider().into_any(),
        "slider-with-label" => slider_with_label().into_any(),
        "slider-with-min-max-labels" => slider_with_min_max_labels().into_any(),
        "slider-with-step-indicators" => slider_with_step_indicators().into_any(),
        "slider-with-value-display" => slider_with_value_display().into_any(),
        "slider-speed-control" => slider_speed_control().into_any(),
        "slider-synced-with-input-field" => slider_synced_with_input_field().into_any(),
        "slider-temperature-control" => slider_temperature_control().into_any(),
        "slider-vertical-range" => slider_vertical_range().into_any(),
        "slider-vertical-with-indicators" => slider_vertical_with_indicators().into_any(),
        "slider-vertical-with-labels" => slider_vertical_with_labels().into_any(),
        "slider-volume-control" => slider_volume_control().into_any(),
        "slider-volume-control-style" => slider_volume_control_style().into_any(),
        "slider-with-gradient-track" => slider_with_gradient_track().into_any(),
        "slider-with-increment-decrement-buttons" => slider_with_increment_decrement_buttons().into_any(),
        "slider-with-live-preview" => slider_with_live_preview().into_any(),
        "slider-with-preset-values" => slider_with_preset_values().into_any(),
        "slider-with-reset-button" => slider_with_reset_button().into_any(),
        "slider-with-tooltip" => slider_with_tooltip().into_any(),
        _ => ().into_any(),
    }
}

// <basic-range-slider>
fn basic_range_slider() -> impl IntoView {
    view! {
        <Slider label="Select Range" title="Select Range" class="w-full max-w-xs" default_value=vec![25.0, 75.0] />
    }
}
// </basic-range-slider>

// <slider-brightness-control>
fn slider_brightness_control() -> impl IntoView {
    let level: RwSignal<Vec<f64>> = RwSignal::new(vec![80.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                <span class="flex items-center gap-2 [&_svg]:size-4"><Icon d=SUN />"Brightness"</span>
                <span class="font-normal tabular-nums text-muted-foreground">{move || format!("{}%", level.get()[0])}</span>
            </p>
            <Slider label="Brightness" value=level class="[&_[class*=bg-primary]]:bg-warning" />
        </div>
    }
}
// </slider-brightness-control>

// <colored-slider>
fn colored_slider() -> impl IntoView {
    let rate: RwSignal<Vec<f64>> = RwSignal::new(vec![60.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Success Rate"
                <span class="font-normal tabular-nums text-muted-foreground">{move || format!("{}%", rate.get()[0])}</span>
            </p>
            <Slider label="Success Rate" value=rate class="[&_[class*=bg-primary]]:bg-success [&_[data-slot=slider-thumb]]:border-success" />
        </div>
    }
}
// </colored-slider>

// <slider-height-selector>
fn slider_height_selector() -> impl IntoView {
    let height: RwSignal<Vec<f64>> = RwSignal::new(vec![170.0]);
    view! {
        <div class="flex h-64 flex-col items-center gap-3">
            <span class="text-sm font-medium">"Height"</span>
            <Slider label="Height" vertical=true value=height min=100.0 max=250.0 />
            <span class="text-sm tabular-nums text-muted-foreground">{move || format!("{} cm", height.get()[0])}</span>
        </div>
    }
}
// </slider-height-selector>

// <large-thick-slider>
fn large_thick_slider() -> impl IntoView {
    let volume: RwSignal<Vec<f64>> = RwSignal::new(vec![55.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Volume"
                <span class="font-normal tabular-nums text-muted-foreground">{move || format!("{}%", volume.get()[0])}</span>
            </p>
            <Slider label="Volume" value=volume class="[&_[class*=bg-muted]]:h-3! [&_[data-slot=slider-thumb]]:size-5" />
        </div>
    }
}
// </large-thick-slider>

// <slider-minimal-style>
fn slider_minimal_style() -> impl IntoView {
    let strength: RwSignal<Vec<f64>> = RwSignal::new(vec![40.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Intensity"
                <span class="font-normal tabular-nums text-muted-foreground">{move || format!("{}", strength.get()[0])}</span>
            </p>
            <Slider label="Intensity" value=strength class="[&_[class*=bg-muted]]:border [&_[class*=bg-muted]]:border-border [&_[class*=bg-muted]]:bg-transparent [&_[class*=bg-muted]]:h-2! [&_[class*=bg-primary]]:bg-foreground/20 [&_[data-slot=slider-thumb]]:border-2 [&_[data-slot=slider-thumb]]:border-foreground" />
        </div>
    }
}
// </slider-minimal-style>

// <slider-percentage-range>
fn slider_percentage_range() -> impl IntoView {
    let range: RwSignal<Vec<f64>> = RwSignal::new(vec![10.0, 90.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Range"
                <span class="font-normal tabular-nums text-muted-foreground">{move || range.with(|range| format!("{}% to {}%", range[0], range[1]))}</span>
            </p>
            <Slider label="Percentage range" value=range step=5.0 />
            <p class="flex justify-between text-xs text-muted-foreground"><span>"0%"</span><span>"100%"</span></p>
        </div>
    }
}
// </slider-percentage-range>

// <price-range-slider>
fn price_range_slider() -> impl IntoView {
    let price: RwSignal<Vec<f64>> = RwSignal::new(vec![200.0, 800.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <span class="text-sm font-medium">"Price Range"</span>
            <Slider label="Price range" value=price max=1000.0 step=10.0 />
            <p class="flex justify-between text-sm tabular-nums text-muted-foreground">
                <span>{move || format!("${}", price.get()[0])}</span>
                <span>{move || format!("${}", price.get()[1])}</span>
            </p>
        </div>
    }
}
// </price-range-slider>

// <slider-range-with-constraints>
fn slider_range_with_constraints() -> impl IntoView {
    let range: RwSignal<Vec<f64>> = RwSignal::new(vec![20.0, 60.0]);
    // A move that brings the thumbs closer than 10 is undone.
    let allowed = StoredValue::new(range.get_untracked());
    Effect::new(move |_| {
        let now = range.get();
        if now[1] - now[0] < 10.0 {
            range.set(allowed.get_value());
        } else {
            allowed.set_value(now);
        }
    });
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Constrained Range"
                <span class="font-normal tabular-nums text-muted-foreground">{move || range.with(|range| format!("{} to {}", range[0], range[1]))}</span>
            </p>
            <Slider label="Constrained range" value=range />
            <p class="text-xs text-muted-foreground">"The thumbs stay at least 10 apart."</p>
        </div>
    }
}
// </slider-range-with-constraints>

// <slider-range-with-value-display>
fn slider_range_with_value_display() -> impl IntoView {
    let range: RwSignal<Vec<f64>> = RwSignal::new(vec![30.0, 70.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Range"
                <span class="font-normal tabular-nums text-muted-foreground">{move || range.with(|range| format!("{} to {}", range[0], range[1]))}</span>
            </p>
            <Slider label="Range" value=range />
        </div>
    }
}
// </slider-range-with-value-display>

// <simple-slider>
fn simple_slider() -> impl IntoView {
    view! {
        <Slider label="Value" class="w-full max-w-xs" default_value=vec![50.0] />
    }
}
// </simple-slider>

// <slider-with-label>
fn slider_with_label() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <span class="text-sm font-medium">"Volume"</span>
            <Slider label="Volume" default_value=vec![30.0] />
        </div>
    }
}
// </slider-with-label>

// <slider-with-min-max-labels>
fn slider_with_min_max_labels() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <span class="text-sm font-medium">"Size"</span>
            <Slider label="Size" default_value=vec![50.0] />
            <p class="flex justify-between text-xs text-muted-foreground"><span>"0"</span><span>"100"</span></p>
        </div>
    }
}
// </slider-with-min-max-labels>

// <slider-with-step-indicators>
fn slider_with_step_indicators() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <span class="text-sm font-medium">"Level"</span>
            <Slider label="Level" default_value=vec![50.0] step=25.0 />
            <p class="flex justify-between text-xs tabular-nums text-muted-foreground">
                {[0, 25, 50, 75, 100].map(|stop| view! { <span>{stop}</span> }).collect_view()}
            </p>
        </div>
    }
}
// </slider-with-step-indicators>

// <slider-with-value-display>
fn slider_with_value_display() -> impl IntoView {
    let quality: RwSignal<Vec<f64>> = RwSignal::new(vec![65.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Quality"
                <span class="font-normal tabular-nums text-muted-foreground">{move || format!("{}%", quality.get()[0])}</span>
            </p>
            <Slider label="Quality" value=quality />
        </div>
    }
}
// </slider-with-value-display>

// <slider-speed-control>
fn slider_speed_control() -> impl IntoView {
    let speed: RwSignal<Vec<f64>> = RwSignal::new(vec![1.0]);
    let names = ["Slow", "Normal", "Fast", "Very Fast"];
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Speed"
                <span class="font-normal text-muted-foreground">{move || names[speed.get()[0] as usize]}</span>
            </p>
            <Slider label="Speed" value=speed max=3.0 />
            <p class="flex justify-between text-xs text-muted-foreground">
                {names.map(|name| view! { <span>{name}</span> }).collect_view()}
            </p>
        </div>
    }
}
// </slider-speed-control>

// <slider-synced-with-input-field>
fn slider_synced_with_input_field() -> impl IntoView {
    let value: RwSignal<Vec<f64>> = RwSignal::new(vec![50.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <span class="text-sm font-medium">"Value"</span>
            <div class="flex items-center gap-3">
                <Slider label="Value" value=value />
                <Input
                    class="w-20 tabular-nums"
                    attr:r#type="number"
                    attr:aria-label="Value"
                    attr:min="0"
                    attr:max="100"
                    prop:value=move || value.get()[0].to_string()
                    on:input=move |ev| {
                        if let Ok(typed) = event_target_value(&ev).parse::<f64>() {
                            value.set(vec![typed.clamp(0.0, 100.0)]);
                        }
                    }
                />
            </div>
        </div>
    }
}
// </slider-synced-with-input-field>

// <slider-temperature-control>
fn slider_temperature_control() -> impl IntoView {
    let degrees: RwSignal<Vec<f64>> = RwSignal::new(vec![22.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Temperature"
                <span class="font-normal tabular-nums text-muted-foreground">{move || format!("{}°C", degrees.get()[0])}</span>
            </p>
            <Slider label="Temperature" value=degrees min=16.0 max=30.0 class="[&_[class*=bg-muted]]:bg-linear-to-r [&_[class*=bg-muted]]:from-blue-500 [&_[class*=bg-muted]]:to-red-500 [&_[class*=bg-primary]]:bg-transparent" />
            <p class="flex justify-between text-xs text-muted-foreground"><span>"16°C"</span><span>"30°C"</span></p>
        </div>
    }
}
// </slider-temperature-control>

// <slider-vertical-range>
fn slider_vertical_range() -> impl IntoView {
    let range: RwSignal<Vec<f64>> = RwSignal::new(vec![30.0, 70.0]);
    view! {
        <div class="flex h-64 flex-col items-center gap-3">
            <span class="text-sm font-medium">"Range"</span>
            <Slider label="Range" vertical=true value=range />
            <span class="flex flex-col items-center text-sm tabular-nums text-muted-foreground">
                <span>{move || range.get()[1]}</span>
                <span>{move || range.get()[0]}</span>
            </span>
        </div>
    }
}
// </slider-vertical-range>

// <slider-vertical-with-indicators>
fn slider_vertical_with_indicators() -> impl IntoView {
    view! {
        <div class="flex h-56 items-stretch gap-3">
            <Slider label="Intensity" vertical=true default_value=vec![50.0] step=25.0 />
            <div class="flex flex-col justify-between text-xs text-muted-foreground">
                {["Max", "High", "Med", "Low", "Min"].map(|name| view! { <span>{name}</span> }).collect_view()}
            </div>
        </div>
    }
}
// </slider-vertical-with-indicators>

// <slider-vertical-with-labels>
fn slider_vertical_with_labels() -> impl IntoView {
    let level: RwSignal<Vec<f64>> = RwSignal::new(vec![50.0]);
    view! {
        <div class="flex h-56 items-stretch gap-3">
            <span class="self-center text-sm font-medium tabular-nums">{move || level.get()[0]}</span>
            <Slider label="Level" vertical=true value=level />
            <div class="flex flex-col justify-between text-xs tabular-nums text-muted-foreground">
                {[100, 75, 50, 25, 0].map(|mark| view! { <span>{mark}</span> }).collect_view()}
            </div>
        </div>
    }
}
// </slider-vertical-with-labels>

// <slider-volume-control>
fn slider_volume_control() -> impl IntoView {
    let volume: RwSignal<Vec<f64>> = RwSignal::new(vec![65.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                <span class="flex items-center gap-2 [&_svg]:size-4"><Icon d=VOLUME_2 />"Volume"</span>
                <span class="font-normal tabular-nums text-muted-foreground">{move || format!("{}%", volume.get()[0])}</span>
            </p>
            <Slider label="Volume" value=volume />
        </div>
    }
}
// </slider-volume-control>

// <slider-volume-control-style>
fn slider_volume_control_style() -> impl IntoView {
    let volume: RwSignal<Vec<f64>> = RwSignal::new(vec![60.0]);
    view! {
        <div class="flex h-64 flex-col items-center gap-3">
            <span class="text-sm font-medium">"Volume"</span>
            <Slider label="Volume" vertical=true value=volume />
            <span class="text-sm tabular-nums text-muted-foreground">{move || format!("{}%", volume.get()[0])}</span>
        </div>
    }
}
// </slider-volume-control-style>

// <slider-with-gradient-track>
fn slider_with_gradient_track() -> impl IntoView {
    let heat: RwSignal<Vec<f64>> = RwSignal::new(vec![70.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Heat"
                <span class="font-normal tabular-nums text-muted-foreground">{move || format!("{}°", heat.get()[0])}</span>
            </p>
            <Slider label="Heat" value=heat class="[&_[class*=bg-muted]]:bg-linear-to-r [&_[class*=bg-muted]]:from-sky-400 [&_[class*=bg-muted]]:via-amber-400 [&_[class*=bg-muted]]:to-red-500 [&_[class*=bg-muted]]:h-2! [&_[class*=bg-primary]]:bg-transparent" />
        </div>
    }
}
// </slider-with-gradient-track>

// <slider-with-increment-decrement-buttons>
fn slider_with_increment_decrement_buttons() -> impl IntoView {
    let amount: RwSignal<Vec<f64>> = RwSignal::new(vec![50.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Quantity"
                <span class="font-normal tabular-nums text-muted-foreground">{move || amount.get()[0]}</span>
            </p>
            <div class="flex items-center gap-3">
                <Button variant=Variant::Outline size=Size::IconSm attr:aria-label="Decrease by 10" on:click=move |_| amount.update(|amount| amount[0] = (amount[0] - 10.0).max(0.0))>
                    <Icon d=MINUS />
                </Button>
                <Slider label="Quantity" value=amount />
                <Button variant=Variant::Outline size=Size::IconSm attr:aria-label="Increase by 10" on:click=move |_| amount.update(|amount| amount[0] = (amount[0] + 10.0).min(100.0))>
                    <Icon d=PLUS />
                </Button>
            </div>
        </div>
    }
}
// </slider-with-increment-decrement-buttons>

// <slider-with-live-preview>
fn slider_with_live_preview() -> impl IntoView {
    let radius: RwSignal<Vec<f64>> = RwSignal::new(vec![50.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Border Radius"
                <span class="font-normal tabular-nums text-muted-foreground">{move || format!("{}px", radius.get()[0])}</span>
            </p>
            <Slider label="Border radius" value=radius max=50.0 />
            <div class="mx-auto size-24 bg-primary" style:border-radius=move || format!("{}px", radius.get()[0])></div>
        </div>
    }
}
// </slider-with-live-preview>

// <slider-with-preset-values>
fn slider_with_preset_values() -> impl IntoView {
    let level: RwSignal<Vec<f64>> = RwSignal::new(vec![50.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Level"
                <span class="font-normal tabular-nums text-muted-foreground">{move || level.get()[0]}</span>
            </p>
            <Slider label="Level" value=level />
            <div class="flex justify-between gap-1">
                {[0.0, 25.0, 50.0, 75.0, 100.0]
                    .map(|preset| view! {
                        <Button variant=Variant::Outline size=Size::Xs class="tabular-nums" on:click=move |_| level.set(vec![preset])>{preset}</Button>
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
// </slider-with-preset-values>

// <slider-with-reset-button>
fn slider_with_reset_button() -> impl IntoView {
    let value: RwSignal<Vec<f64>> = RwSignal::new(vec![50.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <p class="flex items-center justify-between gap-2 text-sm font-medium">
                "Adjustment"
                <span class="flex items-center gap-2">
                    <span class="font-normal tabular-nums text-muted-foreground">{move || value.get()[0]}</span>
                    <Button variant=Variant::Ghost size=Size::Xs on:click=move |_| value.set(vec![50.0])>"Reset"</Button>
                </span>
            </p>
            <Slider label="Adjustment" value=value />
        </div>
    }
}
// </slider-with-reset-button>

// <slider-with-tooltip>
fn slider_with_tooltip() -> impl IntoView {
    let progress: RwSignal<Vec<f64>> = RwSignal::new(vec![45.0]);
    view! {
        <div class="relative w-full max-w-xs pt-9">
            <span
                aria-hidden="true"
                class="pointer-events-none absolute top-0 -translate-x-1/2 rounded-md bg-foreground px-2 py-1 text-xs tabular-nums text-background"
                style:left=move || format!("{}%", progress.get()[0])
            >
                {move || format!("{}%", progress.get()[0])}
            </span>
            <Slider label="Progress" value=progress />
        </div>
    }
}
// </slider-with-tooltip>
