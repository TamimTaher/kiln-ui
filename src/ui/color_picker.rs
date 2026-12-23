use super::button::{Button, Size, Variant};
use super::icon::Icon;
use super::input::FIELD;
use super::input_group::{InGroup, GROUP_INPUT};
use leptos::either::Either;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const PIPETTE: &str = "M12 9l-8.414 8.414A2 2 0 0 0 3 18.828v1.344a2 2 0 0 1-.586 1.414A2 2 0 0 1 3.828 21h1.344a2 2 0 0 0 1.414-.586L15 12M18 9l.4.4a1 1 0 1 1-3 3l-3.8-3.8a1 1 0 1 1 3-3l.4.4 3.4-3.4a1 1 0 1 1 3 3zM2 22l.414-.414";
const CHECK: &str = "M20 6 9 17l-5-5";

/// How the picker writes its value string. It also decides which channels
/// the picker edits: `Hsla` edits HSL saturation and lightness, the others
/// HSB saturation and brightness.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Format {
    /// `rgba(235, 94, 65, 1)`
    #[default]
    Rgba,
    /// `hsla(10.24, 80.95%, 58.82%, 1)`
    Hsla,
    /// `hsba(10.24, 72.34%, 92.16%, 1)`
    Hsba,
}

impl Format {
    fn hsl(self) -> bool {
        self == Format::Hsla
    }
}

/// One property of a color, for a slider, an area axis or an input.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Channel {
    Hue,
    /// HSL saturation in an `Hsla` picker, HSB saturation otherwise.
    Saturation,
    Brightness,
    Lightness,
    Red,
    Green,
    Blue,
    Alpha,
    /// The whole color as `#RRGGBB`. Inputs only.
    Hex,
}

impl Channel {
    fn name(self) -> &'static str {
        match self {
            Channel::Hue => "Hue",
            Channel::Saturation => "Saturation",
            Channel::Brightness => "Brightness",
            Channel::Lightness => "Lightness",
            Channel::Red => "Red",
            Channel::Green => "Green",
            Channel::Blue => "Blue",
            Channel::Alpha => "Alpha",
            Channel::Hex => "Hex",
        }
    }

    /// (min, max, step)
    fn range(self) -> (f64, f64, f64) {
        match self {
            Channel::Hue => (0.0, 360.0, 1.0),
            Channel::Red | Channel::Green | Channel::Blue => (0.0, 255.0, 1.0),
            Channel::Alpha => (0.0, 1.0, 0.01),
            _ => (0.0, 100.0, 1.0),
        }
    }

    /// The value as a screen reader reads it.
    fn text(self, value: f64) -> String {
        match self {
            Channel::Hue => format!("{}°", num(value)),
            Channel::Alpha => format!("{}%", num(value * 100.0)),
            Channel::Red | Channel::Green | Channel::Blue => num(value),
            _ => format!("{}%", num(value)),
        }
    }
}

/// Rounds to two decimals and drops trailing zeros: `10.24`, `50.2`, `1`.
fn num(value: f64) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    if rounded == 0.0 {
        "0".to_string()
    } else {
        rounded.to_string()
    }
}

/// A color. It is kept as hue, saturation and lightness (or brightness)
/// rather than red, green and blue, so a hue survives a trip through black,
/// white or gray.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    /// Degrees, 0 to 360.
    h: f64,
    /// 0 to 1: HSL saturation when `hsl`, HSB saturation otherwise.
    s: f64,
    /// 0 to 1: lightness when `hsl`, brightness otherwise.
    v: f64,
    a: f64,
    hsl: bool,
}

impl Default for Color {
    /// Black.
    fn default() -> Self {
        Color { h: 0.0, s: 0.0, v: 0.0, a: 1.0, hsl: false }
    }
}

fn hsb_to_hsl(s: f64, v: f64) -> (f64, f64) {
    let l = v * (1.0 - s / 2.0);
    let s = if l <= 0.0 || l >= 1.0 { 0.0 } else { (v - l) / l.min(1.0 - l) };
    (s, l)
}

fn hsl_to_hsb(s: f64, l: f64) -> (f64, f64) {
    let v = l + s * l.min(1.0 - l);
    let s = if v <= 0.0 { 0.0 } else { 2.0 * (1.0 - l / v) };
    (s, v)
}

/// A number with an optional `%` (meaning a share of `full`) or `deg`.
fn number(part: &str, full: f64) -> Option<f64> {
    let value = match part.strip_suffix('%') {
        Some(percent) => percent.parse::<f64>().ok()? / 100.0 * full,
        None => part.trim_end_matches("deg").parse::<f64>().ok()?,
    };
    value.is_finite().then_some(value)
}

fn parse_hex(hex: &str) -> Option<Color> {
    let digits: Vec<u8> = hex.chars().map(|c| c.to_digit(16).map(|d| d as u8)).collect::<Option<_>>()?;
    let full: Vec<u8> = match digits.len() {
        3 | 4 => digits.iter().flat_map(|&d| [d, d]).collect(),
        6 | 8 => digits,
        _ => return None,
    };
    let byte = |i: usize| f64::from(full[i * 2] * 16 + full[i * 2 + 1]);
    let alpha = if full.len() == 8 { byte(3) / 255.0 } else { 1.0 };
    Some(Color::from_rgb([byte(0), byte(1), byte(2)], alpha))
}

