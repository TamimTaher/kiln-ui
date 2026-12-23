//! Tools around a cartesian chart: zoom with the wheel, a brush strip that
//! sets the range in view, and a button that saves the chart as an image.

// The docs site doesn't use every part of the kit.
#![allow(dead_code)]

use super::charts::{line_path, use_chart, Brush, Curve, Row};
use super::class::merge;
use leptos::children::ViewFn;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast, JsValue};

/// Lets the reader zoom the chart it sits in: Ctrl or Cmd with the wheel
/// zooms around the pointer, a drag pans, a double-click resets.
#[component]
pub fn ChartZoom(
    /// A Reset button over the plot while it is zoomed.
    #[prop(default = true)]
    show_reset: bool,
) -> impl IntoView {
    let chart = use_chart();
    chart.zoomable.set(true);
    on_cleanup(move || {
        chart.zoomable.try_set(false);
    });
    if show_reset {
        chart.overlay(ViewFn::from(move || {
            view! {
                <Show when=move || chart.zoom.get().is_some()>
                    <button
                        type="button"
                        class="pointer-events-auto absolute right-2 top-1 rounded-md border border-border bg-background px-2 py-0.5 text-[11px] font-medium text-muted-foreground hover:text-foreground"
                        on:click=move |_| chart.zoom.set(None)
                    >
                        "Reset zoom"
                    </button>
                </Show>
            }
            .into_any()
        }));
    }
}

#[derive(Clone, Copy)]
enum Grip {
    From,
    To,
    Both(f64),
}

/// Puts an overview strip under the chart inside it. Dragging or resizing
/// the strip's window sets the range the chart plots.
#[component]
pub fn ChartBrushLayout(
    /// The same rows the chart gets.
    #[prop(into)]
    data: Signal<Vec<Row>>,
    /// The series the strip draws.
    data_key: &'static str,
    /// The strip's height, in pixels.
    #[prop(default = 44.0)]
    height: f64,
    /// The window to start with, as shares of the whole range.
    #[prop(default = (0.6, 1.0))]
    initial: (f64, f64),
    #[prop(default = "var(--chart-1)".to_string(), into)] stroke: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    let extent = Memo::new(move |_| data.with(|rows| (rows.first().map_or(0.0, |row| row.x), rows.last().map_or(1.0, |row| row.x))));
    let share = RwSignal::new(initial);
    let range = move |(from, to): (f64, f64), (first, last): (f64, f64)| Some((first + (last - first) * from, first + (last - first) * to));
    let window = RwSignal::new(range(initial, extent.get_untracked()));
    Effect::new(move |_| window.set(range(share.get(), extent.get())));
    provide_context(Brush { window });

    let outline = move || {
        data.with(|rows| {
            let values: Vec<f64> = rows.iter().filter_map(|row| row.get(data_key)).collect();
            let (low, high) = values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| (low.min(*v), high.max(*v)));
            let every = (values.len() / 240).max(1);
            let points: Vec<(f64, f64)> = values.iter().enumerate().step_by(every).map(|(i, v)| (i as f64 / (values.len().max(2) - 1) as f64 * 100.0, 92.0 - (v - low) / (high - low).max(1e-9) * 84.0)).collect();
            line_path(&points, Curve::Linear)
        })
    };
    let strip = NodeRef::<Div>::new();
    let grip = StoredValue::new(None::<Grip>);
    let place = move |ev: &leptos::ev::PointerEvent| strip.get_untracked().map(|el| el.get_bounding_client_rect()).map(|rect| ((ev.client_x() as f64 - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0));
    view! {
        <div data-slot="chart-brush-layout" class=merge("flex w-full flex-col gap-2", &class)>
            {children()}
            <div
                node_ref=strip
                data-slot="chart-brush"
                class="relative w-full cursor-crosshair touch-none select-none overflow-hidden rounded-md border border-border bg-muted/30"
                style=format!("height:{height}px")
                on:pointerdown=move |ev| {
                    let Some(at) = place(&ev) else { return };
                    let (from, to) = share.get_untracked();
                    let near = 0.02;
                    grip.set_value(Some(if (at - from).abs() < near {
                        Grip::From
                    } else if (at - to).abs() < near {
                        Grip::To
                    } else if at > from && at < to {
                        Grip::Both(at - from)
                    } else {
                        // A press outside the window centers it there.
                        let half = (to - from) / 2.0;
                        let start = (at - half).clamp(0.0, 1.0 - (to - from));
                        share.set((start, start + (to - from)));
                        Grip::Both(at - start)
                    }));
                    if let Some(el) = strip.get_untracked() {
                        let _ = el.set_pointer_capture(ev.pointer_id());
                    }
                }
                on:pointermove=move |ev| {
                    let (Some(at), Some(held)) = (place(&ev), grip.get_value()) else { return };
                    let (from, to) = share.get_untracked();
                    share.set(match held {
                        Grip::From => (at.min(to - 0.03), to),
                        Grip::To => (from, at.max(from + 0.03)),
                        Grip::Both(offset) => {
                            let start = (at - offset).clamp(0.0, 1.0 - (to - from));
                            (start, start + (to - from))
                        }
                    });
                }
                on:pointerup=move |_| grip.set_value(None)
                on:pointercancel=move |_| grip.set_value(None)
            >
                <svg class="absolute inset-0 size-full" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
                    <path d=outline fill="none" stroke=stroke stroke-width="1.5" vector-effect="non-scaling-stroke" opacity="0.7" />
                </svg>
                <div
                    class="absolute inset-y-0 cursor-grab rounded-sm border-x-[3px] border-primary/70 bg-primary/10"
                    style=move || {
                        let (from, to) = share.get();
                        format!("left:{:.3}%;width:{:.3}%", from * 100.0, (to - from) * 100.0)
                    }
                ></div>
            </div>
        </div>
    }
    })
}

