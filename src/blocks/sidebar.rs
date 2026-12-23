//! Sidebar blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CHART_COLUMN, CHEVRONS_UP_DOWN, FOLDER, HOUSE, INBOX, LAYOUT_DASHBOARD, LOG_OUT, PACKAGE, ROCKET, SEARCH, SETTINGS, SHIELD, SHOPPING_CART, STAR, TAG, USERS};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::button::{Button, Size, Variant};
use crate::icons::{CALENDAR, FILE_TEXT};
use crate::ui::calendar::{Calendar, Day};
use crate::ui::dialog::{Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger};
use crate::ui::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger};
use crate::ui::popover::{Align, Popover, PopoverContent, PopoverTitle, PopoverTrigger, Side};
use crate::ui::sidebar::{sidebar_menu_button_class, Collapsible, MenuButtonSize, Sidebar, SidebarContent, SidebarFooter, SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuItem, SidebarMenuSub, SidebarProvider, SidebarSide, SidebarTrigger, SidebarVariant};
use crate::ui::input::Input;
use crate::ui::select::{Select, SelectSize};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "sidebar",
    title: "Sidebar",
    summary: "The rail down the side of an app: an admin's sections, a brand and workspace on top, and the pages of an API.",
    examples: &[
        ("sidebar-admin-panel", "Admin Panel Sidebar", "Commerce and admin", "An admin sidebar: sections for the shop and for the system, counts where something waits, and the signed-in person at the bottom."),
        ("sidebar-header-with-logo", "Brand Header Sidebar", "Headers and sections", "A sidebar that opens with the brand and a workspace switcher, then search, then the sections."),
        ("sidebar-api-docs", "API Docs Sidebar", "Docs and knowledge", "A docs sidebar for an API: a version picker, then endpoints grouped by resource, each with its method."),
        ("sidebar-01", "Grouped workspace sidebar", "Shell", "Navigate grouped workspace and administration pages in a responsive app shell."),
        ("sidebar-02", "Collapsible sidebar sections", "Disclosures", "Expand or collapse whole navigation groups."),
        ("sidebar-03", "Sidebar with expanded submenus", "Submenus", "Keep related pages visible under their parent."),
        ("sidebar-04", "Floating sidebar", "Submenus", "Use a raised navigation panel with an expanded submenu."),
        ("sidebar-05", "Sidebar with collapsible submenus", "Submenus", "Open each submenu independently."),
        ("sidebar-06", "Sidebar with dropdown submenus", "Submenus", "Open an anchored menu to choose a related page."),
        ("sidebar-07", "Icon rail", "Compact navigation", "Collapse the sidebar to icons with tooltips."),
        ("sidebar-08", "Inset sidebar", "Secondary navigation", "Keep secondary navigation beside an inset workspace."),
        ("sidebar-09", "Nested sidebars", "Secondary navigation", "Use a workspace rail alongside an independently collapsible detail rail."),
        ("sidebar-10", "Sidebar in a popover", "Overlays", "Choose a navigation item from an anchored panel."),
        ("sidebar-11", "Sidebar file tree", "Files and calendars", "Expand folders and open a file in the workspace."),
        ("sidebar-12", "Sidebar calendar", "Files and calendars", "Pick a date from a calendar in the navigation rail."),
        ("sidebar-13", "Sidebar in a dialog", "Overlays", "Open workspace navigation in a modal dialog."),
        ("sidebar-14", "Right-hand sidebar", "Secondary navigation", "Place the primary navigation at the right edge."),
        ("sidebar-15", "Two-sided workspace", "Secondary navigation", "Show primary navigation and a separately collapsible context panel."),
        ("sidebar-16", "Sidebar with sticky header", "Shell", "Keep workspace actions in view while the page scrolls."),
    ],
    source: include_str!("sidebar.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "sidebar-admin-panel" => sidebar_admin_panel().into_any(),
        "sidebar-header-with-logo" => sidebar_header_with_logo().into_any(),
        "sidebar-api-docs" => sidebar_api_docs().into_any(),
        "sidebar-01" => sidebar_01().into_any(),
        "sidebar-02" => sidebar_02().into_any(),
        "sidebar-03" => sidebar_03().into_any(),
        "sidebar-04" => sidebar_04().into_any(),
        "sidebar-05" => sidebar_05().into_any(),
        "sidebar-06" => sidebar_06().into_any(),
        "sidebar-07" => sidebar_07().into_any(),
        "sidebar-08" => sidebar_08().into_any(),
        "sidebar-09" => sidebar_09().into_any(),
        "sidebar-10" => sidebar_10().into_any(),
        "sidebar-11" => sidebar_11().into_any(),
        "sidebar-12" => sidebar_12().into_any(),
        "sidebar-13" => sidebar_13().into_any(),
        "sidebar-14" => sidebar_14().into_any(),
        "sidebar-15" => sidebar_15().into_any(),
        "sidebar-16" => sidebar_16().into_any(),
        _ => ().into_any(),
    }
}

