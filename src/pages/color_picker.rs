use crate::icons::SPARKLE;
use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::color_picker::*;
use crate::ui::field::*;
use crate::ui::icon::Icon;
use crate::ui::input_group::{InputGroup, InputGroupAddon};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "color-picker",
    group: "Inputs",
    title: "Color Picker",
    icon: crate::icons::NAV_PIPETTE,
    summary: "A hex field with a swatch, and a popover with a color area, hue and opacity sliders and presets.",
    intro: "A color picker holds one color. People drag across a color area and channel sliders to find it or type in a known hex code, and a row of preset swatches covers a fixed palette. The parts share the picker's state, so they compose into a hex field with a popover, an always-open panel or a row of brand colors. If people only paste hex codes and never need to see the color, a plain Input is enough.",
    file: "src/ui/color_picker.rs",
    source: include_str!("../ui/color_picker.rs"),
    depends: &["button", "input", "input-group"],
    extra_files: &[("src/ui/icon.rs", include_str!("../ui/icon.rs"))],
    crates: &["cargo add leptos --features csr", "cargo add wasm-bindgen-futures", crate::site::UI_WEB],
    usage: r##"use crate::ui::color_picker::*;
use crate::ui::input_group::{InputGroup, InputGroupAddon};

view! {
    <ColorPicker class="w-full max-w-64" default_value="#eb5e41" format=Format::Hsla>
        <ColorPickerControl>
            <InputGroup>
                <InputGroupAddon>
                    <ColorPickerTrigger>
                        <ColorPickerSwatchPreview />
                    </ColorPickerTrigger>
                </InputGroupAddon>
                <ColorPickerInput label="Brand color" />
            </InputGroup>
        </ColorPickerControl>
        <ColorPickerContent>
            <ColorPickerArea />
            <ColorPickerSlider channel=Channel::Hue />
            <ColorPickerSlider channel=Channel::Alpha>
                <ColorPickerTransparencyGrid />
            </ColorPickerSlider>
        </ColorPickerContent>
    </ColorPicker>
}"##,
    a11y: "The trigger is a button, so it takes focus and opens the popover with Enter or Space. The popover is a dialog: opening it moves focus to its first control, and Escape closes it and puts focus back on the trigger. The area's thumb is a two-dimensional slider, each channel slider has a plain one, and both read out their channel values. Each input is named after its channel, such as Hex or Red, unless `label` names it; pass the visible label's text as `label`, as With field does. A swatch is named by its hex code, and the selected one is marked with `aria-pressed`.",
    keys: &[
        ("Enter", "On the trigger, opens the picker. On a swatch, selects its color, closing the picker when `close_on_select` is set. In an input, applies the typed value."),
        ("Arrow Left", "On the area, decreases its horizontal channel, saturation unless `x_channel` sets another. On a slider, decreases its channel."),
        ("Arrow Right", "On the area, increases its horizontal channel. On a slider, increases its channel."),
        ("Arrow Up", "On the area, increases its vertical channel, brightness (lightness in an `Hsla` picker) unless `y_channel` sets another. On a slider, increases its channel."),
        ("Arrow Down", "On the area, decreases its vertical channel. On a slider, decreases its channel."),
        ("Shift + Arrow", "Moves by 10 steps instead of 1."),
        ("Esc", "Closes the picker and moves focus to the trigger."),
        ("Space", "On the trigger, a swatch or the eyedropper button, presses it."),
        ("Page Up", "On the area, increases its horizontal channel by 10. On a slider, increases its channel by 10."),
        ("Page Down", "On the area, decreases its horizontal channel by 10. On a slider, decreases its channel by 10."),
        ("Home", "On a slider, sets its channel to the minimum."),
        ("End", "On a slider, sets its channel to the maximum."),
    ],
    demos: &[
        ("area_channels", "Area channels", "An inline area with `x_channel` set to hue and `y_channel` set to alpha, starting from a deep blue, so one drag picks the color family and its opacity together. Reach for it in a highlighter or an overlay tool where those are the only two choices. Without the two props, the area maps saturation across and brightness up."),
        ("area_dots", "Area dots", "The same hue and opacity area, starting from green, with `show_dots` laying a grid of dots 8 pixels apart over it. The dots are drawn on top and don't snap the thumb. They give the eye fixed points to come back to when someone matches a color against a reference."),
        ("context", "Context", "`ColorPickerContext` hands the picker's state to its children through `let:picker`, and here a caption beside the hex input prints `value_as_string`. It reads `rgba(235, 94, 65, 1)` until a new hex is applied with Enter or by leaving the field. Use it for a caption or a preview when you don't need the color in your own state."),
        ("custom_spacing", "Custom spacing", "The default popover, with `class` on `ColorPickerContent` setting its gap and padding to 8 pixels on a phone and 16 from the `sm` breakpoint up, where the default is 12. The class replaces the default `gap-3 p-3` rather than adding to it."),
        ("inline", "Inline", "With `inline`, the picker drops the trigger and the popover and keeps the color area on the page, with four preset swatches beside it in blue, red, amber and green. A click on a swatch sets the color and shows a check on it. Use it in a theme editor or a sidebar that is already open, where a popover would cover the preview people are judging."),
        ("input_channel", "Input channel", "Four separate pickers, one per row: red, green and blue, then hue, saturation and brightness, then hue, saturation and lightness, then a hex code with an alpha field. Each number is a `ColorPickerInput` with its own `channel`, and a typed value applies on Enter or when focus leaves. Use number fields when people copy exact values out of a design tool."),
        ("input_compact", "Input compact", "One row holds the swatch that opens the popover, a hex field and an opacity field, split by a thin divider. The popover adds a dotted area and sliders for hue, saturation, lightness and alpha. The opacity field shows alpha from 0 to 1, so convert it yourself if people think in percent. Use the layout where the resting control has to stay one line tall."),
        ("input_controlled", "Input controlled", "The color lives in a signal and goes back in as `value` after every change, stored as the value string. That arrives as an `rgba()` string because no `format` is set, so the line below runs it through `Color::parse` to print hex. Control the picker when the color is saved elsewhere or another control on the page also changes it."),
        ("input_disabled", "Input disabled", "`disabled` on `ColorPicker` reaches the hex input, which shows the current color but can't be focused or edited. Use it when the color comes from a parent theme or workspace and this screen only displays it. If the setting doesn't apply here at all, leave the field out rather than show a locked one."),
        ("input_invalid", "Input invalid", "The picker sits in a Field marked `invalid`, starting on a pale yellow, with a FieldError that says it is too light to read on white. `invalid` on the picker turns its input's border red. The picker never holds a color it can't read, since a bad entry snaps back to the last good one on Enter or blur. Set `invalid` from a rule of your own, such as this contrast check or a server response."),
        ("input_with_popover", "Input with popover", "The swatch in the input group opens a popover with the color area and a single hue slider: no opacity, no eyedropper. Use this shorter version when colors are always opaque, such as a tag or a calendar color, and most people type or paste a hex anyway."),
        ("input_with_swatch_preview", "Input with swatch preview", "Here the swatch only shows the color. It sits in an `InputGroupAddon` with no trigger around it, so nothing opens, typing is the whole interaction, and a click on the swatch moves focus to the input. Use it for a brand hex pasted from a style guide, where the swatch confirms the paste."),
        ("open_controlled", "Open controlled", "A button above the field sets `open` to show the popover, and every open and close from the swatch, Escape or a click outside comes back through `on_open_change`. Drive `open` yourself when a toolbar action or a shortcut should reveal the panel. While the popover is open, a click on the button closes it rather than reopening it."),
        ("popover_disabled", "Popover disabled", "`disabled` on `ColorPicker` disables the trigger, a ghost button with a swatch and a label, so the popover never opens while the current color stays in view. Use it while a permission or a lock stops someone from changing a color they still need to see."),
        ("popover_sliders_only", "Popover sliders only", "The trigger opens four labeled sliders for hue, saturation, lightness and alpha, with no color area, and the alpha track sits over the checkerboard. Use separate sliders when people change one property at a time, such as darkening a brand color without shifting its hue. For a first pick from nothing, the area gets there faster."),
        ("popover_with_channel_editing", "Popover with channel editing", "The popover pairs the area and a hue slider with number fields for hue, saturation and lightness, starting on black with no `default_value`. Its format is `Hsla`, so the saturation field means HSL saturation. Offer both when some people drag and others type values they measured in a design tool."),
        ("popover_with_swatch_picker", "Popover with swatch picker", "The popover holds the area, a hue slider and a row of nine preset swatches, each a 16 pixel square with a ring on the selected one. A click on a swatch sets the color and leaves the popover open. Use the mix for a brand palette that still lets people reach any other color."),
        ("root_provider", "Root provider", "`use_color_picker` makes the picker's state outside the tree, and `ColorPickerRootProvider` hands it to the parts. The caption reads `value_as_string` from it, and Reset calls `set_value` with the starting hex. Use it when code outside the picker has to change the color, not only read it."),
        ("slider_alpha_channel", "Slider alpha channel", "One inline slider for alpha, with `ColorPickerTransparencyGrid` inside so the checkerboard shows through the track, starting from red at half opacity. The format is `Rgba`, so the opacity lands in the value as its fourth number. Put it under a swatch when the hue is settled and only the strength of a highlight or an overlay is left."),
        ("slider_controlled", "Slider controlled", "A controlled hue slider with its value string printed under it. The signal starts as an `rgba()` string, but the picker's format is `Hsla`, so the first drag turns the line into an `hsla()` string. Control a slider like this when something else on the page, such as a live preview, needs every change as it happens."),
        ("slider_disabled", "Slider disabled", "`disabled` on an inline picker fades the hue slider to half opacity and takes its thumb out of the tab order, so neither the pointer nor the keyboard moves it. Use it when the hue comes from somewhere else, such as a theme already chosen, and the slider explains the color rather than edits it."),
        ("slider_hsba_channels", "Slider HSBA channels", "Three inline sliders for hue, saturation and brightness, with `format` set to `Hsba`, a blue to start and no alpha track. Brightness runs from black to the full color. Pick HSB when people come from a design tool that speaks in brightness rather than lightness, and the value string then reads `hsba()`."),
        ("slider_hsl_channels", "Slider HSL channels", "Hue, saturation and lightness on three inline sliders, with `format` set to `Hsla` and a green to start. The lightness track runs from black through the color to white, where brightness in the HSBA demo stops at the full color. Use HSL when your stylesheet already writes colors as `hsl()`, so the stored string needs no conversion."),
        ("slider_rgb_channels", "Slider RGB channels", "Red, green and blue each get an inline slider, with `format` set to `Rgba` and no alpha track. Each track shows what moving that one channel does to the current color. Use RGB when the color is headed for a canvas, a shader or an API that takes those three numbers, so nothing converts it on the way out."),
        ("slider_vertical", "Slider vertical", "A single hue slider in an inline picker, with `vertical` set. Hue runs from the bottom up, along the track's gradient, so the thumb always sits over the hue it sets."),
        ("swatch_picker", "Swatch picker", "Four preset swatches, in blue, red, amber and green, sit in a `ColorPickerSwatchGroup` on an inline picker. Each `ColorPickerSwatchTrigger` holds a `ColorPickerSwatch` with a `ColorPickerSwatchIndicator` inside, which shows a check on the selected one, and nothing is checked until a click because the picker starts on black. Use swatches alone when the allowed colors are a short fixed list."),
        ("swatch_picker_controlled", "Swatch picker controlled", "The selected swatch comes from a signal, starting on blue, and the caption under the row prints it as hex through `Color::parse`. Each click stores the value string, an `rgba()` string, so convert it wherever you need hex. Control the group when the choice is a saved setting, or another control on the page can change it."),
        ("swatch_picker_custom_indicator", "Swatch picker custom indicator", "`ColorPickerSwatchIndicator` takes children, and here a sparkle icon replaces the default check on the selected swatch, which appears after the first click. The indicator stays white with a 12 pixel icon, so add a class to it when the mark has to stand out on a light swatch such as amber."),
        ("swatch_picker_custom_radius", "Swatch picker custom radius", "Four swatches, each in a group of its own, with a corner radius class on `ColorPickerSwatchTrigger` that steps from 6 to 14 pixels. The swatch inherits the trigger's radius, and the selection ring follows it. Match the radius to the buttons and cards around the picker, and keep one radius for a whole group."),
        ("swatch_picker_custom_size", "Swatch picker custom size", "The triggers grow from `size-4` to `size-10` with a class on each `ColorPickerSwatchTrigger`, and the smallest leaves out `ColorPickerSwatchIndicator`, so only the ring marks it when selected. Use large swatches when they are the main control, especially on touch screens, and small ones as hints beside a slider."),
        ("swatch_picker_disabled", "Swatch picker disabled", "`disabled` on `ColorPicker` disables every `ColorPickerSwatchTrigger`. The swatches fade to half opacity and ignore clicks, while the colors stay visible. Use it to show a palette that is locked, such as one a workspace admin set."),
        ("with_field", "With field", "A Field puts a label and a line of help, asking for the brand's primary color, around the hex input, with no popover. `ColorPickerLabel` points at the hex input, and `label` gives the input the same name. Use it when the color sits in a form with other fields, so labels and hints line up."),
    ],
    demo_source: include_str!("color_picker.rs"),
    render,
    api: &[
        (
            "ColorPicker",
            &[
                ("default_value", "Option<String>", "None", "The starting color, such as `#eb5e41` or `hsl(0, 100%, 50%)`. Black when left out."),
                ("value", "Option<Signal<String>>", "None", "The color, when you keep it."),
                ("on_value_change", "Option<Callback<String>>", "None", "Runs with the value string on every change, a drag included."),
                ("on_value_change_end", "Option<Callback<String>>", "None", "Runs with the value string when a change is finished: a drag ends, a key is pressed, a value is typed."),
                ("format", "Format", "Rgba", "How the value string is written, and which channels the area edits."),
                ("open", "Option<Signal<bool>>", "None", "Whether the popover is open, when you keep that."),
                ("on_open_change", "Option<Callback<bool>>", "None", "Runs when the popover opens or closes."),
                ("close_on_select", "bool", "false", "Close the popover when a swatch is picked."),
                ("disabled", "MaybeProp<bool>", "false", "No editing, but the color stays in view."),
                ("invalid", "MaybeProp<bool>", "false", "Marks the inputs invalid."),
                ("inline", "bool", "false", "The content sits on the page instead of in a popover."),
                ("name", "Option<String>", "None", "Posts the value string with a form."),
                ("id", "Option<String>", "auto", "The root's id. The hex input's id is this plus `-hex`."),
                ("class", "String", "\"\"", "Extra classes for the root, a `flex w-fit gap-2` row."),
            ],
        ),
        (
            "ColorPickerControl",
            &[("class", "String", "\"\"", "Extra classes for the row. The popover lines up with it.")],
        ),
        (
            "ColorPickerTrigger",
            &[
                ("variant", "Option<Variant>", "None", "Renders a `Button` of this variant. Bare, it is a round button around its children."),
                ("size", "Size", "Md", "The `Button` size, with `variant`."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "ColorPickerContent",
            &[("class", "String", "\"gap-3 p-3\"", "Replaces the default gap and padding.")],
        ),
        (
            "ColorPickerArea",
            &[
                ("x_channel", "Option<Channel>", "Saturation", "The channel across."),
                ("y_channel", "Option<Channel>", "Brightness", "The channel up. Lightness in an `Hsla` picker."),
                ("show_dots", "bool", "false", "Lays a grid of dots over it."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "ColorPickerSlider",
            &[
                ("channel", "Channel", "", "The channel it edits."),
                ("vertical", "bool", "false", "Runs bottom to top."),
                ("children", "Option<Children>", "None", "Drawn under the track, such as a `ColorPickerTransparencyGrid`."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "ColorPickerInput",
            &[
                ("channel", "Channel", "Hex", "The channel it shows and edits."),
                ("label", "Option<String>", "channel name", "Its accessible name."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "ColorPickerSwatchTrigger",
            &[
                ("value", "String", "", "The color it sets."),
                ("disabled", "MaybeProp<bool>", "false", "Ignores clicks."),
                ("class", "String", "\"size-6 rounded-[8px]\"", "Replaces the default size and corner."),
            ],
        ),
        (
            "ColorPickerSwatchIndicator",
            &[("children", "Option<ChildrenFn>", "a check", "The mark on the selected swatch.")],
        ),
        (
            "ColorPickerSwatchPreview",
            &[("class", "String", "\"size-4\"", "Replaces the default size.")],
        ),
        (
            "ColorPickerEyeDropperTrigger",
            &[
                ("variant", "Variant", "Outline", "The button's variant."),
                ("size", "Size", "IconSm", "The button's size."),
            ],
        ),
        (
            "ColorPickerSwatchGroup / ColorPickerSwatch / ColorPickerTransparencyGrid / ColorPickerLabel",
            &[("class", "String", "\"\"", "Extra classes.")],
        ),
        (
            "ColorPickerRootProvider",
            &[
                ("value", "ColorPickerState", "", "State from `use_color_picker`."),
                ("name", "Option<String>", "None", "Posts the value string with a form."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "ColorPickerState",
            &[
                ("value_as_string()", "String", "", "The color in the picker's format, tracked."),
                ("set_value(&str)", "()", "", "Sets the color from any string `Color::parse` reads."),
            ],
        ),
        (
            "Color",
            &[
                ("Color::parse(&str)", "Option<Color>", "", "Reads hex, `rgb()`, `rgba()`, `hsl()`, `hsla()`, `hsb()` and `hsba()`."),
                ("to_hex()", "String", "", "`#RRGGBB`."),
                ("to_css(Format)", "String", "", "Such as `rgba(235, 94, 65, 1)`."),
                ("channel(Channel)", "f64", "", "One channel's value."),
                ("with_channel(Channel, f64)", "Color", "", "The color with one channel set."),
            ],
        ),
    ],
};

demos!(
    hero, area_channels, area_dots, context, custom_spacing, inline, input_channel, input_compact,
    input_controlled, input_disabled, input_invalid, input_with_popover, input_with_swatch_preview,
    open_controlled, popover_disabled, popover_sliders_only, popover_with_channel_editing,
    popover_with_swatch_picker, root_provider, slider_alpha_channel, slider_controlled, slider_disabled,
    slider_hsba_channels, slider_hsl_channels, slider_rgb_channels, slider_vertical, swatch_picker,
    swatch_picker_controlled, swatch_picker_custom_indicator, swatch_picker_custom_radius,
    swatch_picker_custom_size, swatch_picker_disabled, with_field,
);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-xs" default_value="#eb5e41" format=Format::Hsla>
            <ColorPickerControl>
                <InputGroup>
                    <InputGroupAddon>
                        <ColorPickerTrigger>
                            <ColorPickerSwatchPreview />
                        </ColorPickerTrigger>
                    </InputGroupAddon>
                    <ColorPickerInput label="Brand color" />
                </InputGroup>
            </ColorPickerControl>
            <ColorPickerContent>
                <ColorPickerArea />
                <div class="flex items-center gap-2">
                    <ColorPickerEyeDropperTrigger />
                    <div class="flex min-w-0 flex-1 flex-col gap-2">
                        <ColorPickerSlider channel=Channel::Hue />
                        <ColorPickerSlider channel=Channel::Alpha>
                            <ColorPickerTransparencyGrid />
                        </ColorPickerSlider>
                    </div>
                </div>
            </ColorPickerContent>
        </ColorPicker>
    }
}
// </hero>

// <area_channels>
fn area_channels() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-48" default_value="#182098" inline=true>
            <ColorPickerArea x_channel=Channel::Hue y_channel=Channel::Alpha />
        </ColorPicker>
    }
}
// </area_channels>

// <area_dots>
fn area_dots() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-48" default_value="#19932C" inline=true>
            <ColorPickerArea show_dots=true x_channel=Channel::Hue y_channel=Channel::Alpha />
        </ColorPicker>
    }
}
// </area_dots>

// <context>
fn context() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-64" default_value="#eb5e41">
            <ColorPickerContext let:picker>
                <p class="mb-2 text-sm text-muted-foreground">{move || picker.value_as_string()}</p>
            </ColorPickerContext>
            <ColorPickerControl>
                <ColorPickerInput />
            </ColorPickerControl>
        </ColorPicker>
    }
}
// </context>

// <custom_spacing>
fn custom_spacing() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-64" default_value="#eb5e41" format=Format::Hsla>
            <ColorPickerControl>
                <InputGroup>
                    <InputGroupAddon>
                        <ColorPickerTrigger>
                            <ColorPickerSwatchPreview />
                        </ColorPickerTrigger>
                    </InputGroupAddon>
                    <ColorPickerInput />
                </InputGroup>
            </ColorPickerControl>
            <ColorPickerContent class="gap-2 p-2 sm:gap-4 sm:p-4">
                <ColorPickerArea />
                <div class="flex items-center gap-3">
                    <ColorPickerEyeDropperTrigger />
                    <div class="flex flex-1 flex-col gap-2.5">
                        <ColorPickerSlider channel=Channel::Hue />
                        <ColorPickerSlider channel=Channel::Alpha>
                            <ColorPickerTransparencyGrid />
                        </ColorPickerSlider>
                    </div>
                </div>
            </ColorPickerContent>
        </ColorPicker>
    }
}
// </custom_spacing>