/// The file a chart is saved as.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum ExportFormat {
    #[default]
    Png,
    Svg,
}

const PAINT: [&str; 16] = [
    "fill", "fill-opacity", "stroke", "stroke-opacity", "stroke-width", "stroke-dasharray", "stroke-linecap", "stroke-linejoin", "opacity", "font-family", "font-size", "font-weight", "text-anchor", "stop-color",
    "stop-opacity", "visibility",
];

/// A chart's drawing as a standalone SVG, with the colors and fonts it has
/// on the page written into it, and its size in pixels.
pub fn chart_svg(chart: &web_sys::Element, background: Option<&str>) -> Option<(String, f64, f64)> {
    let svg = chart.query_selector("svg").ok().flatten()?;
    let rect = chart.get_bounding_client_rect();
    let copy = svg.clone_node_with_deep(true).ok()?.dyn_into::<web_sys::Element>().ok()?;
    let (from, to) = (svg.query_selector_all("*").ok()?, copy.query_selector_all("*").ok()?);
    for i in 0..from.length() {
        let (Some(live), Some(still)) = (from.item(i).and_then(|n| n.dyn_into::<web_sys::Element>().ok()), to.item(i).and_then(|n| n.dyn_into::<web_sys::Element>().ok())) else { continue };
        let Some(style) = window().get_computed_style(&live).ok().flatten() else { continue };
        let css: String = PAINT.iter().filter_map(|name| style.get_property_value(name).ok().filter(|value| !value.is_empty()).map(|value| format!("{name}:{value};"))).collect();
        let _ = still.set_attribute("style", &css);
        let _ = still.remove_attribute("class");
    }
    let (width, height) = (rect.width(), rect.height());
    let paper = background.map(str::to_string).or_else(|| document().body().and_then(|body| window().get_computed_style(&body).ok().flatten()).and_then(|style| style.get_property_value("background-color").ok()))?;
    Some((
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><rect width=\"100%\" height=\"100%\" fill=\"{paper}\"/>{}</svg>", copy.inner_html()),
        width,
        height,
    ))
}