// <workspace-sidebar-support>
#[derive(Clone, Copy, PartialEq, Eq)]
enum WorkspaceSidebar {
    Grouped,
    Sections,
    Submenus,
    Floating,
    Disclosure,
    Dropdown,
    Icons,
    Inset,
    Nested,
    Popover,
    Files,
    Calendar,
    Dialog,
    Right,
    Dual,
    Sticky,
}

fn workspace_link(
    title: &'static str,
    icon: &'static str,
    active: RwSignal<&'static str>,
    choose: Callback<&'static str>,
) -> impl IntoView {
    view! {
        <li>
            <button type="button" data-slot="sidebar-menu-button"
                class=sidebar_menu_button_class(MenuButtonSize::Default)
                data-active=move || (active.get() == title).then_some("")
                aria-current=move || (active.get() == title).then_some("page")
                aria-label=title title=title on:click=move |_| choose.run(title)>
                <Icon d=icon /><span>{title}</span>
            </button>
        </li>
    }
}

fn workspace_navigation(pattern: WorkspaceSidebar, active: RwSignal<&'static str>, choose: Callback<&'static str>) -> impl IntoView {
    let activities = [("Overview", HOUSE), ("Collections", FOLDER), ("Site visits", CALENDAR)];
    let administration = [("Members", USERS), ("Preferences", SETTINGS)];
    let subitems = move |items: &'static [&'static str]| view! {
        <SidebarMenuSub>
            {items.iter().map(|&title| workspace_link(title, FILE_TEXT, active, choose)).collect_view()}
        </SidebarMenuSub>
    };
    let main = match pattern {
        WorkspaceSidebar::Sections => view! {
            <details open=true class="group mx-1 mb-2">
                <summary class="cursor-pointer rounded-md px-2 py-2 text-sm font-medium">"Workspace"</summary>
                <SidebarMenu>{activities.map(|(title, icon)| workspace_link(title, icon, active, choose)).collect_view()}</SidebarMenu>
            </details>
            <details class="group mx-1">
                <summary class="cursor-pointer rounded-md px-2 py-2 text-sm font-medium">"Administration"</summary>
                <SidebarMenu>{administration.map(|(title, icon)| workspace_link(title, icon, active, choose)).collect_view()}</SidebarMenu>
            </details>
        }.into_any(),
        WorkspaceSidebar::Submenus | WorkspaceSidebar::Floating => view! {
            <SidebarGroupLabel>"Workspace"</SidebarGroupLabel>
            <SidebarMenu>
                {workspace_link("Overview", HOUSE, active, choose)}
                <li>
                    <p class="flex items-center gap-2 px-2 py-2 text-sm font-medium"><Icon d=FOLDER />"Collections"</p>
                    {subitems(&["Active collections", "Archive"])}
                </li>
                {workspace_link("Site visits", CALENDAR, active, choose)}
            </SidebarMenu>
        }.into_any(),
        WorkspaceSidebar::Disclosure => view! {
            <details class="group mx-1">
                <summary class="cursor-pointer rounded-md px-2 py-2 text-sm font-medium">"Collections"</summary>
                {subitems(&["Active collections", "Archive"])}
            </details>
            <details class="group mx-1">
                <summary class="cursor-pointer rounded-md px-2 py-2 text-sm font-medium">"Site visits"</summary>
                {subitems(&["Upcoming visits", "Past visits"])}
            </details>
        }.into_any(),
        WorkspaceSidebar::Dropdown => view! {
            <SidebarMenu>
                {workspace_link("Overview", HOUSE, active, choose)}
                <SidebarMenuItem>
                    <DropdownMenu>
                        <DropdownMenuTrigger plain=true class=sidebar_menu_button_class(MenuButtonSize::Default)>
                            <Icon d=FOLDER /><span class="flex-1">"Collections"</span><Icon d=CHEVRONS_UP_DOWN />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent side=Side::InlineEnd>
                            <DropdownMenuItem on:click=move |_| choose.run("Active collections")>"Active collections"</DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| choose.run("Archive")>"Archive"</DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </SidebarMenuItem>
                {workspace_link("Site visits", CALENDAR, active, choose)}
            </SidebarMenu>
        }.into_any(),
        WorkspaceSidebar::Files => view! {
            <details open=true class="group mx-1">
                <summary class="cursor-pointer rounded-md px-2 py-2 text-sm font-medium">"Project files"</summary>
                <SidebarMenuSub>
                    <li>
                        <details class="group">
                            <summary class="cursor-pointer px-2 py-1 text-sm font-medium">"Site surveys"</summary>
                            {subitems(&["north-hall.md", "studio-notes.md"])}
                        </details>
                    </li>
                    {workspace_link("README.md", FILE_TEXT, active, choose)}
                </SidebarMenuSub>
            </details>
        }.into_any(),
        WorkspaceSidebar::Calendar => {
            let day = RwSignal::new(vec![Day::today()]);
            view! {
                <SidebarGroupLabel>"Visit dates"</SidebarGroupLabel>
                <Calendar value=day cell_size="1.5rem" class="mx-auto rounded-md border" label="Visit date" />
                <p class="mt-2 px-2 text-xs text-muted-foreground" role="status">
                    {move || day.with(|days| days.first().map(|date| format!("Visit date {}", date.iso())).unwrap_or_default())}
                </p>
                <SidebarMenu>{workspace_link("All visits", CALENDAR, active, choose)}</SidebarMenu>
            }.into_any()
        }
        _ => view! {
            <SidebarGroupLabel>"Workspace"</SidebarGroupLabel>
            <SidebarMenu>{activities.map(|(title, icon)| workspace_link(title, icon, active, choose)).collect_view()}</SidebarMenu>
            <SidebarGroupLabel>"Administration"</SidebarGroupLabel>
            <SidebarMenu>{administration.map(|(title, icon)| workspace_link(title, icon, active, choose)).collect_view()}</SidebarMenu>
        }.into_any(),
    };
    view! {
        <nav aria-label="Workspace navigation" class="grid gap-1 p-1">{main}</nav>
    }
}