// <inline>
fn inline() -> impl IntoView {
    let swatches = ["#0485F7", "#EF4444", "#F59E0B", "#10B981"];
    view! {
        <ColorPicker class="w-full max-w-64" default_value="#eb5e41" inline=true>
            <ColorPickerArea />
            <ColorPickerSwatchGroup>
                {swatches
                    .into_iter()
                    .map(|color| {
                        view! {
                            <ColorPickerSwatchTrigger value=color>
                                <ColorPickerSwatch>
                                    <ColorPickerSwatchIndicator />
                                </ColorPickerSwatch>
                            </ColorPickerSwatchTrigger>
                        }
                    })
                    .collect_view()}
            </ColorPickerSwatchGroup>
        </ColorPicker>
    }
}
// </inline>

// <input_channel>
fn input_channel() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-4">
            <ColorPicker class="w-full" default_value="#0485F7" format=Format::Rgba>
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldLabel>"RGB"</FieldLabel>
                    <ColorPickerInput channel=Channel::Red />
                    <ColorPickerInput channel=Channel::Green />
                    <ColorPickerInput channel=Channel::Blue />
                    <ColorPickerSwatchPreview class="size-6" />
                </Field>
            </ColorPicker>
            <ColorPicker class="w-full" default_value="#EF4444" format=Format::Hsba>
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldLabel>"HSB"</FieldLabel>
                    <ColorPickerInput channel=Channel::Hue />
                    <ColorPickerInput channel=Channel::Saturation />
                    <ColorPickerInput channel=Channel::Brightness />
                    <ColorPickerSwatchPreview class="size-6" />
                </Field>
            </ColorPicker>
            <ColorPicker class="w-full" default_value="#F59E0B" format=Format::Hsla>
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldLabel>"HSL"</FieldLabel>
                    <ColorPickerInput channel=Channel::Hue />
                    <ColorPickerInput channel=Channel::Saturation />
                    <ColorPickerInput channel=Channel::Lightness />
                    <ColorPickerSwatchPreview class="size-6" />
                </Field>
            </ColorPicker>
            <ColorPicker class="w-full items-center" default_value="#10B981">
                <FieldLabel>"Hex"</FieldLabel>
                <Field orientation=FieldOrientation::Horizontal>
                    <ColorPickerControl class="min-w-0 flex-1">
                        <ColorPickerInput />
                        <ColorPickerInput channel=Channel::Alpha />
                        <ColorPickerSwatchPreview class="size-6" />
                    </ColorPickerControl>
                </Field>
            </ColorPicker>
        </div>
    }
}
// </input_channel>

