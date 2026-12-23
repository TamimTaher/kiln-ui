//! Scroll a conversation without stealing the reader's place as it grows.

use super::class::merge;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{Element, HtmlDivElement};

const BOTTOM_TOLERANCE: i32 = 8;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum MessageScrollStart {
    #[default]
    Latest,
    Top,
    Message(String),
    LastAnchor,
}

#[derive(Clone, Copy)]
pub struct MessageScrollController {
    viewport: NodeRef<Div>,
    at_latest: RwSignal<bool>,
    at_start: RwSignal<bool>,
    first_visible: RwSignal<Option<String>>,
    anchor: StoredValue<Option<(String, f64)>>,
}

impl Default for MessageScrollController {
    fn default() -> Self {
        Self::new()
    }
}

impl MessageScrollController {
    pub fn new() -> Self {
        Self {
            viewport: NodeRef::new(),
            at_latest: RwSignal::new(false),
            at_start: RwSignal::new(true),
            first_visible: RwSignal::new(None),
            anchor: StoredValue::new(None),
        }
    }

    pub fn at_latest(self) -> ReadSignal<bool> {
        self.at_latest.read_only()
    }

    pub fn at_start(self) -> ReadSignal<bool> {
        self.at_start.read_only()
    }

    pub fn first_visible(self) -> ReadSignal<Option<String>> {
        self.first_visible.read_only()
    }

    pub fn jump_to_start(self) {
        if let Some(viewport) = self.viewport.get_untracked() {
            viewport.set_scroll_top(0);
            self.remember(&viewport);
        }
    }

    pub fn jump_to_latest(self) {
        if let Some(viewport) = self.viewport.get_untracked() {
            viewport.set_scroll_top(viewport.scroll_height());
            self.remember(&viewport);
        }
    }

    /// Jump to a mounted message. Returns false if that ID is absent.
    pub fn jump_to_message(self, id: &str) -> bool {
        self.jump_with_context(id, 0)
    }

    /// Show a few pixels of the preceding item above the requested message.
    pub fn jump_with_context(self, id: &str, previous_peek: i32) -> bool {
        let Some(viewport) = self.viewport.get_untracked() else { return false };
        let Some(item) = find_message(&viewport, id) else { return false };
        set_relative_offset(&viewport, &item, f64::from(previous_peek.clamp(0, (viewport.client_height() - 1).max(0))));
        self.remember(&viewport);
        true
    }

    /// Use from a navigation control when the keyboard should follow the jump.
    pub fn focus_message(self, id: &str) -> bool {
        let Some(viewport) = self.viewport.get_untracked() else { return false };
        let Some(item) = find_message(&viewport, id) else { return false };
        set_relative_offset(&viewport, &item, 0.0);
        self.remember(&viewport);
        if let Ok(target) = item.dyn_into::<web_sys::HtmlElement>() {
            let options = web_sys::FocusOptions::new();
            options.set_prevent_scroll(true);
            let _ = target.focus_with_options(&options);
        }
        true
    }

    fn remember(self, viewport: &HtmlDivElement) {
        let gap = viewport.scroll_height() - viewport.client_height() - viewport.scroll_top();
        let latest = gap <= BOTTOM_TOLERANCE;
        let start = viewport.scroll_top() <= BOTTOM_TOLERANCE;
        if self.at_latest.try_get_untracked() != Some(latest) {
            let _ = self.at_latest.try_set(latest);
        }
        if self.at_start.try_get_untracked() != Some(start) {
            let _ = self.at_start.try_set(start);
        }
        let anchor = visible_anchor(viewport);
        let id = anchor.as_ref().map(|(id, _)| id);
        if !self.first_visible.try_with_untracked(|current| current.as_ref() == id).unwrap_or(true) {
            let _ = self.first_visible.try_set(id.cloned());
        }
        let _ = self.anchor.try_set_value(anchor);
    }

    fn restore(self, viewport: &HtmlDivElement, follow: bool) {
        if follow && self.at_latest.try_get_untracked() == Some(true) {
            viewport.set_scroll_top(viewport.scroll_height());
        } else if let Some((id, offset)) = self.anchor.try_get_value().flatten() {
            if let Some(item) = find_message(viewport, &id) {
                set_relative_offset(viewport, &item, offset);
            }
        }
        self.remember(viewport);
    }
}

