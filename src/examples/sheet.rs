//! Examples of Sheet: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, FILTER, MAIL, MAP_PIN, MENU, PHONE};
use crate::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::field::{Field, FieldGroup, FieldLabel, FieldLegend, FieldOrientation, FieldSet, LegendVariant};
use crate::ui::input::Input;
use crate::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::ui::separator::Separator;
use crate::ui::sheet::{Sheet, SheetClose, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle, SheetTrigger, Side};
use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "sheet",
    title: "Sheet",
    summary: "Panels that slide over the page from an edge: settings, forms, a menu, an order, a product, notifications, and sheets with tabs, steps and long lists.",
    examples: &[
        ("account-settings-sheet", "Account Settings Sheet", "Settings", "Change an email address or a password from a sheet on the right."),
        ("app-preferences-sheet", "App Preferences Sheet", "Settings", "Four preferences to tick. Only one is on to begin with."),
        ("article-preview-sheet", "Article Preview Sheet", "Details", "The start of an article in a sheet: who wrote it, two paragraphs, and a button to read the rest."),
        ("bottom-sliding-sheet", "Bottom-Sliding Sheet", "Standard", "A sheet that rises from the bottom edge."),
        ("contact-form-sheet", "Contact Form Sheet", "Form", "A contact form in a sheet: name, email, a message and a button to send it."),
        ("create-new-item-sheet", "Create New Item Sheet", "Form", "Make a new item: its name, a description and a price, with Cancel and Create at the bottom."),
        ("left-sided-sheet", "Left-Sided Sheet", "Standard", "A sheet that slides in from the left edge."),
        ("mobile-menu-sheet", "Mobile Menu Sheet", "Navigation", "A site's menu on a small screen: four links stacked in a sheet from the left."),
        ("multi-step-form-sheet", "Multi-Step Form Sheet", "Form", "A setup in three steps inside one sheet. Back is off on the first step, and Next becomes Finish on the last."),
        ("navigation-with-search-sheet", "Navigation with Search Sheet", "Navigation", "A menu with a search field above its five links."),
        ("navigation-with-user-profile-sheet", "Navigation with User Profile Sheet", "Navigation", "A menu that starts with who is signed in, then their links, and ends with Sign Out."),
        ("nested-navigation-menu-sheet", "Nested Navigation Menu Sheet", "Navigation", "Two headings, each over three indented links."),
        ("notification-list-sheet", "Notification List Sheet", "Details", "A button with a count that opens four notifications. The unread ones have a dot, and one button marks them all read."),
        ("notification-preferences-sheet", "Notification Preferences Sheet", "Settings", "Checkboxes in two groups, email and push. Three of the four start on."),
        ("order-details-sheet", "Order Details Sheet", "Details", "An order in a sheet: when it was placed, its status, what was in it, the total, and a button to track it."),
        ("privacy-settings-sheet", "Privacy Settings Sheet", "Settings", "Four privacy choices, three of them on, and a destructive button to delete the account under them."),
        ("product-details-sheet", "Product Details Sheet", "Details", "A product in a sheet: its price, whether it's in stock, four features, and Add to Cart."),
        ("search-and-filter-sheet", "Search and Filter Sheet", "Form", "A search field, three categories to tick, and a button to apply them."),
        ("sheet-with-action-buttons-in-footer", "Sheet with Action Buttons in Footer", "Multi Section", "A new task: three fields, and two actions in the footer, one to keep a draft and one to create."),
        ("sheet-with-header-content-and-footer", "Sheet with Header, Content, and Footer", "Multi Section", "The three parts of a sheet: a header, a body and a footer with two buttons."),
        ("sheet-with-scrollable-content", "Sheet with Scrollable Content", "Multi Section", "Twenty items in a sheet. The header stays while the list scrolls under it."),
        ("sheet-with-sticky-header-and-footer", "Sheet with Sticky Header and Footer", "Multi Section", "A long product page in a sheet. The title and the two actions stay in place while three sections scroll between them."),
        ("sheet-with-tabs", "Sheet with Tabs", "Multi Section", "A project's details behind three tabs inside a sheet."),
        ("sheet-with-title-and-description", "Sheet with Title and Description", "Standard", "The least a sheet needs: a title and a description."),
        ("sidebar-navigation-sheet", "Sidebar Navigation Sheet", "Navigation", "A sidebar in a sheet: two groups, each a heading over two indented links."),
        ("theme-settings-sheet", "Theme Settings Sheet", "Settings", "Appearance settings: one of three themes, and two boxes for compact mode and animations. Nothing here changes the page's theme."),
        ("top-sliding-sheet", "Top-Sliding Sheet", "Standard", "A sheet that drops from the top edge."),
        ("user-profile-edit-sheet", "User Profile Edit Sheet", "Form", "Edit a profile: two fields already filled in, and a button to save."),
        ("user-profile-view-sheet", "User Profile View Sheet", "Details", "A person's profile to read: their initials, name, how to reach them, and a button to write to them."),
    ],
    source: include_str!("sheet.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "account-settings-sheet" => account_settings_sheet().into_any(),
        "app-preferences-sheet" => app_preferences_sheet().into_any(),
        "article-preview-sheet" => article_preview_sheet().into_any(),
        "bottom-sliding-sheet" => bottom_sliding_sheet().into_any(),
        "contact-form-sheet" => contact_form_sheet().into_any(),
        "create-new-item-sheet" => create_new_item_sheet().into_any(),
        "left-sided-sheet" => left_sided_sheet().into_any(),
        "mobile-menu-sheet" => mobile_menu_sheet().into_any(),
        "multi-step-form-sheet" => multi_step_form_sheet().into_any(),
        "navigation-with-search-sheet" => navigation_with_search_sheet().into_any(),
        "navigation-with-user-profile-sheet" => navigation_with_user_profile_sheet().into_any(),
        "nested-navigation-menu-sheet" => nested_navigation_menu_sheet().into_any(),
        "notification-list-sheet" => notification_list_sheet().into_any(),
        "notification-preferences-sheet" => notification_preferences_sheet().into_any(),
        "order-details-sheet" => order_details_sheet().into_any(),
        "privacy-settings-sheet" => privacy_settings_sheet().into_any(),
        "product-details-sheet" => product_details_sheet().into_any(),
        "search-and-filter-sheet" => search_and_filter_sheet().into_any(),
        "sheet-with-action-buttons-in-footer" => sheet_with_action_buttons_in_footer().into_any(),
        "sheet-with-header-content-and-footer" => sheet_with_header_content_and_footer().into_any(),
        "sheet-with-scrollable-content" => sheet_with_scrollable_content().into_any(),
        "sheet-with-sticky-header-and-footer" => sheet_with_sticky_header_and_footer().into_any(),
        "sheet-with-tabs" => sheet_with_tabs().into_any(),
        "sheet-with-title-and-description" => sheet_with_title_and_description().into_any(),
        "sidebar-navigation-sheet" => sidebar_navigation_sheet().into_any(),
        "theme-settings-sheet" => theme_settings_sheet().into_any(),
        "top-sliding-sheet" => top_sliding_sheet().into_any(),
        "user-profile-edit-sheet" => user_profile_edit_sheet().into_any(),
        "user-profile-view-sheet" => user_profile_view_sheet().into_any(),
        _ => ().into_any(),
    }
}

