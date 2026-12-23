//! An app's main navigation in a rail down the side of the page: groups of
//! links, a workspace switcher at the top, the account menu at the bottom.
//! It folds to a strip of icons or slides away, and Ctrl+B (Cmd+B) toggles
//! it.

use super::button::{Button, Size, Variant};
use super::class::merge;
use super::dialog::scoped;
use super::drawer::use_is_mobile;
use super::icon::Icon;
use super::motion_highlight::{observe_motion_surface, SELECTION_SURFACE};
use leptos::wasm_bindgen::JsCast;
use super::popover::is_rtl;
use super::sheet::{Sheet, SheetContent, SheetTitle, Side as SheetSide};
use leptos::html;
use leptos::prelude::*;

const PANEL_LEFT: &str = "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM9 3v18";

#[derive(Clone, Copy)]
struct SidebarCtx {
    open: RwSignal<bool>,
    open_mobile: RwSignal<bool>,
    mobile: Signal<bool>,
    rtl: RwSignal<bool>,
}

impl SidebarCtx {
    fn toggle(self) {
        if self.mobile.get_untracked() {
            self.open_mobile.update(|o| *o = !*o);
        } else {
            self.open.update(|o| *o = !*o);
        }
    }
}

/// Holds whether the sidebar is open, and lays the sidebar and the page out
/// side by side.
#[component]
pub fn SidebarProvider(
    /// Whether it is open, when you keep that.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    #[prop(default = true)] default_open: bool,
    /// Ctrl+B (Cmd+B on a Mac) toggles it from anywhere on the page.
    #[prop(default = true)]
    shortcut: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = SidebarCtx {
        open: open.unwrap_or_else(|| RwSignal::new(default_open)),
        open_mobile: RwSignal::new(false),
        mobile: use_is_mobile(),
        rtl: RwSignal::new(false),
    };
    let node = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(el) = node.get() {
            ctx.rtl.set(is_rtl(&el));
        }
    });
    if shortcut {
        let keys = window_event_listener(leptos::ev::keydown, move |ev| {
            let editable = ev.target().and_then(|t| leptos::wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(t).ok()).is_some_and(|t| t.is_content_editable());
            if ev.key() == "b" && (ev.ctrl_key() || ev.meta_key()) && !ev.default_prevented() && !editable {
                ev.prevent_default();
                ctx.toggle();
            }
        });
        on_cleanup(move || keys.remove());
    }
    view! {
        <div
            node_ref=node
            data-slot="sidebar-wrapper"
            style="--sidebar-width: 16rem; --sidebar-width-icon: 3rem"
            class=merge("group/sidebar-wrapper relative flex min-h-svh w-full has-data-[variant=inset]:bg-card", &class)
        >
            {scoped(move || provide_context(ctx), children)}
        </div>
    }
}

#[allow(dead_code)] // A library enum: an app is not expected to use every side.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum SidebarSide {
    /// The start of the line: left, or right in right-to-left text.
    #[default]
    Start,
    End,
}

#[allow(dead_code)] // A library enum: an app is not expected to use every variant.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum SidebarVariant {
    #[default]
    Sidebar,
    /// Floats with a gap around it.
    Floating,
    /// The page sits in a raised card beside it.
    Inset,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Collapsible {
    /// Slides off screen.
    #[default]
    Offcanvas,
    /// Folds to a strip of icons.
    Icon,
    /// Never collapses.
    None,
}

