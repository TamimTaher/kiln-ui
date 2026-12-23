//! Examples of Drawer: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BELL, CALENDAR, CHART_COLUMN, CHEVRON_DOWN, CIRCLE_HELP, DOWNLOAD, ELLIPSIS, FILE, FILE_PLUS, FILE_TEXT, FILTER, FOLDER, FOLDER_OPEN, HOUSE, LAYOUT_DASHBOARD, MAP_PIN, MENU, PACKAGE, SEARCH, SETTINGS, SHARE, SHOPPING_BAG, TRIANGLE_ALERT, UPLOAD, USER, USERS, X};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::ui::drawer::{Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger, SnapPoint, SwipeDirection};
use crate::ui::field::{Field, FieldGroup, FieldLabel, FieldLegend, FieldOrientation, FieldSet, LegendVariant};
use crate::ui::input::Input;
use crate::ui::kbd::Kbd;
use crate::ui::slider::Slider;
use crate::ui::switch::Switch;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "drawer",
    title: "Drawer",
    summary: "Panels that slide in from an edge: a form or details from the bottom, navigation from the left, filters, a cart and settings from the right, and a search or a banner from the top.",
    examples: &[
        ("bottom-drawer-event-details", "Bottom Drawer Event Details", "Bottom", "An event's details from the bottom: what kind it is, when, where, how many are coming, and a button to register."),
        ("bottom-drawer-no-scale-background", "Bottom Drawer No Scale Background", "Bottom", "A plain bottom drawer. The page behind stays as it is and only dims; nothing shrinks back."),
        ("bottom-drawer-with-form", "Bottom Drawer with Form", "Bottom", "A short form from the bottom: three fields, a button to save and one to cancel."),
        ("bottom-drawer-with-snap-points", "Bottom Drawer with Snap Points", "Bottom", "A bottom drawer that rests at three heights. Drag it and it settles on the nearest."),
        ("left-drawer-file-explorer", "Left Drawer File Explorer", "Left", "A file tree from the left. Folders open and close; Projects starts open."),
        ("left-drawer-navigation-menu", "Left Drawer Navigation Menu", "Left", "A site's navigation from the left: five links, each an icon and a word."),
        ("left-drawer-with-nested-items", "Left Drawer with Nested Items", "Left", "A menu where two rows open to show what is under them and two are plain links."),
        ("left-drawer-with-search", "Left Drawer with Search", "Left", "A search field at the top of the menu, then the main links, then a group for settings."),
        ("drawer-nested-bottom-drawers", "Nested Bottom Drawers", "Bottom", "A drawer with a button that opens a second drawer on top of it. Closing the second returns to the first."),
        ("right-drawer-filter-panel", "Right Drawer Filter Panel", "Right", "Filters from the right: categories to tick, a price range to drag, a minimum rating, and Apply beside Reset."),
        ("right-drawer-notifications", "Right Drawer Notifications", "Right", "A bell with a count that opens the unread notifications, with one button to mark them all read."),
        ("right-drawer-settings-panel", "Right Drawer Settings Panel", "Right", "Settings from the right: switches for notifications and privacy, with Save Changes and Cancel."),
        ("right-drawer-shopping-cart", "Right Drawer Shopping Cart", "Right", "A cart from the right: three items with their prices, the total, Checkout and a way back to the shop."),
        ("scrollable-bottom-drawer", "Scrollable Bottom Drawer", "Bottom", "Long terms in a bottom drawer. The paragraphs scroll in the middle while the title and the buttons stay in place."),
        ("simple-bottom-drawer", "Simple Bottom Drawer", "Bottom", "The plain bottom drawer: a title, a description, a line of text and two buttons."),
        ("simple-left-drawer", "Simple Left Drawer", "Left", "A menu button that opens a drawer from the left with a title, a line and a Close button."),
        ("simple-right-drawer", "Simple Right Drawer", "Right", "The plain right drawer: a title, a description, a line of text and two buttons."),
        ("simple-top-drawer", "Simple Top Drawer", "Top", "A drawer that slides down from the top edge, with a title, a line and a Close button."),
        ("top-drawer-command-bar", "Top Drawer Command Bar", "Top", "A command bar from the top: a search field and four commands with their shortcuts."),
        ("top-drawer-notification-banner", "Top Drawer Notification Banner", "Top", "A banner from the top about an update: an icon, what is new, a button to act and one to dismiss."),
        ("top-drawer-quick-actions", "Top Drawer Quick Actions", "Top", "Six actions from the top in three columns, each an icon over a word."),
        ("top-drawer-search-bar", "Top Drawer Search Bar", "Top", "Search from the top: a field, what you looked for lately, and shortcuts to common places."),
    ],
    source: include_str!("drawer.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "bottom-drawer-event-details" => bottom_drawer_event_details().into_any(),
        "bottom-drawer-no-scale-background" => bottom_drawer_no_scale_background().into_any(),
        "bottom-drawer-with-form" => bottom_drawer_with_form().into_any(),
        "bottom-drawer-with-snap-points" => bottom_drawer_with_snap_points().into_any(),
        "left-drawer-file-explorer" => left_drawer_file_explorer().into_any(),
        "left-drawer-navigation-menu" => left_drawer_navigation_menu().into_any(),
        "left-drawer-with-nested-items" => left_drawer_with_nested_items().into_any(),
        "left-drawer-with-search" => left_drawer_with_search().into_any(),
        "drawer-nested-bottom-drawers" => drawer_nested_bottom_drawers().into_any(),
        "right-drawer-filter-panel" => right_drawer_filter_panel().into_any(),
        "right-drawer-notifications" => right_drawer_notifications().into_any(),
        "right-drawer-settings-panel" => right_drawer_settings_panel().into_any(),
        "right-drawer-shopping-cart" => right_drawer_shopping_cart().into_any(),
        "scrollable-bottom-drawer" => scrollable_bottom_drawer().into_any(),
        "simple-bottom-drawer" => simple_bottom_drawer().into_any(),
        "simple-left-drawer" => simple_left_drawer().into_any(),
        "simple-right-drawer" => simple_right_drawer().into_any(),
        "simple-top-drawer" => simple_top_drawer().into_any(),
        "top-drawer-command-bar" => top_drawer_command_bar().into_any(),
        "top-drawer-notification-banner" => top_drawer_notification_banner().into_any(),
        "top-drawer-quick-actions" => top_drawer_quick_actions().into_any(),
        "top-drawer-search-bar" => top_drawer_search_bar().into_any(),
        _ => ().into_any(),
    }
}