// <input_compact>
fn input_compact() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-56" default_value="#0485F7" format=Format::Hsla>
            <ColorPickerControl>
                <InputGroup>
                    <InputGroupAddon>
                        <ColorPickerTrigger>
                            <ColorPickerSwatchPreview />
                        </ColorPickerTrigger>
                    </InputGroupAddon>
                    <ColorPickerInput class="flex-1" />
                    <div role="separator" aria-orientation="vertical" class="order-2 h-4 w-px shrink-0 bg-border" />
                    <ColorPickerInput channel=Channel::Alpha label="Opacity" class="max-w-1/4 text-right" />
                </InputGroup>
            </ColorPickerControl>
            <ColorPickerContent>
                <ColorPickerArea show_dots=true />
                <ColorPickerSlider channel=Channel::Hue />
                <ColorPickerSlider channel=Channel::Saturation />
                <ColorPickerSlider channel=Channel::Lightness />
                <ColorPickerSlider channel=Channel::Alpha>
                    <ColorPickerTransparencyGrid />
                </ColorPickerSlider>
            </ColorPickerContent>
        </ColorPicker>
    }
}
// </input_compact>

// <input_controlled>
fn input_controlled() -> impl IntoView {
    let (value, set_value) = signal("#eb5e41".to_string());
    view! {
        <div class="flex w-full max-w-64 flex-col gap-4">
            <ColorPicker value=value on_value_change=move |v: String| set_value.set(v)>
                <ColorPickerControl>
                    <ColorPickerInput />
                </ColorPickerControl>
            </ColorPicker>
            <p class="text-center text-sm text-muted-foreground">
                {move || Color::parse(&value.get()).map(|color| color.to_hex())}
            </p>
        </div>
    }
}
// </input_controlled>