// <account-settings-sheet>
fn account_settings_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Account Settings"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Account Settings"</SheetTitle>
                    <SheetDescription>"Update your email or password."</SheetDescription>
                </SheetHeader>
                <FieldGroup class="gap-4 px-4">
                    <Field>
                        <FieldLabel html_for="account-email">"Email"</FieldLabel>
                        <Input attr:id="account-email" attr:r#type="email" attr:value="john@example.com" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="account-current">"Current password"</FieldLabel>
                        <Input attr:id="account-current" attr:r#type="password" attr:autocomplete="current-password" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="account-new">"New password"</FieldLabel>
                        <Input attr:id="account-new" attr:r#type="password" attr:autocomplete="new-password" />
                    </Field>
                </FieldGroup>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Save Changes"</SheetClose>
                    <SheetClose>"Cancel"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </account-settings-sheet>

// <app-preferences-sheet>
fn app_preferences_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Preferences"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Preferences"</SheetTitle>
                    <SheetDescription>"Choose how the app behaves."</SheetDescription>
                </SheetHeader>
                <FieldGroup class="gap-3 px-4">
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="pref-0" default_checked=true />
                        <FieldLabel html_for="pref-0" class="font-normal">"Auto Update"</FieldLabel>
                    </Field>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="pref-1" />
                        <FieldLabel html_for="pref-1" class="font-normal">"Send Usage Data"</FieldLabel>
                    </Field>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="pref-2" />
                        <FieldLabel html_for="pref-2" class="font-normal">"Show Tips"</FieldLabel>
                    </Field>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="pref-3" />
                        <FieldLabel html_for="pref-3" class="font-normal">"Play Sounds"</FieldLabel>
                    </Field>
                </FieldGroup>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Save Changes"</SheetClose>
                    <SheetClose>"Cancel"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </app-preferences-sheet>

