use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::*;
use crate::site::Doc;
use crate::ui::alert_dialog::*;
use crate::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::ui::button::*;
use crate::ui::dropdown_menu::*;
use crate::ui::popover::{Align, Side};
use crate::ui::select::Select;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "dropdown-menu",
    group: "Menus",
    title: "Dropdown Menu",
    icon: crate::icons::NAV_LINES,
    summary: "A button opens a list of actions, with submenus, checkbox and radio rows, and shortcut hints.",
    intro: "A dropdown menu is a list of actions that opens from a button: the ellipsis at the end of a table row, the avatar in an app header, a More button in a toolbar. Choosing an item runs it and closes the list. Rows can also open a submenu, or carry a checkbox or radio mark for a view setting. For a value that a form submits, use a Select. A menu that opens with a right-click on an area of the page is a Context Menu.",
    file: "src/ui/dropdown_menu.rs",
    source: include_str!("../ui/dropdown_menu.rs"),
    depends: &["button", "dialog", "popover"],
    extra_files: &[("src/ui/overlay_motion.css", include_str!("../ui/overlay_motion.css"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::dropdown_menu::*;

view! {
    <DropdownMenu>
        <DropdownMenuTrigger>"Open"</DropdownMenuTrigger>
        <DropdownMenuContent class="w-40">
            <DropdownMenuGroup>
                <DropdownMenuGroupLabel>"My Account"</DropdownMenuGroupLabel>
                <DropdownMenuItem>"Profile"<DropdownMenuShortcut>"⇧⌘P"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem>"Billing"</DropdownMenuItem>
            </DropdownMenuGroup>
            <DropdownMenuSeparator />
            <DropdownMenuItem on:click=|_| log_out()>"Log out"</DropdownMenuItem>
        </DropdownMenuContent>
    </DropdownMenu>
}"#,
    a11y: "The trigger is a button with `aria-haspopup=\"menu\"` and `aria-expanded`, and the list has `role=\"menu\"`. Focus moves onto each item in turn, typing a letter jumps to the next item that starts with it, and checkbox and radio rows report `aria-checked`. Choosing an item or pressing Escape returns focus to the trigger. Give an icon-only trigger an `attr:aria-label`, as the ellipsis in the Actions demo has.",
    keys: &[
        ("Space", "When focus is on the trigger, opens the menu. On an item, chooses it and closes the menu, while a checkbox or radio item toggles and the menu stays open."),
        ("Enter", "When focus is on the trigger, opens the menu. On an item, chooses it and closes the menu, while a checkbox or radio item toggles and the menu stays open."),
        ("ArrowDown", "When focus is on the trigger, opens the menu. In the menu, moves focus to the next item, and from the last one back to the first."),
        ("ArrowUp", "When focus is on the trigger, opens the menu. In the menu, moves focus to the previous item, and from the first one to the last."),
        ("ArrowRight", "On a submenu trigger, opens the submenu and moves focus into it. In right-to-left text, closes the submenu instead."),
        ("ArrowLeft", "In a submenu, closes it and moves focus back to its trigger. In right-to-left text, opens a submenu instead."),
        ("Home", "Moves focus to the first item."),
        ("End", "Moves focus to the last item."),
        ("Esc", "Closes the menu, or only the submenu that has focus, and moves focus back to the trigger that opened it."),
    ],
    demos: &[
        ("animated", "Animated", "The panel grows from its trigger. Labels and items enter in sequence. Import `overlay_motion.css` when using the variant in your app."),
        ("basic", "Basic", "Profile, Billing and Settings under a My Account label, then a separator, GitHub, Support and a disabled API row. Start here for a short account menu. The label names the group but isn't an item, so it can't be chosen and the arrow keys pass over it, while the disabled row stays in view for something people can't use yet."),
        ("submenu", "Submenu", "Invite users opens a second panel with Email and Message, and More options inside it opens a third with Calendly, Slack and Webhook. Reach for a submenu when a few related actions would crowd the first list. Keep to two levels where you can, since every extra panel is one more hover path to hold and one more key press back out."),
        ("shortcuts", "Shortcuts", "Profile, Billing, Settings and Log out each end in a key hint, such as ⇧⌘P. `DropdownMenuShortcut` is a styled span: it prints the hint and listens for nothing. Bind the keys yourself at the page level, where they work while the menu is closed, and only show a hint for a shortcut that exists."),
        ("icons", "Icons", "A person, a card and a gear in front of Profile, Billing and Settings, and a destructive Log out below a separator. Icons are hidden from screen readers, because the label already names the action. Add icons to a menu people open often, where a familiar picture is quicker to find than a word."),
        ("checkboxes", "Checkboxes", "An Appearance group where Status Bar starts checked, Activity Bar is disabled and Panel starts off. Each row is its own on or off view setting, held in a signal outside the menu so the marks are still there the next time it opens. When only one row may be on at a time, use a radio group instead."),
        ("checkboxes_icons", "Checkboxes icons", "A Notifications button opens email, SMS and push channels, each with its own icon, and email and push start on. Here the icons earn their place: three channels with similar labels are easier to tell apart at a glance in a narrow menu. The check mark sits at the end of the row, so it never competes with the icon at the start."),
        ("radio_group", "Radio group", "Panel Position offers Top, Bottom and Right, with Bottom chosen. Exactly one row is marked, and choosing another moves the mark, so the menu reads as a setting rather than a list of commands. Hold the chosen value in a signal and start from a real default, since an empty radio group looks unfinished."),
        ("radio_icons", "Radio icons", "A Payment Method button opens Credit Card, PayPal and Bank Transfer, each with an icon, and Credit Card chosen. Use it when the options are a familiar set of brands or kinds that people recognize by their picture. The words still name each option."),
        ("destructive", "Destructive", "Edit and Share, then Delete below a separator with `variant` set to `Destructive`, which colors the row as a warning. The variant changes the color and nothing else: it doesn't ask for confirmation. When the action can't be undone, open a confirmation from the item, as the Actions demo does, and keep the dangerous row last."),
        ("avatar", "Avatar", "A round avatar opens Account, Billing, Notifications and Sign Out. Initials appear while the image loads or if it fails."),
        ("complex", "Complex", "File, View and Account sections in one menu, with shortcut hints, submenus two levels deep, view checkboxes, a theme radio group and a destructive Sign Out. Read it as a reference for how the parts combine rather than a menu to ship. A list this long hides what people came for, and an app's main commands belong in a Menubar."),
        ("placement", "Placement", "An end-aligned menu positioned above its trigger. If it runs out of room it flips, and the list scrolls to keep its commands reachable."),
        ("actions", "Actions", "An ellipsis button on a Project Alpha row, labelled Actions for Project Alpha, opens Edit, Duplicate and Delete. Each item runs its own `on:click`. Edit and Duplicate write the result into a live region under the row, and Delete opens an alert dialog first. Copy this for row actions in a table or list."),
        ("rtl", "RTL", "Arabic or Hebrew labels from an account submenu through view checkboxes, a position radio group and a log out, with `dir` set to `rtl` around the menu. The panels take the direction from the page, so the submenus open to the left, ArrowLeft opens them, and the text and chevrons turn around. Use it on Arabic or Hebrew pages."),
    ],
    demo_source: include_str!("dropdown_menu.rs"),
    render,
    api: &[
        ("DropdownMenu", &[("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that.")]),
        (
            "DropdownMenuTrigger",
            &[
                ("variant", "Variant", "Variant::Outline", "Any `Button` variant."),
                ("size", "Size", "Size::Md", "Any `Button` size."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "DropdownMenuContent",
            &[
                ("side", "Side", "Bottom", "`Top`, `Bottom`, `Left`, `Right`, `InlineStart` or `InlineEnd`. It flips when there is no room."),
                ("align", "Align", "Align::Start", "`Start`, `Center` or `End`: which edge of the trigger it lines up with."),
                ("class", "String", "\"\"", "Extra classes; a width such as `w-40` replaces the trigger's width."),
            ],
        ),
        (
            "DropdownMenuItem",
            &[
                ("variant", "ItemVariant", "Default", "`Destructive` colors the row as a warning."),
                ("disabled", "bool", "false", "Shown dimmed; it can't be chosen and the arrow keys skip it."),
                ("inset", "bool", "false", "Indents the label to line up with rows that have an icon or a check."),
                ("class", "String", "\"\"", "Extra classes. Add `on:click` for what it does."),
            ],
        ),
        (
            "DropdownMenuCheckboxItem",
            &[
                ("checked", "Option<RwSignal<bool>>", "None", "Whether it is checked, when you keep that."),
                ("default_checked", "bool", "false", "Whether it starts checked, when you don't keep `checked`."),
                ("disabled", "bool", "false", "Shown dimmed; it can't be toggled."),
                ("inset", "bool", "false", "Indents the label."),
            ],
        ),
        ("DropdownMenuRadioGroup", &[("value", "RwSignal<String>", "required", "The chosen row's value.")]),
        (
            "DropdownMenuRadioItem",
            &[
                ("value", "String", "required", "What the group's `value` becomes when it is chosen."),
                ("disabled", "bool", "false", "Shown dimmed; it can't be chosen."),
                ("inset", "bool", "false", "Indents the label."),
            ],
        ),
        ("DropdownMenuGroup", &[("children", "Children", "required", "Rows that belong together, named by a GroupLabel inside.")]),
        ("DropdownMenuGroupLabel", &[("inset", "bool", "false", "Indents the label."), ("class", "String", "\"\"", "Extra classes.")]),
        ("DropdownMenuSub", &[("children", "Children", "required", "A SubTrigger and its SubContent.")]),
        ("DropdownMenuSubTrigger", &[("inset", "bool", "false", "Indents the label."), ("class", "String", "\"\"", "Extra classes.")]),
        (
            "DropdownMenuSubContent",
            &[
                ("side", "Side", "InlineEnd", "Which side of its row the submenu opens on."),
                ("align", "Align", "Align::Start", "Which edge of its row it lines up with."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("DropdownMenuSeparator", &[("class", "String", "\"\"", "Extra classes.")]),
        ("DropdownMenuShortcut", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, animated, basic, submenu, shortcuts, icons, checkboxes, checkboxes_icons, radio_group, radio_icons, destructive, avatar, complex, placement, actions, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class="mt-8 self-start">"Open"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-40 max-w-full">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"My Account"</DropdownMenuGroupLabel>
                    <DropdownMenuItem>"Profile"<DropdownMenuShortcut>"⇧⌘P"</DropdownMenuShortcut></DropdownMenuItem>
                    <DropdownMenuItem>"Billing"<DropdownMenuShortcut>"⌘B"</DropdownMenuShortcut></DropdownMenuItem>
                    <DropdownMenuItem>"Settings"<DropdownMenuShortcut>"⌘S"</DropdownMenuShortcut></DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>"Team"</DropdownMenuItem>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger>"Invite users"</DropdownMenuSubTrigger>
                        <DropdownMenuSubContent>
                            <DropdownMenuItem>"Email"</DropdownMenuItem>
                            <DropdownMenuItem>"Message"</DropdownMenuItem>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem>"More..."</DropdownMenuItem>
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                    <DropdownMenuItem>"New Team"<DropdownMenuShortcut>"⌘+T"</DropdownMenuShortcut></DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>"GitHub"</DropdownMenuItem>
                    <DropdownMenuItem>"Support"</DropdownMenuItem>
                    <DropdownMenuItem disabled=true>"API"</DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>"Log out"<DropdownMenuShortcut>"⇧⌘Q"</DropdownMenuShortcut></DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    let density = RwSignal::new("comfortable".to_string());
    let animation = RwSignal::new(MenuCheckAnimation::Draw);
    view! {
        <div class="flex max-w-full flex-col items-center gap-3">
            <div class="flex flex-wrap items-center justify-center gap-2">
                <label for="dropdown-menu-check-animation" class="text-sm font-medium">"Check animation"</label>
                <Select id="dropdown-menu-check-animation" label="Check animation" class="min-w-20"
                    on_change=move |value: String| animation.set(if value == "pop" { MenuCheckAnimation::Pop } else { MenuCheckAnimation::Draw })>
                    <option value="draw">"Draw"</option>
                    <option value="pop">"Pop"</option>
                </Select>
            </div>
            <DropdownMenu animated=true check_animation=animation>
            <DropdownMenuTrigger>"Project actions"</DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuItem>"Rename"</DropdownMenuItem>
                <DropdownMenuItem>"Duplicate"</DropdownMenuItem>
                <DropdownMenuSub>
                    <DropdownMenuSubTrigger>"Share"</DropdownMenuSubTrigger>
                    <DropdownMenuSubContent>
                        <DropdownMenuItem>"Copy link"</DropdownMenuItem>
                        <DropdownMenuItem>"Invite a teammate"</DropdownMenuItem>
                    </DropdownMenuSubContent>
                </DropdownMenuSub>
                <DropdownMenuSeparator />
                <DropdownMenuCheckboxItem>"Pin to sidebar"</DropdownMenuCheckboxItem>
                <DropdownMenuRadioGroup value=density>
                    <DropdownMenuRadioItem value="comfortable">"Comfortable"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="compact">"Compact"</DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
// </animated>

// <basic>
fn basic() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class="mt-8 self-start">"Open"</DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"My Account"</DropdownMenuGroupLabel>
                    <DropdownMenuItem>"Profile"</DropdownMenuItem>
                    <DropdownMenuItem>"Billing"</DropdownMenuItem>
                    <DropdownMenuItem>"Settings"</DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem>"GitHub"</DropdownMenuItem>
                <DropdownMenuItem>"Support"</DropdownMenuItem>
                <DropdownMenuItem disabled=true>"API"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </basic>

// <submenu>
fn submenu() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class="mt-8 self-start">"Open"</DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuGroup>
                    <DropdownMenuItem>"Team"</DropdownMenuItem>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger>"Invite users"</DropdownMenuSubTrigger>
                        <DropdownMenuSubContent>
                            <DropdownMenuItem>"Email"</DropdownMenuItem>
                            <DropdownMenuItem>"Message"</DropdownMenuItem>
                            <DropdownMenuSub>
                                <DropdownMenuSubTrigger>"More options"</DropdownMenuSubTrigger>
                                <DropdownMenuSubContent>
                                    <DropdownMenuItem>"Calendly"</DropdownMenuItem>
                                    <DropdownMenuItem>"Slack"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem>"Webhook"</DropdownMenuItem>
                                </DropdownMenuSubContent>
                            </DropdownMenuSub>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem>"Advanced..."</DropdownMenuItem>
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                    <DropdownMenuItem>"New Team"<DropdownMenuShortcut>"⌘+T"</DropdownMenuShortcut></DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </submenu>

// <shortcuts>
fn shortcuts() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class="mt-8 self-start">"Open"</DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"My Account"</DropdownMenuGroupLabel>
                    <DropdownMenuItem>"Profile"<DropdownMenuShortcut>"⇧⌘P"</DropdownMenuShortcut></DropdownMenuItem>
                    <DropdownMenuItem>"Billing"<DropdownMenuShortcut>"⌘B"</DropdownMenuShortcut></DropdownMenuItem>
                    <DropdownMenuItem>"Settings"<DropdownMenuShortcut>"⌘S"</DropdownMenuShortcut></DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem>"Log out"<DropdownMenuShortcut>"⇧⌘Q"</DropdownMenuShortcut></DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </shortcuts>

// <icons>
fn icons() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class="mt-8 self-start">"Open"</DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuItem><Icon d=USER />"Profile"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=CREDIT_CARD />"Billing"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=SETTINGS />"Settings"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=ItemVariant::Destructive><Icon d=LOG_OUT />"Log out"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </icons>

// <checkboxes>
fn checkboxes() -> impl IntoView {
    let status_bar = RwSignal::new(true);
    let activity_bar = RwSignal::new(false);
    let panel = RwSignal::new(false);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class="mt-8 self-start">"Open"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-40 max-w-full">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Appearance"</DropdownMenuGroupLabel>
                    <DropdownMenuCheckboxItem checked=status_bar>"Status Bar"</DropdownMenuCheckboxItem>
                    <DropdownMenuCheckboxItem checked=activity_bar disabled=true>"Activity Bar"</DropdownMenuCheckboxItem>
                    <DropdownMenuCheckboxItem checked=panel>"Panel"</DropdownMenuCheckboxItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </checkboxes>

// <checkboxes_icons>
fn checkboxes_icons() -> impl IntoView {
    let email = RwSignal::new(true);
    let sms = RwSignal::new(false);
    let push = RwSignal::new(true);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class="mt-8 self-start">"Notifications"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-48 max-w-full">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Notification Preferences"</DropdownMenuGroupLabel>
                    <DropdownMenuCheckboxItem checked=email><Icon d=MAIL />"Email notifications"</DropdownMenuCheckboxItem>
                    <DropdownMenuCheckboxItem checked=sms><Icon d=MESSAGE_SQUARE />"SMS notifications"</DropdownMenuCheckboxItem>
                    <DropdownMenuCheckboxItem checked=push><Icon d=BELL />"Push notifications"</DropdownMenuCheckboxItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </checkboxes_icons>

// <radio_group>
fn radio_group() -> impl IntoView {
    let position = RwSignal::new("bottom".to_string());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class="mt-8 self-start">"Open"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-32 max-w-full">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Panel Position"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioGroup value=position>
                        <DropdownMenuRadioItem value="top">"Top"</DropdownMenuRadioItem>
                        <DropdownMenuRadioItem value="bottom">"Bottom"</DropdownMenuRadioItem>
                        <DropdownMenuRadioItem value="right">"Right"</DropdownMenuRadioItem>
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </radio_group>

// <radio_icons>
fn radio_icons() -> impl IntoView {
    let method = RwSignal::new("card".to_string());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class="mt-8 self-start">"Payment Method"</DropdownMenuTrigger>
            <DropdownMenuContent class="min-w-56 max-w-full">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Select Payment Method"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioGroup value=method>
                        <DropdownMenuRadioItem value="card"><Icon d=CREDIT_CARD />"Credit Card"</DropdownMenuRadioItem>
                        <DropdownMenuRadioItem value="paypal"><Icon d=WALLET />"PayPal"</DropdownMenuRadioItem>
                        <DropdownMenuRadioItem value="bank"><Icon d=BUILDING />"Bank Transfer"</DropdownMenuRadioItem>
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </radio_icons>

// <destructive>
fn destructive() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class="mt-8 self-start">"Actions"</DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuGroup>
                    <DropdownMenuItem><Icon d=PENCIL />"Edit"</DropdownMenuItem>
                    <DropdownMenuItem><Icon d=SHARE />"Share"</DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem variant=ItemVariant::Destructive><Icon d=TRASH />"Delete"</DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </destructive>

// <avatar>
fn avatar() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger variant=Variant::Ghost size=Size::Icon class="mt-8 self-start rounded-full" attr:aria-label="Account menu">
                <Avatar>
                    <AvatarImage src="https://github.com/shadcn.png" alt="" width=32 height=32 />
                    <AvatarFallback>"SC"</AvatarFallback>
                </Avatar>
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End>
                <DropdownMenuGroup>
                    <DropdownMenuItem><Icon d=BADGE_CHECK />"Account"</DropdownMenuItem>
                    <DropdownMenuItem><Icon d=CREDIT_CARD />"Billing"</DropdownMenuItem>
                    <DropdownMenuItem><Icon d=BELL />"Notifications"</DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem><Icon d=LOG_OUT />"Sign Out"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </avatar>

// <complex>
fn complex() -> impl IntoView {
    let sidebar = RwSignal::new(true);
    let status_bar = RwSignal::new(false);
    let push = RwSignal::new(true);
    let email = RwSignal::new(true);
    let theme = RwSignal::new("light".to_string());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class="mt-8 self-start">"Complex DropdownMenu"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-44 max-w-full">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"File"</DropdownMenuGroupLabel>
                    <DropdownMenuItem><Icon d=FILE />"New File"<DropdownMenuShortcut>"⌘N"</DropdownMenuShortcut></DropdownMenuItem>
                    <DropdownMenuItem><Icon d=FOLDER />"New Folder"<DropdownMenuShortcut>"⇧⌘N"</DropdownMenuShortcut></DropdownMenuItem>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger><Icon d=FOLDER_OPEN />"Open Recent"</DropdownMenuSubTrigger>
                        <DropdownMenuSubContent>
                            <DropdownMenuGroup>
                                <DropdownMenuGroupLabel>"Recent Projects"</DropdownMenuGroupLabel>
                                <DropdownMenuItem><Icon d=FILE_CODE />"Project Alpha"</DropdownMenuItem>
                                <DropdownMenuItem><Icon d=FILE_CODE />"Project Beta"</DropdownMenuItem>
                                <DropdownMenuSub>
                                    <DropdownMenuSubTrigger><Icon d=ELLIPSIS />"More Projects"</DropdownMenuSubTrigger>
                                    <DropdownMenuSubContent>
                                        <DropdownMenuItem><Icon d=FILE_CODE />"Project Gamma"</DropdownMenuItem>
                                        <DropdownMenuItem><Icon d=FILE_CODE />"Project Delta"</DropdownMenuItem>
                                    </DropdownMenuSubContent>
                                </DropdownMenuSub>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem><Icon d=FOLDER_SEARCH />"Browse..."</DropdownMenuItem>
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem><Icon d=SAVE />"Save"<DropdownMenuShortcut>"⌘S"</DropdownMenuShortcut></DropdownMenuItem>
                    <DropdownMenuItem><Icon d=DOWNLOAD />"Export"<DropdownMenuShortcut>"⇧⌘E"</DropdownMenuShortcut></DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"View"</DropdownMenuGroupLabel>
                    <DropdownMenuCheckboxItem checked=sidebar><Icon d=EYE />"Show Sidebar"</DropdownMenuCheckboxItem>
                    <DropdownMenuCheckboxItem checked=status_bar><Icon d=LAYOUT />"Show Status Bar"</DropdownMenuCheckboxItem>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger><Icon d=PALETTE />"Theme"</DropdownMenuSubTrigger>
                        <DropdownMenuSubContent>
                            <DropdownMenuGroup>
                                <DropdownMenuGroupLabel>"Appearance"</DropdownMenuGroupLabel>
                                <DropdownMenuRadioGroup value=theme>
                                    <DropdownMenuRadioItem value="light"><Icon d=SUN />"Light"</DropdownMenuRadioItem>
                                    <DropdownMenuRadioItem value="dark"><Icon d=MOON />"Dark"</DropdownMenuRadioItem>
                                    <DropdownMenuRadioItem value="system"><Icon d=MONITOR />"System"</DropdownMenuRadioItem>
                                </DropdownMenuRadioGroup>
                            </DropdownMenuGroup>
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Account"</DropdownMenuGroupLabel>
                    <DropdownMenuItem><Icon d=USER />"Profile"<DropdownMenuShortcut>"⇧⌘P"</DropdownMenuShortcut></DropdownMenuItem>
                    <DropdownMenuItem><Icon d=CREDIT_CARD />"Billing"</DropdownMenuItem>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger><Icon d=SETTINGS />"Settings"</DropdownMenuSubTrigger>
                        <DropdownMenuSubContent>
                            <DropdownMenuGroup>
                                <DropdownMenuGroupLabel>"Preferences"</DropdownMenuGroupLabel>
                                <DropdownMenuItem><Icon d=KEYBOARD />"Keyboard Shortcuts"</DropdownMenuItem>
                                <DropdownMenuItem><Icon d=LANGUAGES />"Language"</DropdownMenuItem>
                                <DropdownMenuSub>
                                    <DropdownMenuSubTrigger><Icon d=BELL />"Notifications"</DropdownMenuSubTrigger>
                                    <DropdownMenuSubContent>
                                        <DropdownMenuGroup>
                                            <DropdownMenuGroupLabel>"Notification Types"</DropdownMenuGroupLabel>
                                            <DropdownMenuCheckboxItem checked=push><Icon d=BELL />"Push Notifications"</DropdownMenuCheckboxItem>
                                            <DropdownMenuCheckboxItem checked=email><Icon d=MAIL />"Email Notifications"</DropdownMenuCheckboxItem>
                                        </DropdownMenuGroup>
                                    </DropdownMenuSubContent>
                                </DropdownMenuSub>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem><Icon d=SHIELD />"Privacy & Security"</DropdownMenuItem>
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem><Icon d=CIRCLE_HELP />"Help & Support"</DropdownMenuItem>
                    <DropdownMenuItem><Icon d=FILE_TEXT />"Documentation"</DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=ItemVariant::Destructive>
                    <Icon d=LOG_OUT />"Sign Out"<DropdownMenuShortcut>"⇧⌘Q"</DropdownMenuShortcut>
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </complex>

// <placement>
fn placement() -> impl IntoView {
    let current = RwSignal::new("No view selected");
    let views = [
        "Active projects",
        "Assigned to me",
        "Waiting for review",
        "Ready for launch",
        "Recently updated",
        "Upcoming deadlines",
        "Archived projects",
        "All projects",
    ];
    view! {
        <div class="flex w-full max-w-sm flex-wrap items-center justify-between gap-2 rounded-lg border p-3">
            <output class="text-sm text-muted-foreground">{current}</output>
            <DropdownMenu>
                <DropdownMenuTrigger>"Switch view"</DropdownMenuTrigger>
                <DropdownMenuContent side=Side::Top align=Align::End class="w-56">
                    <DropdownMenuGroup>
                        <DropdownMenuGroupLabel>"Project views"</DropdownMenuGroupLabel>
                        {views.map(|label| view! {
                            <DropdownMenuItem on:click=move |_| current.set(label)>{label}</DropdownMenuItem>
                        }).collect_view()}
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
// </placement>

// <actions>
fn actions() -> impl IntoView {
    let last = RwSignal::new("None yet");
    let confirming = RwSignal::new(false);
    view! {
        <div class="flex w-full max-w-sm flex-col gap-3">
            <div class="flex items-center justify-between rounded-lg border border-border px-4 py-3">
                <span class="text-sm font-medium">"Project Alpha"</span>
                <DropdownMenu>
                    <DropdownMenuTrigger variant=Variant::Ghost size=Size::IconSm attr:aria-label="Actions for Project Alpha">
                        <Icon d=ELLIPSIS />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent>
                        <DropdownMenuItem on:click=move |_| last.set("Edit")><Icon d=PENCIL />"Edit"</DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| last.set("Duplicate")><Icon d=COPY />"Duplicate"</DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem variant=ItemVariant::Destructive on:click=move |_| confirming.set(true)>
                            <Icon d=TRASH />"Delete"
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </div>
            <p aria-live="polite" class="text-sm text-muted-foreground">
                "Last action: "<span class="font-medium text-foreground">{move || last.get()}</span>
            </p>
            <AlertDialog open=confirming>
                <AlertDialogContent size=AlertDialogSize::Sm>
                    <AlertDialogHeader>
                        <AlertDialogTitle>"Delete Project Alpha?"</AlertDialogTitle>
                        <AlertDialogDescription>"The project and its files are removed for everyone."</AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                        <AlertDialogAction variant=Variant::Destructive on_click=move || last.set("Delete")>
                            "Delete"
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </div>
    }
}
// </actions>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let status_bar = RwSignal::new(true);
    let activity_bar = RwSignal::new(false);
    let panel = RwSignal::new(false);
    let position = RwSignal::new("bottom".to_string());
    view! {
        <div dir="rtl" lang=lang.code()>
            <DropdownMenu>
                <DropdownMenuTrigger class="mt-8 self-start">{lang.text("افتح القائمة", "פתיחת התפריט")}</DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-36 max-w-full">
                    <DropdownMenuGroup>
                        <DropdownMenuSub>
                            <DropdownMenuSubTrigger>{lang.text("الحساب", "חשבון")}</DropdownMenuSubTrigger>
                            <DropdownMenuSubContent>
                                <DropdownMenuItem><Icon d=USER />{lang.text("الملف الشخصي", "פרופיל")}</DropdownMenuItem>
                                <DropdownMenuItem><Icon d=CREDIT_CARD />{lang.text("الفوترة", "חיוב")}</DropdownMenuItem>
                                <DropdownMenuItem><Icon d=SETTINGS />{lang.text("الإعدادات", "הגדרות")}</DropdownMenuItem>
                            </DropdownMenuSubContent>
                        </DropdownMenuSub>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuGroupLabel>{lang.text("الفريق", "צוות")}</DropdownMenuGroupLabel>
                        <DropdownMenuItem>{lang.text("الفريق", "צוות")}</DropdownMenuItem>
                        <DropdownMenuSub>
                            <DropdownMenuSubTrigger>{lang.text("دعوة المستخدمين", "הזמנת משתמשים")}</DropdownMenuSubTrigger>
                            <DropdownMenuSubContent>
                                <DropdownMenuItem>{lang.text("البريد الإلكتروني", "דוא״ל")}</DropdownMenuItem>
                                <DropdownMenuItem>{lang.text("رسالة", "הודעה")}</DropdownMenuItem>
                                <DropdownMenuSub>
                                    <DropdownMenuSubTrigger>{lang.text("المزيد", "אפשרויות נוספות")}</DropdownMenuSubTrigger>
                                    <DropdownMenuSubContent>
                                        <DropdownMenuItem>{lang.text("تقويم", "לוח שנה")}</DropdownMenuItem>
                                        <DropdownMenuItem>{lang.text("دردشة", "צ׳אט")}</DropdownMenuItem>
                                        <DropdownMenuSeparator />
                                        <DropdownMenuItem>{lang.text("خطاف ويب", "התראת ווב")}</DropdownMenuItem>
                                    </DropdownMenuSubContent>
                                </DropdownMenuSub>
                                <DropdownMenuSeparator />
                                <DropdownMenuItem>{lang.text("متقدم...", "אפשרויות מתקדמות…")}</DropdownMenuItem>
                            </DropdownMenuSubContent>
                        </DropdownMenuSub>
                        <DropdownMenuItem>{lang.text("فريق جديد", "צוות חדש")}<DropdownMenuShortcut><bdi dir="ltr">"⌘+T"</bdi></DropdownMenuShortcut></DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuGroupLabel>{lang.text("عرض", "תצוגה")}</DropdownMenuGroupLabel>
                        <DropdownMenuCheckboxItem checked=status_bar>{lang.text("شريط الحالة", "שורת מצב")}</DropdownMenuCheckboxItem>
                        <DropdownMenuCheckboxItem checked=activity_bar>{lang.text("شريط النشاط", "סרגל פעילות")}</DropdownMenuCheckboxItem>
                        <DropdownMenuCheckboxItem checked=panel>{lang.text("اللوحة", "חלונית")}</DropdownMenuCheckboxItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuGroupLabel>{lang.text("الموضع", "מיקום")}</DropdownMenuGroupLabel>
                        <DropdownMenuRadioGroup value=position>
                            <DropdownMenuRadioItem value="top">{lang.text("أعلى", "למעלה")}</DropdownMenuRadioItem>
                            <DropdownMenuRadioItem value="bottom">{lang.text("أسفل", "למטה")}</DropdownMenuRadioItem>
                            <DropdownMenuRadioItem value="right">{lang.text("يمين", "ימין")}</DropdownMenuRadioItem>
                            <DropdownMenuRadioItem value="left">{lang.text("يسار", "שמאל")}</DropdownMenuRadioItem>
                        </DropdownMenuRadioGroup>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant=ItemVariant::Destructive>{lang.text("تسجيل الخروج", "יציאה מהחשבון")}</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
// </rtl>
