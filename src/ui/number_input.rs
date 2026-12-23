use super::icon::Icon;
use leptos::html::Input;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};

const PLUS: &str = "M12 5v14M5 12h14";
const MINUS: &str = "M5 12h14";

#[derive(Clone, Copy, Default, PartialEq)]
pub enum NumberInputSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl NumberInputSize {
    fn height(self) -> &'static str {
        match self {
            NumberInputSize::Sm => "h-7",
            NumberInputSize::Md => "h-8",
            NumberInputSize::Lg => "h-9",
        }
    }
}

/// Decimal places in `step`, so 0.1 + 0.2 shows as 0.3.
fn places(step: f64) -> i32 {
    let text = format!("{step}");
    text.split_once('.').map_or(0, |(_, decimals)| decimals.len() as i32)
}

fn round_to(value: f64, places: i32) -> f64 {
    let scale = 10f64.powi(places);
    (value * scale).round() / scale
}

/// A plain number, without floating-point noise: 0.30000000000000004 → "0.3".
fn plain(value: f64) -> String {
    format!("{}", round_to(value, 10))
}

/// Keeps only what can be part of a number: digits, one leading minus and
/// one decimal point.
fn number_chars(text: &str, allow_minus: bool) -> String {
    let mut out = String::new();
    for c in text.chars() {
        let keep = c.is_ascii_digit()
            || (c == '-' && allow_minus && out.is_empty())
            || (c == '.' && !out.contains('.'));
        if keep {
            out.push(c);
        }
    }
    out
}