impl Color {
    /// Reads `#rgb`, `#rrggbb`, `#rrggbbaa` (the `#` is optional), `rgb()`,
    /// `rgba()`, `hsl()`, `hsla()`, `hsb()` and `hsba()`.
    pub fn parse(text: &str) -> Option<Color> {
        let text = text.trim().to_ascii_lowercase();
        if !text.contains('(') {
            return parse_hex(text.strip_prefix('#').unwrap_or(&text));
        }
        let (name, rest) = text.split_once('(')?;
        let args: Vec<&str> = rest
            .strip_suffix(')')?
            .split(|c: char| c == ',' || c == '/' || c.is_whitespace())
            .filter(|part| !part.is_empty())
            .collect();
        if !(3..=4).contains(&args.len()) {
            return None;
        }
        let a = match args.get(3) {
            Some(part) => number(part, 1.0)?,
            None => 1.0,
        };
        let percent = |i: usize| number(args[i], 100.0).map(|x| x / 100.0);
        let color = match name.trim() {
            "rgb" | "rgba" => Color::from_rgb(
                [number(args[0], 255.0)?, number(args[1], 255.0)?, number(args[2], 255.0)?],
                a,
            ),
            "hsl" | "hsla" => Color { h: number(args[0], 360.0)?, s: percent(1)?, v: percent(2)?, a, hsl: true },
            "hsb" | "hsba" | "hsv" | "hsva" => {
                Color { h: number(args[0], 360.0)?, s: percent(1)?, v: percent(2)?, a, hsl: false }
            }
            _ => return None,
        };
        Some(color.clamped())
    }

