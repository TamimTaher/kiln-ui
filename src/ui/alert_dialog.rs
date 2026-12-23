//! A confirmation before something that can't be undone. It runs on the
//! Dialog's parts: a press outside never dismisses it, and it has no X.

use super::button::{Button, Size, Variant};
use super::dialog::{dialog_content, DialogCtx};
use leptos::prelude::*;

pub use super::dialog::{
    Dialog as AlertDialog, DialogDescription as AlertDialogDescription, DialogDirection as AlertDialogDirection, DialogFooter as AlertDialogFooter,
    DialogHeader as AlertDialogHeader, DialogTitle as AlertDialogTitle, DialogTrigger as AlertDialogTrigger,
};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum AlertDialogSize {
    /// A narrow panel with the two buttons in equal columns.
    Sm,
    #[default]
    Default,
}

/// The window, with the `alertdialog` role. Only Cancel, the action or
/// Escape close it.
#[component]
pub fn AlertDialogContent(
    #[prop(optional)] size: AlertDialogSize,
    /// Which edge the panel tips from when `AlertDialog` has motion enabled.
    #[prop(into, default = Signal::stored(AlertDialogDirection::Top))]
    from: Signal<AlertDialogDirection>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let size_class = match size {
        AlertDialogSize::Sm => {
            "sm:max-w-xs text-center [&_[data-slot=dialog-header]]:items-center [&_[data-slot=dialog-footer]]:grid [&_[data-slot=dialog-footer]]:grid-cols-2"
        }
        AlertDialogSize::Default => "sm:max-w-md",
    };
    let motion = Signal::derive(move || from.get().motion());
    dialog_content(format!("{size_class} {class}"), "alertdialog", false, false, "Close", motion, children)
}

/// An icon over the title, so similar questions read apart at a glance.
#[component]
pub fn AlertDialogMedia(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="alert-dialog-media"
            class=format!("mb-2 inline-flex size-10 items-center justify-center rounded-[10px] bg-muted [&_svg]:size-5 {class}")
        >
            {children()}
        </div>
    }
}

/// The button that backs out. It receives focus when the dialog opens unless
/// `autofocus` is turned off.
#[component]
pub fn AlertDialogCancel(
    #[prop(default = true)] autofocus: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let dialog = expect_context::<DialogCtx>();
    view! {
        <Button variant=Variant::Outline class=class attr:autofocus=autofocus on:click=move |_| dialog.open.set(false)>
            {children()}
        </Button>
    }
}

/// The button that goes ahead. It closes the dialog unless `close` is off,
/// for an action that waits on a request and closes it itself.
#[component]
pub fn AlertDialogAction(
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(default = true)] close: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] on_click: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let dialog = expect_context::<DialogCtx>();
    let press = move |_| {
        if let Some(on_click) = on_click {
            on_click.run(());
        }
        if close {
            dialog.open.set(false);
        }
    };
    view! {
        <Button variant=variant size=size class=class disabled=disabled on:click=press>
            {children()}
        </Button>
    }
}