// <bottom-drawer-event-details>
fn bottom_drawer_event_details() -> impl IntoView {
    view! {
        <Drawer>
            <DrawerTrigger>"View Event"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Design Workshop 2024"</DrawerTitle>
                    <DrawerDescription>"A hands-on day of design systems."</DrawerDescription>
                </DrawerHeader>
                <div class="flex flex-col gap-3 p-4 text-sm">
                    <div class="flex gap-2">
                        <Badge>"Workshop"</Badge>
                        <Badge variant=BadgeVariant::Secondary>"In person"</Badge>
                    </div>
                    <ul class="flex flex-col gap-2 text-muted-foreground [&_svg]:size-4">
                        <li class="flex items-center gap-2"><Icon d=CALENDAR />"March 15, 2024, 10:00 AM"</li>
                        <li class="flex items-center gap-2"><Icon d=MAP_PIN />"Studio 4, San Francisco"</li>
                        <li class="flex items-center gap-2"><Icon d=USERS />"24 attendees"</li>
                    </ul>
                </div>
                <DrawerFooter>
                    <DrawerClose variant=Variant::Default>"Register Now"</DrawerClose>
                    <DrawerClose>"Close"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </bottom-drawer-event-details>

// <bottom-drawer-no-scale-background>
fn bottom_drawer_no_scale_background() -> impl IntoView {
    view! {
        <Drawer>
            <DrawerTrigger>"Open Drawer"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"No Background Scaling"</DrawerTitle>
                    <DrawerDescription>"The page stays put and only the overlay dims."</DrawerDescription>
                </DrawerHeader>
                <p class="p-4 text-sm text-muted-foreground">"Some drawers scale the page back as they open. This one leaves it alone, which is calmer and costs less to draw."</p>
                <DrawerFooter>
                    <DrawerClose>"Close"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </bottom-drawer-no-scale-background>

// <bottom-drawer-with-form>
fn bottom_drawer_with_form() -> impl IntoView {
    view! {
        <Drawer>
            <DrawerTrigger>"Add Contact"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Add New Contact"</DrawerTitle>
                    <DrawerDescription>"Fill in their details and save."</DrawerDescription>
                </DrawerHeader>
                <FieldGroup class="gap-4 p-4">
                    <Field>
                        <FieldLabel html_for="drawer-contact-name">"Name"</FieldLabel>
                        <Input attr:id="drawer-contact-name" attr:placeholder="John Doe" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="drawer-contact-email">"Email"</FieldLabel>
                        <Input attr:id="drawer-contact-email" attr:r#type="email" attr:placeholder="john@example.com" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="drawer-contact-phone">"Phone"</FieldLabel>
                        <Input attr:id="drawer-contact-phone" attr:r#type="tel" attr:placeholder="+1 (555) 000-0000" />
                    </Field>
                </FieldGroup>
                <DrawerFooter>
                    <DrawerClose variant=Variant::Default>"Add Contact"</DrawerClose>
                    <DrawerClose>"Cancel"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </bottom-drawer-with-form>

// <bottom-drawer-with-snap-points>
fn bottom_drawer_with_snap_points() -> impl IntoView {
    view! {
        <Drawer show_swipe_handle=true snap_points=vec![SnapPoint::Px(148.0), SnapPoint::Px(355.0), SnapPoint::Share(1.0)]>
            <DrawerTrigger>"Open Snap Drawer"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Snap Points"</DrawerTitle>
                    <DrawerDescription>"Drag the handle up or down."</DrawerDescription>
                </DrawerHeader>
                <ul class="flex flex-col gap-2 p-4 text-sm text-muted-foreground">
                    <li>"148px: a peek at the title"</li>
                    <li>"355px: room for a short list"</li>
                    <li>"Full screen: everything"</li>
                </ul>
                <div class="mx-4 h-80 rounded-2xl bg-muted"></div>
                <DrawerFooter>
                    <DrawerClose>"Close"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </bottom-drawer-with-snap-points>

// <left-drawer-file-explorer>
fn left_drawer_file_explorer() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Left>
            <DrawerTrigger>"Open Files"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Files"</DrawerTitle>
                    <DrawerDescription>"Browse the workspace."</DrawerDescription>
                </DrawerHeader>
                <div class="flex flex-col gap-1 p-2 text-sm">
                    <Collapsible default_open=true>
                        <CollapsibleTrigger variant=Variant::Ghost class="w-full justify-start gap-2"><Icon d=FOLDER_OPEN />"Projects"</CollapsibleTrigger>
                        <CollapsibleContent class="ms-4 flex flex-col gap-1 border-s border-border ps-2">
                            <Collapsible default_open=true>
                                <CollapsibleTrigger variant=Variant::Ghost class="w-full justify-start gap-2"><Icon d=FOLDER />"Website"</CollapsibleTrigger>
                                <CollapsibleContent class="ms-4 flex flex-col border-s border-border ps-2">
                                    <span class="flex items-center gap-2 px-3 py-1.5 [&_svg]:size-4"><Icon d=FILE />"index.html"</span>
                                    <span class="flex items-center gap-2 px-3 py-1.5 [&_svg]:size-4"><Icon d=FILE />"styles.css"</span>
                                </CollapsibleContent>
                            </Collapsible>
                            <Collapsible>
                                <CollapsibleTrigger variant=Variant::Ghost class="w-full justify-start gap-2"><Icon d=FOLDER />"App"</CollapsibleTrigger>
                                <CollapsibleContent class="ms-4 flex flex-col border-s border-border ps-2">
                                    <span class="flex items-center gap-2 px-3 py-1.5 [&_svg]:size-4"><Icon d=FILE />"main.rs"</span>
                                    <span class="flex items-center gap-2 px-3 py-1.5 [&_svg]:size-4"><Icon d=FILE />"Cargo.toml"</span>
                                </CollapsibleContent>
                            </Collapsible>
                        </CollapsibleContent>
                    </Collapsible>
                    <Collapsible>
                        <CollapsibleTrigger variant=Variant::Ghost class="w-full justify-start gap-2"><Icon d=FOLDER />"Documents"</CollapsibleTrigger>
                        <CollapsibleContent class="ms-4 flex flex-col border-s border-border ps-2">
                            <span class="flex items-center gap-2 px-3 py-1.5 [&_svg]:size-4"><Icon d=FILE_TEXT />"Notes.txt"</span>
                        </CollapsibleContent>
                    </Collapsible>
                </div>
            </DrawerContent>
        </Drawer>
    }
}
// </left-drawer-file-explorer>

// <left-drawer-navigation-menu>
fn left_drawer_navigation_menu() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Left>
            <DrawerTrigger>"Open Menu"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Navigation"</DrawerTitle>
                    <DrawerDescription>"Go to another part of the app."</DrawerDescription>
                </DrawerHeader>
                <nav aria-label="Main" class="flex flex-col gap-1 p-2">
                    {[(HOUSE, "Home"), (USERS, "Team"), (FOLDER, "Projects"), (SETTINGS, "Settings"), (CIRCLE_HELP, "Help")]
                        .map(|(icon, title)| view! { <a href="#" class="flex items-center gap-3 rounded-md px-3 py-2 text-sm hover:bg-muted [&_svg]:size-4 [&_svg]:text-muted-foreground"><Icon d=icon />{title}</a> })
                        .collect_view()}
                </nav>
            </DrawerContent>
        </Drawer>
    }
}
// </left-drawer-navigation-menu>

// <left-drawer-with-nested-items>
fn left_drawer_with_nested_items() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Left>
            <DrawerTrigger>"Open Menu"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Menu"</DrawerTitle>
                    <DrawerDescription>"Products and Orders open."</DrawerDescription>
                </DrawerHeader>
                <nav aria-label="Main" class="flex flex-col gap-1 p-2 text-sm">
                    <a href="#" class="flex items-center gap-3 rounded-md px-3 py-2 text-sm hover:bg-muted [&_svg]:size-4 [&_svg]:text-muted-foreground"><Icon d=LAYOUT_DASHBOARD />"Dashboard"</a>
                    <Collapsible>
                        <CollapsibleTrigger variant=Variant::Ghost class="w-full justify-start gap-3 px-3 font-normal"><Icon d=PACKAGE />"Products"<span class="ms-auto flex"><Icon d=CHEVRON_DOWN /></span></CollapsibleTrigger>
                        <CollapsibleContent class="ms-7 flex flex-col border-s border-border ps-2">
                            <a href="#" class="rounded-md px-3 py-1.5 hover:bg-muted">"All products"</a>
                            <a href="#" class="rounded-md px-3 py-1.5 hover:bg-muted">"Categories"</a>
                        </CollapsibleContent>
                    </Collapsible>
                    <Collapsible>
                        <CollapsibleTrigger variant=Variant::Ghost class="w-full justify-start gap-3 px-3 font-normal"><Icon d=SHOPPING_BAG />"Orders"<span class="ms-auto flex"><Icon d=CHEVRON_DOWN /></span></CollapsibleTrigger>
                        <CollapsibleContent class="ms-7 flex flex-col border-s border-border ps-2">
                            <a href="#" class="rounded-md px-3 py-1.5 hover:bg-muted">"Open"</a>
                            <a href="#" class="rounded-md px-3 py-1.5 hover:bg-muted">"Returns"</a>
                        </CollapsibleContent>
                    </Collapsible>
                    <a href="#" class="flex items-center gap-3 rounded-md px-3 py-2 text-sm hover:bg-muted [&_svg]:size-4 [&_svg]:text-muted-foreground"><Icon d=CHART_COLUMN />"Analytics"</a>
                </nav>
            </DrawerContent>
        </Drawer>
    }
}
// </left-drawer-with-nested-items>

// <left-drawer-with-search>
fn left_drawer_with_search() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Left>
            <DrawerTrigger>"Open Menu"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Menu"</DrawerTitle>
                    <DrawerDescription>"Search or pick a page."</DrawerDescription>
                </DrawerHeader>
                <div class="flex flex-col gap-3 p-2">
                    <Input attr:r#type="search" attr:aria-label="Search" attr:placeholder="Search..." />
                    <nav aria-label="Main" class="flex flex-col gap-1">
                        <p class="px-3 text-xs font-medium text-muted-foreground">"Main Menu"</p>
                        {[(HOUSE, "Home"), (USERS, "Team"), (FILE_TEXT, "Documents")]
                            .map(|(icon, title)| view! { <a href="#" class="flex items-center gap-3 rounded-md px-3 py-2 text-sm hover:bg-muted [&_svg]:size-4 [&_svg]:text-muted-foreground"><Icon d=icon />{title}</a> })
                            .collect_view()}
                        <p class="mt-2 px-3 text-xs font-medium text-muted-foreground">"Settings"</p>
                        {[(USER, "Account"), (BELL, "Notifications")]
                            .map(|(icon, title)| view! { <a href="#" class="flex items-center gap-3 rounded-md px-3 py-2 text-sm hover:bg-muted [&_svg]:size-4 [&_svg]:text-muted-foreground"><Icon d=icon />{title}</a> })
                            .collect_view()}
                    </nav>
                </div>
            </DrawerContent>
        </Drawer>
    }
}
// </left-drawer-with-search>