    fn from_rgb(rgb: [f64; 3], a: f64) -> Color {
        let [r, g, b] = rgb.map(|x| x / 255.0);
        let max = r.max(g).max(b);
        let d = max - r.min(g).min(b);
        let h = if d == 0.0 {
            0.0
        } else if max == r {
            60.0 * ((g - b) / d).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        let s = if max == 0.0 { 0.0 } else { d / max };
        Color { h, s, v: max, a, hsl: false }.clamped()
    }

    fn clamped(self) -> Color {
        Color {
            h: self.h.clamp(0.0, 360.0),
            s: self.s.clamp(0.0, 1.0),
            v: self.v.clamp(0.0, 1.0),
            a: self.a.clamp(0.0, 1.0),
            ..self
        }
    }

    /// The same color kept as HSL (`true`) or HSB.
    fn in_space(self, hsl: bool) -> Color {
        if self.hsl == hsl {
            return self;
        }
        let (s, v) = if hsl { hsb_to_hsl(self.s, self.v) } else { hsl_to_hsb(self.s, self.v) };
        Color { s, v, hsl, ..self }
    }

    /// Red, green and blue, 0 to 255, unrounded.
    fn rgb(self) -> [f64; 3] {
        let Color { h, s, v, .. } = self.in_space(false);
        let part = |n: f64| {
            let k = (n + h / 60.0) % 6.0;
            (v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0
        };
        [part(5.0), part(3.0), part(1.0)]
    }

    /// A channel's value: hue in degrees, saturation, brightness and
    /// lightness in percent, red, green and blue from 0 to 255, alpha from
    /// 0 to 1.
    pub fn channel(self, channel: Channel) -> f64 {
        let [r, g, b] = self.rgb();
        match channel {
            Channel::Hue => self.h,
            Channel::Saturation => self.s * 100.0,
            Channel::Brightness => self.in_space(false).v * 100.0,
            Channel::Lightness => self.in_space(true).v * 100.0,
            Channel::Red => r.round(),
            Channel::Green => g.round(),
            Channel::Blue => b.round(),
            Channel::Alpha => self.a,
            Channel::Hex => 0.0,
        }
    }

    /// The color with one channel set, in the units `channel` returns.
    pub fn with_channel(self, channel: Channel, value: f64) -> Color {
        let (min, max, _) = channel.range();
        let value = value.clamp(min, max);
        match channel {
            Channel::Hue => Color { h: value, ..self },
            Channel::Saturation => Color { s: value / 100.0, ..self },
            Channel::Brightness => Color { v: value / 100.0, ..self.in_space(false) }.in_space(self.hsl),
            Channel::Lightness => Color { v: value / 100.0, ..self.in_space(true) }.in_space(self.hsl),
            Channel::Red | Channel::Green | Channel::Blue => {
                let mut rgb = self.rgb();
                rgb[channel as usize - Channel::Red as usize] = value;
                self.with_rgb(Color::from_rgb(rgb, self.a))
            }
            Channel::Alpha => Color { a: value, ..self },
            Channel::Hex => self,
        }
    }

    /// `other`, kept in this color's space, with this hue when `other` is a
    /// gray and has none.
    fn with_rgb(self, other: Color) -> Color {
        let h = if other.s == 0.0 { self.h } else { other.h };
        Color { h, ..other }.in_space(self.hsl)
    }

    /// The color as `format` writes it, such as `rgba(235, 94, 65, 1)`.
    pub fn to_css(self, format: Format) -> String {
        let a = num(self.a);
        match format {
            Format::Rgba => {
                let [r, g, b] = self.rgb().map(|x| num(x.round()));
                format!("rgba({r}, {g}, {b}, {a})")
            }
            Format::Hsla => {
                let c = self.in_space(true);
                format!("hsla({}, {}%, {}%, {a})", num(c.h), num(c.s * 100.0), num(c.v * 100.0))
            }
            Format::Hsba => {
                let c = self.in_space(false);
                format!("hsba({}, {}%, {}%, {a})", num(c.h), num(c.s * 100.0), num(c.v * 100.0))
            }
        }
    }

    /// `#RRGGBB`, without alpha.
    pub fn to_hex(self) -> String {
        let [r, g, b] = self.rgb().map(|x| x.round() as u8);
        format!("#{r:02X}{g:02X}{b:02X}")
    }

    fn opaque(self) -> String {
        let [r, g, b] = self.rgb().map(|x| num(x.round()));
        format!("rgb({r} {g} {b})")
    }

    fn same(self, other: Color) -> bool {
        self.to_hex() == other.to_hex() && (self.a - other.a).abs() < 0.005
    }
}

/// A channel's track: what each point along it would make the color.
fn track(color: Color, channel: Channel, direction: &str) -> String {
    let stops: Vec<String> = match channel {
        Channel::Hue => (0..=6).map(|i| format!("hsl({} 100% 50%)", i * 60)).collect(),
        _ => {
            let (min, max, _) = channel.range();
            let css = |c: Color| if channel == Channel::Alpha { c.to_css(Format::Rgba) } else { c.opaque() };
            (0..=6).map(|i| css(color.with_channel(channel, min + (max - min) * f64::from(i) / 6.0))).collect()
        }
    };
    format!("linear-gradient({direction}, {})", stops.join(", "))
}

fn area_background(color: Color, x: Channel, y: Channel) -> String {
    let hue = format!("hsl({} 100% 50%)", num(color.h));
    match (x, y) {
        (Channel::Saturation, Channel::Lightness) => format!(
            "background: linear-gradient(to top, #000 0%, transparent 50%, transparent 50%, #fff 100%), linear-gradient(to right, #808080, transparent), {hue}"
        ),
        (Channel::Saturation, Channel::Brightness) => format!(
            "background: linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff, transparent), {hue}"
        ),
        // ponytail: any other pair shows only the x channel's track, faded
        // upward when y is alpha. Draw the real gradient for a pair when a
        // design needs one.
        _ => {
            let fade = if y == Channel::Alpha { "; mask-image: linear-gradient(to top, transparent, #000)" } else { "" };
            format!("background: {}{fade}", track(color.with_channel(Channel::Alpha, 1.0), x, "to right"))
        }
    }
}

/// Everything a picker's parts share. `ColorPicker` makes one; make your
/// own with `use_color_picker` to read or set the color from outside.
#[derive(Clone, Copy)]
pub struct ColorPickerState {
    color: RwSignal<Color>,
    format: Format,
    open: RwSignal<bool>,
    id: StoredValue<String>,
    disabled: Signal<bool>,
    invalid: Signal<bool>,
    inline: bool,
    close_on_select: bool,
    open_prop: Option<Signal<bool>>,
    on_change: Option<Callback<String>>,
    on_change_end: Option<Callback<String>>,
    on_open_change: Option<Callback<bool>>,
}

impl ColorPickerState {
    fn new(color: Color, format: Format) -> Self {
        ColorPickerState {
            color: RwSignal::new(color.in_space(format.hsl())),
            format,
            open: RwSignal::new(false),
            id: StoredValue::new(format!("color-picker-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))),
            disabled: Signal::stored(false),
            invalid: Signal::stored(false),
            inline: false,
            close_on_select: false,
            open_prop: None,
            on_change: None,
            on_change_end: None,
            on_open_change: None,
        }
    }

    /// The color in the picker's format, such as `rgba(235, 94, 65, 1)`.
    pub fn value_as_string(self) -> String {
        self.color.get().to_css(self.format)
    }

    /// Sets the color from any string `Color::parse` reads.
    pub fn set_value(self, text: &str) {
        if let Some(color) = Color::parse(text) {
            self.set(color);
            self.commit();
        }
    }

    fn set(self, color: Color) {
        let color = color.in_space(self.format.hsl());
        if self.color.get_untracked() == color {
            return;
        }
        self.color.set(color);
        if let Some(on_change) = self.on_change {
            on_change.run(color.to_css(self.format));
        }
    }

    /// A change is finished: a drag ended, a key was pressed, a value typed.
    fn commit(self) {
        if let Some(on_change_end) = self.on_change_end {
            on_change_end.run(self.color.get_untracked().to_css(self.format));
        }
    }

    fn part_id(self, part: &str) -> String {
        format!("{}-{part}", self.id.get_value())
    }
}

/// A picker's state made outside it, to hand to `ColorPickerRootProvider`.
pub fn use_color_picker(default_value: &str, format: Format) -> ColorPickerState {
    ColorPickerState::new(Color::parse(default_value).unwrap_or_default(), format)
}

fn open_state(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

fn root(state: ColorPickerState, class: String, name: Option<String>, children: Children) -> impl IntoView {
    provide_context(state);
    let hidden = name.map(|name| view! { <input type="hidden" name=name prop:value=move || state.value_as_string() /> });
    view! {
        <div
            id=state.id.get_value()
            data-slot="color-picker"
            data-disabled=move || state.disabled.get().then_some("")
            data-invalid=move || state.invalid.get().then_some("")
            class=format!("group/color-picker flex w-fit gap-2 {class}")
            style=move || format!("--value: {}", state.value_as_string())
        >
            {children()}
            {hidden}
        </div>
    }
}

/// Holds one color and shares it with the parts inside: a field, a popover
/// with a color area and sliders, swatches. The parts can sit anywhere
/// inside, in any layout.
#[component]
pub fn ColorPicker(
    /// The starting color, in any form `Color::parse` reads. Black if left out.
    #[prop(optional, into)]
    default_value: Option<String>,
    /// The color, when you keep it. Feed `on_value_change` back into it.
    #[prop(optional, into)]
    value: Option<Signal<String>>,
    /// Runs with the value string on every change, a drag included.
    #[prop(optional, into)]
    on_value_change: Option<Callback<String>>,
    /// Runs with the value string when a change is finished.
    #[prop(optional, into)]
    on_value_change_end: Option<Callback<String>>,
    #[prop(optional)] format: Format,
    /// Whether the popover is open, when you keep that.
    #[prop(optional, into)]
    open: Option<Signal<bool>>,
    #[prop(optional, into)] on_open_change: Option<Callback<bool>>,
    /// Close the popover when a swatch is picked.
    #[prop(optional)]
    close_on_select: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Marks its inputs invalid, for a rule of your own.
    #[prop(optional, into)]
    invalid: MaybeProp<bool>,
    /// The content sits on the page instead of in a popover.
    #[prop(optional)]
    inline: bool,
    /// Posts the value string with a form.
    #[prop(optional, into)]
    name: Option<String>,
    /// The root's id. The hex input's id is this plus `-hex`.
    #[prop(optional, into)]
    id: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let start = value.map(|value| value.get_untracked()).or(default_value);
    let mut state = ColorPickerState::new(start.as_deref().and_then(Color::parse).unwrap_or_default(), format);
    if let Some(id) = id {
        state.id = StoredValue::new(id);
    }
    state.disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    state.invalid = Signal::derive(move || invalid.get().unwrap_or(false));
    state.inline = inline;
    state.close_on_select = close_on_select;
    state.open_prop = open;
    state.on_change = on_value_change;
    state.on_change_end = on_value_change_end;
    state.on_open_change = on_open_change;
    if let Some(value) = value {
        Effect::new(move |_| {
            let text = value.get();
            if text != state.color.get_untracked().to_css(format) {
                if let Some(color) = Color::parse(&text) {
                    state.color.set(color.in_space(format.hsl()));
                }
            }
        });
    }
    root(state, class, name, children)
}

/// A picker whose state was made with `use_color_picker`.
#[component]
pub fn ColorPickerRootProvider(
    value: ColorPickerState,
    #[prop(optional, into)] name: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    root(value, class, name, children)
}

/// Hands the picker's state to its children: write `let:picker`.
#[component]
pub fn ColorPickerContext<F, V>(children: F) -> impl IntoView
where
    F: Fn(ColorPickerState) -> V + 'static,
    V: IntoView + 'static,
{
    children(expect_context::<ColorPickerState>())
}

/// A label for the hex input.
#[component]
pub fn ColorPickerLabel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let state = expect_context::<ColorPickerState>();
    view! {
        <label for=state.part_id("hex") data-slot="color-picker-label" class=format!("text-sm font-medium {class}")>
            {children()}
        </label>
    }
}

/// The row that holds the field and the trigger. The popover lines up
/// with it.
#[component]
pub fn ColorPickerControl(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let state = expect_context::<ColorPickerState>();
    view! {
        <div
            data-slot="color-picker-control"
            data-state=move || open_state(state.open.get())
            style=format!("anchor-name: --{}", state.id.get_value())
            class=format!("flex flex-row items-center gap-2 {class}")
        >
            {children()}
        </div>
    }
}

/// Opens the popover. Bare, it is a round button around its children, such
/// as a `ColorPickerSwatchPreview`; with a `variant`, it is a `Button`
/// with a visible label.
#[component]
pub fn ColorPickerTrigger(
    #[prop(optional)] variant: Option<Variant>,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let state = expect_context::<ColorPickerState>();
    let content = state.part_id("content");
    let expanded = move || state.open.get().to_string();
    match variant {
        Some(variant) => Either::Left(view! {
            <Button
                variant=variant
                size=size
                class=class
                disabled=state.disabled
                attr:data-slot="color-picker-trigger"
                attr:popovertarget=content.clone()
                attr:aria-controls=content
                attr:aria-haspopup="dialog"
                attr:aria-expanded=expanded
            >
                {children()}
            </Button>
        }),
        None => Either::Right(view! {
            <button
                type="button"
                data-slot="color-picker-trigger"
                data-state=move || open_state(state.open.get())
                popovertarget=content.clone()
                aria-controls=content
                aria-haspopup="dialog"
                aria-expanded=expanded
                aria-label=move || format!("Select color, current color {}", state.color.get().to_hex())
                disabled=move || state.disabled.get()
                class=format!(
                    "rounded-full outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50 {class}",
                )
            >
                {children()}
            </button>
        }),
    }
}

/// The popover, opening below the control (above it when there is no
/// room). Escape or a press outside closes it. On an `inline` picker it is
/// a plain column on the page.
#[component]
pub fn ColorPickerContent(
    /// Replaces the default gap and padding, `gap-3 p-3`.
    #[prop(into, default = "gap-3 p-3".to_string())]
    class: String,
    children: Children,
) -> impl IntoView {
    let state = expect_context::<ColorPickerState>();
    if state.inline {
        return Either::Left(view! {
            <div data-slot="color-picker-content" class=format!("flex w-full flex-col {class}")>
                {children()}
            </div>
        });
    }
    let node = NodeRef::<leptos::html::Div>::new();
    if let Some(open) = state.open_prop {
        Effect::new(move |_| {
            let want = open.get();
            let Some(panel) = node.get() else { return };
            if panel.matches(":popover-open").unwrap_or(false) != want {
                let _ = if want { panel.show_popover() } else { panel.hide_popover() };
            }
        });
    }
    // Fires after the popover opens or closes, whatever did it.
    let on_toggle = move |_| {
        let Some(panel) = node.get_untracked() else { return };
        let open = panel.matches(":popover-open").unwrap_or(false);
        state.open.set(open);
        if let Some(on_open_change) = state.on_open_change {
            on_open_change.run(open);
        }
        let first = panel
            .query_selector("[tabindex='0'], input:not([disabled]), button:not([disabled])")
            .ok()
            .flatten()
            .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
        if let (true, Some(first)) = (open, first) {
            let _ = first.focus();
        }
    };
    Either::Right(view! {
        <div
            node_ref=node
            id=state.part_id("content")
            popover="auto"
            role="dialog"
            aria-label="Color picker"
            data-slot="color-picker-content"
            data-state=move || open_state(state.open.get())
            style=format!("position-anchor: --{}", state.id.get_value())
            class=format!(
                "z-50 m-0 mt-2 w-64 flex-col rounded-control [&:popover-open]:flex border border-border bg-card text-foreground shadow-md outline-none [position-area:bottom_span-right] [position-try-fallbacks:flip-block] {class}",
            )
            on:toggle=on_toggle
        >
            {children()}
        </div>
    })
}

fn target(ev: &web_sys::PointerEvent) -> Option<web_sys::Element> {
    ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok())
}

/// Where the pointer is inside the element it is over, each axis from 0 to
/// 1, with y counted upward.
fn position(ev: &web_sys::PointerEvent) -> Option<(f64, f64)> {
    let rect = target(ev)?.get_bounding_client_rect();
    let x = (f64::from(ev.client_x()) - rect.left()) / rect.width();
    let y = 1.0 - (f64::from(ev.client_y()) - rect.top()) / rect.height();
    Some((x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)))
}

/// Starts a drag: the element keeps the pointer until it is released.
fn capture(ev: &web_sys::PointerEvent) -> bool {
    if ev.button() != 0 {
        return false;
    }
    ev.prevent_default();
    target(ev).is_some_and(|el| el.set_pointer_capture(ev.pointer_id()).is_ok())
}

fn dragging(ev: &web_sys::PointerEvent) -> bool {
    target(ev).is_some_and(|el| el.has_pointer_capture(ev.pointer_id()))
}

fn share(channel: Channel, color: Color) -> f64 {
    let (min, max, _) = channel.range();
    (color.channel(channel) - min) / (max - min)
}

fn at_share(channel: Channel, share: f64) -> f64 {
    let (min, max, _) = channel.range();
    min + share * (max - min)
}

/// A square to drag across, two channels at once, with a round thumb.
/// Saturation runs across and brightness up, or lightness in an `Hsla`
/// picker.
#[component]
pub fn ColorPickerArea(
    #[prop(optional)] x_channel: Option<Channel>,
    #[prop(optional)] y_channel: Option<Channel>,
    /// Lays a grid of dots over it, 8 pixels apart.
    #[prop(optional)]
    show_dots: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let state = expect_context::<ColorPickerState>();
    let x = x_channel.unwrap_or(Channel::Saturation);
    let y = y_channel.unwrap_or(if state.format.hsl() { Channel::Lightness } else { Channel::Brightness });
    let thumb = NodeRef::<leptos::html::Div>::new();
    let pick = move |ev: &web_sys::PointerEvent| {
        if let Some((fx, fy)) = position(ev) {
            let color = state.color.get_untracked();
            state.set(color.with_channel(x, at_share(x, fx)).with_channel(y, at_share(y, fy)));
        }
    };
    let down = move |ev: web_sys::PointerEvent| {
        if state.disabled.get_untracked() || !capture(&ev) {
            return;
        }
        pick(&ev);
        if let Some(thumb) = thumb.get_untracked() {
            let _ = thumb.focus();
        }
    };
    let up = move |ev: web_sys::PointerEvent| {
        if dragging(&ev) {
            state.commit();
        }
    };
    let key = move |ev: leptos::ev::KeyboardEvent| {
        if state.disabled.get_untracked() {
            return;
        }
        let by = if ev.shift_key() { 10.0 } else { 1.0 };
        let (channel, steps) = match ev.key().as_str() {
            "ArrowRight" => (x, by),
            "ArrowLeft" => (x, -by),
            "ArrowUp" => (y, by),
            "ArrowDown" => (y, -by),
            "PageUp" => (x, 10.0),
            "PageDown" => (x, -10.0),
            _ => return,
        };
        ev.prevent_default();
        let color = state.color.get_untracked();
        state.set(color.with_channel(channel, color.channel(channel) + steps * channel.range().2));
        state.commit();
    };
    let dots = if show_dots {
        "after:pointer-events-none after:absolute after:inset-0 after:rounded-[inherit] after:bg-[radial-gradient(circle,var(--border)_1px,transparent_1px)] after:bg-size-[8px_8px]"
    } else {
        ""
    };
    let thumb_style = move || {
        let color = state.color.get();
        format!(
            "left: {}%; top: {}%; background: {}",
            share(x, color) * 100.0,
            (1.0 - share(y, color)) * 100.0,
            color.opaque()
        )
    };
    let value_text = move || {
        let color = state.color.get();
        format!("{} {}, {} {}", x.name(), x.text(color.channel(x)), y.name(), y.text(color.channel(y)))
    };
    view! {
        <div
            role="group"
            data-slot="color-picker-area"
            class=format!("relative h-40 w-full touch-none overflow-hidden rounded-[8px] border border-border {dots} {class}")
            on:pointerdown=down
            on:pointermove=move |ev| if dragging(&ev) { pick(&ev) }
            on:pointerup=up
        >
            <div class="size-full rounded-[inherit]" style=move || area_background(state.color.get(), x, y) />
            <div
                node_ref=thumb
                role="slider"
                tabindex=move || if state.disabled.get() { "-1" } else { "0" }
                aria-roledescription="2D slider"
                aria-label=format!("{} and {}", x.name(), y.name())
                aria-valuetext=value_text
                aria-disabled=move || state.disabled.get().then_some("true")
                data-slot="color-picker-area-thumb"
                class="absolute size-4 -translate-1/2 rounded-full border-2 border-white shadow-sm outline-none ring-1 ring-black/10 focus-visible:ring-2 focus-visible:ring-ring dark:border-background dark:ring-white/20"
                style=thumb_style
                on:keydown=key
            />
        </div>
    }
}

/// A track for one channel, with a thumb. Put a
/// `ColorPickerTransparencyGrid` inside an alpha slider to show the
/// checkerboard through it.
#[component]
pub fn ColorPickerSlider(
    channel: Channel,
    /// Runs bottom to top instead of left to right.
    #[prop(optional)]
    vertical: bool,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let state = expect_context::<ColorPickerState>();
    let (min, max, step) = channel.range();
    let thumb = NodeRef::<leptos::html::Div>::new();
    let pick = move |ev: &web_sys::PointerEvent| {
        if let Some((fx, fy)) = position(ev) {
            let share = if vertical { fy } else { fx };
            state.set(state.color.get_untracked().with_channel(channel, at_share(channel, share)));
        }
    };
    let down = move |ev: web_sys::PointerEvent| {
        if state.disabled.get_untracked() || !capture(&ev) {
            return;
        }
        pick(&ev);
        if let Some(thumb) = thumb.get_untracked() {
            let _ = thumb.focus();
        }
    };
    let up = move |ev: web_sys::PointerEvent| {
        if dragging(&ev) {
            state.commit();
        }
    };
    let key = move |ev: leptos::ev::KeyboardEvent| {
        if state.disabled.get_untracked() {
            return;
        }
        let by = if ev.shift_key() { 10.0 } else { 1.0 };
        let now = state.color.get_untracked().channel(channel);
        let next = match ev.key().as_str() {
            "ArrowRight" | "ArrowUp" => now + by * step,
            "ArrowLeft" | "ArrowDown" => now - by * step,
            "PageUp" => now + 10.0 * step,
            "PageDown" => now - 10.0 * step,
            "Home" => min,
            "End" => max,
            _ => return,
        };
        ev.prevent_default();
        state.set(state.color.get_untracked().with_channel(channel, next));
        state.commit();
    };
    let (orientation, direction, track_size) =
        if vertical { ("vertical", "to top", "h-full w-3") } else { ("horizontal", "to right", "h-3 w-full") };
    let thumb_style = move || {
        let color = state.color.get();
        let at = share(channel, color) * 100.0;
        let fill = if channel == Channel::Hue { format!("hsl({} 100% 50%)", num(color.h)) } else { color.opaque() };
        if vertical {
            format!("left: 50%; top: {}%; background: {fill}", 100.0 - at)
        } else {
            format!("left: {at}%; top: 50%; background: {fill}")
        }
    };
    view! {
        <div
            data-slot="color-picker-channel-slider"
            data-channel=channel.name()
            data-orientation=orientation
            class=format!(
                "relative flex touch-none select-none items-center rounded-full data-[orientation=horizontal]:h-3 data-[orientation=horizontal]:w-full data-[orientation=vertical]:h-full data-[orientation=vertical]:min-h-32 data-[orientation=vertical]:w-3 data-[orientation=vertical]:flex-col group-data-disabled/color-picker:pointer-events-none group-data-disabled/color-picker:opacity-50 {class}",
            )
            on:pointerdown=down
            on:pointermove=move |ev| if dragging(&ev) { pick(&ev) }
            on:pointerup=up
        >
            {children.map(|children| children())}
            <div
                data-slot="color-picker-channel-slider-track"
                class=format!("relative grow overflow-hidden rounded-full {track_size}")
                style=move || format!("background-image: {}", track(state.color.get(), channel, direction))
            />
            <div
                node_ref=thumb
                role="slider"
                tabindex=move || if state.disabled.get() { "-1" } else { "0" }
                aria-label=channel.name()
                aria-orientation=orientation
                aria-valuemin=min
                aria-valuemax=max
                aria-valuenow=move || state.color.get().channel(channel)
                aria-valuetext=move || channel.text(state.color.get().channel(channel))
                aria-disabled=move || state.disabled.get().then_some("true")
                data-slot="color-picker-channel-slider-thumb"
                class="absolute size-4 shrink-0 -translate-1/2 rounded-full border-2 border-white shadow-sm outline-none ring-1 ring-black/10 focus-visible:ring-2 focus-visible:ring-ring dark:border-background dark:ring-white/20"
                style=thumb_style
                on:keydown=key
            />
        </div>
    }
}

/// A checkerboard that shows through see-through colors. It fills its
/// parent, under the parent's other children.
#[component]
pub fn ColorPickerTransparencyGrid(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <div
            aria-hidden="true"
            class=format!(
                "pointer-events-none absolute inset-0 rounded-[inherit] bg-white bg-[image:repeating-conic-gradient(#eee_0_25%,transparent_0_50%)] bg-size-[12px_12px] {class}",
            )
        />
    }
}

fn eye_dropper() -> Option<web_sys::js_sys::Promise> {
    use web_sys::js_sys::{Array, Function, Reflect};
    let class: Function = Reflect::get(&window(), &"EyeDropper".into()).ok()?.dyn_into().ok()?;
    let dropper = Reflect::construct(&class, &Array::new()).ok()?;
    let open: Function = Reflect::get(&dropper, &"open".into()).ok()?.dyn_into().ok()?;
    open.call0(&dropper).ok()?.dyn_into().ok()
}

/// Samples a color from anywhere on screen. Disabled in browsers without
/// the EyeDropper API (Firefox and Safari, for now).
#[component]
pub fn ColorPickerEyeDropperTrigger(
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(default = Size::IconSm)] size: Size,
) -> impl IntoView {
    let state = expect_context::<ColorPickerState>();
    let supported = web_sys::js_sys::Reflect::has(&window(), &"EyeDropper".into()).unwrap_or(false);
    let sample = move |_: leptos::ev::MouseEvent| {
        let Some(picked) = eye_dropper() else { return };
        leptos::task::spawn_local(async move {
            let Ok(result) = wasm_bindgen_futures::JsFuture::from(picked).await else { return };
            let hex = web_sys::js_sys::Reflect::get(&result, &"sRGBHex".into()).ok().and_then(|v| v.as_string());
            if let Some(color) = hex.as_deref().and_then(Color::parse) {
                let alpha = state.color.get_untracked().a;
                state.set(color.with_channel(Channel::Alpha, alpha));
                state.commit();
            }
        });
    };
    view! {
        <Button
            variant=variant
            size=size
            disabled=Signal::derive(move || !supported || state.disabled.get())
            attr:aria-label="Sample color"
            attr:data-slot="color-picker-eye-dropper"
            on:click=sample
        >
            <Icon d=PIPETTE />
        </Button>
    }
}

