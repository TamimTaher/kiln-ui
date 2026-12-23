//! Saves a string or a Blob as a named file when the button inside it is
//! pressed, even when the data only arrives later from a future. The file
//! is built in the browser, so nothing is fetched from a server.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

/// What to save: text, a Blob, or a future that yields either.
#[derive(Clone)]
pub enum DownloadData {
    Text(String),
    Blob(web_sys::Blob),
    Later(Rc<dyn Fn() -> Pin<Box<dyn Future<Output = DownloadData>>>>),
}

impl From<&str> for DownloadData {
    fn from(text: &str) -> Self {
        DownloadData::Text(text.to_string())
    }
}

impl From<String> for DownloadData {
    fn from(text: String) -> Self {
        DownloadData::Text(text)
    }
}

impl From<web_sys::Blob> for DownloadData {
    fn from(blob: web_sys::Blob) -> Self {
        DownloadData::Blob(blob)
    }
}

impl DownloadData {
    /// Data that arrives later: `make` runs on each press.
    pub fn later<F, Fut>(make: F) -> Self
    where
        F: Fn() -> Fut + 'static,
        Fut: Future<Output = DownloadData> + 'static,
    {
        DownloadData::Later(Rc::new(move || Box::pin(make())))
    }
}

/// Saves `blob` as `file_name` through a link the browser clicks.
fn save(blob: &web_sys::Blob, file_name: &str) {
    let Ok(url) = web_sys::Url::create_object_url_with_blob(blob) else { return };
    if let Some(link) = document().create_element("a").ok().and_then(|a| a.dyn_into::<web_sys::HtmlAnchorElement>().ok()) {
        link.set_href(&url);
        link.set_download(file_name);
        link.click();
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}

/// Wraps one button: pressing it saves `data` as `file_name`. Takes no box
/// of its own, so the button inside is laid out as if it stood alone.
#[component]
pub fn DownloadTrigger(
    /// The file's contents.
    data: DownloadData,
    /// The saved file's name, with its extension.
    #[prop(into)]
    file_name: String,
    /// The type text is saved as; a Blob keeps its own.
    #[prop(default = "text/plain".to_string(), into)]
    mime_type: String,
    children: Children,
) -> impl IntoView {
    let data = StoredValue::new_local(data);
    let (file_name, mime_type) = (StoredValue::new(file_name), StoredValue::new(mime_type));
    let press = move |_| {
        let data = data.get_value();
        spawn_local(async move {
            let mut data = data;
            while let DownloadData::Later(make) = data {
                data = make().await;
            }
            let blob = match data {
                DownloadData::Blob(blob) => Some(blob),
                DownloadData::Text(text) => {
                    let props = web_sys::BlobPropertyBag::new();
                    props.set_type(&mime_type.get_value());
                    web_sys::Blob::new_with_str_sequence_and_options(&web_sys::js_sys::Array::of1(&text.into()), &props).ok()
                }
                DownloadData::Later(_) => None,
            };
            if let Some(blob) = blob {
                save(&blob, &file_name.get_value());
            }
        });
    };
    view! {
        <span class="contents" data-slot="download-trigger" on:click=press>
            {children()}
        </span>
    }
}
