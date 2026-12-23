//! Integration blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CHECK, EXTERNAL_LINK, FOLDER_GIT, X};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use crate::ui::label::Label;
use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "integration",
    title: "Integration",
    summary: "How the product connects to other tools: requests triaged from chat, a webhook to set up, and what a connection may and may not do.",
    examples: &[
        ("integration-slack-list", "Approvals by State Tabs Integration", "Grouped and triaged", "Approval requests that arrived from a chat tool, sorted into tabs by state. Pending ones can be approved or declined in place."),
        ("integration-zapier-setup", "Catch Hook Setup Integration", "Keys and code", "Setting up a webhook: the address to send to with a copy button, a sample of what to send, and a button to test it."),
        ("integration-github-detail", "Can and Cannot Detail Integration", "Scopes and steps", "An integration's page that says plainly what the connection can do and what it cannot, before you connect."),
    ],
    source: include_str!("integration.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "integration-slack-list" => integration_slack_list().into_any(),
        "integration-zapier-setup" => integration_zapier_setup().into_any(),
        "integration-github-detail" => integration_github_detail().into_any(),
        _ => ().into_any(),
    }
}

// <integration-slack-list>
fn integration_slack_list() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex items-center justify-between gap-4">
                        <div>
                            <h2 class="font-semibold">"Approvals from chat"</h2>
                            <p class="text-sm text-muted-foreground">"Requests posted in #releases land here."</p>
                        </div>
                        <Badge variant=BadgeVariant::Success>"Connected"</Badge>
                    </div>
                    <Tabs class="mt-5" default_value="pending">
                        <TabsList>
                            <TabsTrigger value="pending">"Pending (2)"</TabsTrigger>
                            <TabsTrigger value="approved">"Approved (2)"</TabsTrigger>
                            <TabsTrigger value="declined">"Declined (1)"</TabsTrigger>
                        </TabsList>
                        <TabsContent value="pending">
                            <ul class="mt-3 divide-y divide-border">
                                <li class="flex flex-wrap items-center gap-3 py-3">
                                    <Avatar class="size-8"><AvatarFallback>"JK"</AvatarFallback></Avatar>
                                    <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Deploy api to production"</span><span class="block text-sm text-muted-foreground">"Jonas Keller · 2 min ago"</span></span>
                                    <span class="flex gap-2"><Button variant=Variant::Outline size=Size::Sm>"Decline"</Button><Button size=Size::Sm>"Approve"</Button></span>
                                </li>
                                <li class="flex flex-wrap items-center gap-3 py-3">
                                    <Avatar class="size-8"><AvatarFallback>"LT"</AvatarFallback></Avatar>
                                    <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Grant Rina access to billing"</span><span class="block text-sm text-muted-foreground">"Leo Tran · 14 min ago"</span></span>
                                    <span class="flex gap-2"><Button variant=Variant::Outline size=Size::Sm>"Decline"</Button><Button size=Size::Sm>"Approve"</Button></span>
                                </li>
                            </ul>
                        </TabsContent>
                        <TabsContent value="approved">
                            <ul class="mt-3 divide-y divide-border">
                                <li class="flex flex-wrap items-center gap-3 py-3">
                                    <Avatar class="size-8"><AvatarFallback>"AO"</AvatarFallback></Avatar>
                                    <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Rotate the signing key"</span><span class="block text-sm text-muted-foreground">"Amara Okafor · Yesterday"</span></span>
                                    <Badge variant=BadgeVariant::Secondary>"Approved"</Badge>
                                </li>
                                <li class="flex flex-wrap items-center gap-3 py-3">
                                    <Avatar class="size-8"><AvatarFallback>"DN"</AvatarFallback></Avatar>
                                    <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Raise the rate limit for Meridian"</span><span class="block text-sm text-muted-foreground">"Dana Novak · Yesterday"</span></span>
                                    <Badge variant=BadgeVariant::Secondary>"Approved"</Badge>
                                </li>
                            </ul>
                        </TabsContent>
                        <TabsContent value="declined">
                            <ul class="mt-3 divide-y divide-border">
                                <li class="flex flex-wrap items-center gap-3 py-3">
                                    <Avatar class="size-8"><AvatarFallback>"PS"</AvatarFallback></Avatar>
                                    <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Delete the staging database"</span><span class="block text-sm text-muted-foreground">"Priya Shah · Mon"</span></span>
                                    <Badge variant=BadgeVariant::Secondary>"Declined"</Badge>
                                </li>
                            </ul>
                        </TabsContent>
                    </Tabs>
                </div>
            </div>
        </section>
    }
}
// </integration-slack-list>