/// A row of swatch triggers.
#[component]
pub fn ColorPickerSwatchGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div data-slot="color-picker-swatch-group" class=format!("flex flex-wrap items-center gap-2 {class}")>
            {children()}
        </div>
    }
}

#[derive(Clone, Copy)]
struct SwatchCtx {
    color: Color,
    checked: Memo<bool>,
}

/// A button that sets the color to `value`. Pressed while the picker holds
/// that color.
#[component]
pub fn ColorPickerSwatchTrigger(
    #[prop(into)] value: String,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Replaces the default size and corner, `size-6 rounded-[8px]`.
    #[prop(into, default = "size-6 rounded-[8px]".to_string())]
    class: String,
    children: Children,
) -> impl IntoView {
    let state = expect_context::<ColorPickerState>();
    let color = Color::parse(&value).unwrap_or_default();
    let checked = Memo::new(move |_| state.color.get().same(color));
    provide_context(SwatchCtx { color, checked });
    let pick = move |_| {
        state.set(color);
        state.commit();
        if state.close_on_select && !state.inline {
            let panel = document()
                .get_element_by_id(&state.part_id("content"))
                .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
            if let Some(panel) = panel {
                let _ = panel.hide_popover();
            }
        }
    };
    view! {
        <button
            type="button"
            data-slot="color-picker-swatch-trigger"
            data-value=color.to_hex()
            data-state=move || if checked.get() { "checked" } else { "unchecked" }
            aria-label=color.to_hex()
            aria-pressed=move || checked.get().to_string()
            disabled=move || disabled.get().unwrap_or(false) || state.disabled.get()
            style=format!("--color: {}", color.to_css(Format::Rgba))
            class=format!(
                "relative flex items-center justify-center outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50 data-[state=checked]:ring-2 data-[state=checked]:ring-ring data-[state=checked]:ring-offset-2 data-[state=checked]:ring-offset-background {class}",
            )
            on:click=pick
        >
            {children()}
        </button>
    }
}