// <input_disabled>
fn input_disabled() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-64" default_value="#eb5e41" disabled=true>
            <ColorPickerControl>
                <ColorPickerInput />
            </ColorPickerControl>
        </ColorPicker>
    }
}
// </input_disabled>

// <input_invalid>
fn input_invalid() -> impl IntoView {
    view! {
        <Field class="w-full max-w-64" invalid=true>
            <FieldLabel html_for="invalid-color-hex">"Color"</FieldLabel>
            <ColorPicker id="invalid-color" default_value="#facc15" invalid=true>
                <ColorPickerControl>
                    <ColorPickerInput label="Color" />
                </ColorPickerControl>
            </ColorPicker>
            <FieldError>"Too light to read as text on a white background"</FieldError>
        </Field>
    }
}
// </input_invalid>

// <input_with_popover>
fn input_with_popover() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-64" default_value="#eb5e41" format=Format::Hsla>
            <ColorPickerControl>
                <InputGroup>
                    <InputGroupAddon>
                        <ColorPickerTrigger>
                            <ColorPickerSwatchPreview />
                        </ColorPickerTrigger>
                    </InputGroupAddon>
                    <ColorPickerInput />
                </InputGroup>
            </ColorPickerControl>
            <ColorPickerContent>
                <ColorPickerArea />
                <ColorPickerSlider channel=Channel::Hue />
            </ColorPickerContent>
        </ColorPicker>
    }
}
// </input_with_popover>

