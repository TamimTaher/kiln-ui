//! Examples of Command: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CALCULATOR, CALENDAR, COPY, CREDIT_CARD, FILE_PLUS, FILE_TEXT, FILM, FOLDER, FOLDER_PLUS, IMAGE, MAIL, MAP_PIN, PHONE, SEARCH, SETTINGS, SHARE, SMILE, TRASH, USER};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Variant};
use crate::ui::command::{Command, CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList, CommandSeparator, CommandShortcut};
use crate::ui::popover::{Align, Popover, PopoverContent, PopoverTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "command",
    title: "Command",
    summary: "A searchable list of commands: plain, with icons and shortcuts, badges, descriptions, separators and status dots, each on the page, in a dialog and in a popover.",
    examples: &[
        ("command-actions-menu", "Command Actions Menu", "Standard", "File actions in two groups, each row with an icon and its shortcut. It sits open on the page."),
        ("command-dialog-actions-menu", "Command Dialog Actions Menu", "Dialog", "File actions in two groups, each row with an icon and its shortcut. A button opens it in a dialog."),
        ("command-popover-actions-menu", "Command Popover Actions Menu", "Popover", "File actions in two groups, each row with an icon and its shortcut. A button opens it in a popover."),
        ("command-with-badges", "Command with Badges", "Standard", "A list of components with a badge at the end of each row saying how settled it is. It sits open on the page."),
        ("command-dialog-with-badges", "Command Dialog with Badges", "Dialog", "A list of components with a badge at the end of each row saying how settled it is. A button opens it in a dialog."),
        ("command-popover-with-badges", "Command Popover with Badges", "Popover", "A list of components with a badge at the end of each row saying how settled it is. A button opens it in a popover."),
        ("command-with-descriptions", "Command with Descriptions", "Standard", "Contact details, each with a muted second line saying what the row is. It sits open on the page."),
        ("command-dialog-with-descriptions", "Command Dialog with Descriptions", "Dialog", "Contact details, each with a muted second line saying what the row is. A button opens it in a dialog."),
        ("command-popover-with-descriptions", "Command Popover with Descriptions", "Popover", "Contact details, each with a muted second line saying what the row is. A button opens it in a popover."),
        ("command-with-icons-and-shortcuts", "Command with Icons and Shortcuts", "Standard", "Suggestions with icons, and settings with icons and their shortcuts at the end of the row. It sits open on the page."),
        ("command-dialog-with-icons-and-shortcuts", "Command Dialog with Icons and Shortcuts", "Dialog", "Suggestions with icons, and settings with icons and their shortcuts at the end of the row. A button opens it in a dialog."),
        ("command-popover-with-icons-and-shortcuts", "Command Popover with Icons and Shortcuts", "Popover", "Suggestions with icons, and settings with icons and their shortcuts at the end of the row. A button opens it in a popover."),
        ("command-with-separators", "Command with Separators", "Standard", "Recent files, folders and media in three groups with a line between them. It sits open on the page."),
        ("command-dialog-with-separators", "Command Dialog with Separators", "Dialog", "Recent files, folders and media in three groups with a line between them. A button opens it in a dialog."),
        ("command-popover-with-separators", "Command Popover with Separators", "Popover", "Recent files, folders and media in three groups with a line between them. A button opens it in a popover."),
        ("command-with-status-indicators", "Command with Status Indicators", "Standard", "Four services, each with a colored dot and its state in words. It sits open on the page."),
        ("command-dialog-with-status-indicators", "Command Dialog with Status Indicators", "Dialog", "Four services, each with a colored dot and its state in words. A button opens it in a dialog."),
        ("command-popover-with-status-indicators", "Command Popover with Status Indicators", "Popover", "Four services, each with a colored dot and its state in words. A button opens it in a popover."),
        ("simple-command-menu", "Simple Command Menu", "Standard", "A search field over three plain suggestions. It sits open on the page."),
        ("simple-command-dialog", "Simple Command Dialog", "Dialog", "A search field over three plain suggestions. A button opens it in a dialog."),
        ("simple-command-popover", "Simple Command Popover", "Popover", "A search field over three plain suggestions. A button opens it in a popover."),
    ],
    source: include_str!("command.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "command-actions-menu" => command_actions_menu().into_any(),
        "command-dialog-actions-menu" => command_dialog_actions_menu().into_any(),
        "command-popover-actions-menu" => command_popover_actions_menu().into_any(),
        "command-with-badges" => command_with_badges().into_any(),
        "command-dialog-with-badges" => command_dialog_with_badges().into_any(),
        "command-popover-with-badges" => command_popover_with_badges().into_any(),
        "command-with-descriptions" => command_with_descriptions().into_any(),
        "command-dialog-with-descriptions" => command_dialog_with_descriptions().into_any(),
        "command-popover-with-descriptions" => command_popover_with_descriptions().into_any(),
        "command-with-icons-and-shortcuts" => command_with_icons_and_shortcuts().into_any(),
        "command-dialog-with-icons-and-shortcuts" => command_dialog_with_icons_and_shortcuts().into_any(),
        "command-popover-with-icons-and-shortcuts" => command_popover_with_icons_and_shortcuts().into_any(),
        "command-with-separators" => command_with_separators().into_any(),
        "command-dialog-with-separators" => command_dialog_with_separators().into_any(),
        "command-popover-with-separators" => command_popover_with_separators().into_any(),
        "command-with-status-indicators" => command_with_status_indicators().into_any(),
        "command-dialog-with-status-indicators" => command_dialog_with_status_indicators().into_any(),
        "command-popover-with-status-indicators" => command_popover_with_status_indicators().into_any(),
        "simple-command-menu" => simple_command_menu().into_any(),
        "simple-command-dialog" => simple_command_dialog().into_any(),
        "simple-command-popover" => simple_command_popover().into_any(),
        _ => ().into_any(),
    }
}

