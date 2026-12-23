//! A search field over a list of actions: typing narrows the list, the
//! arrow keys move a highlight while focus stays in the field, and Enter
//! runs the highlighted row.

use super::class::merge;
use super::dialog::{Dialog, DialogContent, DialogCtx, DialogDescription, DialogHeader, DialogTitle};
use super::icon::Icon;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

fn next_id(part: &str) -> String {
    format!("command-{part}-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))
}

const SEARCH: &str = "M11 4a7 7 0 1 0 0 14a7 7 0 0 0 0-14zM16.2 16.2L20 20";
const ITEM: &str = "[data-slot=command-item]:not([hidden]):not([data-disabled=true])";

#[derive(Clone, Copy)]
struct CommandCtx {
    query: RwSignal<String>,
    /// The id of the highlighted row.
    active: RwSignal<Option<String>>,
    list: StoredValue<String>,
    list_node: NodeRef<html::Div>,
}

/// The rows that can be highlighted now, in order.
fn rows(scope: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    let Ok(list) = scope.query_selector_all(ITEM) else { return vec![] };
    (0..list.length()).filter_map(|i| list.get(i)?.dyn_into().ok()).collect()
}

/// Search field, list and the keys that move through it.
#[component]
pub fn Command(
    /// ArrowDown on the last row goes to the first, and ArrowUp back.
    #[prop(optional, into)]
    r#loop: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = CommandCtx {
        query: RwSignal::new(String::new()),
        active: RwSignal::new(None),
        list: StoredValue::new(next_id("list")),
        list_node: NodeRef::new(),
    };
    provide_context(ctx);
    // After the list redraws, the first row that is left.
    let first = move || {
        request_animation_frame(move || {
            if let Some(list) = ctx.list_node.try_get_untracked().flatten() {
                if ctx.active.get_untracked().is_none() {
                    list.set_scroll_top(0);
                    ctx.active.set(rows(&list).first().map(|row| row.id()));
                }
            }
        })
    };
    Effect::new(move |_| {
        ctx.query.track();
        first();
    });
    // In a CommandDialog, each opening starts with an empty field.
    if let Some(dialog) = use_context::<DialogCtx>() {
        Effect::new(move |_| {
            if dialog.open.get() {
                ctx.active.set(None);
                ctx.query.set(String::new());
                first();
            }
        });
    }

    let keydown = move |ev: ev::KeyboardEvent| {
        let key = ev.key();
        if ev.default_prevented() || ev.is_composing() || (key == "Enter" && ev.key_code() == 229) {
            return;
        }
        let editing = ev.target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|target| target.get_attribute("data-slot").as_deref() == Some("command-input"));
        if !editing {
            return;
        }
        let Some(list) = ctx.list_node.get_untracked() else { return };
        let all = rows(&list);
        if all.is_empty() {
            return;
        }
        let at = ctx.active.get_untracked().and_then(|id| all.iter().position(|row| row.id() == id));
        let step = |by: isize| {
            let len = all.len() as isize;
            let to = at.map_or(0, |i| i as isize + by);
            let to = if r#loop { to.rem_euclid(len) } else { to.clamp(0, len - 1) };
            all.get(to as usize)
        };
        // The first row of the next (or previous) group.
        let group = |forward: bool| {
            let i = at?;
            let groups: Vec<_> = all.iter().map(|row| row.closest("[data-slot=command-group]").ok().flatten()).collect();
            let j = if forward {
                (i + 1..all.len()).find(|&j| groups[j] != groups[i])?
            } else {
                let j = (0..i).rev().find(|&j| groups[j] != groups[i])?;
                groups.iter().position(|g| *g == groups[j])?
            };
            all.get(j)
        };
        let ctrl = ev.ctrl_key() && !ev.alt_key();
        let row = match key.as_str() {
            "ArrowDown" if ev.alt_key() => group(true),
            "ArrowUp" if ev.alt_key() => group(false),
            "ArrowDown" => step(1),
            "ArrowUp" => step(-1),
            "n" | "j" if ctrl => step(1),
            "p" | "k" if ctrl => step(-1),
            "Home" => all.first(),
            "End" => all.last(),
            "Enter" => {
                ev.prevent_default();
                all[at.unwrap_or(0)].click();
                return;
            }
            _ => return,
        };
        ev.prevent_default();
        if let Some(row) = row {
            ctx.active.set(Some(row.id()));
            // Scroll the results only. scrollIntoView can also scroll the document.
            let viewport = list.get_bounding_client_rect();
            let item = row.get_bounding_client_rect();
            let offset = if item.top() < viewport.top() {
                item.top() - viewport.top()
            } else {
                (item.bottom() - viewport.bottom()).max(0.0)
            };
            list.set_scroll_top(list.scroll_top() + offset.round() as i32);
        }
    };

    view! {
        <div
            data-slot="command"
            class=merge("flex size-full min-h-0 min-w-0 flex-col overflow-hidden rounded-[14px] bg-card p-1 text-foreground", &class)
            on:keydown=keydown
        >
            {children()}
        </div>
    }
}