/// The color square inside a swatch trigger.
#[component]
pub fn ColorPickerSwatch(#[prop(optional, into)] class: String, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    let swatch = expect_context::<SwatchCtx>();
    view! {
        <div
            data-slot="color-picker-swatch"
            data-state=move || if swatch.checked.get() { "checked" } else { "unchecked" }
            style=format!("background: {}", swatch.color.to_css(Format::Rgba))
            class=format!("size-full shrink-0 overflow-hidden rounded-[inherit] border border-border {class}")
        >
            {children.map(|children| children())}
        </div>
    }
}

/// A mark over the selected swatch: a check, or its children.
#[component]
pub fn ColorPickerSwatchIndicator(
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let swatch = expect_context::<SwatchCtx>();
    let class = format!(
        "pointer-events-none absolute inset-0 z-10 flex items-center justify-center text-white [&_svg]:size-3 {class}",
    );
    view! {
        <Show when=move || swatch.checked.get()>
            <div data-slot="color-picker-swatch-indicator" class=class.clone()>
                {match children.clone() {
                    Some(children) => Either::Left(children()),
                    None => Either::Right(view! { <Icon d=CHECK /> }),
                }}
            </div>
        </Show>
    }
}

/// A text field for one channel, `Hex` when left out. A typed value applies
/// on Enter or when focus leaves; one it can't read snaps back. Inside an
/// `InputGroup` it takes the group's input style.
#[component]
pub fn ColorPickerInput(
    #[prop(default = Channel::Hex)] channel: Channel,
    /// Its accessible name; the channel's name when left out.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let state = expect_context::<ColorPickerState>();
    let grouped = use_context::<InGroup>().is_some();
    let text = move |color: Color| match channel {
        Channel::Hex => color.to_hex(),
        _ => num(color.channel(channel)),
    };
    let apply = move |input: web_sys::HtmlInputElement| {
        let typed = input.value();
        let now = state.color.get_untracked();
        let next = match channel {
            Channel::Hex => Color::parse(&typed).map(|color| {
                let color = now.with_rgb(color);
                if color.a < 1.0 { color } else { color.with_channel(Channel::Alpha, now.a) }
            }),
            _ => typed
                .trim()
                .trim_end_matches(['%', '°'])
                .parse::<f64>()
                .ok()
                .filter(|x| x.is_finite())
                .map(|x| now.with_channel(channel, x)),
        };
        if let Some(next) = next {
            state.set(next);
            state.commit();
        }
        input.set_value(&text(state.color.get_untracked()));
    };
    let (slot, base) = if grouped {
        ("input-group-control", GROUP_INPUT.to_string())
    } else {
        ("color-picker-input", format!("h-8 {FIELD}"))
    };
    let id = if channel == Channel::Hex { state.part_id("hex") } else { state.part_id(&channel.name().to_lowercase()) };
    view! {
        <input
            type="text"
            id=id
            data-slot=slot
            data-channel=channel.name().to_lowercase()
            aria-label=label.unwrap_or_else(|| channel.name().to_string())
            aria-invalid=move || state.invalid.get().then_some("true")
            inputmode=if channel == Channel::Hex { "text" } else { "decimal" }
            autocomplete="off"
            spellcheck="false"
            disabled=move || state.disabled.get()
            prop:value=move || text(state.color.get())
            class=format!("{base} {class}")
            on:change=move |ev| apply(event_target(&ev))
            on:keydown=move |ev| {
                if ev.key() == "Enter" {
                    apply(event_target(&ev));
                }
            }
        />
    }
}

