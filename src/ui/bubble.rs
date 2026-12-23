//! Conversation surfaces, quoted replies, and reaction buttons.

use super::class::merge;
use leptos::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleVariant {
    #[default]
    Incoming,
    Outgoing,
    Plain,
    Destructive,
    Secondary,
    Tinted,
    Ghost,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleAlign {
    #[default]
    Start,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubbleReactionSide {
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubblePosition {
    #[default]
    Single,
    First,
    Middle,
    Last,
}

#[component]
pub fn Bubble(
    #[prop(optional)] variant: BubbleVariant,
    #[prop(optional)] position: BubblePosition,
    #[prop(optional)] align: Option<BubbleAlign>,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] on_activate: Option<Callback<()>>,
    #[prop(optional, into)] summary: Option<String>,
    #[prop(optional)] default_open: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let paint = match variant {
        BubbleVariant::Incoming => "bg-muted text-foreground",
        BubbleVariant::Outgoing => "bg-primary text-primary-foreground",
        BubbleVariant::Plain => "border bg-card text-card-foreground",
        BubbleVariant::Destructive => "border border-destructive/40 bg-destructive/10 text-foreground",
        BubbleVariant::Secondary => "border bg-secondary text-secondary-foreground",
        BubbleVariant::Tinted => "bg-primary/12 text-foreground",
        BubbleVariant::Ghost => "bg-transparent text-foreground",
    };
    let layout = if variant == BubbleVariant::Ghost { "w-full" } else { "w-fit px-3 py-2" };
    let end = align.map_or(variant == BubbleVariant::Outgoing, |align| align == BubbleAlign::End);
    let placement = match align {
        Some(BubbleAlign::Start) => "me-auto self-start",
        Some(BubbleAlign::End) => "ms-auto self-end",
        None => "",
    };
    let corner = match (end, position) {
        (true, BubblePosition::First) => "rounded-ee-sm",
        (true, BubblePosition::Middle) => "rounded-se-sm rounded-ee-sm",
        (true, BubblePosition::Last) => "rounded-se-sm",
        (_, BubblePosition::First) => "rounded-es-sm",
        (_, BubblePosition::Middle) => "rounded-ss-sm rounded-es-sm",
        (_, BubblePosition::Last) => "rounded-ss-sm",
        (_, BubblePosition::Single) => "",
    };
    let class = merge(&format!("relative block min-w-0 max-w-full break-words rounded-xl text-sm {paint} {layout} {corner} {placement}"), &class);
    let interactive = format!("{class} cursor-pointer text-start hover:underline focus-visible:outline-2 focus-visible:outline-ring");
    match (summary, href, on_activate) {
        (Some(summary), _, _) => view! {
            <details data-slot="bubble" class=class open=default_open>
                <summary class="cursor-pointer rounded-sm font-medium focus-visible:outline-2 focus-visible:outline-ring">{summary}</summary>
                <div class="mt-2">{children()}</div>
            </details>
        }.into_any(),
        (None, Some(href), _) => view! { <a data-slot="bubble" href=href class=interactive>{children()}</a> }.into_any(),
        (None, None, Some(activate)) => view! {
            <button data-slot="bubble" type="button" class=interactive on:click=move |_| activate.run(())>{children()}</button>
        }.into_any(),
        (None, None, None) => view! { <div data-slot="bubble" class=class>{children()}</div> }.into_any(),
    }
}

#[component]
pub fn BubbleQuote(children: Children) -> impl IntoView {
    view! { <blockquote data-slot="bubble-quote" class="mb-2 border-s-2 border-current ps-2 text-sm opacity-80">{children()}</blockquote> }
}

#[component]
pub fn BubbleGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="bubble-group" class=merge("flex min-w-0 flex-col gap-1", &class)>{children()}</div> }
}

#[component]
pub fn BubbleReactions(
    /// When set, anchor these controls to the matching edge of a Bubble.
    #[prop(optional)] side: Option<BubbleReactionSide>,
    #[prop(default = BubbleAlign::End)] align: BubbleAlign,
    #[prop(default = String::from("Reactions"), into)] label: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let base = match side {
        Some(BubbleReactionSide::Top) => "absolute bottom-full z-10 translate-y-1/2",
        Some(BubbleReactionSide::Bottom) => "absolute top-full z-10 -translate-y-1/2",
        None => "relative",
    };
    let inline = match (side, align) {
        (Some(_), BubbleAlign::Start) => "start-2",
        (Some(_), BubbleAlign::End) => "end-2",
        (None, _) => "",
    };
    let class = merge(&format!("flex flex-wrap items-center gap-1.5 {base} {inline}"), &class);
    view! { <div data-slot="bubble-reactions" class=class role="group" aria-label=label>{children()}</div> }
}

/// `count` is the number of reactions from other people.
#[component]
pub fn BubbleReaction(
    #[prop(into)] emoji: String,
    #[prop(into)] label: String,
    #[prop(default = Signal::stored(0), into)] count: Signal<usize>,
    #[prop(optional)] pressed: Option<RwSignal<bool>>,
    #[prop(optional)] disabled: bool,
) -> impl IntoView {
    let pressed = pressed.unwrap_or_else(|| RwSignal::new(false));
    view! {
        <button
            data-slot="bubble-reaction"
            type="button"
            aria-label=label
            aria-pressed=move || pressed.get().to_string()
            disabled=disabled
            class="inline-flex min-h-8 items-center gap-1 rounded-full border bg-background px-2 text-xs hover:bg-muted focus-visible:outline-2 focus-visible:outline-ring aria-pressed:border-primary aria-pressed:bg-accent disabled:opacity-50"
            on:click=move |_| pressed.update(|pressed| *pressed = !*pressed)
        >
            <span aria-hidden="true">{emoji}</span>
            <span class="tabular-nums">{move || count.get().saturating_add(usize::from(pressed.get()))}</span>
        </button>
    }
}
