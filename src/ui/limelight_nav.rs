//! An icon bar with a light on its top edge that slides to the chosen item
//! and casts a cone of light onto it.

use super::class::merge;
use super::dialog::scoped;
use super::popover::is_rtl;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

#[derive(Clone, Copy)]
struct NavCtx(RwSignal<String>);

fn items(root: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    let Ok(list) = root.query_selector_all("[data-slot='limelight-nav-item']:not([disabled])") else { return Vec::new() };
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into::<web_sys::HtmlElement>().ok())
        .filter(|item| item.closest("[data-slot='limelight-nav']").ok().flatten().is_some_and(|d| &d == root))
        .collect()
}

/// Moves the light over the lit item. The first placement doesn't slide.
fn place(root: &web_sys::HtmlElement) {
    let Some(light) = root.query_selector("[data-slot='limelight-nav-light']").ok().flatten().and_then(|l| l.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    let Some(item) = items(root).into_iter().find(|i| i.has_attribute("data-active")) else {
        let _ = light.remove_attribute("data-placed");
        return;
    };
    let root_el: &web_sys::Element = root;
    let mut left = 0.0;
    let mut current = Some(item.clone());
    while let Some(el) = current {
        let el_ref: &web_sys::Element = &el;
        if el_ref == root_el {
            break;
        }
        left += el.offset_left() as f64;
        current = el.offset_parent().and_then(|p| p.dyn_into::<web_sys::HtmlElement>().ok());
    }
    let x = left + item.offset_width() as f64 / 2.0 - light.offset_width() as f64 / 2.0;
    let _ = light.set_attribute("style", &format!("--limelight-x: {x}px"));
    if !light.has_attribute("data-placed") {
        light.get_bounding_client_rect();
        let _ = light.set_attribute("data-placed", "");
    }
}

/// The bar, a `nav` landmark: give it a `label` such as Main or Views.
#[component]
pub fn LimelightNav(
    /// The lit item's value, when you keep it.
    #[prop(optional, into)]
    value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = NavCtx(value.unwrap_or_else(|| RwSignal::new(default_value)));
    let node = NodeRef::<html::Nav>::new();
    Effect::new(move |_| {
        ctx.0.track();
        if let Some(root) = node.get() {
            request_animation_frame(move || place(&root));
        }
    });
    let resize = window_event_listener(leptos::ev::resize, move |_| {
        if let Some(root) = node.get_untracked() {
            place(&root);
        }
    });
    on_cleanup(move || resize.remove());
    // The arrow keys only move focus; the light waits for Enter or Space.
    let keydown = move |ev: web_sys::KeyboardEvent| {
        let Some(root) = node.get_untracked() else { return };
        let list = items(&root);
        let Some(at) = list.iter().position(|i| document().active_element().as_ref() == Some(i)) else { return };
        let (next, prev) = if is_rtl(&root) { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
        let last = list.len() - 1;
        let to = match ev.key().as_str() {
            k if k == next => if at == last { 0 } else { at + 1 },
            k if k == prev => if at == 0 { last } else { at - 1 },
            "Home" => 0,
            "End" => last,
            _ => return,
        };
        ev.prevent_default();
        let _ = list[to].focus();
    };
    view! {
        <nav
            node_ref=node
            aria-label=label
            data-slot="limelight-nav"
            class=merge("group/limelight-nav relative isolate inline-flex h-16 items-center rounded-lg border border-border bg-card px-2 text-foreground", &class)
            on:keydown=keydown
        >
            {scoped(move || provide_context(ctx), children)}
            <span
                aria-hidden="true"
                data-slot="limelight-nav-light"
                class="pointer-events-none absolute top-0 left-0 z-10 h-[5px] w-11 rounded-full bg-primary opacity-0 shadow-[0_50px_15px_var(--primary)] [translate:var(--limelight-x,0px)_0] data-placed:opacity-100 data-placed:transition-[translate,opacity] data-placed:duration-400 data-placed:ease-in-out motion-reduce:transition-none!"
            >
                // The cone of light, down onto the icon.
                <span class="absolute inset-x-[-30%] top-[5px] h-14 bg-linear-to-b from-primary/30 to-transparent [clip-path:polygon(5%_100%,25%_0,75%_0,95%_100%)]"></span>
            </span>
        </nav>
    }
}

/// One item: a button, or a link with `href`. An icon alone needs an
/// `attr:aria-label`.
#[component]
pub fn LimelightNavItem(
    #[prop(into)] value: String,
    #[prop(optional)] disabled: bool,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let NavCtx(current) = expect_context::<NavCtx>();
    let value = StoredValue::new(value);
    let active = move || !disabled && current.with(|v| value.with_value(|mine| v == mine));
    let kind = if href.is_some() { "page" } else { "true" };
    let class = merge(
        "relative z-20 flex h-full cursor-pointer items-center justify-center gap-1.5 rounded-md p-5 text-foreground outline-none focus-visible:ring-[3px] focus-visible:ring-inset focus-visible:ring-ring/50 [&>*]:opacity-40 [&>*]:transition-opacity [&>*]:duration-100 [&>*]:ease-in-out hover:[&>*]:opacity-70 data-active:[&>*]:opacity-100 [&_svg]:size-6 [&_svg]:shrink-0 disabled:pointer-events-none disabled:[&>*]:opacity-20 motion-reduce:[&>*]:transition-none",
        &class,
    );
    let choose = move |_| current.set(value.get_value());
    let v = value.get_value();
    match href {
        Some(href) => view! {
            <a href=href data-slot="limelight-nav-item" data-value=v data-active=move || active().then_some("") aria-current=move || active().then_some(kind) class=class on:click=choose>
                {children()}
            </a>
        }
        .into_any(),
        None => view! {
            <button
                type="button"
                disabled=disabled
                data-slot="limelight-nav-item"
                data-value=v
                data-active=move || active().then_some("")
                aria-current=move || active().then_some(kind)
                class=class
                on:click=choose
            >
                {children()}
            </button>
        }
        .into_any(),
    }
}
