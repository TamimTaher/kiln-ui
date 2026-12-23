//! Examples of Tabs: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BELL, CREDIT_CARD, SETTINGS, USER};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardDescription, CardFooter, CardHeader, CardTitle};
use crate::ui::field::{Field, FieldLabel};
use crate::ui::input::Input;
use crate::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use crate::ui::tabs::{Orientation, Tabs, TabsContent, TabsList, TabsTrigger, TabsVariant};
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "tabs",
    title: "Tabs",
    summary: "Panels behind a row of tabs: plain, with icons and counts, full width, scrolling, stacked at the side, nested, stepped through, and holding forms, cards and tables.",
    examples: &[
        ("basic-tabs", "Basic Tabs", "Standard", "Four tabs in a row. Each panel is a heading and a short paragraph."),
        ("controlled-tabs", "Controlled Tabs", "Advanced", "Three steps whose tab is kept in a signal, so Previous and Next under the panel can move it too."),
        ("full-width-tabs", "Full Width Tabs", "Layout", "Three tabs that share the whole row equally. Each lists the tasks in that state."),
        ("nested-tabs", "Nested Tabs", "Advanced", "Three tabs whose panels each hold a second, smaller row of tabs."),
        ("scrollable-tabs", "Scrollable Tabs", "Layout", "Twelve months in one row that scrolls sideways, so the tabs keep their size on a narrow screen."),
        ("tabs-with-badge-counts", "Tabs with Badge Counts", "Advanced", "Four mail folders, each tab with a count. The inbox lists its messages with who sent them and whether they've been read."),
        ("tabs-with-cards", "Tabs with Cards", "Content", "Three tabs, each a grid of article cards with a badge, a title, a line of description and a button."),
        ("tabs-with-forms", "Tabs with Forms", "Content", "Login and Register share one card. Each tab holds its own form and its own submit button."),
        ("tabs-with-icons", "Tabs with Icons", "Standard", "Four tabs with an icon before each label. The panel repeats the icon beside its heading."),
        ("tabs-with-tables", "Tabs with Tables", "Content", "One table of people behind three tabs: everyone, only the active, only the inactive."),
        ("vertical-tabs", "Vertical Tabs", "Layout", "Four tabs stacked down the side with the panel beside them, as a settings page has it."),
    ],
    source: include_str!("tabs.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "basic-tabs" => basic_tabs().into_any(),
        "controlled-tabs" => controlled_tabs().into_any(),
        "full-width-tabs" => full_width_tabs().into_any(),
        "nested-tabs" => nested_tabs().into_any(),
        "scrollable-tabs" => scrollable_tabs().into_any(),
        "tabs-with-badge-counts" => tabs_with_badge_counts().into_any(),
        "tabs-with-cards" => tabs_with_cards().into_any(),
        "tabs-with-forms" => tabs_with_forms().into_any(),
        "tabs-with-icons" => tabs_with_icons().into_any(),
        "tabs-with-tables" => tabs_with_tables().into_any(),
        "vertical-tabs" => vertical_tabs().into_any(),
        _ => ().into_any(),
    }
}

// <basic-tabs>
fn basic_tabs() -> impl IntoView {
    let panels = [
        ("overview", "Overview", "Your key numbers and what changed since yesterday."),
        ("analytics", "Analytics", "Traffic, sign-ups and where they came from."),
        ("reports", "Reports", "Monthly summaries, ready to download."),
        ("notifications", "Notifications", "Mentions, replies and alerts from your team."),
    ];
    view! {
        <Tabs class="w-full max-w-md" default_value="overview">
            <TabsList>
                {panels.map(|(value, title, _)| view! { <TabsTrigger value=value>{title}</TabsTrigger> }).collect_view()}
            </TabsList>
            {panels
                .map(|(value, title, body)| view! {
                    <TabsContent value=value>
                        <div class="rounded-[14px] bg-card p-4 text-sm ring-1 ring-foreground/10">
                            <h3 class="text-base font-medium">{title}</h3>
                            <p class="mt-1 text-muted-foreground">{body}</p>
                        </div>
                    </TabsContent>
                })
                .collect_view()}
        </Tabs>
    }
}
// </basic-tabs>

