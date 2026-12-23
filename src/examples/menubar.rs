//! Examples of Menubar: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, FILE, FOLDER, SAVE};
use crate::ui::menubar::{ItemVariant, Menubar, MenubarCheckboxItem, MenubarContent, MenubarGroup, MenubarItem, MenubarMenu, MenubarRadioGroup, MenubarRadioItem, MenubarSeparator, MenubarShortcut, MenubarSub, MenubarSubContent, MenubarSubTrigger, MenubarTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "menubar",
    title: "Menubar",
    summary: "The row of menus at the top of an app: commands with shortcuts and icons, checkboxes, a radio group, sections, a submenu and a destructive action.",
    examples: &[
        ("application-menubar", "Application Menubar", "Standard", "File, Edit and View, as a desktop app has them, with shortcuts beside the common commands."),
        ("compact-menubar", "Compact Menubar", "Standard", "A bar with one menu, Options, for an app with only a few commands."),
        ("menubar-with-checkboxes", "Menubar with Checkboxes", "Standard", "A View menu of things to show or hide. Two start checked, and choosing one flips it without closing the menu's state."),
        ("menubar-with-destructive-action", "Menubar with Destructive Action", "Standard", "An Edit menu that ends, after a separator, with Delete in the destructive color."),
        ("menubar-with-icons", "Menubar with Icons", "Standard", "A File menu with an icon before each command."),
        ("menubar-with-radio-groups", "Menubar with Radio Groups", "Standard", "A View menu with three layouts under a label. One is always chosen, and choosing another replaces it."),
        ("menubar-with-sections", "Menubar with Sections", "Standard", "An Edit menu in two labeled parts, Actions and History."),
        ("menubar-with-shortcuts", "Menubar with Shortcuts", "Standard", "An Edit menu where every command shows its keys at the end of the row."),
        ("menubar-with-submenu", "Menubar with Submenu", "Standard", "A File menu where Open Recent opens a second menu of three documents."),
        ("simple-text-menubar", "Simple Text Menubar", "Standard", "The least a menubar can be: one menu of three plain commands."),
    ],
    source: include_str!("menubar.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "application-menubar" => application_menubar().into_any(),
        "compact-menubar" => compact_menubar().into_any(),
        "menubar-with-checkboxes" => menubar_with_checkboxes().into_any(),
        "menubar-with-destructive-action" => menubar_with_destructive_action().into_any(),
        "menubar-with-icons" => menubar_with_icons().into_any(),
        "menubar-with-radio-groups" => menubar_with_radio_groups().into_any(),
        "menubar-with-sections" => menubar_with_sections().into_any(),
        "menubar-with-shortcuts" => menubar_with_shortcuts().into_any(),
        "menubar-with-submenu" => menubar_with_submenu().into_any(),
        "simple-text-menubar" => simple_text_menubar().into_any(),
        _ => ().into_any(),
    }
}