// <input_with_swatch_preview>
fn input_with_swatch_preview() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-64" default_value="#eb5e41">
            <ColorPickerControl>
                <InputGroup>
                    <InputGroupAddon>
                        <ColorPickerSwatchPreview />
                    </InputGroupAddon>
                    <ColorPickerInput />
                </InputGroup>
            </ColorPickerControl>
        </ColorPicker>
    }
}
// </input_with_swatch_preview>

// <open_controlled>
fn open_controlled() -> impl IntoView {
    let (open, set_open) = signal(false);
    view! {
        <div class="flex w-full max-w-64 flex-col gap-3">
            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| set_open.update(|open| *open = !*open)>
                {move || if open.get() { "Close picker" } else { "Open picker" }}
            </Button>
            <ColorPicker
                default_value="#eb5e41"
                format=Format::Hsla
                open=open
                on_open_change=move |now: bool| set_open.set(now)
            >
                <ColorPickerControl>
                    <InputGroup>
                        <InputGroupAddon>
                            <ColorPickerTrigger>
                                <ColorPickerSwatchPreview />
                            </ColorPickerTrigger>
                        </InputGroupAddon>
                        <ColorPickerInput />
                    </InputGroup>
                </ColorPickerControl>
                <ColorPickerContent>
                    <ColorPickerArea />
                    <ColorPickerSlider channel=Channel::Hue />
                </ColorPickerContent>
            </ColorPicker>
        </div>
    }
}
// </open_controlled>