// <article-preview-sheet>
fn article_preview_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Read More"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Getting Started with React"</SheetTitle>
                    <SheetDescription>"By Jane Smith · 5 min read"</SheetDescription>
                </SheetHeader>
                <div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-4 text-sm text-muted-foreground">
                    <p>"React lets you build a page out of small pieces called components. Each one is a function that returns what should be on screen."</p>
                    <p>"Start with one component, give it some state, and watch it redraw when the state changes. Everything else builds on that."</p>
                </div>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Read Full Article"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </article-preview-sheet>

// <bottom-sliding-sheet>
fn bottom_sliding_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Open Sheet"</SheetTrigger>
            <SheetContent side=Side::Bottom>
                <SheetHeader>
                    <SheetTitle>"Bottom Sheet"</SheetTitle>
                    <SheetDescription>"This sheet slides up from the bottom."</SheetDescription>
                </SheetHeader>
            </SheetContent>
        </Sheet>
    }
}
// </bottom-sliding-sheet>

// <contact-form-sheet>
fn contact_form_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Contact Us"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Contact Us"</SheetTitle>
                    <SheetDescription>"We reply within a working day."</SheetDescription>
                </SheetHeader>
                <FieldGroup class="gap-4 px-4">
                    <Field>
                        <FieldLabel html_for="contact-name">"Name"</FieldLabel>
                        <Input attr:id="contact-name" attr:autocomplete="name" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="contact-email">"Email"</FieldLabel>
                        <Input attr:id="contact-email" attr:r#type="email" attr:autocomplete="email" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="contact-message">"Message"</FieldLabel>
                        <Textarea attr:id="contact-message" class="min-h-28" />
                    </Field>
                </FieldGroup>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Send Message"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </contact-form-sheet>

// <create-new-item-sheet>
fn create_new_item_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Create New"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Create New Item"</SheetTitle>
                    <SheetDescription>"Add an item to your catalog."</SheetDescription>
                </SheetHeader>
                <FieldGroup class="gap-4 px-4">
                    <Field>
                        <FieldLabel html_for="item-name">"Name"</FieldLabel>
                        <Input attr:id="item-name" attr:placeholder="Item name" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="item-description">"Description"</FieldLabel>
                        <Textarea attr:id="item-description" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="item-price">"Price"</FieldLabel>
                        <Input attr:id="item-price" attr:r#type="number" attr:step="0.01" attr:placeholder="0.00" />
                    </Field>
                </FieldGroup>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Create"</SheetClose>
                    <SheetClose>"Cancel"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </create-new-item-sheet>

// <left-sided-sheet>
fn left_sided_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Open Sheet"</SheetTrigger>
            <SheetContent side=Side::Left>
                <SheetHeader>
                    <SheetTitle>"Left Sheet"</SheetTitle>
                    <SheetDescription>"This sheet slides in from the left."</SheetDescription>
                </SheetHeader>
            </SheetContent>
        </Sheet>
    }
}
// </left-sided-sheet>

// <mobile-menu-sheet>
fn mobile_menu_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger><Icon d=MENU />"Menu"</SheetTrigger>
            <SheetContent side=Side::Left>
                <SheetHeader>
                    <SheetTitle>"Menu"</SheetTitle>
                    <SheetDescription>"Go to another page."</SheetDescription>
                </SheetHeader>
                <nav aria-label="Main" class="flex flex-col gap-1 px-2">
                    <a href="#" class="rounded-md px-3 py-2 text-sm hover:bg-muted">"Home"</a>
                    <a href="#" class="rounded-md px-3 py-2 text-sm hover:bg-muted">"Products"</a>
                    <a href="#" class="rounded-md px-3 py-2 text-sm hover:bg-muted">"About"</a>
                    <a href="#" class="rounded-md px-3 py-2 text-sm hover:bg-muted">"Contact"</a>
                </nav>
            </SheetContent>
        </Sheet>
    }
}
// </mobile-menu-sheet>