/// The search field. Its name is the placeholder, or "Search".
#[component]
pub fn CommandInput(#[prop(optional, into)] placeholder: Option<String>, #[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<CommandCtx>();
    let label = placeholder.clone().unwrap_or_else(|| "Search".into());
    let in_dialog = use_context::<DialogCtx>().is_some();
    view! {
        <div data-slot="command-input-wrapper" class="w-full shrink-0 p-1 pb-0">
            <div
                data-slot="input-group"
                class="flex h-8 w-full items-center rounded-[10px] border border-input/30 bg-input/30 ps-2 has-[:focus-visible]:outline-2 has-[:focus-visible]:-outline-offset-2 has-[:focus-visible]:outline-ring [&_svg]:size-4 [&_svg]:shrink-0 [&_svg]:opacity-50"
            >
                <Icon d=SEARCH />
                <input
                    data-slot="command-input"
                    type="text"
                    role="combobox"
                    aria-autocomplete="list"
                    aria-expanded="true"
                    aria-controls=ctx.list.get_value()
                    aria-activedescendant=move || ctx.active.get()
                    aria-label=label
                    placeholder=placeholder
                    autocomplete="off"
                    autofocus=in_dialog
                    spellcheck="false"
                    class=format!(
                        "h-full w-full min-w-0 bg-transparent ps-1.5 pe-2 text-sm outline-hidden placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-50 {class}",
                    )
                    prop:value=move || ctx.query.get()
                    on:input=move |ev| {
                        ctx.active.set(None);
                        ctx.query.set(event_target_value(&ev));
                    }
                />
            </div>
        </div>
    }
}

/// The rows, scrolling past 18rem with the scrollbar hidden.
#[component]
pub fn CommandList(
    /// The list's name for screen readers.
    #[prop(default = "Suggestions".into(), into)]
    label: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<CommandCtx>();
    view! {
        <div
            node_ref=ctx.list_node
            id=ctx.list.get_value()
            role="listbox"
            aria-label=label
            tabindex="-1"
            data-slot="command-list"
            class=merge(
                "group/command-list min-h-0 max-h-72 scroll-py-1 overflow-y-auto overflow-x-hidden overscroll-contain outline-none [scrollbar-width:none]",
                &class,
            )
        >
            {children()}
        </div>
    }
}

/// Shown in place of the rows when nothing matches.
#[component]
pub fn CommandEmpty(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            role="presentation"
            data-slot="command-empty"
            class=format!("py-6 text-center text-sm group-has-[[data-slot=command-item]:not([hidden])]/command-list:hidden {class}")
        >
            {children()}
        </div>
    }
}

/// Rows under a heading. It hides itself when none of its rows match.
#[component]
pub fn CommandGroup(
    #[prop(optional, into)] heading: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let heading_id = heading.as_ref().map(|_| next_id("heading"));
    view! {
        <div
            role="presentation"
            data-slot="command-group"
            class=format!(
                "overflow-hidden p-1 text-foreground [&:not(:has([data-slot=command-item]:not([hidden])))]:hidden {class}",
            )
        >
            {heading.map(|heading| view! {
                <div aria-hidden="true" id=heading_id.clone() class="px-2 py-1.5 text-xs font-medium text-muted-foreground">
                    {heading}
                </div>
            })}
            <div role="group" aria-labelledby=heading_id.clone()>
                {children()}
            </div>
        </div>
    }
}

