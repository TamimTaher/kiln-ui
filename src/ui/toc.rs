//! An outline of a page's headings that marks the section in view and jumps
//! to the one picked.

use super::class::merge;
use super::dialog::scoped;
use super::dropdown_menu::next_id;
use super::icon::Icon;
use leptos::html;
use leptos::prelude::*;

const CIRCLE_ARROW_UP: &str = "M2 12a10 10 0 1 0 20 0a10 10 0 1 0-20 0M16 12l-4-4-4 4M12 16V8";

/// One heading in the outline: the heading's `id`, its text and its level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TocEntry {
    pub value: &'static str,
    pub label: &'static str,
    pub depth: u8,
}

/// The outline's state, for parts outside the list that follow the active
/// heading, such as a select or a progress ring.
#[derive(Clone, Copy)]
pub struct TocState {
    /// The ids of the headings in view.
    pub active: RwSignal<Vec<String>>,
    pub items: StoredValue<Vec<TocEntry>>,
    content: NodeRef<html::Article>,
    title: StoredValue<String>,
    /// How far the article has scrolled, in pixels.
    scrolled: RwSignal<i32>,
}

impl TocState {
    /// Scrolls the article to the heading with id `value`.
    pub fn scroll_to(self, value: &str, smooth: bool) {
        let (Some(content), Some(heading)) = (self.content.get_untracked(), document().get_element_by_id(value)) else { return };
        let margin = window()
            .get_computed_style(&heading)
            .ok()
            .flatten()
            .and_then(|s| s.get_property_value("scroll-margin-top").ok())
            .and_then(|v| v.trim_end_matches("px").parse::<f64>().ok())
            .unwrap_or(0.0);
        let top = content.scroll_top() as f64 + heading.get_bounding_client_rect().top() - content.get_bounding_client_rect().top() - margin;
        let options = web_sys::ScrollToOptions::new();
        options.set_top(top.max(0.0));
        if smooth {
            options.set_behavior(web_sys::ScrollBehavior::Smooth);
        }
        content.scroll_to_with_scroll_to_options(&options);
    }

    /// Works out which headings are in view.
    fn update(self) {
        let Some(content) = self.content.get_untracked() else { return };
        self.scrolled.set(content.scroll_top());
        let items = self.items.get_value();
        let (Some(first), Some(last)) = (items.first(), items.last()) else { return };
        let frame = content.get_bounding_client_rect();
        let left = content.scroll_height() - content.scroll_top() - content.client_height();
        let overflow = content.scroll_height() - content.client_height();
        let ids: Vec<String> = if overflow > 48 && left <= 48 {
            vec![last.value.to_string()]
        } else if content.scroll_top() <= 48 {
            vec![first.value.to_string()]
        } else {
            let tops: Vec<(&str, f64)> = items
                .iter()
                .filter_map(|i| Some((i.value, document().get_element_by_id(i.value)?.get_bounding_client_rect().top())))
                .collect();
            let seen: Vec<String> = tops
                .iter()
                .filter(|(_, top)| *top >= frame.top() - 1.0 && *top < frame.bottom())
                .map(|(v, _)| v.to_string())
                .collect();
            if seen.is_empty() {
                tops.iter().rev().find(|(_, top)| *top < frame.top()).map(|(v, _)| vec![v.to_string()]).unwrap_or_default()
            } else {
                seen
            }
        };
        if self.active.with_untracked(|a| *a != ids) {
            self.active.set(ids);
        }
    }
}

/// The outline's state for the parts inside a Toc.
pub fn use_toc() -> TocState {
    expect_context::<TocState>()
}

/// Holds the headings and which are in view. The article and the outline
/// sit side by side inside it.
#[component]
pub fn Toc(
    items: Vec<TocEntry>,
    /// The ids of the headings in view, when you keep them.
    #[prop(optional, into)]
    active: Option<RwSignal<Vec<String>>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let first = items.first().map(|i| vec![i.value.to_string()]).unwrap_or_default();
    let state = TocState {
        active: active.unwrap_or_else(|| RwSignal::new(first)),
        items: StoredValue::new(items),
        content: NodeRef::new(),
        title: StoredValue::new(next_id("toc-title")),
        scrolled: RwSignal::new(0),
    };
    view! {
        <div data-slot="toc" class=merge("group/toc relative flex w-full items-start gap-8", &class)>
            {scoped(move || provide_context(state), children)}
        </div>
    }
}

/// The article whose headings the outline lists. It scrolls on its own.
#[component]
pub fn TocContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let state = use_toc();
    Effect::new(move |_| {
        if state.content.get().is_some() {
            state.update();
        }
    });
    view! {
        <article
            node_ref=state.content
            data-slot="toc-content"
            class=merge("min-h-0 min-w-0 flex-1 overflow-y-auto overscroll-contain", &class)
            on:scroll=move |_| state.update()
        >
            {children()}
        </article>
    }
}