// <multi-step-form-sheet>
fn multi_step_form_sheet() -> impl IntoView {
    let step = RwSignal::new(0usize);
    view! {
        <Sheet>
            <SheetTrigger>"Start Setup"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Account Setup"</SheetTitle>
                    <SheetDescription>{move || format!("Step {} of 3", step.get() + 1)}</SheetDescription>
                </SheetHeader>
                <div class="flex-1 px-4">
                    {move || match step.get() {
                        0 => view! {
                            <FieldGroup class="gap-4">
                                <Field><FieldLabel html_for="setup-first">"First name"</FieldLabel><Input attr:id="setup-first" attr:autocomplete="given-name" /></Field>
                                <Field><FieldLabel html_for="setup-last">"Last name"</FieldLabel><Input attr:id="setup-last" attr:autocomplete="family-name" /></Field>
                                <Field><FieldLabel html_for="setup-phone">"Phone"</FieldLabel><Input attr:id="setup-phone" attr:r#type="tel" attr:autocomplete="tel" /></Field>
                            </FieldGroup>
                        }.into_any(),
                        1 => view! {
                            <FieldGroup class="gap-4">
                                <Field><FieldLabel html_for="setup-company">"Company"</FieldLabel><Input attr:id="setup-company" attr:autocomplete="organization" /></Field>
                                <Field><FieldLabel html_for="setup-role">"Role"</FieldLabel><Input attr:id="setup-role" /></Field>
                            </FieldGroup>
                        }.into_any(),
                        _ => view! { <p class="text-sm text-muted-foreground">"That's everything. Press Finish to create your account."</p> }.into_any(),
                    }}
                </div>
                <SheetFooter>
                    <Button on:click=move |_| step.update(|step| *step = (*step + 1).min(2))>{move || if step.get() == 2 { "Finish" } else { "Next" }}</Button>
                    <Button variant=Variant::Outline disabled=Signal::derive(move || step.get() == 0) on:click=move |_| step.update(|step| *step -= 1)>"Back"</Button>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </multi-step-form-sheet>

// <navigation-with-search-sheet>
fn navigation_with_search_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger><Icon d=MENU />"Menu"</SheetTrigger>
            <SheetContent side=Side::Left>
                <SheetHeader>
                    <SheetTitle>"Menu"</SheetTitle>
                    <SheetDescription>"Search or pick a page."</SheetDescription>
                </SheetHeader>
                <div class="flex flex-col gap-3 px-2">
                    <Input attr:r#type="search" attr:aria-label="Search" attr:placeholder="Search..." />
                    <nav aria-label="Main" class="flex flex-col gap-1">
                        <a href="#" class="rounded-md px-3 py-2 text-sm hover:bg-muted">"Home"</a>
                        <a href="#" class="rounded-md px-3 py-2 text-sm hover:bg-muted">"Products"</a>
                        <a href="#" class="rounded-md px-3 py-2 text-sm hover:bg-muted">"Services"</a>
                        <a href="#" class="rounded-md px-3 py-2 text-sm hover:bg-muted">"Blog"</a>
                        <a href="#" class="rounded-md px-3 py-2 text-sm hover:bg-muted">"Contact"</a>
                    </nav>
                </div>
            </SheetContent>
        </Sheet>
    }
}
// </navigation-with-search-sheet>

// <navigation-with-user-profile-sheet>
fn navigation_with_user_profile_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger><Icon d=MENU />"Menu"</SheetTrigger>
            <SheetContent side=Side::Left>
                <SheetHeader>
                    <SheetTitle>"Menu"</SheetTitle>
                    <SheetDescription>"Your account and pages."</SheetDescription>
                </SheetHeader>
                <div class="flex flex-col gap-3 px-2">
                    <div class="flex items-center gap-3 px-3">
                        <Avatar>
                            <AvatarImage alt="" src="https://avatar.vercel.sh/john" />
                            <AvatarFallback>"JD"</AvatarFallback>
                        </Avatar>
                        <div class="flex flex-col text-sm">
                            <span class="font-medium">"John Doe"</span>
                            <span class="text-muted-foreground">"john@example.com"</span>
                        </div>
                    </div>
                    <Separator />
                    <nav aria-label="Account" class="flex flex-col gap-1">
                        <a href="#" class="rounded-md px-3 py-2 text-sm hover:bg-muted">"Dashboard"</a>
                        <a href="#" class="rounded-md px-3 py-2 text-sm hover:bg-muted">"Projects"</a>
                        <a href="#" class="rounded-md px-3 py-2 text-sm hover:bg-muted">"Settings"</a>
                        <a href="#" class="rounded-md px-3 py-2 text-sm hover:bg-muted text-destructive">"Sign Out"</a>
                    </nav>
                </div>
            </SheetContent>
        </Sheet>
    }
}
// </navigation-with-user-profile-sheet>

