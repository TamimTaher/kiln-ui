use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardContent};
use crate::ui::input::Input;
use crate::ui::qr_code::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "qr-code",
    group: "Media",
    title: "QR Code",
    icon: crate::icons::NAV_QR_CODE,
    summary: "A QR code: encode a URL or text, pick the error correction, put a logo in the middle and save it as a PNG or SVG.",
    intro: "QR Code turns a URL or a short piece of text into a code a phone camera can open. It fits a sign-in handoff from desktop to phone, a ticket at the door, or a link on a slide or a printed menu. It draws the code as an SVG that stays sharp at any size, from modules the `qrcode` crate encodes. When the person is already on the device that needs the link, a Clipboard button that copies it is quicker.",
    file: "src/ui/qr_code.rs",
    source: include_str!("../ui/qr_code.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", "cargo add qrcode --no-default-features", crate::site::UI_WEB],
    usage: r#"use crate::ui::qr_code::*;

view! {
    <QrCode value="https://example.com/tickets/4821">
        <QrCodeFrame label="QR code for ticket 4821" />
    </QrCode>
}"#,
    a11y: "The code is an SVG with no role or name until you give QrCodeFrame a `label`, which makes it an image named by that label: say where the code leads, and print the link or the ticket number as text beside it for anyone who can't scan. A QrCodeDownload wraps a native button, so it takes focus in page order and saves the file on Enter or Space.",
    keys: &[("Enter", "When focus is on a download button, saves the image."), ("Space", "When focus is on a download button, saves the image.")],
    demos: &[
        ("download", "Download", "A card with a text field, a live code and two QrCodeDownload buttons that save it as qr-code.png and qr-code.svg. The code uses `ecc` M with `boost_ecc`, and the field stops at 500 characters, inside what the encoder can hold. The empty field still draws a code, so in your own form hide the buttons until there is text to save."),
        ("error_correction", "Error correction", "One URL drawn four times at 6rem, with `ecc` set to L, M, Q and H, which recover about 7, 15, 25 and 30 percent of a damaged code. L and M fit this URL in a 25-module grid while Q and H need 29, so their squares come out smaller. Pick H when a logo covers the center or the code goes to print."),
        ("overlay", "Overlay", "A white ticket icon in a black circle covers the center of the code through QrCodeOverlay, with `ecc` set to H so the code still scans. The frame and the overlay share a relative box, so the download button below them doesn't pull the icon off center."),
        ("size", "Size", "Two codes side by side, 6rem and the default 8rem, sized with the --qr-code-size variable on QrCode, and each frame gets a border from its own class. Both carry the same URL, so the grid is the same and only the squares grow. Use the smaller size in a card or a dialog, and a larger one when the phone will be held further away."),
    ],
    demo_source: include_str!("qr_code.rs"),
    render,
    api: &[
        ("QrCode", &[("value", "Signal<String>", "—", "The text the code carries."), ("ecc", "QrEcc", "M", "L, M, Q or H: how much of a damaged code can be recovered."), ("boost_ecc", "bool", "false", "Raises the correction whenever the text leaves room at the same grid size."), ("class", "String", "\"\"", "Extra classes, such as `[--qr-code-size:6rem]`.")]),
        ("QrCodeFrame", &[("label", "Option<String>", "None", "Makes the code an image with this name."), ("class", "String", "\"\"", "Extra classes.")]),
        ("QrCodeOverlay", &[("class", "String", "\"\"", "Extra classes.")]),
        ("QrCodeDownload", &[("file_name", "String", "—", "The saved file's name."), ("format", "QrFormat", "—", "Png or Svg.")]),
    ],
};

demos!(hero, download, error_correction, overlay, size);

fn glyph(d: &'static str) -> impl IntoView {
    view! { <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d=d /></svg> }
}

// <hero>
fn hero() -> impl IntoView {
    view! {
        <QrCode value="https://www.x.com/vinihvc">
            <QrCodeFrame />
        </QrCode>
    }
}
// </hero>

// <download>
fn download() -> impl IntoView {
    // The encoder runs out of room past about 2,300 bytes at M; 500
    // characters stay under it even at 3 bytes each.
    const MAX_LENGTH: usize = 500;
    let value = RwSignal::new(String::new());
    view! {
        <QrCode boost_ecc=true ecc=QrEcc::M value=value>
            <Card class="w-full max-w-xs">
                <CardContent class="flex flex-col justify-center gap-6">
                    <Input
                        attr:aria-label="Text for the QR code"
                        attr:maxlength=MAX_LENGTH
                        attr:placeholder="Generate a QR code"
                        on:input=move |ev| value.set(event_target_value(&ev))
                        prop:value=value
                    />
                    <div class="flex flex-col items-center gap-2">
                        <p class="text-sm font-medium text-muted-foreground">"Live Preview"</p>
                        <QrCodeFrame />
                    </div>
                    <div class="flex items-center gap-2">
                        <QrCodeDownload file_name="qr-code.png" format=QrFormat::Png>
                            <Button class="w-1/2" variant=Variant::Outline>{glyph(crate::icons::DOWNLOAD)}"PNG"</Button>
                        </QrCodeDownload>
                        <QrCodeDownload file_name="qr-code.svg" format=QrFormat::Svg>
                            <Button class="w-1/2">{glyph(crate::icons::DOWNLOAD)}"SVG"</Button>
                        </QrCodeDownload>
                    </div>
                </CardContent>
            </Card>
        </QrCode>
    }
}
// </download>

// <error_correction>
fn error_correction() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-6">
            {[(QrEcc::L, "L"), (QrEcc::M, "M"), (QrEcc::Q, "Q"), (QrEcc::H, "H")]
                .map(|(ecc, name)| view! {
                    <div class="flex flex-col items-center gap-2">
                        <QrCode class="[--qr-code-size:6rem]" ecc=ecc value="https://x.com/vinihvc">
                            <QrCodeFrame />
                        </QrCode>
                        <p class="text-sm text-muted-foreground">{name}</p>
                    </div>
                })
                .collect_view()}
        </div>
    }
}
// </error_correction>

// <overlay>
fn overlay() -> impl IntoView {
    view! {
        // H still scans with about 30% of the code covered.
        <QrCode ecc=QrEcc::H value="https://example.com/tickets/4821">
            // The overlay centers on its nearest positioned box. This one holds
            // only the frame, so the button below doesn't pull the icon off center.
            <div class="relative flex">
                <QrCodeFrame label="QR code for ticket 4821" />
                <QrCodeOverlay>{glyph(crate::icons::TICKET)}</QrCodeOverlay>
            </div>
            <QrCodeDownload file_name="ticket-4821.png" format=QrFormat::Png>
                <Button size=Size::Sm variant=Variant::Outline>{glyph(crate::icons::DOWNLOAD)}"Download PNG"</Button>
            </QrCodeDownload>
        </QrCode>
    }
}
// </overlay>

// <size>
fn size() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-end justify-center gap-6">
            <QrCode class="[--qr-code-size:6rem]" value="https://example.com">
                <QrCodeFrame class="rounded-md border" />
            </QrCode>
            <QrCode class="[--qr-code-size:8rem]" value="https://example.com">
                <QrCodeFrame class="rounded-md border" />
            </QrCode>
        </div>
    }
}
// </size>
