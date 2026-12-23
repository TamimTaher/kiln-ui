//! A Button that shows a download through: its label gives way to the
//! percentage while a fill grows behind it, then to a check. You hold the
//! status and the progress; the button shows them. The three rows share
//! one grid cell, so the width holds. Without `progress` the fill slides
//! back and forth instead. With reduced motion the rows only fade.

use super::button::{Button, Size, Variant};
use super::icon::Icon;
use crate::icons::{CHECK, DOWNLOAD};
use leptos::ev;
use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum DownloadStatus {
    #[default]
    Idle,
    Downloading,
    Done,
}

const STYLE: &str = "@keyframes download-button{from{translate:-100% 0}to{translate:250% 0}}";

/// The rows share one grid cell; each fades and slides in when the state is its own.
const ROW: &str = "invisible col-start-1 row-start-1 inline-flex items-center justify-center gap-[inherit] opacity-0 transition-[opacity,translate,visibility] duration-200 ease-out motion-reduce:translate-none";

/// Use `on_press` to start the download, not `on:click`: it isn't called
/// while one is running.
#[component]
pub fn DownloadButton(
    /// Where the download is.
    #[prop(into)]
    status: Signal<DownloadStatus>,
    /// How far along it is, 0 to 100. Without it the fill only shows that
    /// something is happening.
    #[prop(optional, into)]
    progress: Option<Signal<f64>>,
    /// Runs on a press, unless a download is running.
    #[prop(optional, into)]
    on_press: Option<Callback<()>>,
    /// The label once it's done.
    #[prop(default = "Done".to_string(), into)]
    done_label: String,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    /// The label at rest; it names the button in every state.
    children: ChildrenFn,
) -> impl IntoView {
    let busy = move || status.get() == DownloadStatus::Downloading;
    let press = move |ev: ev::MouseEvent| {
        if status.get_untracked() == DownloadStatus::Downloading {
            ev.prevent_default();
            return;
        }
        if let Some(cb) = on_press {
            cb.run(());
        }
    };
    let state = move || match status.get() {
        DownloadStatus::Idle => "idle",
        DownloadStatus::Downloading => "downloading",
        DownloadStatus::Done => "done",
    };
    let percent = move || progress.map(|p| p.get().clamp(0.0, 100.0));
    let spoken = done_label.clone();
    // With no number to show, a band slides back and forth instead.
    let sliding = if progress.is_none() { "w-2/5 animate-[download-button_1.2s_ease-in-out_infinite] motion-reduce:w-full motion-reduce:animate-none" } else { "" };
    view! {
        <Button
            attr:aria-disabled=move || busy().then_some("true")
            // Working, not broken: the label stays at full strength.
            class=format!("overflow-hidden tabular-nums aria-disabled:opacity-100 [&>span]:rounded-[inherit] {class}")
            on:click=press
            size=size
            variant=variant
        >
            <span class="group/download contents" data-slot="download-button-state" data-state=state>
                <style>{STYLE}</style>
                <span
                    aria-hidden="true"
                    class=format!("pointer-events-none absolute inset-0 hidden origin-left bg-current/15 transition-[scale] duration-200 ease-out group-data-[state=downloading]/download:block rtl:origin-right {sliding}")
                    data-slot="download-button-progress"
                    style:scale=move || percent().map(|p| format!("{} 1", p / 100.0))
                ></span>
                <span class="sr-only">{children()}</span>
                <span aria-hidden="true" class="relative grid">
                    <span class=format!("{ROW} -translate-y-2 group-data-[state=idle]/download:visible group-data-[state=idle]/download:translate-y-0 group-data-[state=idle]/download:opacity-100")>
                        <Icon d=DOWNLOAD />
                        {children()}
                    </span>
                    <span class=format!("{ROW} translate-y-2 group-data-[state=downloading]/download:visible group-data-[state=downloading]/download:translate-y-0 group-data-[state=downloading]/download:opacity-100")>
                        {move || match percent() {
                            Some(p) => format!("{p:.0}%"),
                            None => "Downloading…".to_string(),
                        }}
                    </span>
                    <span class=format!("{ROW} translate-y-2 group-data-[state=done]/download:visible group-data-[state=done]/download:translate-y-0 group-data-[state=done]/download:opacity-100")>
                        <Icon d=CHECK />
                        {done_label}
                    </span>
                </span>
                <span class="sr-only" data-slot="download-button-status" role="status">
                    {move || match status.get() {
                        DownloadStatus::Idle => String::new(),
                        DownloadStatus::Downloading => "Downloading".to_string(),
                        DownloadStatus::Done => spoken.clone(),
                    }}
                </span>
            </span>
        </Button>
    }
}
