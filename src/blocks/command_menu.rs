//! Command Menu blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BUILDING, CHECK, HOUSE, INBOX, LOG_OUT, MONITOR, MOON, PLUS, SETTINGS, SUN, TYPE, USER, USER_PLUS};
use crate::ui::command::{Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList, CommandSeparator, CommandShortcut};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "command-menu",
    title: "Command Menu",
    summary: "A box to type in and a list that answers: search for anything, switch account, or change how the app looks.",
    examples: &[
        ("command-menu-basic", "Basic Command Menu", "Search everything", "A command menu with a search field and two groups, pages and actions, each action with its shortcut."),
        ("command-menu-accounts", "Account Switcher Command Menu", "Switchers", "A menu for switching workspace: each with its initial and plan, the current one checked, and a way to add another."),
        ("command-menu-theme", "Appearance Command Menu", "Visual pickers", "A menu that changes the look: theme first, then text size, each choice with a small preview."),
    ],
    source: include_str!("command_menu.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "command-menu-basic" => command_menu_basic().into_any(),
        "command-menu-accounts" => command_menu_accounts().into_any(),
        "command-menu-theme" => command_menu_theme().into_any(),
        _ => ().into_any(),
    }
}

// <command-menu-basic>
fn command_menu_basic() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <Command class="mx-auto w-full max-w-lg rounded-xl border border-border shadow-lg">
                <CommandInput placeholder="Type a command or search..." />
                <CommandList>
                    <CommandEmpty>"Nothing matches."</CommandEmpty>
                    <CommandGroup heading="Go to">
                        <CommandItem><Icon d=HOUSE />"Home"<CommandShortcut>"G H"</CommandShortcut></CommandItem>
                        <CommandItem><Icon d=INBOX />"Inbox"<CommandShortcut>"G I"</CommandShortcut></CommandItem>
                        <CommandItem><Icon d=SETTINGS />"Settings"<CommandShortcut>"G S"</CommandShortcut></CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="Actions">
                        <CommandItem><Icon d=PLUS />"New release"<CommandShortcut>"N"</CommandShortcut></CommandItem>
                        <CommandItem><Icon d=USER_PLUS />"Invite a teammate"</CommandItem>
                        <CommandItem><Icon d=MOON />"Switch theme"<CommandShortcut>"⌘J"</CommandShortcut></CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </section>
    }
}
// </command-menu-basic>

// <command-menu-accounts>
fn command_menu_accounts() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <Command class="mx-auto w-full max-w-lg rounded-xl border border-border shadow-lg">
                <CommandInput placeholder="Find a workspace..." />
                <CommandList>
                    <CommandEmpty>"Nothing matches."</CommandEmpty>
                    <CommandGroup heading="Workspaces">
                        <CommandItem><Icon d=BUILDING />"Northline"<span class="ml-auto flex items-center gap-2 text-xs text-muted-foreground">"Team"<Icon d=CHECK /></span></CommandItem>
                        <CommandItem><Icon d=BUILDING />"Meridian"<span class="ml-auto text-xs text-muted-foreground">"Business"</span></CommandItem>
                        <CommandItem><Icon d=USER />"Personal"<span class="ml-auto text-xs text-muted-foreground">"Free"</span></CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="More">
                        <CommandItem><Icon d=PLUS />"Create a workspace"</CommandItem>
                        <CommandItem><Icon d=LOG_OUT />"Sign out of all"</CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </section>
    }
}
// </command-menu-accounts>

// <command-menu-theme>
fn command_menu_theme() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <Command class="mx-auto w-full max-w-lg rounded-xl border border-border shadow-lg">
                <CommandInput placeholder="Change the appearance..." />
                <CommandList>
                    <CommandEmpty>"Nothing matches."</CommandEmpty>
                    <CommandGroup heading="Theme">
                        <CommandItem><Icon d=SUN />"Light"<span class="ml-auto size-4 rounded-full border border-border bg-white"></span></CommandItem>
                        <CommandItem><Icon d=MOON />"Dark"<span class="ml-auto size-4 rounded-full border border-border bg-zinc-900"></span></CommandItem>
                        <CommandItem><Icon d=MONITOR />"Follow the system"<CommandShortcut>"Default"</CommandShortcut></CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="Text size">
                        <CommandItem><Icon d=TYPE />"Small"<span class="ml-auto text-xs text-muted-foreground">"Aa"</span></CommandItem>
                        <CommandItem><Icon d=TYPE />"Medium"<span class="ml-auto text-sm text-muted-foreground">"Aa"</span></CommandItem>
                        <CommandItem><Icon d=TYPE />"Large"<span class="ml-auto text-base text-muted-foreground">"Aa"</span></CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </section>
    }
}
// </command-menu-theme>
