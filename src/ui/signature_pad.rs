use super::button::{Button, Size, Variant};
use super::icon::Icon;
use leptos::ev::PointerEvent;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

const ROTATE: &str = "M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5";
const INK: f64 = 2.5;

type Point = (f64, f64);

/// One stroke as an SVG path, smoothed with curves through the midpoints.
/// A single point becomes a dot.
fn stroke_path(points: &[Point]) -> String {
    match points {
        [] => String::new(),
        [(x, y)] => format!("M{x:.1} {y:.1}l0.1 0"),
        _ => {
            let (x0, y0) = points[0];
            let mut d = format!("M{x0:.1} {y0:.1}");
            for pair in points.windows(2).skip(1) {
                let ((x1, y1), (x2, y2)) = (pair[0], pair[1]);
                let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
                d.push_str(&format!("Q{x1:.1} {y1:.1} {mx:.1} {my:.1}"));
            }
            let (xn, yn) = points[points.len() - 1];
            d.push_str(&format!("L{xn:.1} {yn:.1}"));
            d
        }
    }
}

/// The strokes as a PNG data URL in black ink, at the screen's pixel density.
fn to_png(strokes: &[String], (width, height): Point) -> Option<String> {
    let canvas = document().create_element("canvas").ok()?.dyn_into::<web_sys::HtmlCanvasElement>().ok()?;
    let scale = window().device_pixel_ratio();
    canvas.set_width((width * scale).round() as u32);
    canvas.set_height((height * scale).round() as u32);
    let context = canvas
        .get_context("2d")
        .ok()??
        .dyn_into::<web_sys::CanvasRenderingContext2d>()
        .ok()?;
    context.scale(scale, scale).ok()?;
    context.set_stroke_style_str("#111");
    context.set_line_width(INK);
    context.set_line_cap("round");
    context.set_line_join("round");
    for d in strokes {
        context.stroke_with_path(&web_sys::Path2d::new_with_path_string(d).ok()?);
    }
    canvas.to_data_url().ok()
}

/// A box to sign in with a mouse, a pen or a finger.
///
/// Each stroke is kept as an SVG path. When a stroke ends, `on_draw_end`
/// gets the drawing as a PNG data URL (`""` once cleared), and a `name` posts
/// the same string with a form. Nothing can be drawn from the keyboard, so
/// offer another way to sign, such as a typed name.
#[component]
pub fn SignaturePad(
    /// Names the pad for screen readers. A label beside it does not.
    #[prop(into, default = "Signature pad".to_string())]
    label: String,
    /// Posts the PNG data URL with a form under this name.
    #[prop(optional, into)]
    name: Option<String>,
    /// Runs when a stroke ends, and after clearing, with the PNG data URL.
    #[prop(optional, into)]
    on_draw_end: Option<Callback<String>>,
    /// No drawing; the pad dims.
    #[prop(optional, into)]
    disabled: MaybeProp<bool>,
    /// Extra classes, such as a width or a taller `h-56`.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let strokes = RwSignal::new(Vec::<String>::new());
    let current = RwSignal::new(Vec::<Point>::new());
    // The drawing's own coordinate space: the pad's size when drawing began.
    // If the pad is resized later, the drawing scales with it.
    let view_size = RwSignal::new(None::<Point>);
    let image = RwSignal::new(String::new());
    let pad = NodeRef::<Div>::new();
    let disabled = move || disabled.get().unwrap_or(false);

    let publish = move || {
        let url = match view_size.get_untracked() {
            Some(size) if !strokes.with_untracked(Vec::is_empty) => {
                strokes.with_untracked(|strokes| to_png(strokes, size)).unwrap_or_default()
            }
            _ => String::new(),
        };
        image.set(url.clone());
        if let Some(on_draw_end) = on_draw_end {
            on_draw_end.run(url);
        }
    };

    // Pointer position in the drawing's coordinates.
    let locate = move |ev: &PointerEvent| -> Option<(web_sys::Element, Point)> {
        let target = ev.current_target()?.dyn_into::<web_sys::Element>().ok()?;
        let rect = target.get_bounding_client_rect();
        let (w, h) = view_size.get_untracked().unwrap_or((rect.width(), rect.height()));
        let x = (ev.client_x() as f64 - rect.left()) * w / rect.width().max(1.0);
        let y = (ev.client_y() as f64 - rect.top()) * h / rect.height().max(1.0);
        Some((target, (x, y)))
    };

    let on_down = move |ev: PointerEvent| {
        if disabled() || ev.button() != 0 {
            return;
        }
        let Some((target, point)) = locate(&ev) else { return };
        ev.prevent_default();
        let _ = target.set_pointer_capture(ev.pointer_id());
        if view_size.get_untracked().is_none() {
            let rect = target.get_bounding_client_rect();
            view_size.set(Some((rect.width(), rect.height())));
        }
        current.set(vec![point]);
    };
    let on_move = move |ev: PointerEvent| {
        if current.with_untracked(Vec::is_empty) {
            return;
        }
        let Some((_, (x, y))) = locate(&ev) else { return };
        current.update(|points| {
            // Skip points closer than a pixel: they add weight, not shape.
            if points.last().is_none_or(|(px, py)| (x - px).hypot(y - py) >= 1.0) {
                points.push((x, y));
            }
        });
    };
    let on_up = move |_: PointerEvent| {
        let points = current.get_untracked();
        if points.is_empty() {
            return;
        }
        current.set(Vec::new());
        strokes.update(|strokes| strokes.push(stroke_path(&points)));
        publish();
    };
    let clear = move |_| {
        strokes.set(Vec::new());
        view_size.set(None);
        publish();
        if let Some(pad) = pad.get() {
            let _ = pad.focus();
        }
    };

    let view_box = move || view_size.get().map(|(w, h)| format!("0 0 {w} {h}"));

    view! {
        <div
            node_ref=pad
            tabindex=move || if disabled() { "-1" } else { "0" }
            role="application"
            aria-roledescription="signature pad"
            aria-label=label
            aria-disabled=move || disabled().then_some("true")
            class=format!(
                "relative h-40 w-full overflow-hidden rounded-[0.875rem] border border-border bg-muted/65 shadow-xs outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 aria-disabled:cursor-not-allowed aria-disabled:opacity-60 {class}",
            )
        >
            <svg
                class="absolute inset-0 size-full touch-none text-foreground"
                viewBox=view_box
                aria-hidden="true"
                on:pointerdown=on_down
                on:pointermove=on_move
                on:pointerup=on_up
                on:pointercancel=on_up
            >
                <g
                    fill="none"
                    stroke="currentColor"
                    stroke-width=INK.to_string()
                    stroke-linecap="round"
                    stroke-linejoin="round"
                >
                    <For
                        each=move || strokes.get().into_iter().enumerate()
                        key=|(n, _)| *n
                        let:((_, d))
                    >
                        <path d=d />
                    </For>
                    <path d=move || current.with(|points| stroke_path(points)) />
                </g>
            </svg>
            <div class="pointer-events-none absolute inset-x-6 bottom-6 border-b-2 border-dashed border-input"></div>
            <Show when=move || !strokes.with(Vec::is_empty)>
                <div class="absolute end-2 top-2">
                    <Button
                        variant=Variant::Secondary
                        size=Size::IconSm
                        attr:aria-label="Clear signature"
                        on:click=clear
                    >
                        <Icon d=ROTATE />
                    </Button>
                </div>
            </Show>
            {name.map(|name| view! { <input type="hidden" name=name prop:value=move || image.get() /> })}
        </div>
    }
}
