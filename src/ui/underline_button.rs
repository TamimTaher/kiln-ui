//! A link-style Button whose underline draws itself under the label on
//! hover and keyboard focus, and leaves by the far end when the pointer
//! does. The line is a 1px strip scaled from nothing to the label's
//! width; switching which end it's anchored to between the two states is
//! what makes it come in one side and go out the other. With reduced
//! motion the line just appears.

use super::button::{Button, Size, Variant};
use leptos::either::Either;
use leptos::prelude::*;

/// Where the underline grows from.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum UnderlineFrom {
    /// In from the start of the label, out by the end.
    #[default]
    Start,
    /// Out from the middle to both ends, and back.
    Center,
    /// In from the end, out by the start.
    End,
}

#[component]
pub fn UnderlineButton(
    #[prop(optional)] from: UnderlineFrom,
    #[prop(default = Variant::Link)] variant: Variant,
    #[prop(optional)] size: Size,
    /// Renders a link.
    #[prop(optional, into)]
    href: Option<String>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let anchor = match from {
        UnderlineFrom::Start => "origin-right group-hover/button:origin-left group-focus-visible/button:origin-left rtl:origin-left rtl:group-hover/button:origin-right rtl:group-focus-visible/button:origin-right",
        UnderlineFrom::Center => "origin-center",
        UnderlineFrom::End => "origin-left group-hover/button:origin-right group-focus-visible/button:origin-right rtl:origin-right rtl:group-hover/button:origin-left rtl:group-focus-visible/button:origin-left",
    };
    // The Link variant's own underline steps aside for the drawn one.
    let class = format!("hover:no-underline! {class}");
    let content = view! {
        <span class="relative inline-flex items-center gap-[inherit]">
            {children()}
            <span
                aria-hidden="true"
                class=format!("pointer-events-none absolute inset-x-0 -bottom-0.5 h-px scale-x-0 bg-current transition-[scale] duration-300 ease-out group-hover/button:scale-x-100 group-focus-visible/button:scale-x-100 motion-reduce:transition-none {anchor}")
                data-slot="underline-button-line"
            ></span>
        </span>
    };
    match href {
        Some(href) => Either::Left(view! { <Button class=class href=href size=size variant=variant>{content}</Button> }),
        None => Either::Right(view! { <Button class=class disabled=disabled size=size variant=variant>{content}</Button> }),
    }
}