fn fieldwork_content(active: RwSignal<&'static str>) -> impl IntoView {
    let features = [("Collections", "8 active", "Site photographs, floor plans, and notes."),
        ("Next visit", "Tuesday", "North Hall · measuring and access check."),
        ("Reviews", "3 pending", "Drawings awaiting the workspace team.")];
    let recent = [("North Hall", "Room survey attached"), ("Workshop", "Visit time confirmed"), ("Studio", "Floor plan revised"),
        ("Courtyard", "Accessibility review scheduled"), ("Archive", "Three notes labeled")];
    view! {
        <div class="min-w-0 flex-1 px-4 py-5 @2xl:px-6">
            <h2 class="text-xl font-semibold tracking-tight @2xl:text-2xl">{active}</h2>
            <div class="mt-4 grid gap-3 @xl:grid-cols-3">
                {features.map(|(name,value,description)| view! {
                    <article class="min-w-0 rounded-lg border bg-card p-3">
                        <h3 class="text-sm text-muted-foreground">{name}</h3>
                        <p class="mt-1 text-lg font-semibold">{value}</p>
                        <p class="mt-1 text-xs text-muted-foreground">{description}</p>
                    </article>
                }).collect_view()}
            </div>
            <section class="mt-5 rounded-lg border bg-card">
                <h3 class="border-b px-4 py-3 text-sm font-medium">"Recent activity"</h3>
                <ul class="divide-y">
                    {recent.map(|(space,note)| view! {
                        <li class="flex flex-wrap justify-between gap-2 px-4 py-3 text-sm">
                            <span>{space}</span><span class="text-muted-foreground">{note}</span>
                        </li>
                    }).collect_view()}
                </ul>
            </section>
        </div>
    }
}