// <command-actions-menu>
fn command_actions_menu() -> impl IntoView {
    view! {
        <Command class="w-full max-w-sm border border-border">
            <CommandInput placeholder="Search actions..." />
            <CommandList>
                <CommandEmpty>"No actions found."</CommandEmpty>
                <CommandGroup heading="Quick Actions">
                    <CommandItem><Icon d=FILE_PLUS /><span>"New File"</span><CommandShortcut>"⌘N"</CommandShortcut></CommandItem>
                    <CommandItem><Icon d=FOLDER_PLUS /><span>"New Folder"</span><CommandShortcut>"⇧⌘N"</CommandShortcut></CommandItem>
                    <CommandItem><Icon d=SEARCH /><span>"Find"</span><CommandShortcut>"⌘F"</CommandShortcut></CommandItem>
                </CommandGroup>
                <CommandSeparator />
                <CommandGroup heading="File Actions">
                    <CommandItem><Icon d=COPY /><span>"Duplicate"</span><CommandShortcut>"⌘D"</CommandShortcut></CommandItem>
                    <CommandItem><Icon d=SHARE /><span>"Share"</span><CommandShortcut>"⌘S"</CommandShortcut></CommandItem>
                    <CommandItem><Icon d=TRASH /><span>"Delete"</span><CommandShortcut>"⌫"</CommandShortcut></CommandItem>
                </CommandGroup>
            </CommandList>
        </Command>
    }
}
// </command-actions-menu>

// <command-dialog-actions-menu>
fn command_dialog_actions_menu() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button variant=Variant::Outline on:click=move |_| open.set(true)>"Quick Actions"</Button>
        <CommandDialog open=open title="Quick Actions">
            <Command>
                <CommandInput placeholder="Search actions..." />
                <CommandList>
                    <CommandEmpty>"No actions found."</CommandEmpty>
                    <CommandGroup heading="Quick Actions">
                        <CommandItem><Icon d=FILE_PLUS /><span>"New File"</span><CommandShortcut>"⌘N"</CommandShortcut></CommandItem>
                        <CommandItem><Icon d=FOLDER_PLUS /><span>"New Folder"</span><CommandShortcut>"⇧⌘N"</CommandShortcut></CommandItem>
                        <CommandItem><Icon d=SEARCH /><span>"Find"</span><CommandShortcut>"⌘F"</CommandShortcut></CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="File Actions">
                        <CommandItem><Icon d=COPY /><span>"Duplicate"</span><CommandShortcut>"⌘D"</CommandShortcut></CommandItem>
                        <CommandItem><Icon d=SHARE /><span>"Share"</span><CommandShortcut>"⌘S"</CommandShortcut></CommandItem>
                        <CommandItem><Icon d=TRASH /><span>"Delete"</span><CommandShortcut>"⌫"</CommandShortcut></CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}