// <integration-zapier-setup>
fn integration_zapier_setup() -> impl IntoView {
    let (copied, tested) = (RwSignal::new(false), RwSignal::new(false));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <h2 class="font-semibold">"Catch a webhook"</h2>
                    <p class="text-sm text-muted-foreground">"Send a POST to this address and a workflow starts."</p>
                    <div class="mt-5 grid gap-2">
                        <Label html_for="hook-url">"Your address"</Label>
                        <div class="flex gap-2">
                            <Input class="font-mono text-xs" attr:id="hook-url" attr:readonly=true attr:value="https://hooks.acme.dev/catch/8f3a1c/orders" />
                            <Button variant=Variant::Outline on:click=move |_| copied.set(true)>{move || if copied.get() { "Copied" } else { "Copy" }}</Button>
                        </div>
                    </div>
                    <p class="mt-5 text-sm font-medium">"Sample request"</p>
                    <pre class="mt-2 overflow-x-auto rounded-lg bg-muted p-4 font-mono text-xs leading-relaxed"><code>"curl -X POST https://hooks.acme.dev/catch/8f3a1c/orders \\
                      -H \"Content-Type: application/json\" \\
                      -d '{\"order\": 1042, \"total\": 59.9}'"</code></pre>
                    <div class="mt-5 flex flex-wrap items-center gap-3">
                        <Button on:click=move |_| tested.set(true)>"Send a test"</Button>
                        <p class="flex items-center gap-2 text-sm" role="status">
                            {move || if tested.get() {
                                view! { <span class="size-2 rounded-full bg-emerald-500"></span>"Caught 1 request, 200 OK" }.into_any()
                            } else {
                                view! { <span class="size-2 rounded-full bg-muted-foreground/40"></span><span class="text-muted-foreground">"Waiting for the first request"</span> }.into_any()
                            }}
                        </p>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </integration-zapier-setup>

// <integration-github-detail>
fn integration_github_detail() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center gap-4">
                        <span class="flex size-12 items-center justify-center rounded-xl bg-muted [&_svg]:size-6"><Icon d=FOLDER_GIT /></span>
                        <div class="min-w-0 flex-1">
                            <h2 class="font-semibold">"Code hosting"</h2>
                            <p class="text-sm text-muted-foreground">"Link pull requests to releases."</p>
                        </div>
                        <Button>"Connect"<Icon d=EXTERNAL_LINK /></Button>
                    </div>
                    <div class="mt-6 grid gap-6 border-t border-border pt-6 @2xl:grid-cols-2">
                        <div>
                            <h3 class="text-sm font-medium">"It can"</h3>
                            <div class="mt-3">
                                <ul class="grid gap-2 text-sm">
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Read pull requests and their checks"</span></li>
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Post a status on a commit"</span></li>
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Comment with a preview link"</span></li>
                                </ul>
                            </div>
                        </div>
                        <div>
                            <h3 class="text-sm font-medium">"It cannot"</h3>
                            <ul class="mt-3 grid gap-2 text-sm">
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-muted-foreground [&_svg]:size-4"><Icon d=X /></span><span class="text-muted-foreground">"Read or change your code"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-muted-foreground [&_svg]:size-4"><Icon d=X /></span><span class="text-muted-foreground">"Merge or close pull requests"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-muted-foreground [&_svg]:size-4"><Icon d=X /></span><span class="text-muted-foreground">"See private repositories you do not pick"</span></li>
                            </ul>
                        </div>
                    </div>
                    <p class="mt-6 text-xs text-muted-foreground">"You choose the repositories on the next screen, and can disconnect at any time."</p>
                </div>
            </div>
        </section>
    }
}
// </integration-github-detail>
