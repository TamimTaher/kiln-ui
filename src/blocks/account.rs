//! Account blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, DOWNLOAD, KEY, LOG_OUT, MAIL, MONITOR, PHONE, PLUS, SHIELD_ALERT, TABLET};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "account",
    title: "Account",
    summary: "A signed-in person's own pages: their API keys, where they are signed in, and what their account has done.",
    examples: &[
        ("account-api-keys", "API Keys Account", "Keys and tokens", "A list of API keys with when each was made and last used. A key can be revoked, and a new one made."),
        ("account-session-manager", "Active Sessions Account", "Sessions and devices", "The devices signed in to the account, with where and when. Any of them can be signed out, or all at once."),
        ("account-activity-log", "Activity Log Account", "Sessions and devices", "What the account did lately: sign-ins, changes and exports, each with the time and the address it came from."),
    ],
    source: include_str!("account.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "account-api-keys" => account_api_keys().into_any(),
        "account-session-manager" => account_session_manager().into_any(),
        "account-activity-log" => account_activity_log().into_any(),
        _ => ().into_any(),
    }
}

// <account-api-keys>
fn account_api_keys() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"API keys"</h2>
                            <p class="text-sm text-muted-foreground">"Keys act as you. Treat them like passwords."</p>
                        </div>
                        <Button size=Size::Sm><Icon d=PLUS />"New key"</Button>
                    </div>
                    <ul class="mt-5 divide-y divide-border">
                        <li class="flex flex-wrap items-center gap-3 py-3">
                            <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-muted [&_svg]:size-4"><Icon d=KEY /></span>
                            <span class="min-w-0 flex-1"><span class="block font-medium">"Production server"</span><span class="block truncate font-mono text-xs text-muted-foreground">"ak_live_9f3c••••••••••••"</span></span>
                            <span class="text-right text-xs text-muted-foreground"><span class="block">"Made Mar 4"</span><span class="block">"Used 2 minutes ago"</span></span>
                            <Button variant=Variant::Ghost size=Size::Sm class="text-destructive">"Revoke"</Button>
                        </li>
                        <li class="flex flex-wrap items-center gap-3 py-3">
                            <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-muted [&_svg]:size-4"><Icon d=KEY /></span>
                            <span class="min-w-0 flex-1"><span class="block font-medium">"CI pipeline"</span><span class="block truncate font-mono text-xs text-muted-foreground">"ak_live_71be••••••••••••"</span></span>
                            <span class="text-right text-xs text-muted-foreground"><span class="block">"Made Jan 18"</span><span class="block">"Used yesterday"</span></span>
                            <Button variant=Variant::Ghost size=Size::Sm class="text-destructive">"Revoke"</Button>
                        </li>
                        <li class="flex flex-wrap items-center gap-3 py-3">
                            <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-muted [&_svg]:size-4"><Icon d=KEY /></span>
                            <span class="min-w-0 flex-1"><span class="block font-medium">"Local testing"</span><span class="block truncate font-mono text-xs text-muted-foreground">"ak_test_04aa••••••••••••"</span></span>
                            <span class="text-right text-xs text-muted-foreground"><span class="block">"Made Jun 2"</span><span class="block">"Never used"</span></span>
                            <Button variant=Variant::Ghost size=Size::Sm class="text-destructive">"Revoke"</Button>
                        </li>
                    </ul>
                </div>
            </div>
        </section>
    }
}
// </account-api-keys>

// <account-session-manager>
fn account_session_manager() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Where you are signed in"</h2>
                            <p class="text-sm text-muted-foreground">"Three devices have access to your account."</p>
                        </div>
                        <Button variant=Variant::Outline size=Size::Sm>"Sign out everywhere"</Button>
                    </div>
                    <ul class="mt-5 divide-y divide-border">
                        <li class="flex flex-wrap items-center gap-3 py-3">
                            <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-muted [&_svg]:size-4"><Icon d=MONITOR /></span>
                            <span class="min-w-0 flex-1"><span class="flex items-center gap-2 font-medium">"MacBook Pro, Safari"<Badge variant=BadgeVariant::Success>"This device"</Badge></span><span class="block text-sm text-muted-foreground">"Lisbon, Portugal · Active now"</span></span>

                        </li>
                        <li class="flex flex-wrap items-center gap-3 py-3">
                            <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-muted [&_svg]:size-4"><Icon d=PHONE /></span>
                            <span class="min-w-0 flex-1"><span class="flex items-center gap-2 font-medium">"iPhone 16, Acme app"</span><span class="block text-sm text-muted-foreground">"Lisbon, Portugal · 3 hours ago"</span></span>
                            <Button variant=Variant::Ghost size=Size::Sm>"Sign out"</Button>
                        </li>
                        <li class="flex flex-wrap items-center gap-3 py-3">
                            <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-muted [&_svg]:size-4"><Icon d=TABLET /></span>
                            <span class="min-w-0 flex-1"><span class="flex items-center gap-2 font-medium">"iPad, Chrome"</span><span class="block text-sm text-muted-foreground">"Porto, Portugal · Last week"</span></span>
                            <Button variant=Variant::Ghost size=Size::Sm>"Sign out"</Button>
                        </li>
                    </ul>
                </div>
            </div>
        </section>
    }
}
// </account-session-manager>

// <account-activity-log>
fn account_activity_log() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Account activity"</h2>
                            <p class="text-sm text-muted-foreground">"The last 30 days."</p>
                        </div>
                        <Button variant=Variant::Outline size=Size::Sm><Icon d=DOWNLOAD />"Export"</Button>
                    </div>
                    <ol class="mt-5 grid gap-4">
                        <li class="flex gap-3">
                            <span class="flex size-8 shrink-0 items-center justify-center rounded-full bg-muted [&_svg]:size-4"><Icon d=LOG_OUT /></span>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Signed in from a new device"</span><span class="block text-muted-foreground">"Today, 09:12 · 85.240.12.7, Lisbon"</span></span>
                        </li>
                        <li class="flex gap-3">
                            <span class="flex size-8 shrink-0 items-center justify-center rounded-full bg-muted [&_svg]:size-4"><Icon d=KEY /></span>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Created the API key “Local testing”"</span><span class="block text-muted-foreground">"Jun 2, 16:40 · 85.240.12.7, Lisbon"</span></span>
                        </li>
                        <li class="flex gap-3">
                            <span class="flex size-8 shrink-0 items-center justify-center rounded-full bg-destructive/15 text-destructive [&_svg]:size-4"><Icon d=SHIELD_ALERT /></span>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Failed sign-in, wrong password"</span><span class="block text-muted-foreground">"May 30, 03:27 · 102.89.4.61, unknown"</span></span>
                        </li>
                        <li class="flex gap-3">
                            <span class="flex size-8 shrink-0 items-center justify-center rounded-full bg-muted [&_svg]:size-4"><Icon d=MAIL /></span>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Changed email to amara@northline.dev"</span><span class="block text-muted-foreground">"May 21, 11:05 · 85.240.12.7, Lisbon"</span></span>
                        </li>
                        <li class="flex gap-3">
                            <span class="flex size-8 shrink-0 items-center justify-center rounded-full bg-muted [&_svg]:size-4"><Icon d=DOWNLOAD /></span>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Exported account data"</span><span class="block text-muted-foreground">"May 14, 18:22 · 85.240.12.7, Lisbon"</span></span>
                        </li>
                    </ol>
                </div>
            </div>
        </section>
    }
}
// </account-activity-log>