// </command-dialog-actions-menu>

// <command-popover-actions-menu>
fn command_popover_actions_menu() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"Quick Actions"</PopoverTrigger>
            <PopoverContent class="w-72 max-w-full p-0" align=Align::Start>
                <Command>
                    <CommandInput placeholder="Search actions..." />
                    <CommandList>
                        <CommandEmpty>"No actions found."</CommandEmpty>
                        <CommandGroup heading="Quick Actions">
                            <CommandItem><Icon d=FILE_PLUS /><span>"New File"</span><CommandShortcut>"⌘N"</CommandShortcut></CommandItem>
                            <CommandItem><Icon d=FOLDER_PLUS /><span>"New Folder"</span><CommandShortcut>"⇧⌘N"</CommandShortcut></CommandItem>
                            <CommandItem><Icon d=SEARCH /><span>"Find"</span><CommandShortcut>"⌘F"</CommandShortcut></CommandItem>
                        </CommandGroup>
                        <CommandSeparator />
                        <CommandGroup heading="File Actions">
                            <CommandItem><Icon d=COPY /><span>"Duplicate"</span><CommandShortcut>"⌘D"</CommandShortcut></CommandItem>
                            <CommandItem><Icon d=SHARE /><span>"Share"</span><CommandShortcut>"⌘S"</CommandShortcut></CommandItem>
                            <CommandItem><Icon d=TRASH /><span>"Delete"</span><CommandShortcut>"⌫"</CommandShortcut></CommandItem>
                        </CommandGroup>
                    </CommandList>
                </Command>
            </PopoverContent>
        </Popover>
    }
}
// </command-popover-actions-menu>

// <command-with-badges>
fn command_with_badges() -> impl IntoView {
    view! {
        <Command class="w-full max-w-sm border border-border">
            <CommandInput placeholder="Search components..." />
            <CommandList>
                <CommandEmpty>"No components found."</CommandEmpty>
                <CommandGroup heading="Components">
                    {[("Button", "Stable"), ("Input", "Stable"), ("Table", "Beta"), ("DataGrid", "Beta")]
                        .map(|(name, state)| view! {
                            <CommandItem>
                                <span>{name}</span>
                                <Badge variant=if state == "Stable" { BadgeVariant::Secondary } else { BadgeVariant::Outline } class="ms-auto">{state}</Badge>
                            </CommandItem>
                        })
                        .collect_view()}
                </CommandGroup>
            </CommandList>
        </Command>
    }
}
// </command-with-badges>

// <command-dialog-with-badges>
fn command_dialog_with_badges() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button variant=Variant::Outline on:click=move |_| open.set(true)>"Browse Components"</Button>
        <CommandDialog open=open title="Browse Components">
            <Command>
                <CommandInput placeholder="Search components..." />
                <CommandList>
                    <CommandEmpty>"No components found."</CommandEmpty>
                    <CommandGroup heading="Components">
                        {[("Button", "Stable"), ("Input", "Stable"), ("Table", "Beta"), ("DataGrid", "Beta")]
                            .map(|(name, state)| view! {
                                <CommandItem>
                                    <span>{name}</span>
                                    <Badge variant=if state == "Stable" { BadgeVariant::Secondary } else { BadgeVariant::Outline } class="ms-auto">{state}</Badge>
                                </CommandItem>
                            })
                            .collect_view()}
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}
// </command-dialog-with-badges>