/// A line between groups, hidden while a search narrows the list.
#[component]
pub fn CommandSeparator(#[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<CommandCtx>();
    view! {
        <div
            role="separator"
            data-slot="command-separator"
            hidden=move || !ctx.query.get().trim().is_empty()
            class=format!("-mx-1 h-px bg-border {class}")
        />
    }
}

/// One action. It matches a search by `value`, or by its text when there
/// is none, and `on_select` gets that value.
#[component]
pub fn CommandItem(
    #[prop(optional, into)] value: Option<String>,
    #[prop(optional)] disabled: bool,
    #[prop(optional, into)] on_select: Option<Callback<String>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<CommandCtx>();
    let id = next_id("item");
    let node = NodeRef::<html::Div>::new();
    let text = RwSignal::new(value.clone().unwrap_or_default());
    if value.is_none() {
        Effect::new(move |_| {
            if let Some(el) = node.get() {
                text.set(el.text_content().unwrap_or_default().trim().to_string());
            }
        });
    }
    let shown = move || {
        let query = ctx.query.get().trim().to_lowercase();
        query.is_empty() || text.get().to_lowercase().contains(&query)
    };
    let row = StoredValue::new(id.clone());
    let selected = move || row.with_value(|row| ctx.active.get().as_deref() == Some(row.as_str()));
    let hover = id.clone();
    view! {
        <div
            node_ref=node
            id=id
            role="option"
            data-slot="command-item"
            data-value=move || text.get()
            aria-selected=move || selected().to_string()
            data-selected=move || selected().to_string()
            aria-disabled=disabled.to_string()
            data-disabled=disabled.to_string()
            hidden=move || !shown()
            class=merge(
                "group/command-item relative flex min-w-0 cursor-default select-none items-center gap-2 rounded-[6px] px-2 py-1.5 text-sm wrap-anywhere outline-hidden data-[selected=true]:bg-muted data-[selected=true]:text-foreground data-[disabled=true]:pointer-events-none data-[disabled=true]:opacity-50 in-data-[slot=dialog-content]:rounded-[10px] [&_svg]:pointer-events-none [&_svg]:size-4 [&_svg]:shrink-0",
                &class,
            )
            on:pointermove=move |_| {
                if !disabled && ctx.active.get_untracked().as_deref() != Some(hover.as_str()) {
                    ctx.active.set(Some(hover.clone()));
                }
            }
            on:click=move |_| {
                if let (false, Some(on_select)) = (disabled, on_select) {
                    on_select.run(text.get_untracked());
                }
            }
        >
            {children()}
        </div>
    }
}

/// A shortcut hint at the end of a row. It is text: bind the keys yourself.
#[component]
pub fn CommandShortcut(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span
            data-slot="command-shortcut"
            class=format!(
                "ms-auto shrink-0 whitespace-nowrap text-xs tracking-widest text-muted-foreground group-data-[selected=true]/command-item:text-foreground {class}",
            )
        >
            {children()}
        </span>
    }
}

/// A Command in a Dialog that leaves room for the search field and results.
#[component]
pub fn CommandDialog(
    /// Whether it is open, when you keep that.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    #[prop(default = "Command Palette".into(), into)] title: String,
    #[prop(default = "Search for a command to run...".into(), into)] description: String,
    /// The X in the corner.
    #[prop(optional)]
    show_close_button: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let open = open.unwrap_or_else(|| RwSignal::new(false));
    let class = format!(
        "[--command-top:clamp(0.75rem,calc(100dvh-24rem),33dvh)] mt-(--command-top) mb-auto
         max-h-[calc(100dvh-var(--command-top)-0.75rem)] grid-rows-[minmax(0,1fr)] gap-0 overflow-hidden p-0
         sm:max-w-lg max-sm:max-w-[calc(100%-2rem)] max-sm:rounded-b-[14px]
         has-[>[data-slot=dialog-close]]:[&_[data-slot=command-input-wrapper]]:pe-9 {class}",
    );
    view! {
        <Dialog open=open>
            <DialogContent show_close_button=show_close_button class=class>
                <DialogHeader class="sr-only">
                    <DialogTitle>{title}</DialogTitle>
                    <DialogDescription>{description}</DialogDescription>
                </DialogHeader>
                {children()}
            </DialogContent>
        </Dialog>
    }
}
