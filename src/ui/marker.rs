//! System notes, status messages, and labeled conversation dividers.

use super::class::merge;
use leptos::children::ViewFn;
use leptos::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkerVariant {
    #[default]
    Inline,
    Note,
    Outline,
    Separator,
}

#[component]
pub fn Marker(
    #[prop(optional)] variant: MarkerVariant,
    #[prop(optional)] announce: bool,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] on_activate: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] icon: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    let base = match variant {
        MarkerVariant::Inline => "flex items-center gap-2 text-muted-foreground",
        MarkerVariant::Note => "flex items-center gap-2 rounded-md bg-muted px-3 py-2 text-muted-foreground",
        MarkerVariant::Outline => "flex items-center gap-2 rounded-md border px-3 py-2 text-foreground",
        MarkerVariant::Separator => "flex items-center gap-3 text-center text-muted-foreground before:h-px before:flex-1 before:bg-border after:h-px after:flex-1 after:bg-border",
    };
    let class = merge(&format!("{base} text-xs"), &class);
    let control = format!("{class} cursor-pointer hover:underline focus-visible:outline-2 focus-visible:outline-ring");
    let content = view! {
        {icon.map(|icon| view! { <span aria-hidden="true" class="size-4 shrink-0">{icon.run()}</span> })}
        <span class="min-w-0 break-words">{children()}</span>
    };
    match (href, on_activate) {
        (Some(href), _) => view! { <a data-slot="marker" href=href class=control>{content}</a> }.into_any(),
        (None, Some(activate)) => view! {
            <button data-slot="marker" type="button" class=control on:click=move |_| activate.run(())>{content}</button>
        }.into_any(),
        (None, None) => view! {
            <div data-slot="marker" role=announce.then_some("status") class=class>{content}</div>
        }.into_any(),
    }
}
