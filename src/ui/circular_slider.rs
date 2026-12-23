use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// Degrees clockwise from the top of a point relative to the center.
fn angle_of(dx: f64, dy: f64) -> f64 {
    dx.atan2(-dy).to_degrees().rem_euclid(360.0)
}

#[derive(Clone, Copy)]
struct KnobCtx {
    value: RwSignal<f64>,
}

/// A knob: a ring that fills clockwise from the top as its thumb turns,
/// with its children in the middle. It holds an angle from 0 to 359, which
/// you map to your own scale.
#[component]
pub fn CircularSlider(
    #[prop(optional)] default_value: f64,
    /// The angle, when you keep it.
    #[prop(optional, into)]
    value: Option<RwSignal<f64>>,
    #[prop(optional, into)] on_value_change: Option<Callback<f64>>,
    #[prop(default = 1.0)] step: f64,
    /// The diameter in pixels.
    #[prop(default = 100.0)]
    size: f64,
    /// The ring's width in pixels.
    #[prop(default = 6.0)]
    thickness: f64,
    /// Ticks at these angles.
    #[prop(optional)]
    markers: &'static [f64],
    /// A tick on every step.
    #[prop(optional)]
    markers_at_steps: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// The arc and the thumb turn red, with `aria-invalid`.
    #[prop(optional, into)]
    invalid: MaybeProp<bool>,
    /// Focusable, but drags and keys change nothing.
    #[prop(optional)]
    read_only: bool,
    /// Names the thumb; put the unit in it, such as Hue in degrees.
    #[prop(optional, into)]
    label: Option<String>,
    /// Posts the angle with a form.
    #[prop(optional, into)]
    name: Option<String>,
    #[prop(optional, into)] class: String,
    /// What sits in the middle, such as a `CircularSliderValue`.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let angle = value.unwrap_or_else(|| RwSignal::new(default_value));
    provide_context(KnobCtx { value: angle });
    let off = Signal::derive(move || disabled.get().unwrap_or(false));
    let bad = Signal::derive(move || invalid.get().unwrap_or(false));
    let thumb = NodeRef::<leptos::html::Span>::new();
    let set = move |next: f64| {
        let next = ((next / step).round() * step).clamp(0.0, 359.0);
        if next != angle.get_untracked() {
            angle.set(next);
            if let Some(on_value_change) = on_value_change {
                on_value_change.run(next);
            }
        }
    };
    let locked = move || off.get_untracked() || read_only;
    let pick = move |ev: &web_sys::PointerEvent| {
        let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let rect = el.get_bounding_client_rect();
        let dx = f64::from(ev.client_x()) - (rect.left() + rect.width() / 2.0);
        let dy = f64::from(ev.client_y()) - (rect.top() + rect.height() / 2.0);
        set(angle_of(dx, dy));
    };
    let key = move |ev: leptos::ev::KeyboardEvent| {
        if locked() {
            return;
        }
        let now = angle.get_untracked();
        let big = step * 10.0;
        let jump = |dir: f64| if dir > 0.0 { ((now / big).floor() + 1.0) * big } else { ((now / big).ceil() - 1.0) * big };
        let next = match (ev.key().as_str(), ev.shift_key()) {
            ("ArrowRight" | "ArrowDown", false) => now + step,
            ("ArrowLeft" | "ArrowUp", false) => now - step,
            ("ArrowRight" | "ArrowDown", true) => jump(1.0),
            ("ArrowLeft" | "ArrowUp", true) => jump(-1.0),
            ("Home", _) => 0.0,
            ("End", _) => 359.0,
            _ => return,
        };
        ev.prevent_default();
        set(next);
    };
    let radius = size / 2.0 - thickness / 2.0;
    let around = 2.0 * std::f64::consts::PI * radius;
    let ticks: Vec<f64> = if markers_at_steps {
        (0..).map(|i| f64::from(i) * step).take_while(|a| *a < 360.0).collect()
    } else {
        markers.to_vec()
    };
    view! {
        <div
            data-slot="circular-slider"
            data-disabled=move || off.get().then_some("")
            data-invalid=move || bad.get().then_some("")
            style=format!("width: {size}px; height: {size}px")
            class=format!("relative inline-flex flex-col items-center justify-center data-disabled:pointer-events-none data-disabled:opacity-64 {class}")
        >
            <div
                class="group/circular-slider-control absolute inset-0 touch-none select-none"
                on:pointerdown=move |ev| {
                    if locked() || ev.button() != 0 {
                        return;
                    }
                    ev.prevent_default();
                    if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                        let _ = el.set_pointer_capture(ev.pointer_id());
                    }
                    if let Some(thumb) = thumb.get_untracked() {
                        let _ = thumb.focus();
                    }
                    pick(&ev);
                }
                on:pointermove=move |ev| {
                    let held = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|el| el.has_pointer_capture(ev.pointer_id()));
                    if held {
                        pick(&ev);
                    }
                }
            >
                <svg aria-hidden="true" width=size height=size viewBox=format!("0 0 {size} {size}") class="pointer-events-none -rotate-90">
                    <circle cx=size / 2.0 cy=size / 2.0 r=radius fill="transparent" stroke-width=thickness class="stroke-muted" />
                    <circle
                        cx=size / 2.0
                        cy=size / 2.0
                        r=radius
                        fill="transparent"
                        stroke-width=thickness
                        stroke-dasharray=move || {
                            let filled = around * angle.get() / 360.0;
                            format!("{filled} {}", around - filled)
                        }
                        class="stroke-primary [stroke-linecap:round] in-data-invalid:stroke-destructive"
                    />
                </svg>
                <div aria-hidden="true" class="pointer-events-none absolute inset-0">
                    {ticks
                        .into_iter()
                        .map(|mark| {
                            let reached = move || mark <= angle.get();
                            view! {
                                <div class="absolute inset-0" style=format!("rotate: {mark}deg")>
                                    <span
                                        class=move || if reached() { "absolute left-1/2 w-0.5 -translate-x-1/2 rounded-px bg-primary-foreground/70" } else { "absolute left-1/2 w-0.5 -translate-x-1/2 rounded-px bg-border" }
                                        style=format!("top: 1px; height: {}px", thickness - 2.0)
                                    />
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
                <div
                    class="pointer-events-none absolute inset-0 z-10 flex items-center justify-center outline-none"
                    style=move || format!("rotate: {}deg", angle.get())
                >
                    <span
                        node_ref=thumb
                        role="slider"
                        tabindex=move || if off.get() { "-1" } else { "0" }
                        aria-label=label
                        aria-valuemin="0"
                        aria-valuemax="359"
                        aria-valuenow=move || angle.get()
                        aria-invalid=move || bad.get().then_some("true")
                        aria-readonly=read_only.then_some("true")
                        aria-disabled=move || off.get().then_some("true")
                        style=format!("inset-block-start: calc(50% - {}px); inset-inline-start: calc(50% - 8px)", radius + 8.0)
                        class="pointer-events-auto absolute size-4 shrink-0 rounded-full bg-white shadow-xs outline-none ring-2 ring-border transition-[box-shadow] hover:cursor-grab hover:ring-[3px] focus-visible:ring-[3px] focus-visible:ring-ring/50 active:ring-[3px] in-data-invalid:ring-destructive in-data-disabled:pointer-events-none"
                        on:keydown=key
                    />
                </div>
            </div>
            <span class="pointer-events-none z-10 flex flex-col items-center gap-0.5 font-medium tabular-nums [&_svg]:size-4 [&_svg]:shrink-0">
                {children.map(|children| children())}
            </span>
            {name.map(|name| view! { <input type="hidden" name=name prop:value=move || angle.get().to_string() /> })}
        </div>
    }
}

/// The angle as a number, with an optional `prefix` and `suffix`.
#[component]
pub fn CircularSliderValue(
    #[prop(optional, into)] prefix: String,
    #[prop(optional, into)] suffix: String,
) -> impl IntoView {
    let knob = expect_context::<KnobCtx>();
    view! { <span>{prefix} {move || knob.value.get()} {suffix}</span> }
}

/// A small label over the value in the middle of the knob.
#[component]
pub fn CircularSliderLabel(children: Children) -> impl IntoView {
    view! { <span class="text-xs font-normal text-muted-foreground">{children()}</span> }
}

#[cfg(test)]
mod tests {
    use super::angle_of;

    #[test]
    fn angles_read_clockwise() {
        assert_eq!(angle_of(1.0, 0.0), 90.0);
        assert_eq!(angle_of(-1.0, 0.0), 270.0);
    }
}