fn find_message(viewport: &HtmlDivElement, id: &str) -> Option<Element> {
    let items = viewport.query_selector_all("[data-message-id]").ok()?;
    (0..items.length()).filter_map(|i| items.get(i)?.dyn_into::<Element>().ok())
        .find(|item| item.get_attribute("data-message-id").as_deref() == Some(id))
}

fn visible_anchor(viewport: &HtmlDivElement) -> Option<(String, f64)> {
    let items = viewport.query_selector_all("[data-message-id]").ok()?;
    let top = viewport.get_bounding_client_rect().top();
    let (mut low, mut high) = (0, items.length());
    // Message items are vertically ordered. Measure only the candidates needed
    // to find the first item whose bottom still reaches into this viewport.
    while low < high {
        let mid = low + (high - low) / 2;
        let item = items.get(mid)?.dyn_into::<Element>().ok()?;
        if item.get_bounding_client_rect().bottom() <= top {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    let item = items.get(low)?.dyn_into::<Element>().ok()?;
    Some((item.get_attribute("data-message-id")?, item.get_bounding_client_rect().top() - top))
}

fn set_relative_offset(viewport: &HtmlDivElement, item: &Element, offset: f64) {
    let delta = item.get_bounding_client_rect().top() - viewport.get_bounding_client_rect().top() - offset;
    if delta.abs() >= 1.0 {
        viewport.set_scroll_top(viewport.scroll_top().saturating_add(delta.round() as i32));
    }
}

#[component]
pub fn MessageScroller(
    #[prop(default = "Conversation".to_string(), into)] label: String,
    #[prop(optional)] controller: Option<MessageScrollController>,
    #[prop(optional)] start_at: MessageScrollStart,
    #[prop(default = Signal::stored(String::new()), into)] conversation: Signal<String>,
    #[prop(default = true)] follow: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let controller = controller.unwrap_or_default();
    let content = NodeRef::<Div>::new();
    let start = StoredValue::new(start_at);
    let generation = StoredValue::new(0u64);
    Effect::new(move |_| {
        let _ = conversation.get();
        let Some(viewport) = controller.viewport.get() else { return };
        let turn = generation.get_value().wrapping_add(1);
        generation.set_value(turn);
        // A saved transcript and its rows may change in the same render.
        request_animation_frame(move || {
            if generation.try_get_value() != Some(turn) {
                return;
            }
            match start.get_value() {
                MessageScrollStart::Top => controller.jump_to_start(),
                MessageScrollStart::Latest => controller.jump_to_latest(),
                MessageScrollStart::Message(id) => {
                    if !controller.jump_to_message(&id) {
                        controller.jump_to_latest();
                    }
                }
                MessageScrollStart::LastAnchor => {
                    let anchor = viewport.query_selector_all("[data-message-anchor]").ok().and_then(|items| {
                        let last = items.length().checked_sub(1)?;
                        items.get(last)?.dyn_into::<Element>().ok()?.get_attribute("data-message-id")
                    });
                    if !anchor.as_ref().is_some_and(|id| controller.jump_to_message(id)) {
                        controller.jump_to_latest();
                    }
                }
            }
        });
    });
    Effect::new(move |_| {
        let (Some(viewport), Some(body)) = (controller.viewport.get(), content.get()) else { return };
        let target = viewport.clone();
        let callback = Closure::<dyn FnMut()>::new(move || controller.restore(&target, follow));
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&viewport);
            observer.observe(&body);
            let subscription = StoredValue::new_local((observer, callback));
            on_cleanup(move || {
                subscription.with_value(|(observer, _)| observer.disconnect());
            });
        }
    });
    view! {
        <div
            data-slot="message-scroller"
            node_ref=controller.viewport
            role="region"
            aria-label=label
            tabindex="0"
            class=merge("h-80 min-h-0 w-full overflow-y-auto overscroll-contain scroll-auto rounded-lg border [overflow-anchor:none] focus-visible:outline-2 focus-visible:outline-ring", &class)
            on:scroll=move |_| {
                if let Some(viewport) = controller.viewport.get_untracked() {
                    controller.remember(&viewport);
                }
            }
        >
            <div node_ref=content class="grid gap-3 p-3">{children()}</div>
        </div>
    }
}

#[component]
pub fn MessageScrollItem(
    #[prop(into)] id: String,
    #[prop(optional)] scroll_anchor: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-slot="message-scroll-item" data-message-id=id data-message-anchor=scroll_anchor.then_some("") tabindex="-1"
            class=merge("min-w-0 rounded-sm focus-visible:outline-2 focus-visible:outline-ring", &class)>
            {children()}
        </div>
    }
}
