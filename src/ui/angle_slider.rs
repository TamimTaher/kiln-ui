use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// The angle in degrees, clockwise from the top, of a point relative to a
/// center: 0 to under 360.
fn angle_of(dx: f64, dy: f64) -> f64 {
    dx.atan2(-dy).to_degrees().rem_euclid(360.0)
}

fn snap(angle: f64, step: f64) -> f64 {
    let snapped = (angle / step).round() * step;
    if snapped >= 360.0 { 0.0 } else { snapped }
}

/// A round dial with one thumb for an angle from 0 at the top, clockwise to
/// 359: a rotation, a compass heading, a gradient's direction. Drag the
/// thumb, or press anywhere on the dial to move it there.
#[component]
pub fn AngleSlider(
    #[prop(optional)] default_value: f64,
    /// The angle, when you keep it.
    #[prop(optional, into)]
    value: Option<RwSignal<f64>>,
    #[prop(optional, into)] on_value_change: Option<Callback<f64>>,
    #[prop(default = 1.0)] step: f64,
    /// Ticks at these angles.
    #[prop(optional)]
    markers: &'static [f64],
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// A visible label above the dial, which names the thumb.
    #[prop(optional, into)]
    label: Option<String>,
    /// Names the thumb when there is no visible label.
    #[prop(optional, into)]
    aria_label: Option<String>,
    /// Shows the angle under the dial, `45deg` by default.
    #[prop(default = true)]
    show_value: bool,
    /// Writes the readout yourself.
    #[prop(optional, into)]
    value_text: Option<Callback<f64, String>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let angle = value.unwrap_or_else(|| RwSignal::new(default_value));
    let off = Signal::derive(move || disabled.get().unwrap_or(false));
    let thumb = NodeRef::<leptos::html::Div>::new();
    let label_id = format!("angle-slider-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let set = move |next: f64| {
        let next = next.clamp(0.0, 359.0);
        if next != angle.get_untracked() {
            angle.set(next);
            if let Some(on_value_change) = on_value_change {
                on_value_change.run(next);
            }
        }
    };
    let pick = move |ev: &web_sys::PointerEvent| {
        let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let rect = el.get_bounding_client_rect();
        let dx = f64::from(ev.client_x()) - (rect.left() + rect.width() / 2.0);
        let dy = f64::from(ev.client_y()) - (rect.top() + rect.height() / 2.0);
        set(snap(angle_of(dx, dy), step));
    };
    let down = move |ev: web_sys::PointerEvent| {
        if off.get_untracked() || ev.button() != 0 {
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
    };
    let key = move |ev: leptos::ev::KeyboardEvent| {
        if off.get_untracked() {
            return;
        }
        let now = angle.get_untracked();
        let big = step * 10.0;
        // Shift jumps land on a multiple of ten steps.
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
    let readout = move || {
        let a = angle.get();
        value_text.map_or_else(|| format!("{a}deg"), |text| text.run(a))
    };
    view! {
        <div
            data-slot="angle-slider"
            data-disabled=move || off.get().then_some("")
            class=format!("inline-flex flex-col items-center gap-4 data-disabled:pointer-events-none data-disabled:opacity-64 data-disabled:grayscale {class}")
        >
            {label.map(|label| {
                view! {
                    <span
                        id=label_id.clone()
                        class="select-none text-sm font-medium"
                        on:click=move |_| {
                            if let Some(thumb) = thumb.get_untracked() {
                                let _ = thumb.focus();
                            }
                        }
                    >
                        {label}
                    </span>
                }
            })}
            <div
                class="relative flex size-[var(--size)] select-none items-center justify-center rounded-full bg-muted shadow-[inset_0_2px_4px_rgb(0_0_0/0.06)] [--size:100px] [--thumb-width:3px] [--track-width:4px] before:pointer-events-none before:absolute before:inset-[var(--track-width)] before:rounded-full before:bg-background before:shadow-[inset_0_1px_3px_rgb(0_0_0/0.08)] after:pointer-events-none after:absolute after:z-1 after:size-1.5 after:rounded-full after:bg-muted-foreground has-focus-visible:ring-[3px] has-focus-visible:ring-ring/30"
                on:pointerdown=down
                on:pointermove=move |ev| {
                    let held = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|el| el.has_pointer_capture(ev.pointer_id()));
                    if held {
                        pick(&ev);
                    }
                }
            >
                <div aria-hidden="true" class="pointer-events-none absolute inset-0 z-0 rounded-full">
                    {markers
                        .iter()
                        .map(|&mark| {
                            let state = move || {
                                let a = angle.get();
                                if mark == a { "at-value" } else if mark < a { "under-value" } else { "over-value" }
                            };
                            view! {
                                <div
                                    data-state=state
                                    style=format!("rotate: {mark}deg")
                                    class="absolute inset-y-0 left-[calc(50%-1px)] w-0.5 before:absolute before:left-1/2 before:top-1.5 before:h-1.5 before:w-0.5 before:-translate-x-1/2 before:rounded-px before:bg-border data-[state=at-value]:before:bg-primary data-[state=under-value]:before:bg-primary/40"
                                />
                            }
                        })
                        .collect_view()}
                </div>
                <div
                    node_ref=thumb
                    role="slider"
                    tabindex=move || if off.get() { "-1" } else { "0" }
                    aria-labelledby=label_id.clone()
                    aria-label=aria_label
                    aria-valuemin="0"
                    aria-valuemax="359"
                    aria-valuenow=move || angle.get()
                    aria-valuetext=move || format!("{}°", angle.get())
                    aria-disabled=move || off.get().then_some("true")
                    style=move || format!("rotate: {}deg", angle.get())
                    class="absolute inset-y-0 left-[calc(50%-var(--thumb-width)/2)] z-2 w-[var(--thumb-width)] outline-none before:absolute before:left-1/2 before:top-1 before:size-2.5 before:-translate-x-1/2 before:rounded-full before:border-2 before:border-background before:bg-primary before:shadow-xs before:transition-transform after:absolute after:left-1/2 after:top-3.5 after:h-[calc(var(--size)/2-18px)] after:w-0.5 after:-translate-x-1/2 after:rounded-px after:bg-linear-to-b after:from-primary after:to-transparent active:before:scale-110 motion-reduce:before:transition-none"
                    on:keydown=key
                />
            </div>
            {show_value.then(|| view! { <span class="text-xl font-semibold leading-none tabular-nums">{readout}</span> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles_read_clockwise_from_the_top() {
        assert_eq!(angle_of(0.0, -1.0), 0.0);
        assert_eq!(angle_of(1.0, 0.0), 90.0);
        assert_eq!(angle_of(0.0, 1.0), 180.0);
        assert_eq!(angle_of(-1.0, 0.0), 270.0);
        assert_eq!(snap(359.6, 1.0), 0.0);
        assert_eq!(snap(52.0, 15.0), 45.0);
    }
}