// <drawer-nested-bottom-drawers>
fn drawer_nested_bottom_drawers() -> impl IntoView {
    view! {
        <Drawer>
            <DrawerTrigger>"Open Parent Drawer"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Parent Drawer"</DrawerTitle>
                    <DrawerDescription>"This drawer holds another."</DrawerDescription>
                </DrawerHeader>
                <DrawerFooter>
                    <Drawer>
                        <DrawerTrigger variant=Variant::Default>"Open Nested Drawer"</DrawerTrigger>
                        <DrawerContent>
                            <DrawerHeader>
                                <DrawerTitle>"Nested Drawer"</DrawerTitle>
                                <DrawerDescription>"The parent stays behind this one."</DrawerDescription>
                            </DrawerHeader>
                            <DrawerFooter>
                                <DrawerClose>"Close"</DrawerClose>
                            </DrawerFooter>
                        </DrawerContent>
                    </Drawer>
                    <DrawerClose>"Close"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </drawer-nested-bottom-drawers>

// <right-drawer-filter-panel>
fn right_drawer_filter_panel() -> impl IntoView {
    let price = RwSignal::new(vec![0.0, 1000.0]);
    view! {
        <Drawer swipe_direction=SwipeDirection::Right>
            <DrawerTrigger><Icon d=FILTER />"Filters"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Filters"</DrawerTitle>
                    <DrawerDescription>"Narrow down the results."</DrawerDescription>
                </DrawerHeader>
                <div class="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto p-4">
                    <FieldSet>
                        <FieldLegend variant=LegendVariant::Label>"Category"</FieldLegend>
                        <FieldGroup class="gap-3">
                            {["Electronics", "Clothing", "Books", "Home"]
                                .map(|category| view! {
                                    <Field orientation=FieldOrientation::Horizontal>
                                        <Checkbox id=format!("filter-category-{category}") />
                                        <FieldLabel html_for=format!("filter-category-{category}") class="font-normal">{category}</FieldLabel>
                                    </Field>
                                })
                                .collect_view()}
                        </FieldGroup>
                    </FieldSet>
                    <div class="flex flex-col gap-3">
                        <p class="flex justify-between text-sm font-medium">
                            "Price"
                            <span class="font-normal tabular-nums text-muted-foreground">{move || price.with(|price| format!("${} to ${}", price[0], price[1]))}</span>
                        </p>
                        <Slider label="Price range" value=price max=1000.0 step=10.0 />
                    </div>
                    <FieldSet>
                        <FieldLegend variant=LegendVariant::Label>"Rating"</FieldLegend>
                        <FieldGroup class="gap-3">
                            {[4, 3, 2]
                                .map(|stars| view! {
                                    <Field orientation=FieldOrientation::Horizontal>
                                        <Checkbox id=format!("filter-rating-{stars}") />
                                        <FieldLabel html_for=format!("filter-rating-{stars}") class="font-normal">{format!("{stars} stars and up")}</FieldLabel>
                                    </Field>
                                })
                                .collect_view()}
                        </FieldGroup>
                    </FieldSet>
                </div>
                <DrawerFooter>
                    <DrawerClose variant=Variant::Default>"Apply"</DrawerClose>
                    <Button variant=Variant::Outline on:click=move |_| price.set(vec![0.0, 1000.0])>"Reset"</Button>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </right-drawer-filter-panel>

// <right-drawer-notifications>
fn right_drawer_notifications() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Right>
            <DrawerTrigger size=Size::Icon class="relative" attr:aria-label="Notifications, 5 unread">
                <Icon d=BELL />
                <Badge class="absolute -end-1.5 -top-1.5 h-4 min-w-4 px-1 text-[10px] tabular-nums">"5"</Badge>
            </DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Notifications"</DrawerTitle>
                    <DrawerDescription>"5 unread"</DrawerDescription>
                </DrawerHeader>
                <ul class="flex min-h-0 flex-1 flex-col divide-y divide-border overflow-y-auto px-4 text-sm">
                    {[("New comment on your post", "2 minutes ago"), ("Ada invited you to a project", "1 hour ago"), ("Your export is ready", "3 hours ago"), ("Payment received", "Yesterday"), ("Welcome to the team", "2 days ago")]
                        .map(|(what, when)| view! {
                            <li class="flex flex-col gap-0.5 py-3">
                                <span class="font-medium">{what}</span>
                                <span class="text-xs text-muted-foreground">{when}</span>
                            </li>
                        })
                        .collect_view()}
                </ul>
                <DrawerFooter>
                    <DrawerClose>"Mark all as read"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </right-drawer-notifications>

// <right-drawer-settings-panel>
fn right_drawer_settings_panel() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Right>
            <DrawerTrigger><Icon d=SETTINGS />"Settings"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Settings"</DrawerTitle>
                    <DrawerDescription>"Changes apply when you save."</DrawerDescription>
                </DrawerHeader>
                <div class="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto p-4">
                    {[("Notifications", [("settings-email", "Email notifications", true), ("settings-push", "Push notifications", false)]), ("Privacy", [("settings-profile", "Public profile", true), ("settings-activity", "Show activity", false)])]
                        .map(|(heading, rows)| view! {
                            <FieldSet>
                                <FieldLegend variant=LegendVariant::Label>{heading}</FieldLegend>
                                <FieldGroup class="gap-3">
                                    {rows
                                        .map(|(id, title, on)| view! {
                                            <Field orientation=FieldOrientation::Horizontal class="justify-between">
                                                <FieldLabel html_for=id class="font-normal">{title}</FieldLabel>
                                                <Switch id=id default_checked=on />
                                            </Field>
                                        })
                                        .collect_view()}
                                </FieldGroup>
                            </FieldSet>
                        })
                        .collect_view()}
                </div>
                <DrawerFooter>
                    <DrawerClose variant=Variant::Default>"Save Changes"</DrawerClose>
                    <DrawerClose>"Cancel"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </right-drawer-settings-panel>

// <right-drawer-shopping-cart>
fn right_drawer_shopping_cart() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Right>
            <DrawerTrigger><Icon d=SHOPPING_BAG />"Cart (3)"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Shopping Cart"</DrawerTitle>
                    <DrawerDescription>"3 items"</DrawerDescription>
                </DrawerHeader>
                <ul class="flex min-h-0 flex-1 flex-col divide-y divide-border overflow-y-auto px-4 text-sm">
                    {[("Wireless Headphones", "$129.00"), ("USB-C Cable", "$9.00"), ("Carrying Case", "$19.00")]
                        .map(|(item, price)| view! {
                            <li class="flex items-center justify-between gap-3 py-3">
                                <span class="font-medium">{item}</span>
                                <span class="tabular-nums text-muted-foreground">{price}</span>
                            </li>
                        })
                        .collect_view()}
                </ul>
                <p class="flex justify-between border-t border-border p-4 text-sm font-semibold"><span>"Total"</span><span class="tabular-nums">"$157.00"</span></p>
                <DrawerFooter>
                    <DrawerClose variant=Variant::Default>"Checkout"</DrawerClose>
                    <DrawerClose>"Continue Shopping"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </right-drawer-shopping-cart>

// <scrollable-bottom-drawer>
fn scrollable_bottom_drawer() -> impl IntoView {
    view! {
        <Drawer>
            <DrawerTrigger>"View Terms"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Terms and Conditions"</DrawerTitle>
                    <DrawerDescription>"Read them through before you accept."</DrawerDescription>
                </DrawerHeader>
                <div class="flex max-h-64 flex-col gap-3 overflow-y-auto px-4 text-sm text-muted-foreground" tabindex="0" role="region" aria-label="Terms text">
                    {(1..=6)
                        .map(|n| view! {
                            <p>{format!("{n}. You agree to use the service lawfully, to keep your account secure, and to accept changes to these terms after notice. The service is provided as it is.")}</p>
                        })
                        .collect_view()}
                </div>
                <DrawerFooter>
                    <DrawerClose variant=Variant::Default>"Accept"</DrawerClose>
                    <DrawerClose>"Decline"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </scrollable-bottom-drawer>

// <simple-bottom-drawer>
fn simple_bottom_drawer() -> impl IntoView {
    view! {
        <Drawer>
            <DrawerTrigger>"Open Drawer"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Drawer Title"</DrawerTitle>
                    <DrawerDescription>"A short description of what this drawer is for."</DrawerDescription>
                </DrawerHeader>
                <p class="p-4 text-sm">"This is the body of the drawer."</p>
                <DrawerFooter>
                    <DrawerClose variant=Variant::Default>"Submit"</DrawerClose>
                    <DrawerClose>"Cancel"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </simple-bottom-drawer>

// <simple-left-drawer>
fn simple_left_drawer() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Left>
            <DrawerTrigger size=Size::Icon attr:aria-label="Open menu"><Icon d=MENU /></DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Menu"</DrawerTitle>
                    <DrawerDescription>"A drawer from the left edge."</DrawerDescription>
                </DrawerHeader>
                <DrawerFooter>
                    <DrawerClose>"Close"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </simple-left-drawer>

// <simple-right-drawer>
fn simple_right_drawer() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Right>
            <DrawerTrigger>"Open Drawer"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Drawer Title"</DrawerTitle>
                    <DrawerDescription>"A short description of what this drawer is for."</DrawerDescription>
                </DrawerHeader>
                <p class="flex-1 p-4 text-sm">"This is the body of the drawer."</p>
                <DrawerFooter>
                    <DrawerClose variant=Variant::Default>"Confirm"</DrawerClose>
                    <DrawerClose>"Cancel"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </simple-right-drawer>

// <simple-top-drawer>
fn simple_top_drawer() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Up>
            <DrawerTrigger>"Open Top Drawer"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Top Drawer"</DrawerTitle>
                    <DrawerDescription>"This one slides down from the top."</DrawerDescription>
                </DrawerHeader>
                <DrawerFooter>
                    <DrawerClose>"Close"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </simple-top-drawer>

// <top-drawer-command-bar>
fn top_drawer_command_bar() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Up>
            <DrawerTrigger><Icon d=SEARCH />"Commands"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Command Bar"</DrawerTitle>
                    <DrawerDescription>"Search or choose a command."</DrawerDescription>
                </DrawerHeader>
                <div class="flex flex-col gap-2 p-4">
                    <Input attr:r#type="search" attr:aria-label="Search commands" attr:placeholder="Type a command..." />
                    <ul class="flex flex-col text-sm">
                        {[("New File", "⌘N"), ("Open", "⌘O"), ("Save", "⌘S"), ("Find", "⌘F")]
                            .map(|(command, keys)| view! {
                                <li>
                                    <button type="button" class="flex w-full cursor-pointer items-center justify-between rounded-md px-3 py-2 outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring">
                                        {command}
                                        <Kbd>{keys}</Kbd>
                                    </button>
                                </li>
                            })
                            .collect_view()}
                    </ul>
                </div>
            </DrawerContent>
        </Drawer>
    }
}
// </top-drawer-command-bar>

// <top-drawer-notification-banner>
fn top_drawer_notification_banner() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Up>
            <DrawerTrigger>"Show Banner"</DrawerTrigger>
            <DrawerContent>
                <div class="flex flex-wrap items-center gap-3 p-4">
                    <span class="flex text-amber-500 [&_svg]:size-5"><Icon d=TRIANGLE_ALERT /></span>
                    <DrawerHeader class="flex-1 p-0">
                        <DrawerTitle>"System Update Available"</DrawerTitle>
                        <DrawerDescription>"Version 2.1 is ready to install."</DrawerDescription>
                    </DrawerHeader>
                    <DrawerClose variant=Variant::Default size=Size::Sm>"Update Now"</DrawerClose>
                    <DrawerClose variant=Variant::Ghost size=Size::IconSm attr:aria-label="Dismiss"><Icon d=X /></DrawerClose>
                </div>
            </DrawerContent>
        </Drawer>
    }
}
// </top-drawer-notification-banner>

// <top-drawer-quick-actions>
fn top_drawer_quick_actions() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Up>
            <DrawerTrigger>"Quick Actions"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Quick Actions"</DrawerTitle>
                    <DrawerDescription>"Pick what to do next."</DrawerDescription>
                </DrawerHeader>
                <div class="grid grid-cols-3 gap-2 p-4">
                    {[(FILE_PLUS, "New File"), (UPLOAD, "Upload"), (DOWNLOAD, "Download"), (SHARE, "Share"), (SETTINGS, "Settings"), (ELLIPSIS, "More")]
                        .map(|(icon, title)| view! {
                            <DrawerClose class="h-auto flex-col gap-2 py-4"><Icon d=icon />{title}</DrawerClose>
                        })
                        .collect_view()}
                </div>
            </DrawerContent>
        </Drawer>
    }
}
// </top-drawer-quick-actions>

// <top-drawer-search-bar>
fn top_drawer_search_bar() -> impl IntoView {
    view! {
        <Drawer swipe_direction=SwipeDirection::Up>
            <DrawerTrigger><Icon d=SEARCH />"Search"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Search"</DrawerTitle>
                    <DrawerDescription>"Find anything in the workspace."</DrawerDescription>
                </DrawerHeader>
                <div class="flex flex-col gap-4 p-4 text-sm">
                    <Input attr:r#type="search" attr:aria-label="Search" attr:placeholder="Search..." />
                    <div>
                        <p class="pb-1 text-xs font-medium text-muted-foreground">"Recent Searches"</p>
                        <ul class="flex flex-col">
                            {["quarterly report", "design tokens", "invoice march"].map(|query| view! { <li><a href="#" class="block rounded-md px-2 py-1.5 hover:bg-muted">{query}</a></li> }).collect_view()}
                        </ul>
                    </div>
                    <div>
                        <p class="pb-2 text-xs font-medium text-muted-foreground">"Quick Access"</p>
                        <div class="flex flex-wrap gap-2">
                            {["Documents", "Projects", "Team", "Settings"].map(|place| view! { <DrawerClose size=Size::Sm>{place}</DrawerClose> }).collect_view()}
                        </div>
                    </div>
                </div>
            </DrawerContent>
        </Drawer>
    }
}
// </top-drawer-search-bar>
