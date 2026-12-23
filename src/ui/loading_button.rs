//! The Button's loading state with a label of its own: with `loading_text`
//! or `spinner_position`, the label rolls up and out while a spinner and
//! the loading label roll in, then back. Both rows share one grid cell, so
//! the width holds. Presses stop while it loads, and focus stays. With
//! neither prop it's the Button's own centered spinner. CSS transitions
//! only; with reduced motion the rows just fade.

use super::button::{Button, Size, Spinner, Variant};
use leptos::ev;
use leptos::prelude::*;

/// Which side of the label the spinner sits on, by reading direction.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SpinnerPosition {
    Start,
    End,
}

/// Both labels share one grid cell; each fades and slides in when the state is its own.
const LAYER: &str = "col-start-1 row-start-1 inline-flex items-center justify-center gap-[inherit] opacity-0 transition-[opacity,translate] duration-200 ease-out motion-reduce:translate-none";

/// Use `on_press` for the action, not `on:click`: it isn't called while
/// the button loads.
#[component]
pub fn LoadingButton(
    /// Whether the action is running.
    #[prop(into)]
    loading: Signal<bool>,
    /// The label while loading, such as "Saving…", beside the spinner.
    #[prop(optional, into)]
    loading_text: Option<String>,
    /// Puts the spinner beside the label instead of over it.
    #[prop(optional, into)]
    spinner_position: Option<SpinnerPosition>,
    /// Runs on a press, unless it's loading.
    #[prop(optional, into)]
    on_press: Option<Callback<()>>,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    /// The label at rest; it names the button in both states.
    children: ChildrenFn,
) -> impl IntoView {
    // Without a loading label or a side, the spinner covers the label: the Button's own.
    let centered = loading_text.is_none() && spinner_position.is_none();
    let rolling = Memo::new(move |_| loading.get() && !centered);
    let press = move |ev: ev::MouseEvent| {
        if rolling.get_untracked() {
            ev.prevent_default();
            return;
        }
        if let Some(cb) = on_press {
            cb.run(());
        }
    };
    let spoken = loading_text.clone().unwrap_or_else(|| "Loading".to_string());
    let reverse = if spinner_position == Some(SpinnerPosition::End) { " flex-row-reverse" } else { "" };
    view! {
        <Button
            attr:aria-disabled=move || rolling.get().then_some("true")
            class=format!("overflow-hidden {class}")
            loading=Signal::derive(move || centered && loading.get())
            on:click=press
            size=size
            variant=variant
        >
            <span class="group/loading grid" data-slot="loading-button-label" data-state=move || if rolling.get() { "loading" } else { "idle" }>
                <span class=format!("{LAYER} -translate-y-2 group-data-[state=idle]/loading:translate-y-0 group-data-[state=idle]/loading:opacity-100")>
                    {children()}
                </span>
                <span
                    aria-hidden="true"
                    class=format!("{LAYER} translate-y-2 group-data-[state=loading]/loading:translate-y-0 group-data-[state=loading]/loading:opacity-100{reverse}")
                >
                    <Spinner />
                    {match loading_text.clone() {
                        Some(text) => text.into_any(),
                        None => children().into_any(),
                    }}
                </span>
            </span>
            <span class="sr-only" data-slot="loading-button-status" role="status">
                {move || rolling.get().then(|| spoken.clone())}
            </span>
        </Button>
    }
}