fn workspace_sidebar(pattern: WorkspaceSidebar, id: &'static str) -> impl IntoView {
    let active = RwSignal::new("Overview");
    let secondary = RwSignal::new(true);
    let overlay = RwSignal::new(false);
    let choose = Callback::new(move |label| {
        active.set(label);
        overlay.set(false);
    });
    let nested = pattern == WorkspaceSidebar::Nested;
    let dual = pattern == WorkspaceSidebar::Dual;
    let side_id = StoredValue::new(format!("{id}-context"));
    let is_overlay = matches!(pattern, WorkspaceSidebar::Popover | WorkspaceSidebar::Dialog);
    let sticky = pattern == WorkspaceSidebar::Sticky;
    let variant = match pattern {
        WorkspaceSidebar::Floating => SidebarVariant::Floating,
        WorkspaceSidebar::Inset => SidebarVariant::Inset,
        _ => SidebarVariant::Sidebar,
    };
    let side = if pattern == WorkspaceSidebar::Right { SidebarSide::End } else { SidebarSide::Start };
    let collapsible = if pattern == WorkspaceSidebar::Icons || nested { Collapsible::Icon } else { Collapsible::Offcanvas };
    let tools = move || view! {
        <header data-slot="workspace-header" class="z-20 flex min-h-12 flex-wrap items-center gap-2 border-b bg-background px-4 py-2"
            class:sticky=sticky class:top-0=sticky>
            {match pattern {
                WorkspaceSidebar::Popover => view! {
                    <Popover open=overlay>
                        <PopoverTrigger variant=Variant::Outline size=Size::Sm>"Workspace menu"</PopoverTrigger>
                        <PopoverContent align=Align::Start class="w-56 p-2">
                            <PopoverTitle class="sr-only">"Workspace navigation"</PopoverTitle>
                            {workspace_navigation(pattern, active, choose)}
                        </PopoverContent>
                    </Popover>
                }.into_any(),
                WorkspaceSidebar::Dialog => view! {
                    <Dialog open=overlay>
                        <DialogTrigger size=Size::Sm>"Workspace menu"</DialogTrigger>
                        <DialogContent>
                            <DialogHeader>
                                <DialogTitle>"Workspace navigation"</DialogTitle>
                                <DialogDescription>"Choose a page to open."</DialogDescription>
                            </DialogHeader>
                            {workspace_navigation(pattern, active, choose)}
                        </DialogContent>
                    </Dialog>
                }.into_any(),
                _ => view! { <SidebarTrigger /> }.into_any(),
            }}
            <span class="text-sm font-semibold">"Fieldwork"</span>
            {(nested || dual).then(|| view! {
                <Button variant=Variant::Outline size=Size::Sm class="ms-auto"
                    attr:aria-expanded=move || secondary.get().to_string() attr:aria-controls=side_id.get_value()
                    on:click=move |_| secondary.update(|open| *open = !*open)>
                    {if nested { "Collection tools" } else { "Context panel" }}
                </Button>
            })}
        </header>
    };
    let body = move || view! {
        {(!is_overlay).then(|| view! {
            <Sidebar side=side variant=variant collapsible=collapsible>
                <SidebarHeader class="flex-row items-center border-b">
                    <div class="flex h-8 items-center gap-2 overflow-hidden rounded-md bg-muted px-2 font-medium">
                        <Icon d=FOLDER attr:class="size-4 shrink-0" /><span class="truncate">"Fieldwork team"</span>
                    </div>
                    <SidebarTrigger class="ms-auto md:hidden" />
                </SidebarHeader>
                <SidebarContent>
                    {workspace_navigation(pattern, active, choose)}
                    {(pattern == WorkspaceSidebar::Inset).then(|| view! {
                        <SidebarGroupLabel>"Resources"</SidebarGroupLabel>
                        <SidebarMenu class="px-2">
                            {workspace_link("Help center", SEARCH, active, choose)}
                            {workspace_link("Release notes", FILE_TEXT, active, choose)}
                        </SidebarMenu>
                    })}
                </SidebarContent>
                <SidebarFooter class="border-t">
                    <div class="flex items-center gap-2 overflow-hidden text-sm">
                        <Avatar class="size-7 shrink-0"><AvatarFallback>"NR"</AvatarFallback></Avatar>
                        <span class="truncate">"Nora Reed"</span>
                    </div>
                </SidebarFooter>
            </Sidebar>
        })}
        <SidebarInset class="min-w-0">
            {(!sticky).then(tools)}
            <div class="flex min-w-0 flex-1 flex-wrap @3xl:flex-nowrap">
                {(nested || dual).then(|| view! {
                    <aside id=side_id.get_value() aria-label=if nested { "Collection tools" } else { "Context panel" }
                        hidden=move || !secondary.get()
                        class=if nested { "w-full shrink-0 border-b bg-muted/40 p-3 @3xl:w-42 @3xl:border-e @3xl:border-b-0" }
                            else { "order-last w-full shrink-0 border-t bg-muted/40 p-3 @3xl:w-42 @3xl:border-s @3xl:border-t-0" }>
                        <p class="mb-2 text-sm font-medium">{if nested { "Collection tools" } else { "Context panel" }}</p>
                        <ul>
                            {workspace_link("Review queue", FILE_TEXT, active, choose)}
                            {workspace_link("Schedule", CALENDAR, active, choose)}
                        </ul>
                    </aside>
                })}
                {fieldwork_content(active)}
            </div>
        </SidebarInset>
    };
    view! {
        <section data-block=id class="@container w-full bg-background text-foreground">
            <div class="mx-auto max-w-7xl overflow-hidden rounded-lg border" class:max-h-96=sticky class:overflow-y-auto=sticky>
                <SidebarProvider shortcut=false class=if sticky { "min-h-0 flex-col" } else { "min-h-96" }>
                    {if sticky {
                        view! { {tools()} <div class="relative flex min-h-0 w-full">{body()}</div> }.into_any()
                    } else { body().into_any() }}
                </SidebarProvider>
            </div>
        </section>
    }
}
// </workspace-sidebar-support>

