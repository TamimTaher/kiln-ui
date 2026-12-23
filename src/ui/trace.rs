//! A list of tool calls, sources, or other activity with optional details.

use super::class::merge;
use super::icon::Icon;
use leptos::children::ViewFn;
use leptos::prelude::*;

const CHEVRON: &str = "M6 9l6 6 6-6";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TraceStatus {
    #[default]
    Neutral,
    Pending,
    Running,
    Completed,
    Failed,
}

impl TraceStatus {
    fn label(self) -> &'static str {
        match self {
            Self::Neutral => "",
            Self::Pending => "Pending",
            Self::Running => "Running",
            Self::Completed => "Completed",
            Self::Failed => "Failed",
        }
    }
}

#[component]
pub fn Trace(
    #[prop(default = "Activity".to_string(), into)] label: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <ol data-slot="trace" aria-label=label class=merge("w-full divide-y divide-border overflow-hidden rounded-lg border bg-card", &class)>
            {children()}
        </ol>
    }
}

#[component]
pub fn TraceLine(
    #[prop(into)] title: Signal<String>,
    #[prop(default = Signal::stored(String::new()), into)] description: Signal<String>,
    #[prop(default = Signal::stored(TraceStatus::Neutral), into)] status: Signal<TraceStatus>,
    #[prop(optional, into)] icon: Option<ViewFn>,
) -> impl IntoView {
    trace_line(title, description, status, icon)
}

fn trace_line(
    title: Signal<String>,
    description: Signal<String>,
    status: Signal<TraceStatus>,
    icon: Option<ViewFn>,
) -> impl IntoView {
    view! {
      <span data-slot="trace-line" class="flex min-w-0 flex-1 items-start gap-2.5 text-start">
        <span aria-hidden="true" class="mt-0.5 grid size-4 shrink-0 place-items-center text-muted-foreground">
            {icon.map(|icon| icon.run()).unwrap_or_else(|| view! { <span class="size-1.5 rounded-full bg-current"></span> }.into_any())}
        </span>
        <span class="min-w-0 flex-1 break-words">
            <span class="block font-medium">{title}</span>
            <span class="block text-xs text-muted-foreground" class:hidden=move || description.with(String::is_empty)>{description}</span>
        </span>
        <span class="self-center text-xs text-muted-foreground empty:hidden" class:text-destructive=move || status.get() == TraceStatus::Failed>
            {move || status.get().label()}
        </span>
      </span>
    }
}

#[component]
pub fn TraceStep(
    #[prop(into)] title: Signal<String>,
    #[prop(default = Signal::stored(String::new()), into)] description: Signal<String>,
    #[prop(default = Signal::stored(TraceStatus::Neutral), into)] status: Signal<TraceStatus>,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional)] default_open: bool,
    #[prop(optional)] open: Option<RwSignal<bool>>,
    #[prop(optional, into)] icon: Option<ViewFn>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let row = "flex min-w-0 items-start gap-2.5 px-3 py-2.5 text-sm";
    let control = format!("{row} cursor-pointer hover:bg-muted/60 focus-visible:outline-2 focus-visible:outline-ring focus-visible:outline-offset-[-2px]");
    let content = trace_line(title, description, status, icon);
    let is_open = move || open.map_or(default_open, |open| open.get());
    view! {
        <li data-slot="trace-step">
            {match (children, href) {
                (Some(children), href) => view! {
                    <details open=is_open class="group/trace" on:toggle=move |event| {
                        use leptos::wasm_bindgen::JsCast;
                        if let Some((open, details)) = open.zip(event.target().and_then(|el| el.dyn_into::<web_sys::Element>().ok())) {
                            let expanded = details.has_attribute("open");
                            if open.get_untracked() != expanded {
                                open.set(expanded);
                            }
                        }
                    }>
                        <summary class=format!("{control} list-none [&::-webkit-details-marker]:hidden")>
                            {content}
                            <span aria-hidden="true" class="size-4 shrink-0 self-center text-muted-foreground group-open/trace:rotate-180"><Icon d=CHEVRON /></span>
                        </summary>
                        <div data-slot="trace-details" class="border-t border-border px-3 py-2.5 text-sm">
                            {children()}
                            {href.map(|href| view! { <a href=href class="mt-2 block w-fit text-sm underline underline-offset-4">"Open source"</a> })}
                        </div>
                    </details>
                }.into_any(),
                (None, Some(href)) => view! { <a href=href class=control>{content}</a> }.into_any(),
                (None, None) => view! { <div class=row>{content}</div> }.into_any(),
            }}
        </li>
    }
}