// <command-popover-with-badges>
fn command_popover_with_badges() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"Browse Components"</PopoverTrigger>
            <PopoverContent class="w-72 max-w-full p-0" align=Align::Start>
                <Command>
                    <CommandInput placeholder="Search components..." />
                    <CommandList>
                        <CommandEmpty>"No components found."</CommandEmpty>
                        <CommandGroup heading="Components">
                            {[("Button", "Stable"), ("Input", "Stable"), ("Table", "Beta"), ("DataGrid", "Beta")]
                                .map(|(name, state)| view! {
                                    <CommandItem>
                                        <span>{name}</span>
                                        <Badge variant=if state == "Stable" { BadgeVariant::Secondary } else { BadgeVariant::Outline } class="ms-auto">{state}</Badge>
                                    </CommandItem>
                                })
                                .collect_view()}
                        </CommandGroup>
                    </CommandList>
                </Command>
            </PopoverContent>
        </Popover>
    }
}
// </command-popover-with-badges>

// <command-with-descriptions>
fn command_with_descriptions() -> impl IntoView {
    view! {
        <Command class="w-full max-w-sm border border-border">
            <CommandInput placeholder="Search contacts..." />
            <CommandList>
                <CommandEmpty>"No contacts found."</CommandEmpty>
                <CommandGroup heading="Contact">
                    {[(USER, "John Doe", "Software Engineer"), (MAIL, "john@example.com", "Email"), (PHONE, "+1 (555) 123-4567", "Phone"), (MAP_PIN, "San Francisco, CA", "Location")]
                        .map(|(icon, value, kind)| view! {
                            <CommandItem value=value>
                                <Icon d=icon />
                                <span class="flex flex-col">
                                    <span>{value}</span>
                                    <span class="text-xs text-muted-foreground">{kind}</span>
                                </span>
                            </CommandItem>
                        })
                        .collect_view()}
                </CommandGroup>
            </CommandList>
        </Command>
    }
}
// </command-with-descriptions>

// <command-dialog-with-descriptions>
fn command_dialog_with_descriptions() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button variant=Variant::Outline on:click=move |_| open.set(true)>"Search Contacts"</Button>
        <CommandDialog open=open title="Search Contacts">
            <Command>
                <CommandInput placeholder="Search contacts..." />
                <CommandList>
                    <CommandEmpty>"No contacts found."</CommandEmpty>
                    <CommandGroup heading="Contact">
                        {[(USER, "John Doe", "Software Engineer"), (MAIL, "john@example.com", "Email"), (PHONE, "+1 (555) 123-4567", "Phone"), (MAP_PIN, "San Francisco, CA", "Location")]
                            .map(|(icon, value, kind)| view! {
                                <CommandItem value=value>
                                    <Icon d=icon />
                                    <span class="flex flex-col">
                                        <span>{value}</span>
                                        <span class="text-xs text-muted-foreground">{kind}</span>
                                    </span>
                                </CommandItem>
                            })
                            .collect_view()}
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}
// </command-dialog-with-descriptions>

// <command-popover-with-descriptions>
fn command_popover_with_descriptions() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"Search Contacts"</PopoverTrigger>
            <PopoverContent class="w-72 max-w-full p-0" align=Align::Start>
                <Command>
                    <CommandInput placeholder="Search contacts..." />
                    <CommandList>
                        <CommandEmpty>"No contacts found."</CommandEmpty>
                        <CommandGroup heading="Contact">
                            {[(USER, "John Doe", "Software Engineer"), (MAIL, "john@example.com", "Email"), (PHONE, "+1 (555) 123-4567", "Phone"), (MAP_PIN, "San Francisco, CA", "Location")]
                                .map(|(icon, value, kind)| view! {
                                    <CommandItem value=value>
                                        <Icon d=icon />
                                        <span class="flex flex-col">
                                            <span>{value}</span>
                                            <span class="text-xs text-muted-foreground">{kind}</span>
                                        </span>
                                    </CommandItem>
                                })
                                .collect_view()}
                        </CommandGroup>
                    </CommandList>
                </Command>
            </PopoverContent>
        </Popover>
    }
}
// </command-popover-with-descriptions>