// <sidebar-01>
fn sidebar_01() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Grouped, "sidebar-01")
}
// </sidebar-01>

// <sidebar-02>
fn sidebar_02() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Sections, "sidebar-02")
}
// </sidebar-02>

// <sidebar-03>
fn sidebar_03() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Submenus, "sidebar-03")
}
// </sidebar-03>

// <sidebar-04>
fn sidebar_04() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Floating, "sidebar-04")
}
// </sidebar-04>

// <sidebar-05>
fn sidebar_05() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Disclosure, "sidebar-05")
}
// </sidebar-05>

// <sidebar-06>
fn sidebar_06() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Dropdown, "sidebar-06")
}
// </sidebar-06>

// <sidebar-07>
fn sidebar_07() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Icons, "sidebar-07")
}
// </sidebar-07>

// <sidebar-08>
fn sidebar_08() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Inset, "sidebar-08")
}
// </sidebar-08>

// <sidebar-09>
fn sidebar_09() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Nested, "sidebar-09")
}
// </sidebar-09>

// <sidebar-10>
fn sidebar_10() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Popover, "sidebar-10")
}
// </sidebar-10>

// <sidebar-11>
fn sidebar_11() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Files, "sidebar-11")
}
// </sidebar-11>

// <sidebar-12>
fn sidebar_12() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Calendar, "sidebar-12")
}
// </sidebar-12>

// <sidebar-13>
fn sidebar_13() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Dialog, "sidebar-13")
}
// </sidebar-13>

// <sidebar-14>
fn sidebar_14() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Right, "sidebar-14")
}
// </sidebar-14>

// <sidebar-15>
fn sidebar_15() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Dual, "sidebar-15")
}
// </sidebar-15>

// <sidebar-16>
fn sidebar_16() -> impl IntoView {
    // Include demo: workspace-sidebar-support
    workspace_sidebar(WorkspaceSidebar::Sticky, "sidebar-16")
}
// </sidebar-16>