/// A field for one number, with step buttons and limits it stays inside.
///
/// It is a text field that keeps letters out, not `type="number"`, so it
/// behaves the same in every browser. While focused it shows the plain number;
/// on blur the value is clamped to `min` and `max` and shown through
/// `format`. Up and Down step it, Page Up and Page Down by ten steps, Home and
/// End jump to the limits.
#[component]
pub fn NumberInput(
    /// The number, when you hold it. Pair it with `on_change`.
    #[prop(optional, into)]
    value: Option<Signal<f64>>,
    /// The starting number, when the field holds it.
    #[prop(optional)]
    default_value: f64,
    /// Runs with the new number after a step, or as a typed number parses.
    #[prop(optional, into)]
    on_change: Option<Callback<f64>>,
    #[prop(optional)] min: Option<f64>,
    #[prop(optional)] max: Option<f64>,
    /// How far one step moves. Results are rounded to its decimal places.
    #[prop(default = 1.0)]
    step: f64,
    /// How the number shows when the field isn't focused, such as `$19.00`.
    #[prop(optional, into)]
    format: Option<Callback<f64, String>>,
    /// Show the − and + buttons. Turn off for a dense table cell.
    #[prop(default = true)]
    buttons: bool,
    /// Turning the mouse wheel over the focused field steps it.
    #[prop(optional)]
    allow_mouse_wheel: bool,
    /// A label above the field that changes the value when dragged sideways.
    #[prop(optional, into)]
    scrub_label: Option<String>,
    /// The input's id, for a `<label for>`.
    #[prop(optional, into)]
    id: Option<String>,
    /// Names the field when no label points at `id`.
    #[prop(optional, into)]
    label: Option<String>,
    /// Posts the plain number with a form under this name.
    #[prop(optional, into)]
    name: Option<String>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] invalid: MaybeProp<bool>,
    #[prop(optional)] size: NumberInputSize,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let places = places(step);
    let clamp = move |v: f64| {
        let v = min.map_or(v, |min| v.max(min));
        max.map_or(v, |max| v.min(max))
    };
    let number = RwSignal::new(clamp(value.map_or(default_value, |value| value.get_untracked())));
    if let Some(value) = value {
        Effect::new(move |_| number.set(clamp(value.get())));
    }
    let editing = RwSignal::new(false);
    let input = NodeRef::<Input>::new();
    let disabled = move || disabled.get().unwrap_or(false);
    let shown = move |v: f64| format.map_or_else(|| plain(v), |format| format.run(v));

    let commit = move |v: f64| {
        let v = clamp(v);
        if number.get_untracked() != v {
            number.set(v);
            if let Some(on_change) = on_change {
                on_change.run(v);
            }
        }
    };
    let step_by = move |steps: f64| {
        if disabled() {
            return;
        }
        commit(round_to(number.get_untracked() + steps * step, places));
        if let Some(element) = input.get() {
            element.set_value(&plain(number.get_untracked()));
        }
    };
    // What the field shows when it isn't being typed in.
    Effect::new(move |_| {
        let v = number.get();
        if !editing.get() {
            if let Some(element) = input.get() {
                element.set_value(&shown(v));
            }
        }
    });

    let on_input = move |ev: leptos::ev::Event| {
        let typed = event_target_value(&ev);
        let kept = number_chars(&typed, min.is_none_or(|min| min < 0.0));
        if kept != typed {
            if let Some(element) = input.get() {
                element.set_value(&kept);
            }
        }
        if let Ok(v) = kept.parse::<f64>() {
            // Out-of-range numbers wait for blur, so 1 on the way to 15 isn't refused.
            if min.is_none_or(|min| v >= min) && max.is_none_or(|max| v <= max) {
                commit(v);
            }
        }
    };
    let on_blur = move |_| {
        if let Some(element) = input.get() {
            // An unparseable entry falls back to the last good number.
            if let Ok(v) = element.value().parse::<f64>() {
                commit(v);
            }
            editing.set(false);
            element.set_value(&shown(number.get_untracked()));
        }
    };
    let on_focus = move |_| {
        editing.set(true);
        if let Some(element) = input.get() {
            element.set_value(&plain(number.get_untracked()));
        }
    };
    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        let steps = match ev.key().as_str() {
            "ArrowUp" => 1.0,
            "ArrowDown" => -1.0,
            "PageUp" => 10.0,
            "PageDown" => -10.0,
            "Home" if min.is_some() => {
                ev.prevent_default();
                commit(min.unwrap_or_default());
                if let Some(element) = input.get() {
                    element.set_value(&plain(number.get_untracked()));
                }
                return;
            }
            "End" if max.is_some() => {
                ev.prevent_default();
                commit(max.unwrap_or_default());
                if let Some(element) = input.get() {
                    element.set_value(&plain(number.get_untracked()));
                }
                return;
            }
            _ => return,
        };
        ev.prevent_default();
        step_by(steps);
    };

    // The wheel listener goes on the element itself, not passive, so that
    // stepping the value can stop the page from scrolling.
    if allow_mouse_wheel {
        Effect::new(move |_| {
            let Some(element) = input.get() else { return };
            let field = element.clone();
            let on_wheel = Closure::<dyn Fn(web_sys::WheelEvent)>::new(move |ev: web_sys::WheelEvent| {
                if document().active_element().as_ref() != Some(field.as_ref()) {
                    return;
                }
                ev.prevent_default();
                step_by(if ev.delta_y() < 0.0 { 1.0 } else { -1.0 });
            });
            let options = web_sys::AddEventListenerOptions::new();
            options.set_passive(false);
            let _ = element.add_event_listener_with_callback_and_add_event_listener_options(
                "wheel",
                on_wheel.as_ref().unchecked_ref(),
                &options,
            );
            // ponytail: the listener lives as long as the page; fine for a
            // field, revisit if fields are created and destroyed by the thousand.
            on_wheel.forget();
        });
    }

    // Scrubbing: drag the label sideways, one step per four pixels.
    let scrub_from = StoredValue::new(None::<(i32, f64)>);
    let scrub_down = move |ev: leptos::ev::PointerEvent| {
        if disabled() || ev.button() != 0 {
            return;
        }
        if let Some(target) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
            let _ = target.set_pointer_capture(ev.pointer_id());
        }
        ev.prevent_default();
        scrub_from.set_value(Some((ev.client_x(), number.get_untracked())));
    };
    let scrub_move = move |ev: leptos::ev::PointerEvent| {
        if let Some((x, start)) = scrub_from.get_value() {
            let steps = ((ev.client_x() - x) / 4) as f64;
            commit(round_to(start + steps * step, places));
        }
    };
    let scrub_up = move |_: leptos::ev::PointerEvent| scrub_from.set_value(None);

    let at_min = move || min.is_some_and(|min| number.get() <= min);
    let at_max = move || max.is_some_and(|max| number.get() >= max);
    let button = "grid w-9 shrink-0 cursor-pointer place-items-center text-muted-foreground outline-none \
        transition-colors hover:bg-foreground/5 hover:text-foreground disabled:pointer-events-none \
        disabled:opacity-50 [&_svg]:size-4";
    let label_for = id.clone();
    // Phones show digits only when the number can't be negative or fractional.
    let whole = places == 0 && min.is_some_and(|min| min >= 0.0);
    let keypad = if whole { "numeric" } else { "decimal" };

    view! {
        <div data-slot="number-input" class=format!("grid w-full gap-2 {class}")>
            {scrub_label
                .map(|text| {
                    view! {
                        <label
                            for=label_for
                            class="w-fit cursor-ew-resize touch-none select-none text-sm font-medium"
                            on:pointerdown=scrub_down
                            on:pointermove=scrub_move
                            on:pointerup=scrub_up
                            on:pointercancel=scrub_up
                        >
                            {text}
                        </label>
                    }
                })}
            <div class=move || {
                format!(
                    "flex w-full min-w-0 items-stretch overflow-hidden rounded-control border has-[input:focus-visible]:border-ring has-[input:focus-visible]:ring-3 has-[input:focus-visible]:ring-ring/50 dark:bg-input/30 {} {}",
                    size.height(),
                    match (invalid.get().unwrap_or(false), disabled()) {
                        (true, _) => "border-destructive ring-destructive/20 dark:border-destructive/50",
                        (false, true) => "border-border opacity-50 dark:border-input",
                        (false, false) => "border-border dark:border-input",
                    },
                )
            }>
                {buttons
                    .then(|| {
                        view! {
                            <button
                                type="button"
                                tabindex="-1"
                                aria-label="Decrement"
                                class=button
                                disabled=move || disabled() || at_min()
                                on:mousedown=|ev| ev.prevent_default()
                                on:click=move |_| step_by(-1.0)
                            >
                                <Icon d=MINUS />
                            </button>
                        }
                    })}
                <input
                    node_ref=input
                    id=id
                    r#type="text"
                    role="spinbutton"
                    inputmode=keypad
                    autocomplete="off"
                    aria-label=label
                    aria-valuenow=move || plain(number.get())
                    aria-valuemin=min.map(plain)
                    aria-valuemax=max.map(plain)
                    aria-valuetext=move || format.map(|format| format.run(number.get()))
                    aria-invalid=move || invalid.get().unwrap_or(false).then_some("true")
                    disabled=disabled
                    class="min-w-0 flex-1 bg-transparent px-2 text-center text-sm tabular-nums outline-none disabled:cursor-not-allowed"
                    on:input=on_input
                    on:focus=on_focus
                    on:blur=on_blur
                    on:keydown=on_keydown
                />
                {buttons
                    .then(|| {
                        view! {
                            <button
                                type="button"
                                tabindex="-1"
                                aria-label="Increment"
                                class=button
                                disabled=move || disabled() || at_max()
                                on:mousedown=|ev| ev.prevent_default()
                                on:click=move |_| step_by(1.0)
                            >
                                <Icon d=PLUS />
                            </button>
                        }
                    })}
            </div>
            {name
                .map(|name| {
                    view! {
                        <input
                            type="hidden"
                            name=name
                            disabled=disabled
                            prop:value=move || plain(number.get())
                        />
                    }
                })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_stay_clean() {
        assert_eq!(places(0.1), 1);
        assert_eq!(places(5.0), 0);
        assert_eq!(round_to(0.1 + 0.2, places(0.1)), 0.3);
        assert_eq!(plain(0.1 + 0.2), "0.3");
        assert_eq!(number_chars("-1a2.3.4-", true), "-12.34");
        assert_eq!(number_chars("-12", false), "12");
    }
}