// <popover_disabled>
fn popover_disabled() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-64" default_value="#eb5e41" disabled=true>
            <ColorPickerControl>
                <ColorPickerTrigger variant=Variant::Ghost size=Size::Lg>
                    <ColorPickerSwatchPreview class="size-6" />
                    "Pick a color"
                </ColorPickerTrigger>
            </ColorPickerControl>
            <ColorPickerContent>
                <ColorPickerArea />
            </ColorPickerContent>
        </ColorPicker>
    }
}
// </popover_disabled>

// <popover_sliders_only>
fn popover_sliders_only() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-64" default_value="#eb5e41" format=Format::Hsla>
            <ColorPickerControl>
                <ColorPickerTrigger variant=Variant::Ghost size=Size::Lg>
                    <ColorPickerSwatchPreview class="size-6" />
                    "Pick a color"
                </ColorPickerTrigger>
            </ColorPickerControl>
            <ColorPickerContent>
                <div class="flex flex-col gap-4">
                    <Field>
                        <FieldLabel>"Hue"</FieldLabel>
                        <ColorPickerSlider channel=Channel::Hue />
                    </Field>
                    <Field>
                        <FieldLabel>"Saturation"</FieldLabel>
                        <ColorPickerSlider channel=Channel::Saturation />
                    </Field>
                    <Field>
                        <FieldLabel>"Lightness"</FieldLabel>
                        <ColorPickerSlider channel=Channel::Lightness />
                    </Field>
                    <Field>
                        <FieldLabel>"Alpha"</FieldLabel>
                        <ColorPickerSlider channel=Channel::Alpha>
                            <ColorPickerTransparencyGrid />
                        </ColorPickerSlider>
                    </Field>
                </div>
            </ColorPickerContent>
        </ColorPicker>
    }
}
// </popover_sliders_only>

// <popover_with_channel_editing>
fn popover_with_channel_editing() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-64" format=Format::Hsla>
            <ColorPickerControl>
                <ColorPickerTrigger variant=Variant::Ghost size=Size::Lg>
                    <ColorPickerSwatchPreview class="size-6" />
                    "Pick a color"
                </ColorPickerTrigger>
            </ColorPickerControl>
            <ColorPickerContent>
                <ColorPickerArea />
                <ColorPickerSlider channel=Channel::Hue />
                <div class="grid grid-cols-3 gap-2">
                    <ColorPickerInput channel=Channel::Hue />
                    <ColorPickerInput channel=Channel::Saturation />
                    <ColorPickerInput channel=Channel::Lightness />
                </div>
            </ColorPickerContent>
        </ColorPicker>
    }
}
// </popover_with_channel_editing>

// <popover_with_swatch_picker>
fn popover_with_swatch_picker() -> impl IntoView {
    let swatches = [
        "#ef4444", "#f97316", "#eab308", "#22c55e", "#06b6d4", "#3b82f6", "#8b5cf6", "#ec4899", "#f43f5e",
    ];
    view! {
        <ColorPicker class="w-full max-w-64" default_value="#eb5e41" format=Format::Hsla>
            <ColorPickerControl>
                <ColorPickerTrigger variant=Variant::Ghost size=Size::Lg>
                    <ColorPickerSwatchPreview class="size-6" />
                    "Pick a color"
                </ColorPickerTrigger>
            </ColorPickerControl>
            <ColorPickerContent>
                <ColorPickerArea />
                <ColorPickerSlider channel=Channel::Hue />
                <ColorPickerSwatchGroup>
                    {swatches
                        .into_iter()
                    .map(|color| {
                            view! {
                                <ColorPickerSwatchTrigger value=color class="size-4 rounded-[8px]">
                                    <ColorPickerSwatch />
                                </ColorPickerSwatchTrigger>
                            }
                        })
                        .collect_view()}
                </ColorPickerSwatchGroup>
            </ColorPickerContent>
        </ColorPicker>
    }
}
// </popover_with_swatch_picker>

