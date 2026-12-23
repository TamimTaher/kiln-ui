//! Click a photo, a screenshot or an SVG diagram to see it enlarged over the
//! page, then click again or press Escape to return. A viewer: nothing is
//! cropped or saved.

use super::class::merge;
use leptos::html::{Dialog, Div};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// The enlarged view's place: where the picture sits on the page, and the
/// scale and shift that fit it to the window.
#[derive(Clone, Copy, PartialEq, Default)]
struct Place {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    scale: f64,
    dx: f64,
    dy: f64,
}

/// The picture, and the button over it that opens the enlarged view. Without
/// children it renders an `<img>` from `src`; with them, the first `svg` or
/// `img` inside is what enlarges.
#[component]
pub fn ImageZoom(
    #[prop(optional, into)] src: Option<String>,
    /// The picture's description; empty marks it decorative.
    #[prop(optional, into)]
    alt: String,
    #[prop(optional)] width: Option<u32>,
    #[prop(optional)] height: Option<u32>,
    /// A larger file for the enlarged view, fetched when it opens.
    #[prop(optional, into)]
    zoom_src: Option<String>,
    /// Classes for the image `src` renders.
    #[prop(optional, into)]
    class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let wrap = NodeRef::<Div>::new();
    let dialog = NodeRef::<Dialog>::new();
    // Closed, opening (drawn at the picture's place), open (fitted), closing.
    let shown = RwSignal::new(false);
    let fitted = RwSignal::new(false);
    let place = RwSignal::new(Place::default());
    let clone = RwSignal::new(String::new());
    let big = zoom_src.clone().or(src.clone()).unwrap_or_default();
    let has_src = src.is_some();
    let label = alt.clone();

    let source = move || -> Option<web_sys::Element> { wrap.get_untracked()?.query_selector("[data-zoom-source]").ok().flatten().or_else(|| wrap.get_untracked()?.query_selector("svg, img").ok().flatten()) };
    let open = move || {
        let Some(el) = source() else { return };
        let r = el.get_bounding_client_rect();
        let (vw, vh) = (window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0), window().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(0.0));
        // A photo grows to its own size at most; a drawing to the window.
        let (cap_w, cap_h) = match el.dyn_ref::<web_sys::HtmlImageElement>() {
            Some(img) if img.natural_width() > 0 => (vw.min(img.natural_width() as f64), vh.min(img.natural_height() as f64)),
            _ => (vw, vh),
        };
        let scale = (cap_w / r.width()).min(cap_h / r.height()).max(1.0);
        let dx = (vw - r.width() * scale) / 2.0 - r.left();
        let dy = (vh - r.height() * scale) / 2.0 - r.top();
        place.set(Place { left: r.left(), top: r.top(), width: r.width(), height: r.height(), scale, dx, dy });
        if !has_src {
            clone.set(el.outer_html());
        }
        if let Some(d) = dialog.get_untracked() {
            let _ = d.show_modal();
        }
        if let Some(body) = document().body() {
            let _ = body.style().set_property("overflow", "hidden");
        }
        shown.set(true);
        // Drawn at the picture's place first, then moved to fit.
        request_animation_frame(move || request_animation_frame(move || fitted.set(true)));
    };
    let close = move || {
        if !shown.get_untracked() {
            return;
        }
        fitted.set(false);
        let reduce = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches());
        set_timeout(
            move || {
                shown.set(false);
                if let Some(d) = dialog.get_untracked() {
                    d.close();
                }
                if let Some(body) = document().body() {
                    let _ = body.style().remove_property("overflow");
                }
                if let Some(b) = wrap.get_untracked().and_then(|w| w.query_selector("[data-rmiz-btn-zoom]").ok().flatten()).and_then(|b| b.dyn_into::<web_sys::HtmlElement>().ok()) {
                    let _ = b.focus();
                }
            },
            std::time::Duration::from_millis(if reduce { 0 } else { 300 }),
        );
    };
    let transform = move || {
        let p = place.get();
        if fitted.get() { format!("transform:translate({}px,{}px) scale({})", p.dx, p.dy, p.scale) } else { "transform:translate(0,0) scale(1)".to_string() }
    };
    let frame = move || {
        let p = place.get();
        format!("left:{}px;top:{}px;width:{}px;height:{}px;", p.left, p.top, p.width, p.height)
    };
    let alt_img = alt.clone();
    let alt_dialog = alt.clone();
    let shown_alt = StoredValue::new(alt);
    let big = StoredValue::new(big);
    view! {
        <div node_ref=wrap class="relative block" data-rmiz="" data-rmiz-content="found">
            {match children {
                Some(c) => c(),
                None => view! {
                    <img alt=alt_img.clone() class=merge("h-auto w-full cursor-zoom-in", &class) data-zoom-source="" height=height src=src.clone() width=width />
                }
                .into_any(),
            }}
            <div class="pointer-events-none absolute inset-0" data-rmiz-ghost="">
                <button
                    type="button"
                    aria-label=format!("Expand image{}", if label.is_empty() { String::new() } else { format!(": {label}") })
                    class="pointer-events-auto absolute inset-0 block size-full cursor-zoom-in appearance-none border-0 bg-transparent p-0 outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
                    data-rmiz-btn-zoom=""
                    on:click=move |_| open()
                ></button>
            </div>
            <dialog
                node_ref=dialog
                aria-label=alt_dialog
                aria-modal="true"
                class="fixed m-0 h-dvh max-h-none w-dvw max-w-none overflow-hidden border-0 bg-transparent p-0 backdrop:hidden focus-visible:outline-none"
                data-rmiz-modal=""
                on:cancel=move |ev: web_sys::Event| {
                    ev.prevent_default();
                    close();
                }
                on:click=move |_| close()
            >
                <div class="relative size-full" data-rmiz-modal-content="">
                    <div
                        class="absolute inset-0 transition-[background-color] duration-300 data-[state=visible]:bg-background motion-reduce:duration-[0.01ms]"
                        data-state=move || if fitted.get() { "visible" } else { "hidden" }
                        data-rmiz-modal-overlay=""
                    ></div>
                    <Show when=move || shown.get()>
                        {
                            let big = big.get_value();
                            let alt = shown_alt.get_value();
                            move || if has_src {
                                view! {
                                    <img
                                        alt=alt.clone()
                                        class="absolute origin-top-left cursor-zoom-out [image-rendering:high-quality] transition-transform duration-300 motion-reduce:duration-[0.01ms]"
                                        data-rmiz-modal-img=""
                                        src=big.clone()
                                        style=move || format!("{}{}", frame(), transform())
                                    />
                                }
                                .into_any()
                            } else {
                                view! {
                                    <div
                                        class="absolute origin-top-left cursor-zoom-out transition-transform duration-300 motion-reduce:duration-[0.01ms] [&>svg]:size-full [&>svg]:max-w-none"
                                        data-rmiz-modal-img=""
                                        inner_html=move || clone.get()
                                        style=move || format!("{}{}", frame(), transform())
                                    ></div>
                                }
                                .into_any()
                            }
                        }
                    </Show>
                    <button
                        type="button"
                        aria-label="Minimize image"
                        autofocus
                        class="absolute end-5 top-5 z-10 m-0 flex size-10 cursor-zoom-out items-center justify-center rounded-full border bg-background p-2.5 text-foreground outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
                        data-rmiz-btn-unzoom=""
                        on:click=move |ev| {
                            ev.stop_propagation();
                            close();
                        }
                    >
                        <svg aria-hidden="true" class="size-full" fill="currentColor" viewBox="0 0 16 16">
                            <path d="M14.144 1.148a.5.5 0 0 1 .708.708L10.207 6.5H13.5a.5.5 0 0 1 0 1h-4.5a.5.5 0 0 1-.5-.5V2.5a.5.5 0 0 1 1 0v3.293zM1.148 14.144a.5.5 0 0 0 .708.708L6.5 10.207V13.5a.5.5 0 0 0 1 0V9a.5.5 0 0 0-.5-.5H2.5a.5.5 0 0 0 0 1h3.293z" />
                        </svg>
                    </button>
                </div>
            </dialog>
        </div>
    }
}
/// Magnify a photo in its own frame. The pointer sets the center of the zoom.
#[component]
pub fn InlineImageZoom(
    #[prop(into)] src: String,
    #[prop(into)] alt: String,
    #[prop(optional)] hover: bool,
    #[prop(default = 2.0)] zoom_scale: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    use leptos::wasm_bindgen::JsCast;
    let pinned = RwSignal::new(false);
    let hovered = RwSignal::new(false);
    let track = move |event: leptos::ev::PointerEvent| {
        if event.pointer_type() == "touch" { return; }
        let Some(node) = event.current_target().and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
        let rect = node.get_bounding_client_rect();
        if rect.width() > 0.0 && rect.height() > 0.0 {
            let x = ((f64::from(event.client_x()) - rect.left()) / rect.width()).clamp(0.0, 1.0) * 100.0;
            let y = ((f64::from(event.client_y()) - rect.top()) / rect.height()).clamp(0.0, 1.0) * 100.0;
            let _ = node.style().set_property("--zoom-point", &format!("{x}% {y}%"));
        }
    };
    let zoom_scale = if zoom_scale.is_finite() { zoom_scale.clamp(1.0, 5.0) } else { 2.0 };
    let label = format!("Magnify {alt}");
    view! {
        <button type="button" data-slot="inline-image-zoom"
            aria-label=label aria-pressed=move || pinned.get().to_string()
            data-zoomed=move || (pinned.get() || hovered.get()).then_some("")
            style=format!("--zoom-scale:{zoom_scale}")
            class=format!("group/image-zoom relative block w-full overflow-hidden rounded-lg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring cursor-zoom-in data-zoomed:cursor-zoom-out {class}")
            on:pointermove=track
            on:pointerenter=move |event: leptos::ev::PointerEvent| {
                track(event.clone());
                hovered.set(hover && event.pointer_type() != "touch");
            } on:pointerleave=move |_| hovered.set(false)
            on:click=move |_| pinned.update(|zoomed| *zoomed = !*zoomed)
            on:keydown=move |event: leptos::ev::KeyboardEvent| {
                if event.key() == "Escape" { pinned.set(false); hovered.set(false); }
            }>
            <img src=src alt=alt class="block aspect-video w-full object-cover [transform-origin:var(--zoom-point,center)] group-data-zoomed/image-zoom:scale-(--zoom-scale) motion-safe:transition-transform motion-safe:duration-300 motion-safe:ease-out" />
        </button>
    }
}