// <command-with-icons-and-shortcuts>
fn command_with_icons_and_shortcuts() -> impl IntoView {
    view! {
        <Command class="w-full max-w-sm border border-border">
            <CommandInput placeholder="Type a command or search..." />
            <CommandList>
                <CommandEmpty>"No results found."</CommandEmpty>
                <CommandGroup heading="Suggestions">
                    <CommandItem><Icon d=CALENDAR /><span>"Calendar"</span></CommandItem>
                    <CommandItem><Icon d=SMILE /><span>"Search Emoji"</span></CommandItem>
                    <CommandItem><Icon d=CALCULATOR /><span>"Calculator"</span></CommandItem>
                </CommandGroup>
                <CommandSeparator />
                <CommandGroup heading="Settings">
                    <CommandItem><Icon d=USER /><span>"Profile"</span><CommandShortcut>"⌘P"</CommandShortcut></CommandItem>
                    <CommandItem><Icon d=CREDIT_CARD /><span>"Billing"</span><CommandShortcut>"⌘B"</CommandShortcut></CommandItem>
                    <CommandItem><Icon d=SETTINGS /><span>"Settings"</span><CommandShortcut>"⌘S"</CommandShortcut></CommandItem>
                </CommandGroup>
            </CommandList>
        </Command>
    }
}
// </command-with-icons-and-shortcuts>

// <command-dialog-with-icons-and-shortcuts>
fn command_dialog_with_icons_and_shortcuts() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button variant=Variant::Outline on:click=move |_| open.set(true)>"Open Command Menu"</Button>
        <CommandDialog open=open title="Open Command Menu">
            <Command>
                <CommandInput placeholder="Type a command or search..." />
                <CommandList>
                    <CommandEmpty>"No results found."</CommandEmpty>
                    <CommandGroup heading="Suggestions">
                        <CommandItem><Icon d=CALENDAR /><span>"Calendar"</span></CommandItem>
                        <CommandItem><Icon d=SMILE /><span>"Search Emoji"</span></CommandItem>
                        <CommandItem><Icon d=CALCULATOR /><span>"Calculator"</span></CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="Settings">
                        <CommandItem><Icon d=USER /><span>"Profile"</span><CommandShortcut>"⌘P"</CommandShortcut></CommandItem>
                        <CommandItem><Icon d=CREDIT_CARD /><span>"Billing"</span><CommandShortcut>"⌘B"</CommandShortcut></CommandItem>
                        <CommandItem><Icon d=SETTINGS /><span>"Settings"</span><CommandShortcut>"⌘S"</CommandShortcut></CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}
// </command-dialog-with-icons-and-shortcuts>

// <command-popover-with-icons-and-shortcuts>
fn command_popover_with_icons_and_shortcuts() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"Open Command Menu"</PopoverTrigger>
            <PopoverContent class="w-72 max-w-full p-0" align=Align::Start>
                <Command>
                    <CommandInput placeholder="Type a command or search..." />
                    <CommandList>
                        <CommandEmpty>"No results found."</CommandEmpty>
                        <CommandGroup heading="Suggestions">
                            <CommandItem><Icon d=CALENDAR /><span>"Calendar"</span></CommandItem>
                            <CommandItem><Icon d=SMILE /><span>"Search Emoji"</span></CommandItem>
                            <CommandItem><Icon d=CALCULATOR /><span>"Calculator"</span></CommandItem>
                        </CommandGroup>
                        <CommandSeparator />
                        <CommandGroup heading="Settings">
                            <CommandItem><Icon d=USER /><span>"Profile"</span><CommandShortcut>"⌘P"</CommandShortcut></CommandItem>
                            <CommandItem><Icon d=CREDIT_CARD /><span>"Billing"</span><CommandShortcut>"⌘B"</CommandShortcut></CommandItem>
                            <CommandItem><Icon d=SETTINGS /><span>"Settings"</span><CommandShortcut>"⌘S"</CommandShortcut></CommandItem>
                        </CommandGroup>
                    </CommandList>
                </Command>
            </PopoverContent>
        </Popover>
    }
}
// </command-popover-with-icons-and-shortcuts>