// <nested-navigation-menu-sheet>
fn nested_navigation_menu_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger><Icon d=MENU />"Menu"</SheetTrigger>
            <SheetContent side=Side::Left>
                <SheetHeader>
                    <SheetTitle>"Menu"</SheetTitle>
                    <SheetDescription>"Everything on the site."</SheetDescription>
                </SheetHeader>
                <nav aria-label="Main" class="flex flex-col gap-4 px-2">
                    {[("Products", ["Analytics", "Automation", "Reports"]), ("Resources", ["Documentation", "Guides", "Blog"])]
                        .map(|(heading, pages)| view! {
                            <div class="flex flex-col gap-1">
                                <p class="px-3 text-sm font-semibold">{heading}</p>
                                {pages.map(|page| view! { <a href="#" class="ms-3 rounded-md px-3 py-2 text-sm hover:bg-muted text-muted-foreground">{page}</a> }).collect_view()}
                            </div>
                        })
                        .collect_view()}
                </nav>
            </SheetContent>
        </Sheet>
    }
}
// </nested-navigation-menu-sheet>

// <notification-list-sheet>
fn notification_list_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Notifications"<Badge class="tabular-nums">"2"</Badge></SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Notifications"</SheetTitle>
                    <SheetDescription>"2 unread"</SheetDescription>
                </SheetHeader>
                <ul class="flex min-h-0 flex-1 flex-col divide-y divide-border overflow-y-auto px-4 text-sm">
                    {[("New comment on your post", "5 minutes ago", true), ("Ada invited you to a project", "1 hour ago", true), ("Your export is ready", "Yesterday", false), ("Welcome to the team", "2 days ago", false)]
                        .map(|(what, when, unread)| view! {
                            <li class="flex items-start gap-3 py-3">
                                <span class=if unread { "mt-1.5 size-2 shrink-0 rounded-full bg-primary" } else { "mt-1.5 size-2 shrink-0" }></span>
                                <span class="flex flex-col gap-0.5">
                                    <span class="font-medium">{what}{unread.then_some(view! { <span class="sr-only">" (unread)"</span> })}</span>
                                    <span class="text-xs text-muted-foreground">{when}</span>
                                </span>
                            </li>
                        })
                        .collect_view()}
                </ul>
                <SheetFooter>
                    <SheetClose>"Mark All as Read"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </notification-list-sheet>

// <notification-preferences-sheet>
fn notification_preferences_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Notification Settings"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Notification Settings"</SheetTitle>
                    <SheetDescription>"Choose what we tell you about."</SheetDescription>
                </SheetHeader>
                <div class="flex flex-col gap-6 px-4">
                    <FieldSet>
                        <FieldLegend variant=LegendVariant::Label>"Email"</FieldLegend>
                        <FieldGroup class="gap-3">
                            <Field orientation=FieldOrientation::Horizontal>
                                <Checkbox id="notify-email-0" default_checked=true />
                                <FieldLabel html_for="notify-email-0" class="font-normal">"Comments"</FieldLabel>
                            </Field>
                            <Field orientation=FieldOrientation::Horizontal>
                                <Checkbox id="notify-email-1" default_checked=true />
                                <FieldLabel html_for="notify-email-1" class="font-normal">"Mentions"</FieldLabel>
                            </Field>
                        </FieldGroup>
                    </FieldSet>
                    <FieldSet>
                        <FieldLegend variant=LegendVariant::Label>"Push"</FieldLegend>
                        <FieldGroup class="gap-3">
                            <Field orientation=FieldOrientation::Horizontal>
                                <Checkbox id="notify-push-0" default_checked=true />
                                <FieldLabel html_for="notify-push-0" class="font-normal">"Direct messages"</FieldLabel>
                            </Field>
                            <Field orientation=FieldOrientation::Horizontal>
                                <Checkbox id="notify-push-1" />
                                <FieldLabel html_for="notify-push-1" class="font-normal">"Reminders"</FieldLabel>
                            </Field>
                        </FieldGroup>
                    </FieldSet>
                </div>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Save Changes"</SheetClose>
                    <SheetClose>"Cancel"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </notification-preferences-sheet>