/// The sidebar. Below 768px it opens as a sheet over the page instead.
#[component]
pub fn Sidebar(
    #[prop(optional)] side: SidebarSide,
    #[prop(optional)] variant: SidebarVariant,
    #[prop(optional)] collapsible: Collapsible,
    /// Uses a softened easing when the desktop sidebar folds.
    #[prop(optional)] animated: bool,
    #[prop(optional, into)] class: String,
    #[prop(default = "Sidebar".to_owned(), into)] mobile_label: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<SidebarCtx>();
    if collapsible == Collapsible::None {
        return view! {
            <div data-slot="sidebar" class=merge("flex h-full w-(--sidebar-width) flex-col bg-card text-foreground", &class)>{children()}</div>
        }
        .into_any();
    }
    // ponytail: mobile or desktop is decided once, as the sidebar mounts.
    if ctx.mobile.get_untracked() {
        // Logical margins let the sheet follow inherited direction on first render.
        let (edge, placement) = match side {
            SidebarSide::Start => (SheetSide::Left, "ms-0! me-auto! border-s-0! border-e"),
            SidebarSide::End => (SheetSide::Right, "ms-auto! me-0! border-e-0! border-s"),
        };
        return view! {
            <Sheet open=ctx.open_mobile>
                <SheetContent side=edge show_close_button=false class=format!("w-72 bg-card p-0 text-foreground {placement}")>
                    <SheetTitle class="sr-only">{mobile_label}</SheetTitle>
                    <div class="flex h-full min-h-0 w-full flex-col" data-slot="sidebar" data-mobile="true">{children()}</div>
                </SheetContent>
            </Sheet>
        }
        .into_any();
    }
    let placement = move || if (side == SidebarSide::Start) != ctx.rtl.get() { "left" } else { "right" };
    let state = move || if ctx.open.get() { "expanded" } else { "collapsed" };
    let kind = match collapsible {
        Collapsible::Icon => "icon",
        _ => "offcanvas",
    };
    let floating = variant != SidebarVariant::Sidebar;
    let class = if animated {
        format!("group-data-animated:duration-[280ms] group-data-animated:ease-[cubic-bezier(.4,0,.2,1)] motion-reduce:transition-none {class}")
    } else { class };
    view! {
        <div
            data-slot="sidebar"
            data-state=state
            data-animated=animated.then_some("")
            data-collapsible=move || if ctx.open.get() { "" } else { kind }
            data-variant=match variant {
                SidebarVariant::Sidebar => "sidebar",
                SidebarVariant::Floating => "floating",
                SidebarVariant::Inset => "inset",
            }
            data-side=placement
            class=if side == SidebarSide::End { "group peer order-last hidden text-foreground md:block" } else { "group peer hidden text-foreground md:block" }
        >
            // The space the sidebar takes in the layout.
            <div
                data-slot="sidebar-gap"
                class=if floating {
                    "relative w-(--sidebar-width) bg-transparent transition-[width] duration-200 ease-linear group-data-animated:duration-[280ms] group-data-animated:ease-[cubic-bezier(.4,0,.2,1)] motion-reduce:transition-none group-data-[collapsible=offcanvas]:w-0 group-data-[side=right]:rotate-180 group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4)))]"
                } else {
                    "relative w-(--sidebar-width) bg-transparent transition-[width] duration-200 ease-linear group-data-animated:duration-[280ms] group-data-animated:ease-[cubic-bezier(.4,0,.2,1)] motion-reduce:transition-none group-data-[collapsible=offcanvas]:w-0 group-data-[side=right]:rotate-180 group-data-[collapsible=icon]:w-(--sidebar-width-icon)"
                }
            ></div>
            <div
                data-slot="sidebar-container"
                data-side=placement
                class=merge(
                    if floating {
                        "absolute inset-y-0 z-10 hidden h-full w-(--sidebar-width) p-2 transition-[left,right,width] duration-200 ease-linear data-[side=left]:left-0 data-[side=right]:right-0 data-[side=left]:group-data-[collapsible=offcanvas]:left-[calc(var(--sidebar-width)*-1)] data-[side=right]:group-data-[collapsible=offcanvas]:right-[calc(var(--sidebar-width)*-1)] md:flex group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4))+2px)]"
                    } else {
                        "absolute inset-y-0 z-10 hidden h-full w-(--sidebar-width) transition-[left,right,width] duration-200 ease-linear data-[side=left]:left-0 data-[side=right]:right-0 data-[side=left]:group-data-[collapsible=offcanvas]:left-[calc(var(--sidebar-width)*-1)] data-[side=right]:group-data-[collapsible=offcanvas]:right-[calc(var(--sidebar-width)*-1)] md:flex group-data-[collapsible=icon]:w-(--sidebar-width-icon) group-data-[side=left]:border-r group-data-[side=right]:border-l border-border"
                    },
                    &class,
                )
            >
                <div
                    data-slot="sidebar-inner"
                    data-sidebar="sidebar"
                    class="flex size-full flex-col bg-card group-data-[variant=floating]:rounded-lg group-data-[variant=floating]:shadow-sm group-data-[variant=floating]:ring-1 group-data-[variant=floating]:ring-border"
                >
                    {children()}
                </div>
            </div>
        </div>
    }
    .into_any()
}