// <controlled-tabs>
fn controlled_tabs() -> impl IntoView {
    let step = RwSignal::new("1".to_string());
    let number = move || step.with(|step| step.parse::<u8>().unwrap_or(1));
    view! {
        <Tabs class="w-full max-w-md" value=step>
            <TabsList class="w-full">
                <TabsTrigger value="1">"Step 1"</TabsTrigger>
                <TabsTrigger value="2">"Step 2"</TabsTrigger>
                <TabsTrigger value="3">"Step 3"</TabsTrigger>
            </TabsList>
            <TabsContent value="1"><div class="rounded-[14px] bg-card p-4 text-sm ring-1 ring-foreground/10"><h3 class="text-base font-medium">"Basic Information"</h3><p class="mt-1 text-muted-foreground">"Your name and how to reach you."</p></div></TabsContent>
            <TabsContent value="2"><div class="rounded-[14px] bg-card p-4 text-sm ring-1 ring-foreground/10"><h3 class="text-base font-medium">"Preferences"</h3><p class="mt-1 text-muted-foreground">"How the app should look and what it should tell you."</p></div></TabsContent>
            <TabsContent value="3"><div class="rounded-[14px] bg-card p-4 text-sm ring-1 ring-foreground/10"><h3 class="text-base font-medium">"Review"</h3><p class="mt-1 text-muted-foreground">"Check everything, then finish."</p></div></TabsContent>
            <div class="mt-3 flex justify-between">
                <Button variant=Variant::Outline disabled=Signal::derive(move || number() == 1) on:click=move |_| step.set((number() - 1).to_string())>"Previous"</Button>
                <Button disabled=Signal::derive(move || number() == 3) on:click=move |_| step.set((number() + 1).to_string())>"Next"</Button>
            </div>
        </Tabs>
    }
}
// </controlled-tabs>

// <full-width-tabs>
fn full_width_tabs() -> impl IntoView {
    let tasks = [("Design the landing page", true), ("Write the API docs", false), ("Review open pull requests", false)];
    view! {
        <Tabs class="w-full max-w-md" default_value="all">
            <TabsList class="grid w-full grid-cols-3">
                <TabsTrigger value="all">"All"</TabsTrigger>
                <TabsTrigger value="active">"Active"</TabsTrigger>
                <TabsTrigger value="completed">"Completed"</TabsTrigger>
            </TabsList>
            {[("all", None), ("active", Some(false)), ("completed", Some(true))]
                .map(|(value, only)| view! {
                    <TabsContent value=value>
                        <ul class="flex flex-col gap-2 rounded-[14px] bg-card p-4 text-sm ring-1 ring-foreground/10">
                            {tasks
                                .into_iter()
                                .filter(|(_, done)| only.is_none_or(|only| only == *done))
                                .map(|(title, done)| view! {
                                    <li class="flex items-center gap-2">
                                        <span class=if done { "size-2 rounded-full bg-emerald-500" } else { "size-2 rounded-full bg-amber-500" }></span>
                                        {title}
                                        <span class="sr-only">{if done { ", completed" } else { ", active" }}</span>
                                    </li>
                                })
                                .collect_view()}
                        </ul>
                    </TabsContent>
                })
                .collect_view()}
        </Tabs>
    }
}
// </full-width-tabs>