fn save(url: &str, file_name: &str) {
    if let Some(link) = document().create_element("a").ok().and_then(|a| a.dyn_into::<web_sys::HtmlAnchorElement>().ok()) {
        link.set_href(url);
        link.set_download(file_name);
        link.click();
    }
}

/// Saves a chart as `<file_name>.png` or `.svg`. `chart` is the chart's
/// root element, or anything that holds one.
pub fn download_chart(chart: &web_sys::Element, format: ExportFormat, file_name: &str, scale: f64, background: Option<&str>) {
    let root = if chart.matches("[data-slot=chart]").unwrap_or(false) { Some(chart.clone()) } else { chart.query_selector("[data-slot=chart]").ok().flatten() };
    let Some((svg, width, height)) = root.and_then(|root| chart_svg(&root, background)) else { return };
    let url = format!("data:image/svg+xml;charset=utf-8,{}", String::from(web_sys::js_sys::encode_uri_component(&svg)));
    if format == ExportFormat::Svg {
        return save(&url, &format!("{file_name}.svg"));
    }
    let Ok(image) = web_sys::HtmlImageElement::new() else { return };
    let (loaded, file_name) = (image.clone(), format!("{file_name}.png"));
    let draw = Closure::once_into_js(move || {
        let Some(canvas) = document().create_element("canvas").ok().and_then(|c| c.dyn_into::<web_sys::HtmlCanvasElement>().ok()) else { return };
        canvas.set_width((width * scale) as u32);
        canvas.set_height((height * scale) as u32);
        let Some(context) = canvas.get_context("2d").ok().flatten().and_then(|c| c.dyn_into::<web_sys::CanvasRenderingContext2d>().ok()) else { return };
        if context.draw_image_with_html_image_element_and_dw_and_dh(&loaded, 0.0, 0.0, width * scale, height * scale).is_ok() {
            if let Ok(png) = canvas.to_data_url() {
                save(&png, &file_name);
            }
        }
    });
    image.set_onload(Some(draw.unchecked_ref()));
    image.set_src(&url);
    let _: JsValue = draw;
}

/// A button that saves the chart in the card around it, or beside it in
/// its parent, as a PNG or an SVG. The file shows the chart as it is on
/// the page, in the current theme's colors.
#[component]
pub fn ChartExportButton(
    #[prop(optional)] format: ExportFormat,
    /// The file's name, without its extension.
    #[prop(default = "chart")]
    filename: &'static str,
    /// How many pixels a PNG gets per CSS pixel.
    #[prop(default = 2.0)]
    scale: f64,
    /// The color behind the chart. Left out, it is the page's.
    #[prop(optional, into)]
    background: Option<String>,
    /// The button's name for screen readers.
    #[prop(default = "Save chart as image".to_string(), into)]
    label: String,
    #[prop(optional, into)] class: String,
    /// What the button shows, in place of the download icon.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            data-slot="chart-export-button"
            aria-label=label
            class=merge("inline-flex h-8 min-w-8 items-center justify-center gap-1.5 rounded-md border border-border bg-background px-2 text-xs font-medium text-muted-foreground hover:bg-muted hover:text-foreground", &class)
            on:click=move |ev| {
                let Some(mut holder) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
                // Up from the button until something holds a chart.
                while holder.query_selector("[data-slot=chart]").ok().flatten().is_none() {
                    match holder.parent_element() {
                        Some(parent) => holder = parent,
                        None => return,
                    }
                }
                download_chart(&holder, format, filename, scale, background.as_deref());
            }
        >
            {match children {
                Some(children) => children().into_any(),
                None => view! {
                    <svg viewBox="0 0 24 24" class="size-4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M12 4v11M7 10.5l5 5 5-5M5 20h14" />
                    </svg>
                }
                .into_any(),
            }}
        </button>
    }
}