/// The button that opens and closes the sidebar, named Toggle Sidebar.
#[component]
pub fn SidebarTrigger(#[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<SidebarCtx>();
    view! {
        <Button variant=Variant::Ghost size=Size::IconSm class=class attr:data-slot="sidebar-trigger" on:click=move |_| ctx.toggle()>
            <span class="flex rtl:rotate-180"><Icon d=PANEL_LEFT /></span>
            <span class="sr-only">"Toggle Sidebar"</span>
        </Button>
    }
}

/// A thin strip along the sidebar's edge: a click toggles it. Out of the
/// tab order, since SidebarTrigger does the same.
#[component]
pub fn SidebarRail() -> impl IntoView {
    let ctx = expect_context::<SidebarCtx>();
    view! {
        <button
            type="button"
            tabindex="-1"
            aria-label="Toggle Sidebar"
            title="Toggle Sidebar"
            data-slot="sidebar-rail"
            class="absolute inset-y-0 z-20 hidden w-4 -translate-x-1/2 after:absolute after:inset-y-0 after:left-1/2 after:w-[2px] hover:after:bg-border group-data-[side=left]:-right-4 group-data-[side=right]:left-0 sm:flex group-data-[side=left]:cursor-w-resize group-data-[side=right]:cursor-e-resize group-data-[side=left]:group-data-[state=collapsed]:cursor-e-resize group-data-[side=right]:group-data-[state=collapsed]:cursor-w-resize group-data-[collapsible=offcanvas]:translate-x-0 group-data-[collapsible=offcanvas]:after:left-full hover:group-data-[collapsible=offcanvas]:bg-card"
            on:click=move |_| ctx.toggle()
        ></button>
    }
}

/// The page beside the sidebar.
#[component]
pub fn SidebarInset(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <main
            data-slot="sidebar-inset"
            class=merge(
                "relative flex w-full flex-1 flex-col bg-background md:peer-data-[variant=inset]:m-2 md:peer-data-[variant=inset]:ms-0 md:peer-data-[variant=inset]:rounded-xl md:peer-data-[variant=inset]:shadow-sm md:peer-data-[variant=inset]:peer-data-[state=collapsed]:ms-2",
                &class,
            )
        >
            {children()}
        </main>
    }
}

macro_rules! part {
    ($name:ident, $tag:ident, $slot:literal, $base:literal, $doc:literal) => {
        #[doc = $doc]
        #[component]
        pub fn $name(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
            view! { <$tag data-slot=$slot data-sidebar=$slot class=merge($base, &class)>{children()}</$tag> }
        }
    };
}