// <command-with-separators>
fn command_with_separators() -> impl IntoView {
    view! {
        <Command class="w-full max-w-sm border border-border">
            <CommandInput placeholder="Search files..." />
            <CommandList>
                <CommandEmpty>"No files found."</CommandEmpty>
                <CommandGroup heading="Recent Files">
                    <CommandItem><Icon d=FILE_TEXT /><span>"Document.pdf"</span></CommandItem>
                    <CommandItem><Icon d=FILE_TEXT /><span>"Notes.txt"</span></CommandItem>
                </CommandGroup>
                <CommandSeparator />
                <CommandGroup heading="Folders">
                    <CommandItem><Icon d=FOLDER /><span>"Projects"</span></CommandItem>
                    <CommandItem><Icon d=FOLDER /><span>"Downloads"</span></CommandItem>
                </CommandGroup>
                <CommandSeparator />
                <CommandGroup heading="Media">
                    <CommandItem><Icon d=IMAGE /><span>"Photo.png"</span></CommandItem>
                    <CommandItem><Icon d=FILM /><span>"Video.mp4"</span></CommandItem>
                </CommandGroup>
            </CommandList>
        </Command>
    }
}
// </command-with-separators>

// <command-dialog-with-separators>
fn command_dialog_with_separators() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button variant=Variant::Outline on:click=move |_| open.set(true)>"Search Files"</Button>
        <CommandDialog open=open title="Search Files">
            <Command>
                <CommandInput placeholder="Search files..." />
                <CommandList>
                    <CommandEmpty>"No files found."</CommandEmpty>
                    <CommandGroup heading="Recent Files">
                        <CommandItem><Icon d=FILE_TEXT /><span>"Document.pdf"</span></CommandItem>
                        <CommandItem><Icon d=FILE_TEXT /><span>"Notes.txt"</span></CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="Folders">
                        <CommandItem><Icon d=FOLDER /><span>"Projects"</span></CommandItem>
                        <CommandItem><Icon d=FOLDER /><span>"Downloads"</span></CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="Media">
                        <CommandItem><Icon d=IMAGE /><span>"Photo.png"</span></CommandItem>
                        <CommandItem><Icon d=FILM /><span>"Video.mp4"</span></CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}
// </command-dialog-with-separators>

// <command-popover-with-separators>
fn command_popover_with_separators() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"Search Files"</PopoverTrigger>
            <PopoverContent class="w-72 max-w-full p-0" align=Align::Start>
                <Command>
                    <CommandInput placeholder="Search files..." />
                    <CommandList>
                        <CommandEmpty>"No files found."</CommandEmpty>
                        <CommandGroup heading="Recent Files">
                            <CommandItem><Icon d=FILE_TEXT /><span>"Document.pdf"</span></CommandItem>
                            <CommandItem><Icon d=FILE_TEXT /><span>"Notes.txt"</span></CommandItem>
                        </CommandGroup>
                        <CommandSeparator />
                        <CommandGroup heading="Folders">
                            <CommandItem><Icon d=FOLDER /><span>"Projects"</span></CommandItem>
                            <CommandItem><Icon d=FOLDER /><span>"Downloads"</span></CommandItem>
                        </CommandGroup>
                        <CommandSeparator />
                        <CommandGroup heading="Media">
                            <CommandItem><Icon d=IMAGE /><span>"Photo.png"</span></CommandItem>
                            <CommandItem><Icon d=FILM /><span>"Video.mp4"</span></CommandItem>
                        </CommandGroup>
                    </CommandList>
                </Command>
            </PopoverContent>
        </Popover>
    }
}
// </command-popover-with-separators>

// <command-with-status-indicators>
fn command_with_status_indicators() -> impl IntoView {
    view! {
        <Command class="w-full max-w-sm border border-border">
            <CommandInput placeholder="Search services..." />
            <CommandList>
                <CommandEmpty>"No services found."</CommandEmpty>
                <CommandGroup heading="Services">
                    {[("API Server", "Running", "bg-emerald-500"), ("Database", "Running", "bg-emerald-500"), ("Cache", "Warning", "bg-amber-500"), ("Worker", "Stopped", "bg-red-500")]
                        .map(|(name, state, dot)| view! {
                            <CommandItem value=name>
                                <span class=format!("size-2 shrink-0 rounded-full {dot}") aria-hidden="true"></span>
                                <span>{name}</span>
                                <span class="ms-auto text-xs text-muted-foreground">{state}</span>
                            </CommandItem>
                        })
                        .collect_view()}
                </CommandGroup>
            </CommandList>
        </Command>
    }
}
// </command-with-status-indicators>