// <order-details-sheet>
fn order_details_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"View Order"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Order #12345"</SheetTitle>
                    <SheetDescription>"Placed January 15, 2024"</SheetDescription>
                </SheetHeader>
                <div class="flex flex-1 flex-col gap-4 px-4 text-sm">
                    <Badge variant=BadgeVariant::Secondary class="w-fit">"Shipped"</Badge>
                    <ul class="flex flex-col divide-y divide-border">
                        {[("Wireless Mouse", "$29.99"), ("Mechanical Keyboard", "$49.99"), ("USB-C Hub", "$14.99")]
                            .map(|(item, price)| view! { <li class="flex justify-between py-2"><span>{item}</span><span class="tabular-nums text-muted-foreground">{price}</span></li> })
                            .collect_view()}
                    </ul>
                    <p class="flex justify-between font-semibold"><span>"Total"</span><span class="tabular-nums">"$94.97"</span></p>
                </div>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Track Shipment"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </order-details-sheet>

// <privacy-settings-sheet>
fn privacy_settings_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Privacy"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Privacy"</SheetTitle>
                    <SheetDescription>"Control who sees what."</SheetDescription>
                </SheetHeader>
                <FieldGroup class="flex-1 gap-3 px-4">
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="privacy-0" default_checked=true />
                        <FieldLabel html_for="privacy-0" class="font-normal">"Public profile"</FieldLabel>
                    </Field>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="privacy-1" />
                        <FieldLabel html_for="privacy-1" class="font-normal">"Show email address"</FieldLabel>
                    </Field>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="privacy-2" default_checked=true />
                        <FieldLabel html_for="privacy-2" class="font-normal">"Show activity"</FieldLabel>
                    </Field>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="privacy-3" default_checked=true />
                        <FieldLabel html_for="privacy-3" class="font-normal">"Allow search engines"</FieldLabel>
                    </Field>
                </FieldGroup>
                <SheetFooter>
                    <Button variant=Variant::Destructive>"Delete Account"</Button>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </privacy-settings-sheet>

// <product-details-sheet>
fn product_details_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"View Details"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Premium Headphones"</SheetTitle>
                    <SheetDescription>"Wireless, over-ear."</SheetDescription>
                </SheetHeader>
                <div class="flex flex-1 flex-col gap-4 px-4 text-sm">
                    <p class="flex items-center gap-3"><span class="text-2xl font-semibold tabular-nums">"$299.99"</span><Badge variant=BadgeVariant::Secondary>"In Stock"</Badge></p>
                    <ul class="flex list-disc flex-col gap-1 ps-5 text-muted-foreground">
                        <li>"Active noise cancelling"</li>
                        <li>"30 hours of battery"</li>
                        <li>"Bluetooth 5.3"</li>
                        <li>"Folds flat into its case"</li>
                    </ul>
                </div>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Add to Cart"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </product-details-sheet>

// <search-and-filter-sheet>
fn search_and_filter_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger><Icon d=FILTER />"Filters"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Filters"</SheetTitle>
                    <SheetDescription>"Narrow down the list."</SheetDescription>
                </SheetHeader>
                <div class="flex flex-1 flex-col gap-4 px-4">
                    <Input attr:r#type="search" attr:aria-label="Search" attr:placeholder="Search..." />
                    <FieldSet>
                        <FieldLegend variant=LegendVariant::Label>"Category"</FieldLegend>
                        <FieldGroup class="gap-3">
                            <Field orientation=FieldOrientation::Horizontal>
                                <Checkbox id="sheet-category-0" />
                                <FieldLabel html_for="sheet-category-0" class="font-normal">"Electronics"</FieldLabel>
                            </Field>
                            <Field orientation=FieldOrientation::Horizontal>
                                <Checkbox id="sheet-category-1" />
                                <FieldLabel html_for="sheet-category-1" class="font-normal">"Clothing"</FieldLabel>
                            </Field>
                            <Field orientation=FieldOrientation::Horizontal>
                                <Checkbox id="sheet-category-2" />
                                <FieldLabel html_for="sheet-category-2" class="font-normal">"Books"</FieldLabel>
                            </Field>
                        </FieldGroup>
                    </FieldSet>
                </div>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Apply Filters"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </search-and-filter-sheet>