// <sidebar-admin-panel>
fn sidebar_admin_panel() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto flex h-[30rem] max-w-5xl overflow-hidden rounded-xl border border-border">
                <aside aria-label="Admin" class="flex w-60 shrink-0 flex-col border-r border-border bg-card">
                    <div class="flex h-14 items-center border-b border-border px-4"><span class="flex items-center gap-2 font-semibold tracking-tight "><span class="flex size-6 items-center justify-center rounded-md bg-primary text-xs text-primary-foreground">"A"</span>"Acme Admin"</span></div>
                    <nav class="flex-1 overflow-y-auto px-2 pb-2">
                        <p class="px-2.5 pb-1 pt-4 text-xs font-medium text-muted-foreground">"Shop"</p>
                        <ul class="grid gap-0.5">
                            <li><button type="button" aria-current="page" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=LAYOUT_DASHBOARD /><span class="flex-1 truncate">"Overview"</span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=SHOPPING_CART /><span class="flex-1 truncate">"Orders"</span><span class="rounded-full bg-muted-foreground/15 px-1.5 text-xs tabular-nums">"12"</span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=PACKAGE /><span class="flex-1 truncate">"Products"</span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=USERS /><span class="flex-1 truncate">"Customers"</span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=TAG /><span class="flex-1 truncate">"Discounts"</span></button></li>
                        </ul>
                        <p class="px-2.5 pb-1 pt-4 text-xs font-medium text-muted-foreground">"System"</p>
                        <ul class="grid gap-0.5">
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=CHART_COLUMN /><span class="flex-1 truncate">"Reports"</span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=SHIELD /><span class="flex-1 truncate">"Roles"</span><span class="rounded-full bg-muted-foreground/15 px-1.5 text-xs tabular-nums">"2"</span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=SETTINGS /><span class="flex-1 truncate">"Settings"</span></button></li>
                        </ul>
                    </nav>
                    <div class="flex items-center gap-2.5 border-t border-border p-3">
                        <Avatar class="size-8"><AvatarFallback>"AO"</AvatarFallback></Avatar>
                        <span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">"Amara Okafor"</span><span class="block truncate text-xs text-muted-foreground">"Owner"</span></span>
                        <Button variant=Variant::Ghost size=Size::IconSm attr:aria-label="Sign out"><Icon d=LOG_OUT /></Button>
                    </div>
                </aside>
                <div class="hidden flex-1 flex-col gap-4 bg-muted/30 p-6 @2xl:flex" aria-hidden="true">
                    <div class="h-6 w-40 rounded-md bg-muted"></div>
                    <div class="grid grid-cols-3 gap-4"><div class="h-20 rounded-lg bg-muted"></div><div class="h-20 rounded-lg bg-muted"></div><div class="h-20 rounded-lg bg-muted"></div></div>
                    <div class="flex-1 rounded-lg bg-muted"></div>
                </div>
            </div>
        </section>
    }
}
// </sidebar-admin-panel>

// <sidebar-header-with-logo>
fn sidebar_header_with_logo() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto flex h-[30rem] max-w-5xl overflow-hidden rounded-xl border border-border">
                <aside aria-label="Workspace" class="flex w-60 shrink-0 flex-col border-r border-border bg-card">
                    <div class="border-b border-border p-3">
                        <button type="button" class="flex w-full cursor-pointer items-center gap-2.5 rounded-lg p-1.5 text-left hover:bg-muted" aria-label="Switch workspace">
                            <span class="flex size-9 items-center justify-center rounded-lg bg-primary font-semibold text-primary-foreground">"N"</span>
                            <span class="min-w-0 flex-1 text-sm"><span class="block truncate font-semibold">"Northline"</span><span class="block truncate text-xs text-muted-foreground">"Team plan · 12 members"</span></span>
                            <span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=CHEVRONS_UP_DOWN /></span>
                        </button>
                        <div class="relative mt-2">
                            <span class="pointer-events-none absolute left-2.5 top-1/2 flex -translate-y-1/2 text-muted-foreground [&_svg]:size-4"><Icon d=SEARCH /></span>
                            <Input class="h-8 pl-8" attr:r#type="search" attr:placeholder="Search" attr:aria-label="Search" />
                        </div>
                    </div>
                    <nav class="flex-1 overflow-y-auto px-2 pb-2">
                        <p class="px-2.5 pb-1 pt-4 text-xs font-medium text-muted-foreground">"Workspace"</p>
                        <ul class="grid gap-0.5">
                            <li><button type="button" aria-current="page" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=HOUSE /><span class="flex-1 truncate">"Home"</span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=INBOX /><span class="flex-1 truncate">"Inbox"</span><span class="rounded-full bg-muted-foreground/15 px-1.5 text-xs tabular-nums">"4"</span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=ROCKET /><span class="flex-1 truncate">"Releases"</span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=FOLDER /><span class="flex-1 truncate">"Projects"</span></button></li>
                        </ul>
                        <p class="px-2.5 pb-1 pt-4 text-xs font-medium text-muted-foreground">"Favorites"</p>
                        <ul class="grid gap-0.5">
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=STAR /><span class="flex-1 truncate">"api"</span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4"><Icon d=STAR /><span class="flex-1 truncate">"web"</span></button></li>
                        </ul>
                    </nav>
                </aside>
                <div class="hidden flex-1 flex-col gap-4 bg-muted/30 p-6 @2xl:flex" aria-hidden="true">
                    <div class="h-6 w-40 rounded-md bg-muted"></div>
                    <div class="grid grid-cols-3 gap-4"><div class="h-20 rounded-lg bg-muted"></div><div class="h-20 rounded-lg bg-muted"></div><div class="h-20 rounded-lg bg-muted"></div></div>
                    <div class="flex-1 rounded-lg bg-muted"></div>
                </div>
            </div>
        </section>
    }
}
// </sidebar-header-with-logo>