// <command-dialog-with-status-indicators>
fn command_dialog_with_status_indicators() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button variant=Variant::Outline on:click=move |_| open.set(true)>"View Services"</Button>
        <CommandDialog open=open title="View Services">
            <Command>
                <CommandInput placeholder="Search services..." />
                <CommandList>
                    <CommandEmpty>"No services found."</CommandEmpty>
                    <CommandGroup heading="Services">
                        {[("API Server", "Running", "bg-emerald-500"), ("Database", "Running", "bg-emerald-500"), ("Cache", "Warning", "bg-amber-500"), ("Worker", "Stopped", "bg-red-500")]
                            .map(|(name, state, dot)| view! {
                                <CommandItem value=name>
                                    <span class=format!("size-2 shrink-0 rounded-full {dot}") aria-hidden="true"></span>
                                    <span>{name}</span>
                                    <span class="ms-auto text-xs text-muted-foreground">{state}</span>
                                </CommandItem>
                            })
                            .collect_view()}
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}
// </command-dialog-with-status-indicators>

// <command-popover-with-status-indicators>
fn command_popover_with_status_indicators() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"View Services"</PopoverTrigger>
            <PopoverContent class="w-72 max-w-full p-0" align=Align::Start>
                <Command>
                    <CommandInput placeholder="Search services..." />
                    <CommandList>
                        <CommandEmpty>"No services found."</CommandEmpty>
                        <CommandGroup heading="Services">
                            {[("API Server", "Running", "bg-emerald-500"), ("Database", "Running", "bg-emerald-500"), ("Cache", "Warning", "bg-amber-500"), ("Worker", "Stopped", "bg-red-500")]
                                .map(|(name, state, dot)| view! {
                                    <CommandItem value=name>
                                        <span class=format!("size-2 shrink-0 rounded-full {dot}") aria-hidden="true"></span>
                                        <span>{name}</span>
                                        <span class="ms-auto text-xs text-muted-foreground">{state}</span>
                                    </CommandItem>
                                })
                                .collect_view()}
                        </CommandGroup>
                    </CommandList>
                </Command>
            </PopoverContent>
        </Popover>
    }
}
// </command-popover-with-status-indicators>

// <simple-command-menu>
fn simple_command_menu() -> impl IntoView {
    view! {
        <Command class="w-full max-w-sm border border-border">
            <CommandInput placeholder="Type a command or search..." />
            <CommandList>
                <CommandEmpty>"No results found."</CommandEmpty>
                <CommandGroup heading="Suggestions">
                    <CommandItem>"Calendar"</CommandItem>
                    <CommandItem>"Search Emoji"</CommandItem>
                    <CommandItem>"Calculator"</CommandItem>
                </CommandGroup>
            </CommandList>
        </Command>
    }
}
// </simple-command-menu>

// <simple-command-dialog>
fn simple_command_dialog() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button variant=Variant::Outline on:click=move |_| open.set(true)>"Open Command Menu"</Button>
        <CommandDialog open=open title="Open Command Menu">
            <Command>
                <CommandInput placeholder="Type a command or search..." />
                <CommandList>
                    <CommandEmpty>"No results found."</CommandEmpty>
                    <CommandGroup heading="Suggestions">
                        <CommandItem>"Calendar"</CommandItem>
                        <CommandItem>"Search Emoji"</CommandItem>
                        <CommandItem>"Calculator"</CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}
// </simple-command-dialog>

// <simple-command-popover>
fn simple_command_popover() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"Open Command Menu"</PopoverTrigger>
            <PopoverContent class="w-72 max-w-full p-0" align=Align::Start>
                <Command>
                    <CommandInput placeholder="Type a command or search..." />
                    <CommandList>
                        <CommandEmpty>"No results found."</CommandEmpty>
                        <CommandGroup heading="Suggestions">
                            <CommandItem>"Calendar"</CommandItem>
                            <CommandItem>"Search Emoji"</CommandItem>
                            <CommandItem>"Calculator"</CommandItem>
                        </CommandGroup>
                    </CommandList>
                </Command>
            </PopoverContent>
        </Popover>
    }
}
// </simple-command-popover>