/// A round chip of the current color, over a checkerboard for alpha.
#[component]
pub fn ColorPickerSwatchPreview(
    /// Replaces the default size, `size-4`.
    #[prop(into, default = "size-4".to_string())]
    class: String,
) -> impl IntoView {
    let state = expect_context::<ColorPickerState>();
    view! {
        <div
            aria-hidden="true"
            data-slot="color-picker-input-swatch"
            class=format!("pointer-events-none relative shrink-0 overflow-hidden rounded-full border border-border {class}")
        >
            <ColorPickerTransparencyGrid />
            <div class="absolute inset-0" style=move || format!("background: {}", state.color.get().to_css(Format::Rgba)) />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_read_and_print() {
        let coral = Color::parse("#EB5E41").unwrap();
        assert_eq!(coral.to_css(Format::Rgba), "rgba(235, 94, 65, 1)");
        assert_eq!(coral.to_css(Format::Hsla), "hsla(10.24, 80.95%, 58.82%, 1)");
        assert_eq!(coral.to_hex(), "#EB5E41");
        let red = Color::parse("#ef4444").unwrap();
        let hsb = [Channel::Hue, Channel::Saturation, Channel::Brightness].map(|c| num(red.channel(c)));
        assert_eq!(hsb, ["0", "71.55", "93.73"]);
        let amber = Color::parse("#F59E0B").unwrap().in_space(true);
        let hsl = [Channel::Hue, Channel::Saturation, Channel::Lightness].map(|c| num(amber.channel(c)));
        assert_eq!(hsl, ["37.69", "92.13", "50.2"]);
        let blue = Color::parse("#0485F7").unwrap();
        let rgb = [Channel::Red, Channel::Green, Channel::Blue].map(|c| num(blue.channel(c)));
        assert_eq!(rgb, ["4", "133", "247"]);
        assert_eq!(Color::parse("hsla(0, 100%, 50%, 0.5)").unwrap().to_css(Format::Rgba), "rgba(255, 0, 0, 0.5)");
        let green = Color::parse("hsla(136, 69%, 50%, 1)").unwrap();
        assert_eq!(green.to_css(Format::Hsla), "hsla(136, 69%, 50%, 1)");
        assert_eq!(Color::parse("rgba(82, 65, 235, 1)").unwrap().to_hex(), "#5241EB");
        assert_eq!(Color::parse("#f00").unwrap().to_hex(), "#FF0000");
        assert_eq!(Color::parse("10b981").unwrap().to_hex(), "#10B981");
        assert_eq!(num(Color::parse("#ff000080").unwrap().a), "0.5");
        for bad in ["zzz", "#12", "#ggg", "rgb(1, 2)", "hsl(a, b, c)", ""] {
            assert!(Color::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn hue_survives_black_and_gray() {
        let coral = Color::parse("#eb5e41").unwrap();
        let back = coral.with_channel(Channel::Brightness, 0.0).with_channel(Channel::Brightness, 92.16);
        assert_eq!(back.to_hex(), "#EB5E41");
        let hsl = coral.in_space(true);
        let back = hsl.with_channel(Channel::Lightness, 0.0).with_channel(Channel::Lightness, 58.82);
        assert_eq!(back.to_hex(), "#EB5E41");
        let gray = coral.with_rgb(Color::parse("#808080").unwrap());
        assert_eq!(num(gray.h), "10.24");
        assert_eq!(coral.with_channel(Channel::Red, 0.0).to_hex(), "#005E41");
    }
}
