use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// `value` snapped to the nearest step from `min`, inside `[min, max]`.
fn snap(value: f64, min: f64, max: f64, step: f64) -> f64 {
    let steps = ((value - min) / step).round();
    // Rounded again so 0.1 steps don't print as 0.30000000000000004.
    (((min + steps * step) * 1e9).round() / 1e9).clamp(min, max)
}

/// Sets thumb `at` to `value`, pushing the thumbs it runs into along.
fn place(values: &mut [f64], at: usize, value: f64) {
    values[at] = value;
    for i in at + 1..values.len() {
        values[i] = values[i].max(value);
    }
    for i in 0..at {
        values[i] = values[i].min(value);
    }
}

/// A track with one or more thumbs for picking a value or a range. Each
/// thumb is a slider the arrow keys move one step at a time.
#[component]
pub fn Slider(
    /// One value per thumb at the start.
    #[prop(optional)]
    default_value: Vec<f64>,
    /// The values, when you keep them.
    #[prop(optional, into)]
    value: Option<RwSignal<Vec<f64>>>,
    /// Runs on every move, a drag included.
    #[prop(optional, into)]
    on_value_change: Option<Callback<Vec<f64>>>,
    /// Runs when a drag ends or a key is pressed.
    #[prop(optional, into)]
    on_value_commit: Option<Callback<Vec<f64>>>,
    #[prop(default = 0.0)] min: f64,
    #[prop(default = 100.0)] max: f64,
    #[prop(default = 1.0)] step: f64,
    /// The step for Page Up, Page Down and Shift with an arrow.
    #[prop(default = 10.0)]
    large_step: f64,
    /// Runs bottom to top; give it a height.
    #[prop(optional)]
    vertical: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Stretches the active thumb and glides on a track press.
    #[prop(optional)] animated: bool,
    /// Names every thumb, when there is no visible `title`.
    #[prop(optional, into)]
    label: Option<String>,
    /// A visible label above the track, with the values beside it.
    #[prop(optional, into)]
    title: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let start = if default_value.is_empty() { vec![min] } else { default_value };
    let values = value.unwrap_or_else(|| RwSignal::new(start));
    let off = Signal::derive(move || disabled.get().unwrap_or(false));
    let control = NodeRef::<leptos::html::Div>::new();
    let active = StoredValue::new(0usize);
    let pressed = RwSignal::new(None::<usize>);
    let glide = RwSignal::new(false);
    let motion = |animated: bool| if animated {
        "motion-safe:transition-[width,height,color,box-shadow] motion-safe:duration-240 motion-safe:ease-[cubic-bezier(.2,1.2,.45,1)] motion-safe:data-glide:transition-[inset-inline-start,top,width,height,color,box-shadow] motion-safe:data-stretch:data-[orientation=horizontal]:w-3.5 motion-safe:data-stretch:data-[orientation=vertical]:h-3.5"
    } else { "transition-[color,box-shadow]" };
    let share = move |v: f64| ((v - min) / (max - min)).clamp(0.0, 1.0) * 100.0;
    let set = move |at: usize, v: f64| {
        let mut next = values.get_untracked();
        place(&mut next, at, snap(v, min, max, step).clamp(min, max));
        if next != values.get_untracked() {
            values.set(next.clone());
            if let Some(on_value_change) = on_value_change {
                on_value_change.run(next);
            }
        }
    };
    let commit = move || {
        if let Some(on_value_commit) = on_value_commit {
            on_value_commit.run(values.get_untracked());
        }
    };
    let rtl = move || control.get_untracked().is_some_and(|c| c.matches(":dir(rtl)").unwrap_or(false));
    // The value under the pointer.
    let at_pointer = move |ev: &web_sys::PointerEvent| {
        let rect = control.get_untracked()?.get_bounding_client_rect();
        let share = if vertical {
            1.0 - (f64::from(ev.client_y()) - rect.top()) / rect.height()
        } else {
            let s = (f64::from(ev.client_x()) - rect.left()) / rect.width();
            if rtl() { 1.0 - s } else { s }
        };
        Some(min + share.clamp(0.0, 1.0) * (max - min))
    };
    let down = move |ev: web_sys::PointerEvent| {
        if off.get_untracked() || ev.button() != 0 {
            return;
        }
        let Some(v) = at_pointer(&ev) else { return };
        ev.prevent_default();
        // The nearest thumb takes the press; ties go to the one that can move.
        let now = values.get_untracked();
        let at = now
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1 - v).abs().total_cmp(&(b.1 - v).abs()).then(if v > *a.1 { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less }))
            .map_or(0, |(i, _)| i);
        active.set_value(at);
        if animated {
            let thumb_press = ev.target().and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                .is_some_and(|target| target.closest("[data-slot=slider-thumb]").ok().flatten().is_some());
            pressed.set(Some(at));
            glide.set(!thumb_press);
        }
        if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
            let _ = el.set_pointer_capture(ev.pointer_id());
            if let Some(thumb) = el.query_selector_all("[role=slider]").ok().and_then(|l| l.item(at as u32)).and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) {
                let _ = thumb.focus();
            }
        }
        set(at, v);
    };
    let dragging = |ev: &web_sys::PointerEvent| {
        ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|el| el.has_pointer_capture(ev.pointer_id()))
    };
    let fill = move || {
        let v = values.get();
        let (low, high) = if v.len() > 1 { (share(v[0]), share(v[v.len() - 1])) } else { (0.0, share(v[0])) };
        if vertical {
            format!("bottom: {low}%; height: {}%", high - low)
        } else {
            format!("inset-inline-start: {low}%; width: {}%", high - low)
        }
    };
    let count = values.get_untracked().len();
    let thumb_label = label.or_else(|| title.clone());
    let thumbs = (0..count)
        .map(|at| {
            let key = move |ev: leptos::ev::KeyboardEvent| {
                if off.get_untracked() {
                    return;
                }
                let now = values.get_untracked();
                let v = now[at];
                let big = if ev.shift_key() { large_step } else { step };
                let flip = if rtl() && !vertical { -1.0 } else { 1.0 };
                let next = match ev.key().as_str() {
                    "ArrowRight" => v + big * flip,
                    "ArrowLeft" => v - big * flip,
                    "ArrowUp" => v + big,
                    "ArrowDown" => v - big,
                    "PageUp" => v + large_step,
                    "PageDown" => v - large_step,
                    "Home" => if at > 0 { now[at - 1] } else { min },
                    "End" => if at + 1 < now.len() { now[at + 1] } else { max },
                    _ => return,
                };
                ev.prevent_default();
                if animated { glide.set(false); }
                set(at, next);
                commit();
            };
            let style = move || {
                let p = share(values.get()[at]);
                if vertical { format!("top: {}%; inset-inline-start: 50%", 100.0 - p) } else { format!("inset-inline-start: {p}%; top: 50%") }
            };
            view! {
                <div
                    role="slider"
                    tabindex=move || if off.get() { "-1" } else { "0" }
                    aria-label=thumb_label.clone()
                    aria-valuemin=min
                    aria-valuemax=max
                    aria-valuenow=move || values.get()[at]
                    aria-orientation=if vertical { "vertical" } else { "horizontal" }
                    aria-disabled=move || off.get().then_some("true")
                    data-slot="slider-thumb"
                    data-orientation=if vertical { "vertical" } else { "horizontal" }
                    data-stretch=move || (animated && pressed.get() == Some(at)).then_some("")
                    data-glide=move || (animated && glide.get()).then_some("")
                    class=format!("absolute block size-3 shrink-0 select-none rounded-full border border-ring bg-white ring-ring/50 after:absolute after:-inset-2 hover:ring-3 focus-visible:outline-hidden focus-visible:ring-3 active:ring-3 ltr:-translate-x-1/2 rtl:translate-x-1/2 -translate-y-1/2 {}", motion(animated))
                    style=style
                    on:keydown=key
                />
            }
        })
        .collect_view();
    let shown = move || {
        let digits = if step.fract() == 0.0 { 0 } else { 1 };
        values.get().iter().map(|v| format!("{v:.digits$}")).collect::<Vec<_>>().join(", ")
    };
    let orientation = if vertical { "vertical" } else { "horizontal" };
    view! {
        <div
            data-slot="slider"
            data-orientation=orientation
            data-disabled=move || off.get().then_some("")
            class=format!("flex flex-col gap-3 data-[orientation=horizontal]:w-full data-[orientation=vertical]:h-full {class}")
        >
            {title.map(|title| view! {
                <div class="flex items-center gap-2 text-sm">
                    <span class="font-medium">{title}</span>
                    <span class="ms-auto tabular-nums text-muted-foreground">{shown}</span>
                </div>
            })}
            <div
                node_ref=control
                data-orientation=orientation
                class="relative flex w-full touch-none select-none items-center data-[orientation=vertical]:h-full data-[orientation=vertical]:min-h-40 data-[orientation=vertical]:w-auto data-[orientation=vertical]:flex-col data-[orientation=vertical]:justify-center"
                class:opacity-50=move || off.get()
                on:pointerdown=down
                on:pointermove=move |ev| {
                    if dragging(&ev) {
                        if animated { glide.set(false); }
                        if let Some(v) = at_pointer(&ev) {
                            set(active.get_value(), v);
                        }
                    }
                }
                on:pointerup=move |ev| {
                    if animated { pressed.set(None); }
                    if dragging(&ev) {
                        commit();
                    }
                }
                on:lostpointercapture=move |_| { if animated { pressed.set(None); } }
            >
                <div
                    data-orientation=orientation
                    class="relative grow select-none overflow-hidden rounded-full bg-muted data-[orientation=horizontal]:h-1 data-[orientation=horizontal]:w-full data-[orientation=vertical]:h-full data-[orientation=vertical]:w-1"
                >
                    <div
                        class="absolute select-none bg-primary data-[orientation=horizontal]:h-full data-[orientation=vertical]:w-full motion-safe:data-glide:transition-[inset-inline-start,bottom,width,height] motion-safe:data-glide:duration-240 motion-safe:data-glide:ease-[cubic-bezier(.2,1.2,.45,1)]"
                        data-orientation=orientation
                        data-glide=move || (animated && glide.get()).then_some("")
                        style=fill
                    />
                </div>
                {thumbs}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumbs_snap_and_push() {
        assert_eq!(snap(0.34, 0.0, 1.0, 0.1), 0.3);
        assert_eq!(snap(23.0, 0.0, 100.0, 5.0), 25.0);
        let mut values = vec![25.0, 50.0];
        place(&mut values, 0, 60.0);
        assert_eq!(values, vec![60.0, 60.0]);
    }
}
