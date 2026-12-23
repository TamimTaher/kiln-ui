//! Message layout for a conversation. Compose a row with Bubble for its body.

use super::class::merge;
use leptos::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageAlign {
    #[default]
    Start,
    End,
}

#[component]
pub fn Message(
    #[prop(optional)] align: MessageAlign,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let base = match align {
        MessageAlign::Start => "group/message flex min-w-0 items-start gap-2.5",
        MessageAlign::End => "group/message flex min-w-0 flex-row-reverse items-start gap-2.5",
    };
    let side = if align == MessageAlign::End { "end" } else { "start" };
    view! {
        <article data-slot="message" data-align=side aria-label=label class=merge(base, &class)>
            {children()}
        </article>
    }
}

#[component]
pub fn MessageGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="message-group" class=merge("grid min-w-0 gap-1.5", &class)>{children()}</div> }
}

#[component]
pub fn MessageAvatar(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    view! { <div data-slot="message-avatar" class="w-8 shrink-0">{children.map(|children| children())}</div> }
}

#[component]
pub fn MessageContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div data-slot="message-content" class=merge("flex min-w-0 max-w-full flex-col items-start gap-1.5 group-data-[align=end]/message:items-end", &class)>
            {children()}
        </div>
    }
}

#[component]
pub fn MessageHeader(children: Children) -> impl IntoView {
    view! { <header data-slot="message-header" class="flex flex-wrap items-baseline gap-2 text-xs">{children()}</header> }
}

#[component]
pub fn MessageFooter(children: Children) -> impl IntoView {
    view! { <footer data-slot="message-footer" class="flex flex-wrap items-center gap-2 text-xs text-muted-foreground">{children()}</footer> }
}
