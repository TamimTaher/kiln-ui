use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::download_trigger::{DownloadData, DownloadTrigger};
use crate::ui::icon::Icon;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "download-trigger",
    group: "Utilities",
    title: "Download Trigger",
    icon: crate::icons::NAV_DOWNLOAD_TRIGGER,
    summary: "Save a Blob or a string as a named file from any button, even when the data comes from a future, when the file is built in the browser.",
    intro: "Download Trigger wraps a button and saves a file when it's pressed: a string, a Blob, or data a future yields first, under the name you give it. Use it when the file is built in the browser, such as an export of what's on screen; for a file a server already has, a link with the download attribute is enough.",
    file: "src/ui/download_trigger.rs",
    source: include_str!("../ui/download_trigger.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::download_trigger::DownloadTrigger;

view! {
    <DownloadTrigger data="Hello, World!".into() file_name="hello.txt" mime_type="text/plain">
        <Button variant=Variant::Outline>"Download"</Button>
    </DownloadTrigger>
}"#,
    a11y: "Download Trigger adds no element of its own, so the button inside keeps its name, role and keys, and a press saves the file. Say what the file is in the button's label, such as Download SVG, since the browser's save notice is all that follows.",
    keys: &[("Enter", "Activates the focused button."), ("Space", "Activates the focused button.")],
    demos: &[
        ("download_svg", "Download SVG", "A button that saves an icon as icon.svg with the image/svg+xml type, from a string of SVG markup."),
        ("promise", "Promise", "A button whose data comes from a future that resolves after half a second with a JSON Blob, saved as data.json. Each press runs the future again, so the file is built fresh every time."),
    ],
    demo_source: include_str!("download_trigger.rs"),
    render,
    api: &[(
        "DownloadTrigger",
        &[
            ("data", "DownloadData", "—", "Text, a Blob, or DownloadData::later(|| async { ... })."),
            ("file_name", "String", "—", "The saved file's name."),
            ("mime_type", "String", "\"text/plain\"", "The type text is saved as."),
            ("children", "Children", "—", "The button that saves it."),
        ],
    )],
};

demos!(hero, download_svg, promise);

/// The outline Download button the demos share.
fn download_button(label: &'static str) -> impl IntoView {
    view! {
        <Button size=Size::Lg variant=Variant::Outline>
            <Icon d=crate::icons::DOWNLOAD />
            {label}
        </Button>
    }
}

// <hero>
fn hero() -> impl IntoView {
    use crate::ui::item::{Item, ItemTitle, ItemVariant};
    let content = "Hello, World! This is a sample text file.";
    view! {
        <div class="flex flex-col gap-4">
            <Item variant=ItemVariant::Outline>
                <span class="flex [&_svg]:size-6">
                    <Icon d=crate::icons::FILE_TEXT />
                </span>
                <ItemTitle>{content}</ItemTitle>
            </Item>
            <DownloadTrigger data=content.into() file_name="hello.txt" mime_type="text/plain">
                {download_button("Download")}
            </DownloadTrigger>
        </div>
    }
}
// </hero>

// <download_svg>
const SVG: &str = r##"<svg fill="none" height="512" viewBox="0 0 512 512" width="512" xmlns="http://www.w3.org/2000/svg"><path d="M149.978 73.374c12.889 6.02 17.7 19.947 10.746 31.105l-6.43 10.317c-57.065 91.56-54.802 202.263 5.97 292.018 7.406 10.938 3.167 25.002-9.467 31.414-12.635 6.411-28.882 2.742-36.288-8.196-70.14-103.592-72.753-231.363-6.89-337.039l6.43-10.316c6.954-11.158 23.04-15.323 35.929-9.303M294.024 73.374c12.888 6.02 17.7 19.947 10.746 31.105l-6.431 10.317c-57.065 91.56-54.801 202.263 5.970 292.018 7.406 10.938 3.168 25.002-9.467 31.414-12.634 6.411-28.881 2.742-36.287-8.196-70.142-103.592-72.754-231.363-6.891-337.039l6.43-10.316c6.955-11.158 23.041-15.323 35.930-9.303M438.069 73.374c12.889 6.02 17.7 19.947 10.746 31.105l-6.43 10.317c-57.066 91.56-54.802 202.263 5.970 292.018 7.405 10.938 3.167 25.002-9.467 31.414-12.635 6.411-28.882 2.742-36.288-8.196-70.141-103.592-72.754-231.363-6.891-337.039l6.431-10.316c6.954-11.158 23.04-15.323 35.929-9.303" fill="currentColor"/></svg>"##;

fn download_svg() -> impl IntoView {
    view! {
        <DownloadTrigger data=SVG.into() file_name="icon.svg" mime_type="image/svg+xml">
            {download_button("Download SVG")}
        </DownloadTrigger>
    }
}
// </download_svg>

// <promise>
/// Waits `ms` milliseconds.
async fn sleep(ms: i32) {
    let wait = web_sys::js_sys::Promise::new(&mut |resolve, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(wait).await;
}

fn promise() -> impl IntoView {
    let data = DownloadData::later(|| async {
        sleep(500).await;
        let props = web_sys::BlobPropertyBag::new();
        props.set_type("application/json");
        let parts = web_sys::js_sys::Array::of1(&r#"{"message": "Loaded asynchronously!"}"#.into());
        web_sys::Blob::new_with_str_sequence_and_options(&parts, &props).map(DownloadData::Blob).unwrap_or_else(|_| DownloadData::Text(String::new()))
    });
    view! {
        <DownloadTrigger data=data file_name="data.json" mime_type="application/json">
            {download_button("Download")}
        </DownloadTrigger>
    }
}
// </promise>