// <sheet-with-action-buttons-in-footer>
fn sheet_with_action_buttons_in_footer() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Create Task"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"New Task"</SheetTitle>
                    <SheetDescription>"Add a task to the project."</SheetDescription>
                </SheetHeader>
                <FieldGroup class="flex-1 gap-4 px-4">
                    <Field>
                        <FieldLabel html_for="task-name">"Task name"</FieldLabel>
                        <Input attr:id="task-name" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="task-assignee">"Assignee"</FieldLabel>
                        <Input attr:id="task-assignee" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="task-due">"Due date"</FieldLabel>
                        <Input attr:id="task-due" attr:r#type="date" />
                    </Field>
                </FieldGroup>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Create Task"</SheetClose>
                    <SheetClose>"Save Draft"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </sheet-with-action-buttons-in-footer>

// <sheet-with-header-content-and-footer>
fn sheet_with_header_content_and_footer() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Open Sheet"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Complete Your Profile"</SheetTitle>
                    <SheetDescription>"A few details and you're done."</SheetDescription>
                </SheetHeader>
                <p class="flex-1 px-4 text-sm text-muted-foreground">"Add a photo and a short bio so your team knows who you are. You can change them later from your settings."</p>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Continue"</SheetClose>
                    <SheetClose>"Cancel"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </sheet-with-header-content-and-footer>

// <sheet-with-scrollable-content>
fn sheet_with_scrollable_content() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"View All Items"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"All Items"</SheetTitle>
                    <SheetDescription>"20 items"</SheetDescription>
                </SheetHeader>
                <ul class="flex min-h-0 flex-1 flex-col divide-y divide-border overflow-y-auto px-4 text-sm" tabindex="0" aria-label="Items">
                    {(1..=20).map(|n| view! { <li class="py-3">{format!("Item {n}")}</li> }).collect_view()}
                </ul>
            </SheetContent>
        </Sheet>
    }
}
// </sheet-with-scrollable-content>

// <sheet-with-sticky-header-and-footer>
fn sheet_with_sticky_header_and_footer() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"View Details"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Product Information"</SheetTitle>
                    <SheetDescription>"Everything about this product."</SheetDescription>
                </SheetHeader>
                <div class="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto border-y border-border px-4 py-4 text-sm" tabindex="0" role="region" aria-label="Product information">
                    {[("Description", "A compact wireless speaker with a warm, full sound. It fills a room and fits in a bag."), ("Specifications", "Bluetooth 5.3, 20 hours of battery, 680 grams, water resistant to IP67."), ("Reviews", "Rated 4.8 out of 5 by 312 buyers. Most mention the battery and the bass.")]
                        .map(|(heading, text)| view! {
                            <section>
                                <h3 class="font-medium">{heading}</h3>
                                <p class="mt-1 text-muted-foreground">{text}</p>
                            </section>
                        })
                        .collect_view()}
                </div>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Add to Cart"</SheetClose>
                    <SheetClose>"Close"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </sheet-with-sticky-header-and-footer>

// <sheet-with-tabs>
fn sheet_with_tabs() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Open Sheet"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Project Details"</SheetTitle>
                    <SheetDescription>"Website redesign"</SheetDescription>
                </SheetHeader>
                <Tabs class="px-4" default_value="overview">
                    <TabsList>
                        <TabsTrigger value="overview">"Overview"</TabsTrigger>
                        <TabsTrigger value="activity">"Activity"</TabsTrigger>
                        <TabsTrigger value="settings">"Settings"</TabsTrigger>
                    </TabsList>
                    <TabsContent value="overview"><p class="pt-2 text-sm text-muted-foreground">"Due March 30. Eight of twelve tasks are done."</p></TabsContent>
                    <TabsContent value="activity"><p class="pt-2 text-sm text-muted-foreground">"Ada closed three tasks yesterday."</p></TabsContent>
                    <TabsContent value="settings"><p class="pt-2 text-sm text-muted-foreground">"Visible to the whole team."</p></TabsContent>
                </Tabs>
            </SheetContent>
        </Sheet>
    }
}
// </sheet-with-tabs>

// <sheet-with-title-and-description>
fn sheet_with_title_and_description() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Open Sheet"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Sheet Title"</SheetTitle>
                    <SheetDescription>"A short description of what this sheet is for."</SheetDescription>
                </SheetHeader>
            </SheetContent>
        </Sheet>
    }
}
// </sheet-with-title-and-description>

