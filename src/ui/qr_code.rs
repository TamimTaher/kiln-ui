//! A QR code for a URL or a short text, drawn as an SVG that stays sharp at
//! any size, with an optional logo in the middle and PNG or SVG downloads.
//! The encoding is the `qrcode` crate's.

use super::class::merge;
use leptos::svg::Svg;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};
use qrcode::{Color, EcLevel, QrCode as Code};

/// How much of a damaged code can be recovered: about 7, 15, 25 or 30
/// percent. Higher levels need a bigger grid for the same text.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum QrEcc {
    L,
    #[default]
    M,
    Q,
    H,
}

impl QrEcc {
    fn level(self) -> EcLevel {
        match self {
            QrEcc::L => EcLevel::L,
            QrEcc::M => EcLevel::M,
            QrEcc::Q => EcLevel::Q,
            QrEcc::H => EcLevel::H,
        }
    }
}

/// The grid's width in modules, and each module, dark or not, row by row.
fn encode(text: &str, ecc: QrEcc, boost: bool) -> (usize, Vec<bool>) {
    let Ok(mut code) = Code::with_error_correction_level(text.as_bytes(), ecc.level()) else { return (0, vec![]) };
    // A higher level costs nothing when the text still fits the same grid.
    if boost {
        for higher in [EcLevel::M, EcLevel::Q, EcLevel::H] {
            if higher > code.error_correction_level() {
                if let Ok(c) = Code::with_version(text.as_bytes(), code.version(), higher) {
                    code = c;
                }
            }
        }
    }
    (code.width(), code.to_colors().into_iter().map(|c| c == Color::Dark).collect())
}

/// The image format a download saves.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum QrFormat {
    Png,
    Svg,
}

#[derive(Clone, Copy)]
struct Ctx {
    modules: Memo<(usize, Vec<bool>)>,
    frame: NodeRef<Svg>,
}

/// The code's box: a column holding the frame and anything you put beside
/// it. `--qr-code-size` sets the size, 8rem by default.
#[component]
pub fn QrCode(
    /// The text the code carries.
    #[prop(into)]
    value: Signal<String>,
    #[prop(optional)] ecc: QrEcc,
    /// Raises the error correction whenever the text leaves room at the same grid size.
    #[prop(optional)]
    boost_ecc: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let modules = Memo::new(move |_| encode(&value.get(), ecc, boost_ecc));
    provide_context(Ctx { modules, frame: NodeRef::new() });
    view! {
        <div
            class=merge("relative flex w-fit shrink-0 flex-col gap-4 [--qr-code-overlay-size:calc(var(--qr-code-size)/4)] [--qr-code-size:--spacing(32)]", &class)
            data-slot="qr-code"
        >
            {children()}
        </div>
    }
}

/// The code itself: dark modules on white, a module's width of quiet zone
/// around them. Give it `role="img"` and a label that says where it leads.
#[component]
pub fn QrCodeFrame(#[prop(optional, into)] label: Option<String>, #[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let size = move || ctx.modules.with(|(w, _)| (w + 2) * 10);
    let path = move || {
        ctx.modules.with(|(w, dark)| {
            let mut d = String::new();
            for (i, on) in dark.iter().enumerate() {
                if *on {
                    d.push_str(&format!("M{},{}h10v10h-10z", (i % w + 1) * 10, (i / w + 1) * 10));
                }
            }
            d
        })
    };
    let role = label.is_some().then_some("img");
    view! {
        <svg
            node_ref=ctx.frame
            aria-label=label
            class=merge("size-(--qr-code-size) overflow-hidden rounded-md bg-white fill-black", &class)
            data-slot="qr-code-frame"
            role=role
            viewBox=move || format!("0 0 {0} {0}", size())
            xmlns="http://www.w3.org/2000/svg"
        >
            // A downloaded file is drawn without the page's styles: this
            // square is its white background, clear on screen.
            <rect class="fill-transparent" fill="white" height="100%" width="100%" />
            <path d=path data-slot="qr-code-pattern" />
        </svg>
    }
}

/// A logo or an icon over the middle of the code. Raise `ecc` to H so the
/// code still scans.
#[component]
pub fn QrCodeOverlay(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            class=merge(
                "absolute left-1/2 top-1/2 flex size-(--qr-code-overlay-size) -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-full bg-black p-2 text-white [&_img]:size-full [&_img]:object-contain [&_svg]:size-full",
                &class,
            )
            data-slot="qr-code-overlay"
        >
            {children()}
        </div>
    }
}

fn save(href: &str, name: &str) {
    let Ok(a) = document().create_element("a") else { return };
    let _ = a.set_attribute("href", href);
    let _ = a.set_attribute("download", name);
    if let Ok(a) = a.dyn_into::<web_sys::HtmlElement>() {
        a.click();
    }
}

/// Saves the code when its child, a button, is pressed.
#[component]
pub fn QrCodeDownload(#[prop(into)] file_name: String, format: QrFormat, children: Children) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let name = StoredValue::new(file_name);
    let download = move |_| {
        let Some(svg) = ctx.frame.get_untracked() else { return };
        let markup = svg.outer_html();
        let url = format!("data:image/svg+xml;charset=utf-8,{}", String::from(web_sys::js_sys::encode_uri_component(&markup)));
        match format {
            QrFormat::Svg => save(&url, &name.get_value()),
            QrFormat::Png => {
                // Drawn from the SVG at a module's ten pixels, onto a canvas.
                let Ok(img) = web_sys::HtmlImageElement::new() else { return };
                let side = ctx.modules.with_untracked(|(w, _)| ((w + 2) * 10) as u32);
                let drawn = img.clone();
                let file = name.get_value();
                let onload = Closure::once_into_js(move || {
                    let Some(canvas) = document().create_element("canvas").ok().and_then(|c| c.dyn_into::<web_sys::HtmlCanvasElement>().ok()) else { return };
                    canvas.set_width(side);
                    canvas.set_height(side);
                    let Some(ctx2d) = canvas.get_context("2d").ok().flatten().and_then(|c| c.dyn_into::<web_sys::CanvasRenderingContext2d>().ok()) else { return };
                    let _ = ctx2d.draw_image_with_html_image_element_and_dw_and_dh(&drawn, 0.0, 0.0, side as f64, side as f64);
                    if let Ok(png) = canvas.to_data_url() {
                        save(&png, &file);
                    }
                });
                img.set_onload(Some(onload.unchecked_ref()));
                img.set_src(&url);
            }
        }
    };
    view! {
        <span class="contents" data-slot="qr-code-download-trigger" on:click=download>
            {children()}
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn higher_correction_needs_a_bigger_grid() {
        let (l, cells) = encode("https://x.com/vinihvc", QrEcc::L, false);
        assert_eq!(cells.len(), l * l);
        let (h, _) = encode("https://x.com/vinihvc", QrEcc::H, false);
        assert!(h > l);
    }
}
