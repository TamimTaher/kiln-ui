//! Navbar blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, BELL, CHEVRON_DOWN, CREDIT_CARD, LOG_OUT, MENU, SEARCH, SETTINGS, USER, X};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::Badge;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger};
use crate::ui::input::Input;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "navbar",
    title: "Navbar",
    summary: "The bar across the top of a site: sign-in buttons, an account menu, and an announcement on top.",
    examples: &[
        ("navbar-auth-buttons", "Auth Buttons Navbar", "Accounts and scopes", "A brand, a row of links, and Sign in and Sign up on the right. On a narrow box the links give way to a menu button."),
        ("navbar-user-menu", "Account Menu Navbar", "Accounts and scopes", "A signed-in bar: search, notifications and an avatar that opens the account menu."),
        ("navbar-announcement-bar", "Announcement Pill Navbar", "Calls to action", "A navbar with a dismissible announcement above it, pointing at what is new."),
    ],
    source: include_str!("navbar.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "navbar-auth-buttons" => navbar_auth_buttons().into_any(),
        "navbar-user-menu" => navbar_user_menu().into_any(),
        "navbar-announcement-bar" => navbar_announcement_bar().into_any(),
        _ => ().into_any(),
    }
}

// <navbar-auth-buttons>
fn navbar_auth_buttons() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground border-b border-border px-6">
            <nav aria-label="Main" class="mx-auto flex h-14 max-w-5xl items-center gap-6">
                <span class="flex items-center gap-2 font-semibold tracking-tight "><span class="flex size-6 items-center justify-center rounded-md bg-primary text-xs text-primary-foreground">"A"</span>"Acme"</span>
                <div class="hidden flex-1 items-center gap-5 @2xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Product"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Docs"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Changelog"</button></div>
                <div class="ml-auto flex items-center gap-2">
                    <Button variant=Variant::Ghost size=Size::Sm class="hidden @md:inline-flex">"Sign in"</Button>
                    <Button size=Size::Sm>"Sign up"</Button>
                    <Button variant=Variant::Outline size=Size::IconSm class="@2xl:hidden" attr:aria-label="Open menu"><Icon d=MENU /></Button>
                </div>
            </nav>
        </section>
    }
}
// </navbar-auth-buttons>

// <navbar-user-menu>
fn navbar_user_menu() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground border-b border-border px-6">
            <nav aria-label="Main" class="mx-auto flex h-14 max-w-5xl items-center gap-6">
                <span class="flex items-center gap-2 font-semibold tracking-tight "><span class="flex size-6 items-center justify-center rounded-md bg-primary text-xs text-primary-foreground">"A"</span>"Acme"</span>
                <div class="hidden items-center gap-5 @2xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Projects"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Reports"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Team"</button></div>
                <div class="ml-auto flex items-center gap-2">
                    <div class="relative hidden @lg:block">
                        <span class="pointer-events-none absolute left-2.5 top-1/2 flex -translate-y-1/2 text-muted-foreground [&_svg]:size-4"><Icon d=SEARCH /></span>
                        <Input class="h-8 w-48 pl-8" attr:r#type="search" attr:placeholder="Search" attr:aria-label="Search" />
                    </div>
                    <Button variant=Variant::Ghost size=Size::IconSm attr:aria-label="Notifications, 3 unread" class="relative"><Icon d=BELL /><span class="absolute right-1 top-1 size-2 rounded-full bg-destructive"></span></Button>
                    <DropdownMenu>
                        <DropdownMenuTrigger variant=Variant::Ghost class="h-9 gap-2 px-1.5" attr:aria-label="Account menu">
                            <Avatar class="size-7"><AvatarFallback>"AO"</AvatarFallback></Avatar>
                            <span class="hidden text-sm @md:inline">"Amara"</span>
                            <Icon d=CHEVRON_DOWN />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent>
                            <p class="px-2 py-1.5 text-xs text-muted-foreground">"amara@northline.dev"</p>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem><Icon d=USER />"Profile"</DropdownMenuItem>
                            <DropdownMenuItem><Icon d=SETTINGS />"Settings"</DropdownMenuItem>
                            <DropdownMenuItem><Icon d=CREDIT_CARD />"Billing"</DropdownMenuItem>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem><Icon d=LOG_OUT />"Sign out"</DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </div>
            </nav>
        </section>
    }
}
// </navbar-user-menu>

// <navbar-announcement-bar>
fn navbar_announcement_bar() -> impl IntoView {
    let open = RwSignal::new(true);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground ">
            <div class="border-b border-border bg-muted/50 px-6 py-2" class:hidden=move || !open.get()>
                <div class="mx-auto flex max-w-5xl items-center justify-center gap-3 text-sm">
                    <Badge>"New"</Badge>
                    <span class="text-muted-foreground">"Shared dashboards are out of beta."</span>
                    <button type="button" class="cursor-pointer font-medium underline underline-offset-4">"Read the post"</button>
                    <button type="button" class="ml-auto flex cursor-pointer rounded-md p-1 text-muted-foreground hover:text-foreground [&_svg]:size-4" aria-label="Dismiss announcement" on:click=move |_| open.set(false)><Icon d=X /></button>
                </div>
            </div>
            <div class="border-b border-border px-6">
                <nav aria-label="Main" class="mx-auto flex h-14 max-w-5xl items-center gap-6">
                    <span class="flex items-center gap-2 font-semibold tracking-tight "><span class="flex size-6 items-center justify-center rounded-md bg-primary text-xs text-primary-foreground">"A"</span>"Acme"</span>
                    <div class="hidden flex-1 items-center gap-5 @2xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Product"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Docs"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Changelog"</button></div>
                    <div class="ml-auto"><Button size=Size::Sm>"Get started"<Icon d=ARROW_RIGHT /></Button></div>
                </nav>
            </div>
        </section>
    }
}
// </navbar-announcement-bar>
