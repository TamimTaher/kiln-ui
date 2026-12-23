use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::image_cropper::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "image-cropper",
    group: "Media",
    title: "Image Cropper",
    icon: crate::icons::NAV_IMAGE_CROPPER,
    summary: "A crop box over a photo that people drag, resize and zoom, with a locked aspect ratio or a circle for avatars.",
    intro: "An image cropper lays a movable, resizable box over a photo, dims everything outside it, and lets people zoom and pan the picture underneath. Reach for it before an upload, when an avatar, a cover or a product shot has to fit a set shape. It only marks the region: the file stays as it is until your code exports the crop. The box, its handles and the zoom are this file's own code, with no cropping library. For a closer look at a picture with nothing saved, use Image Zoom.",
    file: "src/ui/image_cropper.rs",
    source: include_str!("../ui/image_cropper.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::image_cropper::*;

view! {
    <ImageCropper class="max-w-lg">
        <ImageCropperImage alt="Crop me" src="https://images.unsplash.com/photo-1662692735672-544412d65934?w=600&auto=format" />
        <ImageCropperSelection />
    </ImageCropper>
}"#,
    a11y: "The selection is a focusable slider labeled Crop selection area (rectangle), or (circle) for a round crop, and a screen reader hears its position and size as it moves, such as Position X 120px, Y 40px. Size 200px by 150px, with a hint about the keys below. The root is a group named Image cropper whose description reports the zoom and the crop, and the photo is hidden from assistive technology, so its alt is never read. The handles answer the pointer only. With `fixed_crop_area`, the arrow keys pan the photo under the box and Alt with an arrow does nothing. The words are English, in `src/ui/image_cropper.rs`.",
    keys: &[
        ("ArrowUp", "Moves the crop selection up a pixel. Hold Shift for 10 or Ctrl/Cmd for 50."),
        ("ArrowDown", "Moves the crop selection down a pixel. Hold Shift for 10 or Ctrl/Cmd for 50."),
        ("ArrowLeft", "Moves the crop selection left a pixel. Hold Shift for 10 or Ctrl/Cmd for 50."),
        ("ArrowRight", "Moves the crop selection right a pixel. Hold Shift for 10 or Ctrl/Cmd for 50."),
        ("Alt+ArrowUp", "Resizes the crop from the bottom handle, reducing the height. Hold Shift or Ctrl/Cmd for the larger steps."),
        ("Alt+ArrowDown", "Resizes the crop from the bottom handle, increasing the height. Hold Shift or Ctrl/Cmd for the larger steps."),
        ("Alt+ArrowLeft", "Resizes the crop from the right handle, reducing the width. Hold Shift or Ctrl/Cmd for the larger steps."),
        ("Alt+ArrowRight", "Resizes the crop from the right handle, increasing the width. Hold Shift or Ctrl/Cmd for the larger steps."),
        ("+", "Zooms in on the image. The = key does the same on keyboards where both symbols share a key."),
        ("-", "Zooms out of the image. The _ key does the same on keyboards where both symbols share a key."),
        ("Tab", "Moves focus to the crop selection, the cropper's one stop in the tab order."),
    ],
    demos: &[
        ("export", "Export the crop", "A CropperApi made by the demo goes to the cropper as `api`, so the Crop button outside it can call `cropped_data_url`. Here it asks for a data URL at most 256 pixels wide and shows it in a round preview. The photo sets `cross_origin` to anonymous, since a picture from another site can't be read back otherwise."),
        ("aspect_ratio", "Aspect ratio", "`aspect_ratio` set to 16 / 9 keeps the box widescreen through every drag of a handle, and it starts 80 percent as wide as the frame. Lock the ratio when the crop fills a slot of known shape, such as a blog cover or a video poster. Leave it out and people can draw any rectangle."),
        ("circle_crop", "Circle crop", "`circle` rounds the box and holds it at one to one, whatever `aspect_ratio` says, which is the shape a round avatar needs. The circle is only the mask on screen: the image you export is the square around it, so show it in a round frame such as an Avatar or round its corners when you save it."),
        ("controlled_zoom", "Controlled zoom", "The zoom level lives in the demo's signal, passed in as `zoom`, which the wheel and the plus and minus keys move too. The two buttons under the photo step it by a quarter, and they stop at the same 1 and 3 that `min_zoom` and `max_zoom` give the cropper, so the signal and the photo never drift apart."),
        ("fixed_crop_area", "Fixed crop area", "`fixed_crop_area` pins the box, hides its handles and turns every drag into a pan of the photo underneath, so people choose what lands in the frame instead of drawing it. Use it when the output shape is decided, such as a profile photo or a banner. The arrow keys pan the photo here too, and the wheel and the plus and minus keys still zoom."),
        ("initial_crop", "Initial crop", "`initial_crop` places the first box at an x of 100 and a y of 80, 200 by 150 pixels, measured from the top-left corner of the frame on screen rather than in the photo's own pixels. Use it to reopen a crop someone saved earlier. It only lines up again when the frame is the same size as when it was saved."),
        ("min_max_size", "Min max size", "`min_width` and `min_height` of 80, with `max_width` at 280 and `max_height` at 160, keep the box between a usable square and a size well inside the frame, so on a wide screen it starts at that maximum. Every value is in pixels on screen. Without them the floor is 40 by 40 and there is no ceiling."),
        ("zoom_limits", "Zoom limits", "`min_zoom` at 0.5 and `max_zoom` at 2 let the photo shrink to half the frame and grow to twice its size, in place of the defaults of 1 and 5. Below 1 the frame shows empty space around the photo, which suits a picture that should fit whole inside the crop. Keep the maximum low when a deep zoom would export a crop too small to use."),
    ],
    demo_source: include_str!("image_cropper.rs"),
    render,
    api: &[
        (
            "ImageCropper",
            &[
                ("api", "Option<CropperApi>", "None", "Your handle, for `cropped_data_url(max)`."),
                ("aspect_ratio", "Option<f64>", "None", "Width over height, held through every drag."),
                ("circle", "bool", "false", "A round crop at one to one."),
                ("fixed_crop_area", "bool", "false", "Pins the box: a drag pans the photo instead."),
                ("initial_crop", "Option<CropRect>", "None", "The first box, in pixels on screen."),
                ("min_width / min_height", "f64", "40", "The smallest box, in pixels on screen."),
                ("max_width / max_height", "f64", "∞", "The largest box."),
                ("min_zoom / max_zoom", "f64", "1 / 5", "How far the photo shrinks and grows."),
                ("zoom", "Option<RwSignal<f64>>", "None", "The zoom, held in your signal."),
                ("class", "String", "\"\"", "Extra classes, such as a width."),
            ],
        ),
        ("ImageCropperImage", &[("src", "String", "—", "The photo."), ("alt", "String", "—", "Its description, kept for when the image fails."), ("cross_origin", "Option<String>", "None", "anonymous for a photo on another site that you'll export.")]),
        ("ImageCropperSelection", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, export, aspect_ratio, circle_crop, controlled_zoom, fixed_crop_area, initial_crop, min_max_size, zoom_limits);

const PHOTO: &str = "https://images.unsplash.com/photo-1662692735672-544412d65934?w=600&auto=format";

// <hero>
fn hero() -> impl IntoView {
    view! {
        <ImageCropper class="max-w-lg">
            <ImageCropperImage alt="Crop me" src=PHOTO />
            <ImageCropperSelection />
        </ImageCropper>
    }
}
// </hero>

// <export>
fn export() -> impl IntoView {
    let cropper = CropperApi::new();
    let preview = RwSignal::new(None::<String>);
    view! {
        <div class="flex w-full max-w-lg flex-col gap-3">
            <ImageCropper api=cropper circle=true>
                <ImageCropperImage alt="Crop me" cross_origin="anonymous" src=PHOTO />
                <ImageCropperSelection />
            </ImageCropper>
            <div class="flex items-center gap-3">
                <Button on:click=move |_| preview.set(cropper.cropped_data_url(256.0)) variant=Variant::Outline>"Crop"</Button>
                {move || match preview.get() {
                    Some(src) => view! { <img alt="Cropped preview" class="size-16 rounded-full" height="64" src=src width="64" /> }.into_any(),
                    None => view! { <p class="text-sm text-muted-foreground">"No crop yet"</p> }.into_any(),
                }}
            </div>
        </div>
    }
}
// </export>

// <aspect_ratio>
fn aspect_ratio() -> impl IntoView {
    view! {
        <ImageCropper aspect_ratio=16.0 / 9.0 class="max-w-lg">
            <ImageCropperImage alt="Crop me" src=PHOTO />
            <ImageCropperSelection />
        </ImageCropper>
    }
}
// </aspect_ratio>

// <circle_crop>
fn circle_crop() -> impl IntoView {
    view! {
        <ImageCropper circle=true class="max-w-lg">
            <ImageCropperImage alt="Crop me" src=PHOTO />
            <ImageCropperSelection />
        </ImageCropper>
    }
}
// </circle_crop>

// <controlled_zoom>
fn controlled_zoom() -> impl IntoView {
    const MIN_ZOOM: f64 = 1.0;
    const MAX_ZOOM: f64 = 3.0;
    const ZOOM_STEP: f64 = 0.25;
    let zoom = RwSignal::new(MIN_ZOOM);
    let icon = |d: &'static str| view! { <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d=d /></svg> };
    view! {
        <div class="flex w-full max-w-lg flex-col items-end gap-2">
            <ImageCropper max_zoom=MAX_ZOOM min_zoom=MIN_ZOOM zoom=zoom>
                <ImageCropperImage alt="Crop me" src=PHOTO />
                <ImageCropperSelection />
            </ImageCropper>
            <div class="flex gap-1">
                <Button attr:aria-label="Zoom out" on:click=move |_| zoom.update(|z| *z = (*z - ZOOM_STEP).max(MIN_ZOOM)) size=Size::IconSm variant=Variant::Outline>
                    {icon(crate::icons::ZOOM_OUT)}
                </Button>
                <Button attr:aria-label="Zoom in" on:click=move |_| zoom.update(|z| *z = (*z + ZOOM_STEP).min(MAX_ZOOM)) size=Size::IconSm variant=Variant::Outline>
                    {icon(crate::icons::ZOOM_IN)}
                </Button>
            </div>
        </div>
    }
}
// </controlled_zoom>

// <fixed_crop_area>
fn fixed_crop_area() -> impl IntoView {
    view! {
        <ImageCropper class="max-w-lg" fixed_crop_area=true>
            <ImageCropperImage alt="Crop me" src=PHOTO />
            <ImageCropperSelection />
        </ImageCropper>
    }
}
// </fixed_crop_area>

// <initial_crop>
fn initial_crop() -> impl IntoView {
    view! {
        <ImageCropper class="max-w-lg" initial_crop=CropRect { x: 100.0, y: 80.0, width: 200.0, height: 150.0 }>
            <ImageCropperImage alt="Crop me" src=PHOTO />
            <ImageCropperSelection />
        </ImageCropper>
    }
}
// </initial_crop>

// <min_max_size>
fn min_max_size() -> impl IntoView {
    view! {
        <ImageCropper class="max-w-lg" max_height=160.0 max_width=280.0 min_height=80.0 min_width=80.0>
            <ImageCropperImage alt="Crop me" src=PHOTO />
            <ImageCropperSelection />
        </ImageCropper>
    }
}
// </min_max_size>

// <zoom_limits>
fn zoom_limits() -> impl IntoView {
    view! {
        <ImageCropper class="max-w-lg" max_zoom=2.0 min_zoom=0.5>
            <ImageCropperImage alt="Crop me" src=PHOTO />
            <ImageCropperSelection />
        </ImageCropper>
    }
}
// </zoom_limits>
