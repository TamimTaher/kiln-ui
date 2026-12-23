use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::Variant;
use crate::ui::download_button::{DownloadButton, DownloadStatus};
use leptos::prelude::*;
use std::time::Duration;

pub const DOC: Doc = Doc {
    slug: "download-button",
    group: BUTTONS_SECTION,
    title: "Download Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Shows a download through in place: the label gives way to a percentage over a growing fill, then to a check.",
    intro: "At rest it's a button with a download icon. While the file comes down the label becomes the percentage and a fill grows behind it; when it's done a check and a short label take over. The button keeps one width through all three, so nothing beside it moves. You hold the status and the progress, since the download is your code's: the button only shows them. Without a progress number a band slides back and forth instead. Use it for exports, reports and installs that take a few seconds. With reduced motion the rows only fade.",
    file: "src/ui/download_button.rs",
    source: include_str!("../ui/download_button.rs"),
    depends: &["button"],
    extra_files: &[
        ("src/icons.rs", include_str!("../icons.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::download_button::{DownloadButton, DownloadStatus};

view! {
    <DownloadButton on_press=move |_| start_download() progress=progress status=status>
        "Download report"
    </DownloadButton>
}"#,
    a11y: "The button keeps its name, the resting label, in every state. A polite status says Downloading when it starts and the done label when it ends; the percentage isn't read out as it changes. While a download runs the button is marked aria-disabled and ignores presses, but keeps focus.",
    keys: &[("Enter", "Starts the download."), ("Space", "Starts the download.")],
    demos: &[
        ("indeterminate", "Without a Percentage", "Leave `progress` out when you can't tell how far along it is. The label says Downloading… and a band slides across until you set the status to Done."),
    ],
    demo_source: include_str!("download_button.rs"),
    render,
    api: &[
        (
            "DownloadButton",
            &[
                ("status", "Signal<DownloadStatus>", "required", "Where the download is."),
                ("progress", "Option<Signal<f64>>", "None", "How far along, 0 to 100."),
                ("on_press", "Option<Callback<()>>", "None", "Runs on a press, unless one is running."),
                ("done_label", "String", "\"Done\"", "The label once it's done."),
                ("variant", "Variant", "Default", "The Button's variant."),
                ("size", "Size", "Md", "The Button's size."),
                ("children", "ChildrenFn", "required", "The label at rest."),
            ],
        ),
        ("DownloadStatus", &[("Idle", "variant", "default", "Nothing started."), ("Downloading", "variant", "", "In progress."), ("Done", "variant", "", "Finished.")]),
    ],
};

demos!(hero, indeterminate);

// <hero>
fn hero() -> impl IntoView {
    let status = RwSignal::new(DownloadStatus::Idle);
    let progress = RwSignal::new(0.0_f64);
    // A pretend download: a few percent every 80ms, then back to rest.
    Effect::new(move |_| {
        if status.get() != DownloadStatus::Downloading {
            return;
        }
        let step = move || {
            progress.update(|p| *p = (*p + 4.0).min(100.0));
            if progress.get_untracked() >= 100.0 {
                status.set(DownloadStatus::Done);
                set_timeout(move || { let _ = status.try_set(DownloadStatus::Idle); }, Duration::from_secs(2));
            }
        };
        if let Ok(timer) = set_interval_with_handle(step, Duration::from_millis(80)) {
            on_cleanup(move || timer.clear());
        }
    });
    let start = move |_| {
        progress.set(0.0);
        status.set(DownloadStatus::Downloading);
    };
    view! {
        <DownloadButton done_label="Saved" on_press=start progress=progress status=status>
            "Download report"
        </DownloadButton>
    }
}
// </hero>

// <indeterminate>
fn indeterminate() -> impl IntoView {
    let status = RwSignal::new(DownloadStatus::Idle);
    let start = move |_| {
        status.set(DownloadStatus::Downloading);
        set_timeout(move || { let _ = status.try_set(DownloadStatus::Done); }, Duration::from_secs(3));
        set_timeout(move || { let _ = status.try_set(DownloadStatus::Idle); }, Duration::from_secs(5));
    };
    view! {
        <DownloadButton on_press=start status=status variant=Variant::Outline>
            "Export CSV"
        </DownloadButton>
    }
}
// </indeterminate>