// <nested-tabs>
fn nested_tabs() -> impl IntoView {
    let sections = [
        ("profile", [("personal", "Personal Info", "John Doe, john@example.com."), ("social", "Social", "Links to your other profiles.")]),
        ("settings", [("general", "General", "Language, time zone and theme."), ("privacy", "Privacy", "Who can see what you post.")]),
        ("billing", [("plan", "Plan", "You are on the Pro plan."), ("invoices", "Invoices", "Three invoices this year.")]),
    ];
    view! {
        <Tabs class="w-full max-w-md" default_value="profile">
            <TabsList>
                <TabsTrigger value="profile">"Profile"</TabsTrigger>
                <TabsTrigger value="settings">"Settings"</TabsTrigger>
                <TabsTrigger value="billing">"Billing"</TabsTrigger>
            </TabsList>
            {sections
                .map(|(value, inner)| view! {
                    <TabsContent value=value>
                        <Tabs class="rounded-[14px] bg-card p-4 ring-1 ring-foreground/10" default_value=inner[0].0>
                            <TabsList variant=TabsVariant::Line>
                                {inner.map(|(value, title, _)| view! { <TabsTrigger value=value>{title}</TabsTrigger> }).collect_view()}
                            </TabsList>
                            {inner.map(|(value, _, body)| view! { <TabsContent value=value><p class="pt-2 text-sm text-muted-foreground">{body}</p></TabsContent> }).collect_view()}
                        </Tabs>
                    </TabsContent>
                })
                .collect_view()}
        </Tabs>
    }
}
// </nested-tabs>

// <scrollable-tabs>
fn scrollable_tabs() -> impl IntoView {
    let months = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    view! {
        <Tabs class="w-full max-w-md" default_value="January">
            <div class="overflow-x-auto pb-1">
                <TabsList class="w-max">
                    {months.map(|month| view! { <TabsTrigger value=month>{month}</TabsTrigger> }).collect_view()}
                </TabsList>
            </div>
            {months
                .iter()
                .enumerate()
                .map(|(n, &month)| view! {
                    <TabsContent value=month>
                        <dl class="grid grid-cols-2 gap-4 rounded-[14px] bg-card p-4 text-sm ring-1 ring-foreground/10">
                            <div><dt class="text-muted-foreground">"Total Tasks"</dt><dd class="text-2xl font-semibold tabular-nums">{24 + n * 3}</dd></div>
                            <div><dt class="text-muted-foreground">"Completed"</dt><dd class="text-2xl font-semibold tabular-nums">{18 + n * 2}</dd></div>
                        </dl>
                    </TabsContent>
                })
                .collect_view()}
        </Tabs>
    }
}
// </scrollable-tabs>

// <tabs-with-badge-counts>
fn tabs_with_badge_counts() -> impl IntoView {
    let folders = [("inbox", "Inbox", 12), ("unread", "Unread", 5), ("archived", "Archived", 48), ("spam", "Spam", 3)];
    let mail = [
        ("Quarterly report is ready", "Priya Raman", false),
        ("Lunch on Thursday?", "Marcus Oyelaran", false),
        ("Your invoice for March", "Billing", true),
        ("Welcome to the team", "Ada Lindqvist", true),
    ];
    view! {
        <Tabs class="w-full max-w-lg" default_value="inbox">
            <TabsList>
                {folders
                    .map(|(value, title, count)| view! {
                        <TabsTrigger value=value>
                            {title}
                            <Badge variant=BadgeVariant::Secondary class="tabular-nums">{count}</Badge>
                        </TabsTrigger>
                    })
                    .collect_view()}
            </TabsList>
            <TabsContent value="inbox">
                <ul class="flex flex-col divide-y divide-border rounded-[14px] bg-card px-4 text-sm ring-1 ring-foreground/10">
                    {mail
                        .map(|(subject, sender, read)| view! {
                            <li class="flex items-center justify-between gap-3 py-3">
                                <div class="min-w-0">
                                    <p class="truncate font-medium">{subject}</p>
                                    <p class="text-muted-foreground">{sender}</p>
                                </div>
                                <Badge variant=if read { BadgeVariant::Outline } else { BadgeVariant::Default }>{if read { "Read" } else { "Unread" }}</Badge>
                            </li>
                        })
                        .collect_view()}
                </ul>
            </TabsContent>
            <TabsContent value="unread"><p class="rounded-[14px] bg-card p-4 text-sm text-muted-foreground ring-1 ring-foreground/10">"5 unread messages."</p></TabsContent>
            <TabsContent value="archived"><p class="rounded-[14px] bg-card p-4 text-sm text-muted-foreground ring-1 ring-foreground/10">"48 archived messages."</p></TabsContent>
            <TabsContent value="spam"><p class="rounded-[14px] bg-card p-4 text-sm text-muted-foreground ring-1 ring-foreground/10">"3 messages marked as spam."</p></TabsContent>
        </Tabs>
    }
}
// </tabs-with-badge-counts>