part!(SidebarHeader, div, "sidebar-header", "flex flex-col gap-2 p-2", "The top of the sidebar, such as a workspace switcher.");
part!(SidebarFooter, div, "sidebar-footer", "flex flex-col gap-2 p-2", "The bottom of the sidebar, such as the account menu.");
part!(
    SidebarContent,
    div,
    "sidebar-content",
    "flex min-h-0 flex-1 flex-col gap-0 overflow-auto group-data-[collapsible=icon]:overflow-hidden",
    "The scrolling middle, holding the groups."
);
part!(SidebarGroup, div, "sidebar-group", "relative flex w-full min-w-0 flex-col p-2", "A group of rows under a label.");
part!(
    SidebarGroupLabel,
    div,
    "sidebar-group-label",
    "flex h-8 shrink-0 items-center rounded-md px-2 text-xs font-medium text-foreground/70 outline-hidden transition-[margin,opacity] duration-200 ease-linear group-data-[collapsible=icon]:pointer-events-none group-data-[collapsible=icon]:-mt-8 group-data-[collapsible=icon]:opacity-0 [&>svg]:size-4 [&>svg]:shrink-0",
    "A group's name. It fades out when the sidebar folds to icons."
);
/// A list of navigation rows. Opt in to a surface that tracks hover or keyboard focus.
#[component]
pub fn SidebarMenu(#[prop(optional)] animated: bool, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let node = NodeRef::<html::Ul>::new();
    let rows = "[data-slot=sidebar-menu-button], [data-slot=sidebar-menu-sub-button], [data-slot=collapsible-trigger]";
    let clear = move || {
        if let Some(root) = node.get_untracked() {
            if let Ok(Some(row)) = root.query_selector("[data-motion-lit]") { let _ = row.remove_attribute("data-motion-lit"); }
        }
    };
    let light = move |target: Option<web_sys::EventTarget>| {
        if !animated { return; }
        let Some(root) = node.get_untracked() else { return };
        let candidate = target.and_then(|node| node.dyn_into::<web_sys::Element>().ok()).and_then(|node| node.closest(rows).ok().flatten());
        if root.query_selector("[data-motion-lit]").ok().flatten() == candidate { return; }
        clear();
        if let Some(candidate) = candidate.filter(|candidate| root.contains(Some(candidate))) { let _ = candidate.set_attribute("data-motion-lit", ""); }
    };
    if animated {
        Effect::new(move |_| {
            if let Some(root) = node.get() { observe_motion_surface(root.into(), "[data-motion-lit]", "data-motion-lit"); }
        });
    }
    let base = if animated { "group/sidebar-motion relative isolate flex w-full min-w-0 flex-col gap-0" } else { "flex w-full min-w-0 flex-col gap-0" };
    view! {
        <ul data-slot="sidebar-menu" class=merge(base, &class) node_ref=node
            on:pointerover=move |ev| light(ev.target()) on:pointerleave=move |_| { if animated { clear(); } }
            on:focusin=move |ev| light(ev.target()) on:focusout=move |ev: leptos::ev::FocusEvent| light(ev.related_target())>
            {animated.then(|| view! { <li role="presentation" aria-hidden="true" data-slot="selection-surface" class=format!("{SELECTION_SURFACE} bg-muted") /> })}
            {children()}
        </ul>
    }
}
part!(SidebarMenuItem, li, "sidebar-menu-item", "group/menu-item relative", "One row, with room for an action or a badge beside its button.");
/// A row's sub-items. Inside a collapsible, `stagger` animates the rows in order.
#[component]
pub fn SidebarMenuSub(
    #[prop(optional)] stagger: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <ul data-slot="sidebar-menu-sub" data-stagger=stagger.then_some("")
            class=merge("mx-3.5 flex min-w-0 translate-x-px flex-col gap-1 border-s border-border px-2.5 py-0.5 group-data-[collapsible=icon]:hidden", &class)>
            {children()}
        </ul>
    }
}
part!(SidebarMenuSubItem, li, "sidebar-menu-sub-item", "group/menu-sub-item relative", "One sub-item.");

#[allow(dead_code)] // A library enum: an app is not expected to use every size.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum MenuButtonSize {
    Sm,
    #[default]
    Default,
    Lg,
}

/// A row's look, for a dropdown trigger that stands in for a
/// SidebarMenuButton.
pub fn sidebar_menu_button_class(size: MenuButtonSize) -> String {
    let size = match size {
        MenuButtonSize::Sm => "h-7 text-xs",
        MenuButtonSize::Default => "h-8 text-sm",
        MenuButtonSize::Lg => "h-12 text-sm group-data-[collapsible=icon]:p-0!",
    };
    format!("peer/menu-button group/menu-button flex w-full items-center gap-2 overflow-hidden rounded-md p-2 text-start text-sm outline-hidden ring-ring transition-[width,height,padding] hover:bg-muted hover:text-foreground focus-visible:ring-2 active:bg-muted data-active:bg-muted data-active:font-medium group-has-[[data-motion-lit]]/sidebar-motion:data-motion-lit:hover:bg-transparent group-has-[[data-motion-lit]]/sidebar-motion:data-motion-lit:data-active:bg-transparent aria-expanded:bg-muted disabled:pointer-events-none disabled:opacity-50 group-has-data-[sidebar=menu-action]/menu-item:pe-8 group-data-[collapsible=icon]:size-8! group-data-[collapsible=icon]:p-2! [&>span:last-child]:truncate [&_svg]:size-4 [&_svg]:shrink-0 {size}")
}