/// The outline's landmark, named by its TocTitle. `scroll_to_top` adds a
/// button under it once the article has scrolled down.
#[component]
pub fn TocNav(#[prop(optional)] scroll_to_top: bool, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let state = use_toc();
    view! {
        <nav
            data-slot="toc-nav"
            aria-labelledby=state.title.get_value()
            class=merge("sticky top-0 flex min-h-0 w-48 shrink-0 flex-col gap-3 self-start overflow-visible", &class)
        >
            {children()}
            {scroll_to_top.then(|| view! { <TocScrollToTop /> })}
        </nav>
    }
}

/// The outline's heading, an `<h2>` that names the landmark.
#[component]
pub fn TocTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let state = use_toc();
    view! {
        <h2 id=state.title.get_value() data-slot="toc-title" class=merge("px-2 text-xs font-medium tracking-wide text-muted-foreground", &class)>
            {children()}
        </h2>
    }
}

/// The list of links, with a hairline down its start edge.
#[component]
pub fn TocList(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <ul
            data-slot="toc-list"
            class=merge("relative m-0 list-none p-0 before:absolute before:inset-y-0 before:inset-s-0 before:w-px before:bg-border", &class)
        >
            {children()}
        </ul>
    }
}

#[derive(Clone, Copy)]
struct ItemCtx(TocEntry);

/// One heading's row, indented by its level.
#[component]
pub fn TocItem(item: TocEntry, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let state = use_toc();
    let active = move || state.active.with(|a| a.iter().any(|v| v == item.value));
    view! {
        <li
            data-slot="toc-item"
            data-depth=item.depth
            data-value=item.value
            data-active=move || active().then_some("")
            style=format!("--depth: {}", item.depth)
            class=merge("data-[depth=3]:ps-3 data-[depth=4]:ps-5.5 data-[depth=5]:ps-8", &class)
        >
            {scoped(move || provide_context(ItemCtx(item)), children)}
        </li>
    }
}

/// The link to a heading. It scrolls the article there at once and keeps
/// focus on the link.
#[component]
pub fn TocLink(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let state = use_toc();
    let ItemCtx(item) = expect_context::<ItemCtx>();
    let active = move || state.active.with(|a| a.iter().any(|v| v == item.value));
    view! {
        <a
            href=format!("#{}", item.value)
            data-slot="toc-link"
            data-value=item.value
            data-active=move || active().then_some("")
            aria-current=move || active().then_some("location")
            class=merge(
                "relative block rounded-md px-2 py-1 text-sm leading-5 text-muted-foreground no-underline outline-none hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/30 data-active:font-medium data-active:text-foreground",
                &class,
            )
            on:click=move |ev: web_sys::MouseEvent| {
                if ev.button() != 0 || ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.alt_key() {
                    return;
                }
                ev.prevent_default();
                state.scroll_to(item.value, false);
            }
        >
            {children()}
        </a>
    }
}

/// A bar along the list's edge over the active links. Put it first in
/// TocList.
#[component]
pub fn TocIndicator(#[prop(optional, into)] class: String) -> impl IntoView {
    let state = use_toc();
    let node = NodeRef::<html::Div>::new();
    let place = RwSignal::new((0.0, 0.0));
    Effect::new(move |_| {
        let active = state.active.get();
        let Some(list) = node.get().and_then(|n| n.parent_element()) else { return };
        let top_of = list.get_bounding_client_rect().top();
        let rects: Vec<web_sys::DomRect> = active
            .iter()
            .filter_map(|v| list.query_selector(&format!("[data-slot='toc-link'][data-value='{v}']")).ok().flatten())
            .map(|el| el.get_bounding_client_rect())
            .collect();
        let top = rects.iter().map(|r| r.top()).fold(f64::INFINITY, f64::min);
        let bottom = rects.iter().map(|r| r.bottom()).fold(f64::NEG_INFINITY, f64::max);
        if top.is_finite() {
            place.set((top - top_of, bottom - top));
        }
    });
    view! {
        <div
            node_ref=node
            aria-hidden="true"
            data-slot="toc-indicator"
            style=move || format!("top: {}px; height: {}px", place.get().0, place.get().1)
            class=merge("pointer-events-none absolute inset-s-0 w-0.5 rounded-full bg-primary", &class)
        ></div>
    }
}

/// Scrolls the article back to the top. It shows once the article has
/// scrolled `offset` pixels.
#[component]
pub fn TocScrollToTop(#[prop(default = 180)] offset: i32, #[prop(optional, into)] class: String) -> impl IntoView {
    let state = use_toc();
    view! {
        <button
            type="button"
            data-slot="toc-scroll-to-top"
            hidden=move || state.scrolled.get() < offset
            class=merge(
                "relative inline-flex items-center gap-2 self-start rounded-md py-1 text-sm leading-5 text-muted-foreground outline-none hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/30 [&_svg]:size-4",
                &class,
            )
            on:click=move |_| {
                if let Some(content) = state.content.get_untracked() {
                    content.set_scroll_top(0);
                }
                if let Some(first) = state.items.with_value(|i| i.first().map(|f| f.value.to_string())) {
                    state.active.set(vec![first]);
                }
            }
        >
            <Icon d=CIRCLE_ARROW_UP />
            "Scroll to top"
        </button>
    }
}