// <tabs-with-cards>
fn tabs_with_cards() -> impl IntoView {
    let shelves = [
        ("featured", "Featured", [("Getting started", "Set up your first project in five minutes."), ("Theming", "Change a few tokens and restyle everything.")]),
        ("popular", "Popular", [("Forms that validate", "Field, label and error working together."), ("Data tables", "Sorting, filtering and paging rows.")]),
        ("recent", "Recent", [("What's new in 0.1", "Every component added this month."), ("Accessible menus", "Keyboard and screen reader behavior, explained.")]),
    ];
    view! {
        <Tabs class="w-full max-w-2xl" default_value="featured">
            <TabsList>
                <TabsTrigger value="featured">"Featured"</TabsTrigger>
                <TabsTrigger value="popular">"Popular"</TabsTrigger>
                <TabsTrigger value="recent">"Recent"</TabsTrigger>
            </TabsList>
            {shelves
                .map(|(value, tag, articles)| view! {
                    <TabsContent value=value>
                        <div class="grid gap-4 sm:grid-cols-2">
                            {articles
                                .map(|(title, line)| view! {
                                    <Card>
                                        <CardHeader>
                                            <Badge variant=BadgeVariant::Secondary class="w-fit">{tag}</Badge>
                                            <CardTitle>{title}</CardTitle>
                                            <CardDescription>{line}</CardDescription>
                                        </CardHeader>
                                        <CardFooter>
                                            <Button variant=Variant::Outline size=Size::Sm>"Learn More"</Button>
                                        </CardFooter>
                                    </Card>
                                })
                                .collect_view()}
                        </div>
                    </TabsContent>
                })
                .collect_view()}
        </Tabs>
    }
}
// </tabs-with-cards>

// <tabs-with-forms>
fn tabs_with_forms() -> impl IntoView {
    view! {
        <Tabs class="w-full max-w-sm" default_value="login">
            <TabsList class="grid w-full grid-cols-2">
                <TabsTrigger value="login">"Login"</TabsTrigger>
                <TabsTrigger value="register">"Register"</TabsTrigger>
            </TabsList>
            <TabsContent value="login">
                <form class="flex flex-col gap-4 rounded-[14px] bg-card p-4 ring-1 ring-foreground/10">
                    <Field>
                        <FieldLabel html_for="tabs-login-email">"Email"</FieldLabel>
                        <Input attr:id="tabs-login-email" attr:r#type="email" attr:placeholder="m@example.com" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="tabs-login-password">"Password"</FieldLabel>
                        <Input attr:id="tabs-login-password" attr:r#type="password" />
                    </Field>
                    <Button>"Login"</Button>
                </form>
            </TabsContent>
            <TabsContent value="register">
                <form class="flex flex-col gap-4 rounded-[14px] bg-card p-4 ring-1 ring-foreground/10">
                    <Field>
                        <FieldLabel html_for="tabs-register-name">"Full Name"</FieldLabel>
                        <Input attr:id="tabs-register-name" attr:placeholder="John Doe" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="tabs-register-email">"Email"</FieldLabel>
                        <Input attr:id="tabs-register-email" attr:r#type="email" attr:placeholder="m@example.com" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="tabs-register-password">"Password"</FieldLabel>
                        <Input attr:id="tabs-register-password" attr:r#type="password" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="tabs-register-bio">"Bio"</FieldLabel>
                        <Textarea attr:id="tabs-register-bio" attr:placeholder="Tell us a little about yourself" />
                    </Field>
                    <Button>"Create Account"</Button>
                </form>
            </TabsContent>
        </Tabs>
    }
}
// </tabs-with-forms>