// <root_provider>
fn root_provider() -> impl IntoView {
    let picker = use_color_picker("#eb5e41", Format::Rgba);
    view! {
        <div class="flex w-full max-w-64 flex-col gap-3">
            <p class="text-sm text-muted-foreground">{move || picker.value_as_string()}</p>
            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| picker.set_value("#eb5e41")>
                "Reset"
            </Button>
            <ColorPickerRootProvider value=picker>
                <ColorPickerControl>
                    <ColorPickerInput />
                </ColorPickerControl>
            </ColorPickerRootProvider>
        </div>
    }
}
// </root_provider>

// <slider_alpha_channel>
fn slider_alpha_channel() -> impl IntoView {
    view! {
        <ColorPicker
            class="w-full max-w-64"
            default_value="hsla(0, 100%, 50%, 0.5)"
            format=Format::Rgba
            inline=true
        >
            <ColorPickerSlider channel=Channel::Alpha>
                <ColorPickerTransparencyGrid />
            </ColorPickerSlider>
        </ColorPicker>
    }
}
// </slider_alpha_channel>

// <slider_controlled>
fn slider_controlled() -> impl IntoView {
    let (color, set_color) = signal("rgba(82, 65, 235, 1)".to_string());
    view! {
        <div class="flex w-full max-w-64 flex-col gap-4">
            <ColorPicker
                class="w-full"
                format=Format::Hsla
                inline=true
                value=color
                on_value_change=move |v: String| set_color.set(v)
            >
                <ColorPickerSlider channel=Channel::Hue />
            </ColorPicker>
            <p class="text-center text-sm text-muted-foreground">{color}</p>
        </div>
    }
}
// </slider_controlled>

// <slider_disabled>
fn slider_disabled() -> impl IntoView {
    view! {
        <ColorPicker
            class="w-full max-w-64"
            default_value="#EB5E41"
            disabled=true
            format=Format::Hsla
            inline=true
        >
            <ColorPickerSlider channel=Channel::Hue />
        </ColorPicker>
    }
}
// </slider_disabled>

// <slider_hsba_channels>
fn slider_hsba_channels() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-64" default_value="#0485F7" format=Format::Hsba inline=true>
            <div class="flex w-full flex-col gap-4">
                <ColorPickerSlider channel=Channel::Hue />
                <ColorPickerSlider channel=Channel::Saturation />
                <ColorPickerSlider channel=Channel::Brightness />
            </div>
        </ColorPicker>
    }
}
// </slider_hsba_channels>

// <slider_hsl_channels>
fn slider_hsl_channels() -> impl IntoView {
    view! {
        <ColorPicker
            class="w-full max-w-64"
            default_value="hsla(136, 69%, 50%, 1)"
            format=Format::Hsla
            inline=true
        >
            <div class="flex w-full flex-col gap-4">
                <ColorPickerSlider channel=Channel::Hue />
                <ColorPickerSlider channel=Channel::Saturation />
                <ColorPickerSlider channel=Channel::Lightness />
            </div>
        </ColorPicker>
    }
}
// </slider_hsl_channels>

// <slider_rgb_channels>
fn slider_rgb_channels() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-64" default_value="#ff6432" format=Format::Rgba inline=true>
            <div class="flex w-full flex-col gap-4">
                <ColorPickerSlider channel=Channel::Red />
                <ColorPickerSlider channel=Channel::Green />
                <ColorPickerSlider channel=Channel::Blue />
            </div>
        </ColorPicker>
    }
}
// </slider_rgb_channels>

// <slider_vertical>
fn slider_vertical() -> impl IntoView {
    view! {
        <ColorPicker
            class="h-56 justify-between"
            default_value="hsl(0, 100%, 50%)"
            format=Format::Hsla
            inline=true
        >
            <div class="flex flex-col gap-4">
                <ColorPickerSlider channel=Channel::Hue vertical=true />
            </div>
        </ColorPicker>
    }
}
// </slider_vertical>

// <swatch_picker>
fn swatch_picker() -> impl IntoView {
    let swatches = ["#0485F7", "#EF4444", "#F59E0B", "#10B981"];
    view! {
        <ColorPicker class="w-full max-w-64" inline=true>
            <ColorPickerSwatchGroup>
                {swatches
                    .into_iter()
                    .map(|color| {
                        view! {
                            <ColorPickerSwatchTrigger value=color>
                                <ColorPickerSwatch>
                                    <ColorPickerSwatchIndicator />
                                </ColorPickerSwatch>
                            </ColorPickerSwatchTrigger>
                        }
                    })
                    .collect_view()}
            </ColorPickerSwatchGroup>
        </ColorPicker>
    }
}
// </swatch_picker>

