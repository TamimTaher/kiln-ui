//! A dialog that slides in from one edge and runs its whole length. It runs
//! on the Dialog's parts.

use super::dialog::{modal, DialogCtx};
use leptos::prelude::*;

pub use super::dialog::{Dialog as Sheet, DialogClose as SheetClose, DialogTrigger as SheetTrigger};

/// The edge a sheet slides in from. A physical edge: `Left` stays on the
/// left in a right-to-left page.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Side {
    Top,
    #[default]
    Right,
    Bottom,
    Left,
}

/// The panel, pinned to `side`.
#[component]
pub fn SheetContent(
    #[prop(optional)] side: Side,
    #[prop(default = true)] show_close_button: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let edge = match side {
        Side::Right => "my-0 ml-auto mr-0 h-dvh max-h-none w-3/4 border-l sm:max-w-sm",
        Side::Left => "my-0 ml-0 mr-auto h-dvh max-h-none w-3/4 border-r sm:max-w-sm",
        Side::Top => "mx-0 mb-auto mt-0 h-auto max-h-[50vh] w-full max-w-none border-b",
        Side::Bottom => "mx-0 mb-0 mt-auto h-auto max-h-[50vh] w-full max-w-none border-t",
    };
    let class = format!(
        "flex-col gap-4 overflow-y-auto border-border open:flex bg-background p-0 text-sm text-foreground shadow-lg backdrop:bg-black/50 {edge} {class}",
    );
    let motion = match side {
        Side::Top => "sheet-top",
        Side::Right => "sheet-right",
        Side::Bottom => "sheet-bottom",
        Side::Left => "sheet-left",
    };
    modal(class, "dialog", true, show_close_button, "Close", motion, children)
}

/// The title and description, at the top.
#[component]
pub fn SheetHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="sheet-header" class=format!("flex flex-col gap-1.5 p-4 {class}")>{children()}</div> }
}

/// The buttons, at the bottom.
#[component]
pub fn SheetFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="sheet-footer" class=format!("mt-auto flex flex-col gap-2 p-4 {class}")>{children()}</div> }
}

/// The sheet's name, an `<h2>`.
#[component]
pub fn SheetTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let dialog = expect_context::<DialogCtx>();
    view! { <h2 id=dialog.part("title") data-slot="sheet-title" class=format!("text-base font-medium text-foreground {class}")>{children()}</h2> }
}

/// A line under the title, announced with it.
#[component]
pub fn SheetDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let dialog = expect_context::<DialogCtx>();
    view! { <p id=dialog.part("description") data-slot="sheet-description" class=format!("text-sm text-muted-foreground {class}")>{children()}</p> }
}