/// A row's button, or a link with `href`. With `tooltip`, its label shows
/// beside the icon while the sidebar is folded.
#[component]
pub fn SidebarMenuButton(
    #[prop(optional)] size: MenuButtonSize,
    #[prop(optional)] active: bool,
    #[prop(optional, into)] tooltip: Option<String>,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<SidebarCtx>();
    let tip = NodeRef::<html::Span>::new();
    let anchor = super::dropdown_menu::next_id("sidebar-tip");
    let show = move |on: bool| {
        let Some(el) = tip.get_untracked() else { return };
        let _ = if on && !ctx.open.get_untracked() && !ctx.mobile.get_untracked() { el.show_popover() } else { el.hide_popover() };
    };
    let class = merge(&sidebar_menu_button_class(size), &class);
    let style = format!("anchor-name: --{anchor}");
    let button = match href {
        Some(href) => view! {
            <a href=href data-slot="sidebar-menu-button" data-sidebar="menu-button" data-active=active.then_some("") class=class style=style
                on:pointerenter=move |_| show(true) on:pointerleave=move |_| show(false) on:focus=move |_| show(true) on:blur=move |_| show(false)>
                {children()}
            </a>
        }
        .into_any(),
        None => view! {
            <button type="button" data-slot="sidebar-menu-button" data-sidebar="menu-button" data-active=active.then_some("") class=class style=style
                on:pointerenter=move |_| show(true) on:pointerleave=move |_| show(false) on:focus=move |_| show(true) on:blur=move |_| show(false)>
                {children()}
            </button>
        }
        .into_any(),
    };
    view! {
        {button}
        {tooltip.map(|text| view! {
            <span
                node_ref=tip
                popover="manual"
                role="tooltip"
                style=format!("position-anchor: --{anchor}")
                class="m-0 ms-2 rounded-[8px] border-0 bg-foreground px-3 py-1.5 text-xs text-background [position-area:right] rtl:[position-area:left]"
            >
                {text}
            </span>
        })}
    }
}

/// The look of a row's action button, for a dropdown trigger that stands in
/// for one. `show_on_hover` hides it until the row is hovered or focused.
pub fn sidebar_menu_action_class(show_on_hover: bool) -> String {
    format!(
        "absolute end-1 top-1.5 flex aspect-square w-5 items-center justify-center rounded-md p-0 text-foreground outline-hidden ring-ring hover:bg-muted focus-visible:ring-2 peer-hover/menu-button:text-foreground group-data-[collapsible=icon]:hidden [&>svg]:size-4 [&>svg]:shrink-0 {}",
        if show_on_hover { "group-focus-within/menu-item:opacity-100 group-hover/menu-item:opacity-100 aria-expanded:opacity-100 md:opacity-0" } else { "" }
    )
}

/// A sub-item's link.
#[component]
pub fn SidebarMenuSubButton(#[prop(into)] href: String, #[prop(optional)] active: bool, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <a
            href=href
            data-slot="sidebar-menu-sub-button"
            data-active=active.then_some("")
            class=merge(
                "flex h-7 min-w-0 -translate-x-px items-center gap-2 overflow-hidden rounded-md px-2 text-sm text-foreground outline-hidden ring-ring hover:bg-muted focus-visible:ring-2 active:bg-muted data-active:bg-muted group-data-[collapsible=icon]:hidden [&>span:last-child]:truncate [&>svg]:size-4 [&>svg]:shrink-0",
                &class,
            )
        >
            {children()}
        </a>
    }
}

