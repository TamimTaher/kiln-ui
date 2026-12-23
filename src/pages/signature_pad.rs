use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::signature_pad::*;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

pub const DOC: Doc = Doc {
    slug: "signature-pad",
    group: "Inputs",
    title: "Signature Pad",
    icon: crate::icons::NAV_SIGNATURE,
    summary: "A box to sign in with a mouse, a pen or a finger, kept as SVG paths and handed over as a PNG image.",
    intro: "A signature pad is a box people sign in with a mouse, a pen or a finger. Each stroke is kept as an SVG path, and when a stroke ends the pad hands you the drawing as a PNG data URL. Reach for it when a form needs a drawn mark, such as a proof of delivery, a consent form or a lease signed on a tablet. When a typed name is enough to agree to terms, an Input is faster to fill in.",
    file: "src/ui/signature_pad.rs",
    source: include_str!("../ui/signature_pad.rs"),
    depends: &["button"],
    extra_files: &[("src/ui/icon.rs", include_str!("../ui/icon.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::FULL_WEB],
    usage: r#"use crate::ui::signature_pad::SignaturePad;

view! {
    <SignaturePad
        label="Signature"
        name="signature"
        on_draw_end=move |png: String| save(png)
    />
}"#,
    a11y: "The pad is in the tab order and announced as a signature pad, named by `label`. A `<label>` beside it does not name it, so pass the same words to `label`. Nothing can be drawn from the keyboard, so give people who can't use a pointer another way to sign, such as a typed full name. The clear button is named Clear signature, appears only once there is a stroke, and puts focus back on the pad after it erases.",
    keys: &[
        ("Tab", "Moves focus to the pad, then to the clear button once there is a drawing."),
        ("Enter", "On the clear button, erases the drawing and returns focus to the pad."),
    ],
    demos: &[
        ("field", "Field", "The pad under a visible Signature label, with a line below asking people to draw in the box. The label does not name the pad, so the demo passes the same word to `label`, and a screen reader hears Signature too. Use this layout when the signature is one step in a longer form."),
        ("form", "Form", "The pad has a `name`, so the form posts the drawing as a PNG data URL beside its other fields, or an empty string while nothing is drawn. Submitting an empty pad shows an error under it, checked in the submit handler."),
        ("image_preview", "Image preview", "When a stroke ends, `on_draw_end` hands over the PNG, and the demo shows it in the box below the pad. The preview follows finished strokes, not the one being drawn, and clearing the pad empties it. The ink is black, so the preview uses `dark:invert`."),
    ],
    demo_source: include_str!("signature_pad.rs"),
    render,
    api: &[(
        "SignaturePad",
        &[
            ("label", "String", "\"Signature pad\"", "Names the pad for screen readers."),
            ("name", "Option<String>", "None", "Posts the PNG data URL with a form under this name."),
            ("on_draw_end", "Option<Callback<String>>", "None", "Runs when a stroke ends, and after clearing, with the PNG data URL (`\"\"` when empty)."),
            ("disabled", "MaybeProp<bool>", "false", "No drawing; the pad dims."),
            ("class", "String", "\"\"", "Extra classes, such as a width or a taller `h-56`."),
        ],
    )],
};

demos!(hero, field, form, image_preview);

// <hero>
fn hero() -> impl IntoView {
    view! { <SignaturePad class="max-w-md" /> }
}
// </hero>

// <field>
fn field() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-md gap-2">
            <p class="text-sm font-medium">"Signature"</p>
            <SignaturePad label="Signature" />
            <p class="text-sm text-muted-foreground">"Draw your signature in the box above."</p>
        </div>
    }
}
// </field>

// <form>
fn form() -> impl IntoView {
    let (missing, set_missing) = signal(false);
    let (received, set_received) = signal(String::new());
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        // What a server would get: the PNG as a data URL, or "" for an empty pad.
        let signature = ev
            .target()
            .and_then(|form| form.dyn_into::<web_sys::HtmlFormElement>().ok())
            .and_then(|form| web_sys::FormData::new_with_form(&form).ok())
            .and_then(|data| data.get("signature").as_string())
            .unwrap_or_default();
        set_missing.set(signature.is_empty());
        set_received.set(if signature.is_empty() {
            String::new()
        } else {
            format!("Sent a {} KB PNG data URL.", signature.len().div_ceil(1024))
        });
    };
    let changed = move |_: String| {
        set_missing.set(false);
        set_received.set(String::new());
    };
    view! {
        <form class="flex w-full max-w-md flex-col gap-4" on:submit=submit>
            <div class="grid gap-2">
                <p class="text-sm font-medium" class:text-destructive=missing>
                    "Signature"
                </p>
                <SignaturePad label="Signature" name="signature" on_draw_end=changed />
                <Show when=move || missing.get()>
                    <p class="text-sm text-destructive">"Draw your signature before you submit."</p>
                </Show>
            </div>
            <div class="flex items-center gap-3">
                <Button attr:r#type="submit">"Submit"</Button>
                <p class="text-sm text-muted-foreground" role="status">
                    {received}
                </p>
            </div>
        </form>
    }
}
// </form>

// <image_preview>
fn image_preview() -> impl IntoView {
    let (image, set_image) = signal(String::new());
    view! {
        <div class="flex w-full max-w-md flex-col gap-4">
            <SignaturePad on_draw_end=move |png: String| set_image.set(png) />
            <p class="text-sm text-muted-foreground">"Image preview"</p>
            <div class="relative h-40 w-full rounded-lg border border-border bg-muted">
                <Show when=move || !image.get().is_empty()>
                    <img
                        src=image
                        alt="Your signature as captured from the pad above"
                        class="size-full dark:invert"
                    />
                </Show>
            </div>
        </div>
    }
}
// </image_preview>