// <sidebar-api-docs>
fn sidebar_api_docs() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto flex h-[30rem] max-w-5xl overflow-hidden rounded-xl border border-border">
                <aside aria-label="API reference" class="flex w-60 shrink-0 flex-col border-r border-border bg-card">
                    <div class="flex items-center justify-between gap-2 border-b border-border p-3">
                        <span class="text-sm font-semibold">"API reference"</span>
                        <Select label="Version" size=SelectSize::Sm>
                            <option value="2026-06">"2026-06"</option>
                            <option value="2025-11">"2025-11"</option>
                        </Select>
                    </div>
                    <nav class="flex-1 overflow-y-auto px-2 pb-2">
                        <p class="px-2.5 pb-1 pt-4 text-xs font-medium text-muted-foreground">"Releases"</p>
                        <ul class="grid gap-0.5">
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-sm hover:bg-muted aria-[current=page]:bg-muted"><span class="w-10 shrink-0 font-mono text-[10px] font-semibold text-emerald-600">"GET"</span><span class="truncate font-mono text-xs">"/releases"</span></button></li>
                            <li><button type="button" aria-current="page" class="flex w-full cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-sm hover:bg-muted aria-[current=page]:bg-muted"><span class="w-10 shrink-0 font-mono text-[10px] font-semibold text-sky-600">"POST"</span><span class="truncate font-mono text-xs">"/releases"</span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-sm hover:bg-muted aria-[current=page]:bg-muted"><span class="w-10 shrink-0 font-mono text-[10px] font-semibold text-sky-600">"POST"</span><span class="truncate font-mono text-xs">"/releases/{id}/rollback"</span></button></li>
                        </ul>
                        <p class="px-2.5 pb-1 pt-4 text-xs font-medium text-muted-foreground">"Projects"</p>
                        <ul class="grid gap-0.5">
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-sm hover:bg-muted aria-[current=page]:bg-muted"><span class="w-10 shrink-0 font-mono text-[10px] font-semibold text-emerald-600">"GET"</span><span class="truncate font-mono text-xs">"/projects"</span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-sm hover:bg-muted aria-[current=page]:bg-muted"><span class="w-10 shrink-0 font-mono text-[10px] font-semibold text-amber-600">"PATCH"</span><span class="truncate font-mono text-xs">"/projects/{id}"</span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-sm hover:bg-muted aria-[current=page]:bg-muted"><span class="w-10 shrink-0 font-mono text-[10px] font-semibold text-red-600">"DELETE"</span><span class="truncate font-mono text-xs">"/projects/{id}"</span></button></li>
                        </ul>
                        <p class="px-2.5 pb-1 pt-4 text-xs font-medium text-muted-foreground">"Audit"</p>
                        <ul class="grid gap-0.5">
                            <li><button type="button" class="flex w-full cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-sm hover:bg-muted aria-[current=page]:bg-muted"><span class="w-10 shrink-0 font-mono text-[10px] font-semibold text-emerald-600">"GET"</span><span class="truncate font-mono text-xs">"/audit"</span></button></li>
                        </ul>
                    </nav>
                </aside>
                <div class="hidden flex-1 flex-col gap-4 bg-muted/30 p-6 @2xl:flex" aria-hidden="true">
                    <div class="h-6 w-40 rounded-md bg-muted"></div>
                    <div class="grid grid-cols-3 gap-4"><div class="h-20 rounded-lg bg-muted"></div><div class="h-20 rounded-lg bg-muted"></div><div class="h-20 rounded-lg bg-muted"></div></div>
                    <div class="flex-1 rounded-lg bg-muted"></div>
                </div>
            </div>
        </section>
    }
}
// </sidebar-api-docs>