// <sidebar-navigation-sheet>
fn sidebar_navigation_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Navigation"</SheetTrigger>
            <SheetContent side=Side::Left>
                <SheetHeader>
                    <SheetTitle>"Navigation"</SheetTitle>
                    <SheetDescription>"Jump to a section."</SheetDescription>
                </SheetHeader>
                <nav aria-label="Sections" class="flex flex-col gap-4 px-2">
                    {[("Dashboard", ["Overview", "Analytics"]), ("Settings", ["Profile", "Billing"])]
                        .map(|(heading, pages)| view! {
                            <div class="flex flex-col gap-1">
                                <p class="px-3 text-xs font-medium uppercase tracking-wider text-muted-foreground">{heading}</p>
                                {pages.map(|page| view! { <a href="#" class="ms-3 rounded-md px-3 py-2 text-sm hover:bg-muted">{page}</a> }).collect_view()}
                            </div>
                        })
                        .collect_view()}
                </nav>
            </SheetContent>
        </Sheet>
    }
}
// </sidebar-navigation-sheet>

// <theme-settings-sheet>
fn theme_settings_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Appearance"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Appearance"</SheetTitle>
                    <SheetDescription>"Choose how the app looks."</SheetDescription>
                </SheetHeader>
                <div class="flex flex-col gap-6 px-4">
                    <FieldSet>
                        <FieldLegend variant=LegendVariant::Label>"Theme"</FieldLegend>
                        <RadioGroup default_value="system" label="Theme">
                            {[("theme-light", "light", "Light"), ("theme-dark", "dark", "Dark"), ("theme-system", "system", "System")]
                                .map(|(id, value, title)| view! {
                                    <div class="flex items-center gap-3">
                                        <RadioGroupItem id=id value=value />
                                        <FieldLabel html_for=id class="font-normal">{title}</FieldLabel>
                                    </div>
                                })
                                .collect_view()}
                        </RadioGroup>
                    </FieldSet>
                    <FieldGroup class="gap-3">
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="appearance-0" />
                            <FieldLabel html_for="appearance-0" class="font-normal">"Compact mode"</FieldLabel>
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="appearance-1" default_checked=true />
                            <FieldLabel html_for="appearance-1" class="font-normal">"Animations"</FieldLabel>
                        </Field>
                    </FieldGroup>
                </div>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Save Changes"</SheetClose>
                    <SheetClose>"Cancel"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </theme-settings-sheet>

// <top-sliding-sheet>
fn top_sliding_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Open Sheet"</SheetTrigger>
            <SheetContent side=Side::Top>
                <SheetHeader>
                    <SheetTitle>"Top Sheet"</SheetTitle>
                    <SheetDescription>"This sheet slides down from the top."</SheetDescription>
                </SheetHeader>
            </SheetContent>
        </Sheet>
    }
}
// </top-sliding-sheet>

// <user-profile-edit-sheet>
fn user_profile_edit_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Edit Profile"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Edit Profile"</SheetTitle>
                    <SheetDescription>"Make changes and save when you're done."</SheetDescription>
                </SheetHeader>
                <FieldGroup class="flex-1 gap-4 px-4">
                    <Field>
                        <FieldLabel html_for="profile-username">"Username"</FieldLabel>
                        <Input attr:id="profile-username" attr:value="johndoe" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="profile-fullname">"Full Name"</FieldLabel>
                        <Input attr:id="profile-fullname" attr:value="John Doe" attr:autocomplete="name" />
                    </Field>
                </FieldGroup>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Save Changes"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </user-profile-edit-sheet>

// <user-profile-view-sheet>
fn user_profile_view_sheet() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"View Profile"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"John Doe"</SheetTitle>
                    <SheetDescription>"Software Engineer"</SheetDescription>
                </SheetHeader>
                <div class="flex flex-1 flex-col gap-4 px-4 text-sm">
                    <Avatar class="size-14">
                        <AvatarFallback>"JD"</AvatarFallback>
                    </Avatar>
                    <ul class="flex flex-col gap-2 text-muted-foreground [&_svg]:size-4">
                        <li class="flex items-center gap-2"><Icon d=MAIL />"john@example.com"</li>
                        <li class="flex items-center gap-2"><Icon d=PHONE />"+1 (555) 123-4567"</li>
                        <li class="flex items-center gap-2"><Icon d=MAP_PIN />"San Francisco, CA"</li>
                    </ul>
                </div>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Send Message"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </user-profile-view-sheet>