// <tabs-with-icons>
fn tabs_with_icons() -> impl IntoView {
    let panels = [
        ("account", USER, "Account", "Your name, email and password."),
        ("billing", CREDIT_CARD, "Billing", "Your plan and how you pay for it."),
        ("notifications", BELL, "Notifications", "What we tell you about, and where."),
        ("settings", SETTINGS, "Settings", "Language, theme and other preferences."),
    ];
    view! {
        <Tabs class="w-full max-w-lg" default_value="account">
            <TabsList>
                {panels.map(|(value, icon, title, _)| view! { <TabsTrigger value=value><Icon d=icon />{title}</TabsTrigger> }).collect_view()}
            </TabsList>
            {panels
                .map(|(value, icon, title, body)| view! {
                    <TabsContent value=value>
                        <div class="rounded-[14px] bg-card p-4 text-sm ring-1 ring-foreground/10">
                            <h3 class="flex items-center gap-2 text-base font-medium [&_svg]:size-4"><Icon d=icon />{title}</h3>
                            <p class="mt-1 text-muted-foreground">{body}</p>
                        </div>
                    </TabsContent>
                })
                .collect_view()}
        </Tabs>
    }
}
// </tabs-with-icons>

// <tabs-with-tables>
fn tabs_with_tables() -> impl IntoView {
    let users = [
        ("John Doe", "john@example.com", "Admin", true),
        ("Jane Smith", "jane@example.com", "Editor", true),
        ("Robert Brown", "robert@example.com", "Viewer", false),
        ("Emily Davis", "emily@example.com", "Editor", true),
        ("Michael Wilson", "michael@example.com", "Viewer", false),
    ];
    view! {
        <Tabs class="w-full max-w-2xl" default_value="all">
            <TabsList>
                <TabsTrigger value="all">"All Users"</TabsTrigger>
                <TabsTrigger value="active">"Active"</TabsTrigger>
                <TabsTrigger value="inactive">"Inactive"</TabsTrigger>
            </TabsList>
            {[("all", None), ("active", Some(true)), ("inactive", Some(false))]
                .map(|(value, only)| view! {
                    <TabsContent value=value>
                        <div class="overflow-hidden rounded-lg border">
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>"Name"</TableHead>
                                        <TableHead>"Email"</TableHead>
                                        <TableHead>"Role"</TableHead>
                                        <TableHead>"Status"</TableHead>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    {users
                                        .into_iter()
                                        .filter(|user| only.is_none_or(|only| only == user.3))
                                        .map(|(name, email, role, active)| view! {
                                            <TableRow>
                                                <TableCell class="font-medium">{name}</TableCell>
                                                <TableCell>{email}</TableCell>
                                                <TableCell>{role}</TableCell>
                                                <TableCell>{if active { "Active" } else { "Inactive" }}</TableCell>
                                            </TableRow>
                                        })
                                        .collect_view()}
                                </TableBody>
                            </Table>
                        </div>
                    </TabsContent>
                })
                .collect_view()}
        </Tabs>
    }
}
// </tabs-with-tables>

// <vertical-tabs>
fn vertical_tabs() -> impl IntoView {
    let panels = [
        ("profile", "Profile", "Your photo, name and public details."),
        ("security", "Security", "Password, two-factor codes and sessions."),
        ("preferences", "Preferences", "Theme, language and time zone."),
        ("team", "Team", "Who is on your team and what they can do."),
    ];
    view! {
        <Tabs class="w-full max-w-lg" default_value="profile" orientation=Orientation::Vertical>
            <TabsList>
                {panels.map(|(value, title, _)| view! { <TabsTrigger value=value>{title}</TabsTrigger> }).collect_view()}
            </TabsList>
            {panels
                .map(|(value, title, body)| view! {
                    <TabsContent value=value>
                        <div class="rounded-[14px] bg-card p-4 text-sm ring-1 ring-foreground/10">
                            <h3 class="text-base font-medium">{format!("{title} Settings")}</h3>
                            <p class="mt-1 text-muted-foreground">{body}</p>
                        </div>
                    </TabsContent>
                })
                .collect_view()}
        </Tabs>
    }
}
// </vertical-tabs>