// <swatch_picker_controlled>
fn swatch_picker_controlled() -> impl IntoView {
    let swatches = ["#0485F7", "#EF4444", "#F59E0B", "#10B981"];
    let (value, set_value) = signal("#0485F7".to_string());
    view! {
        <div class="flex w-full max-w-64 flex-col items-center gap-4">
            <ColorPicker inline=true value=value on_value_change=move |v: String| set_value.set(v)>
                <ColorPickerSwatchGroup>
                    {swatches
                        .into_iter()
                    .map(|color| {
                            view! {
                                <ColorPickerSwatchTrigger value=color>
                                    <ColorPickerSwatch>
                                        <ColorPickerSwatchIndicator />
                                    </ColorPickerSwatch>
                                </ColorPickerSwatchTrigger>
                            }
                        })
                        .collect_view()}
                </ColorPickerSwatchGroup>
            </ColorPicker>
            <p class="text-center text-sm text-muted-foreground">
                {move || Color::parse(&value.get()).map(|color| color.to_hex())}
            </p>
        </div>
    }
}
// </swatch_picker_controlled>

// <swatch_picker_custom_indicator>
fn swatch_picker_custom_indicator() -> impl IntoView {
    let swatches = ["#0485F7", "#EF4444", "#F59E0B", "#10B981"];
    view! {
        <ColorPicker class="w-full max-w-64" inline=true>
            <ColorPickerSwatchGroup>
                {swatches
                    .into_iter()
                    .map(|color| {
                        view! {
                            <ColorPickerSwatchTrigger value=color>
                                <ColorPickerSwatch>
                                    <ColorPickerSwatchIndicator>
                                        <Icon d=SPARKLE />
                                    </ColorPickerSwatchIndicator>
                                </ColorPickerSwatch>
                            </ColorPickerSwatchTrigger>
                        }
                    })
                    .collect_view()}
            </ColorPickerSwatchGroup>
        </ColorPicker>
    }
}
// </swatch_picker_custom_indicator>

// <swatch_picker_custom_radius>
fn swatch_picker_custom_radius() -> impl IntoView {
    let corners = [("#0485F7", "size-6 rounded-[6px]"), ("#EF4444", "size-6 rounded-[8px]"), ("#F59E0B", "size-6 rounded-[10px]"), ("#10B981", "size-6 rounded-[14px]")];
    view! {
        <ColorPicker class="w-full max-w-64" inline=true>
            {corners
                .into_iter()
                    .map(|(color, class)| {
                    view! {
                        <ColorPickerSwatchGroup>
                            <ColorPickerSwatchTrigger value=color class=class>
                                <ColorPickerSwatch>
                                    <ColorPickerSwatchIndicator />
                                </ColorPickerSwatch>
                            </ColorPickerSwatchTrigger>
                        </ColorPickerSwatchGroup>
                    }
                })
                .collect_view()}
        </ColorPicker>
    }
}
// </swatch_picker_custom_radius>

// <swatch_picker_custom_size>
fn swatch_picker_custom_size() -> impl IntoView {
    view! {
        <ColorPicker class="w-full flex-wrap justify-center gap-4" inline=true>
            <ColorPickerSwatchGroup>
                <ColorPickerSwatchTrigger value="#0485F7" class="size-4 rounded-[8px]">
                    <ColorPickerSwatch />
                </ColorPickerSwatchTrigger>
                <ColorPickerSwatchTrigger value="#EF4444" class="size-6 rounded-[8px]">
                    <ColorPickerSwatch>
                        <ColorPickerSwatchIndicator />
                    </ColorPickerSwatch>
                </ColorPickerSwatchTrigger>
                <ColorPickerSwatchTrigger value="#F59E0B" class="size-8 rounded-[8px]">
                    <ColorPickerSwatch>
                        <ColorPickerSwatchIndicator />
                    </ColorPickerSwatch>
                </ColorPickerSwatchTrigger>
                <ColorPickerSwatchTrigger value="#10B981" class="size-10 rounded-[8px]">
                    <ColorPickerSwatch>
                        <ColorPickerSwatchIndicator />
                    </ColorPickerSwatch>
                </ColorPickerSwatchTrigger>
            </ColorPickerSwatchGroup>
        </ColorPicker>
    }
}
// </swatch_picker_custom_size>

// <swatch_picker_disabled>
fn swatch_picker_disabled() -> impl IntoView {
    let swatches = ["#0485F7", "#EF4444", "#F59E0B", "#10B981"];
    view! {
        <ColorPicker class="w-full max-w-64" disabled=true>
            <ColorPickerSwatchGroup>
                {swatches
                    .into_iter()
                    .map(|color| {
                        view! {
                            <ColorPickerSwatchTrigger value=color>
                                <ColorPickerSwatch>
                                    <ColorPickerSwatchIndicator />
                                </ColorPickerSwatch>
                            </ColorPickerSwatchTrigger>
                        }
                    })
                    .collect_view()}
            </ColorPickerSwatchGroup>
        </ColorPicker>
    }
}
// </swatch_picker_disabled>

// <with_field>
fn with_field() -> impl IntoView {
    view! {
        <ColorPicker class="w-full max-w-64" default_value="#eb5e41">
            <Field>
                <ColorPickerLabel>"Color"</ColorPickerLabel>
                <ColorPickerControl>
                    <ColorPickerInput label="Color" />
                </ColorPickerControl>
                <FieldDescription>"Enter your brand's primary color"</FieldDescription>
            </Field>
        </ColorPicker>
    }
}
// </with_field>