// <application-menubar>
fn application_menubar() -> impl IntoView {
    view! {
        <Menubar>
            <MenubarMenu>
                <MenubarTrigger>"File"</MenubarTrigger>
                <MenubarContent>
                    <MenubarItem>"New"<MenubarShortcut>"⌘N"</MenubarShortcut></MenubarItem>
                    <MenubarItem>"Open..."<MenubarShortcut>"⌘O"</MenubarShortcut></MenubarItem>
                    <MenubarSeparator />
                    <MenubarItem>"Save"<MenubarShortcut>"⌘S"</MenubarShortcut></MenubarItem>
                    <MenubarItem>"Save As..."<MenubarShortcut>"⇧⌘S"</MenubarShortcut></MenubarItem>
                </MenubarContent>
            </MenubarMenu>
            <MenubarMenu>
                <MenubarTrigger>"Edit"</MenubarTrigger>
                <MenubarContent>
                    <MenubarItem>"Undo"<MenubarShortcut>"⌘Z"</MenubarShortcut></MenubarItem>
                    <MenubarItem>"Redo"<MenubarShortcut>"⇧⌘Z"</MenubarShortcut></MenubarItem>
                    <MenubarSeparator />
                    <MenubarItem>"Cut"<MenubarShortcut>"⌘X"</MenubarShortcut></MenubarItem>
                    <MenubarItem>"Copy"<MenubarShortcut>"⌘C"</MenubarShortcut></MenubarItem>
                    <MenubarItem>"Paste"<MenubarShortcut>"⌘V"</MenubarShortcut></MenubarItem>
                </MenubarContent>
            </MenubarMenu>
            <MenubarMenu>
                <MenubarTrigger>"View"</MenubarTrigger>
                <MenubarContent>
                    <MenubarItem>"Zoom In"<MenubarShortcut>"⌘+"</MenubarShortcut></MenubarItem>
                    <MenubarItem>"Zoom Out"<MenubarShortcut>"⌘-"</MenubarShortcut></MenubarItem>
                    <MenubarSeparator />
                    <MenubarItem>"Toggle Fullscreen"</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </application-menubar>

// <compact-menubar>
fn compact_menubar() -> impl IntoView {
    view! {
        <Menubar>
            <MenubarMenu>
                <MenubarTrigger>"Options"</MenubarTrigger>
                <MenubarContent>
                    <MenubarItem>"Settings"</MenubarItem>
                    <MenubarItem>"Preferences"</MenubarItem>
                    <MenubarSeparator />
                    <MenubarItem>"Sign Out"</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </compact-menubar>

// <menubar-with-checkboxes>
fn menubar_with_checkboxes() -> impl IntoView {
    view! {
        <Menubar>
            <MenubarMenu>
                <MenubarTrigger>"View"</MenubarTrigger>
                <MenubarContent class="w-48 max-w-full">
                    <MenubarCheckboxItem default_checked=true>"Show Toolbar"</MenubarCheckboxItem>
                    <MenubarCheckboxItem>"Show Sidebar"</MenubarCheckboxItem>
                    <MenubarCheckboxItem default_checked=true>"Show Status Bar"</MenubarCheckboxItem>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </menubar-with-checkboxes>

// <menubar-with-destructive-action>
fn menubar_with_destructive_action() -> impl IntoView {
    view! {
        <Menubar>
            <MenubarMenu>
                <MenubarTrigger>"Edit"</MenubarTrigger>
                <MenubarContent>
                    <MenubarItem>"Cut"</MenubarItem>
                    <MenubarItem>"Copy"</MenubarItem>
                    <MenubarItem>"Paste"</MenubarItem>
                    <MenubarSeparator />
                    <MenubarItem variant=ItemVariant::Destructive>"Delete"</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </menubar-with-destructive-action>

// <menubar-with-icons>
fn menubar_with_icons() -> impl IntoView {
    view! {
        <Menubar>
            <MenubarMenu>
                <MenubarTrigger>"File"</MenubarTrigger>
                <MenubarContent>
                    <MenubarItem><Icon d=FILE />"New File"</MenubarItem>
                    <MenubarItem><Icon d=FOLDER />"Open"</MenubarItem>
                    <MenubarItem><Icon d=SAVE />"Save"</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </menubar-with-icons>

// <menubar-with-radio-groups>
fn menubar_with_radio_groups() -> impl IntoView {
    let layout = RwSignal::new("grid".to_string());
    view! {
        <Menubar>
            <MenubarMenu>
                <MenubarTrigger>"View"</MenubarTrigger>
                <MenubarContent class="w-40 max-w-full">
                    <MenubarGroup>
                        <p class="px-2 py-1.5 text-xs font-medium text-muted-foreground">"Layout"</p>
                        <MenubarRadioGroup value=layout>
                            <MenubarRadioItem value="grid">"Grid"</MenubarRadioItem>
                            <MenubarRadioItem value="list">"List"</MenubarRadioItem>
                            <MenubarRadioItem value="columns">"Columns"</MenubarRadioItem>
                        </MenubarRadioGroup>
                    </MenubarGroup>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </menubar-with-radio-groups>

// <menubar-with-sections>
fn menubar_with_sections() -> impl IntoView {
    view! {
        <Menubar>
            <MenubarMenu>
                <MenubarTrigger>"Edit"</MenubarTrigger>
                <MenubarContent class="w-40 max-w-full">
                    <MenubarGroup>
                        <p class="px-2 py-1.5 text-xs font-medium text-muted-foreground">"Actions"</p>
                        <MenubarItem>"Cut"</MenubarItem>
                        <MenubarItem>"Copy"</MenubarItem>
                        <MenubarItem>"Paste"</MenubarItem>
                    </MenubarGroup>
                    <MenubarSeparator />
                    <MenubarGroup>
                        <p class="px-2 py-1.5 text-xs font-medium text-muted-foreground">"History"</p>
                        <MenubarItem>"Undo"</MenubarItem>
                        <MenubarItem>"Redo"</MenubarItem>
                    </MenubarGroup>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </menubar-with-sections>

// <menubar-with-shortcuts>
fn menubar_with_shortcuts() -> impl IntoView {
    view! {
        <Menubar>
            <MenubarMenu>
                <MenubarTrigger>"Edit"</MenubarTrigger>
                <MenubarContent class="w-44 max-w-full">
                    <MenubarItem>"Undo"<MenubarShortcut>"⌘Z"</MenubarShortcut></MenubarItem>
                    <MenubarItem>"Redo"<MenubarShortcut>"⇧⌘Z"</MenubarShortcut></MenubarItem>
                    <MenubarSeparator />
                    <MenubarItem>"Cut"<MenubarShortcut>"⌘X"</MenubarShortcut></MenubarItem>
                    <MenubarItem>"Copy"<MenubarShortcut>"⌘C"</MenubarShortcut></MenubarItem>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </menubar-with-shortcuts>

// <menubar-with-submenu>
fn menubar_with_submenu() -> impl IntoView {
    view! {
        <Menubar>
            <MenubarMenu>
                <MenubarTrigger>"File"</MenubarTrigger>
                <MenubarContent>
                    <MenubarItem>"New File"</MenubarItem>
                    <MenubarSub>
                        <MenubarSubTrigger>"Open Recent"</MenubarSubTrigger>
                        <MenubarSubContent>
                            <MenubarItem>"Document 1.txt"</MenubarItem>
                            <MenubarItem>"Document 2.txt"</MenubarItem>
                            <MenubarItem>"Document 3.txt"</MenubarItem>
                        </MenubarSubContent>
                    </MenubarSub>
                    <MenubarSeparator />
                    <MenubarItem>"Save"</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </menubar-with-submenu>

// <simple-text-menubar>
fn simple_text_menubar() -> impl IntoView {
    view! {
        <Menubar>
            <MenubarMenu>
                <MenubarTrigger>"File"</MenubarTrigger>
                <MenubarContent>
                    <MenubarItem>"New File"</MenubarItem>
                    <MenubarItem>"Open"</MenubarItem>
                    <MenubarItem>"Save"</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </simple-text-menubar>
