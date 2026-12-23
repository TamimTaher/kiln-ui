//! Web3 blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_DOWN, ARROW_UP_DOWN, ARROW_UP_RIGHT, CHECK, CIRCLE_CHECK, COPY, EXTERNAL_LINK, PARTY_POPPER, PLUS, X};
use crate::ui::button::{Button, Size, Variant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "web3",
    title: "Web3",
    summary: "Screens from a wallet: what moved, who you send to, and a claim to make.",
    examples: &[
        ("web3-activity-feed", "Activity Feed Web3", "Chain data", "A wallet's recent transactions: sent, received and swapped, each with its amount, the other party and its state."),
        ("web3-address-book", "Address Book Web3", "Names and contacts", "Saved addresses with a label each. A button copies the address, and says so."),
        ("web3-airdrop-claim", "Airdrop Claim Web3", "Launches and claims", "An airdrop to claim: how much you are due, why, and a button that claims it and then shows that it is done."),
    ],
    source: include_str!("web3.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "web3-activity-feed" => web3_activity_feed().into_any(),
        "web3-address-book" => web3_address_book().into_any(),
        "web3-airdrop-claim" => web3_airdrop_claim().into_any(),
        _ => ().into_any(),
    }
}

// <web3-activity-feed>
fn web3_activity_feed() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Activity"</h2>
                            <p class="text-sm text-muted-foreground">"Wallet 0x7a3f…c91e, on mainnet."</p>
                        </div>
                        <Button variant=Variant::Outline size=Size::Sm>"Explorer"<Icon d=EXTERNAL_LINK /></Button>
                    </div>
                    <ul class="mt-5 divide-y divide-border">
                        <li class="flex items-center gap-3 py-3">
                            <span class="flex size-9 shrink-0 items-center justify-center rounded-full bg-muted [&_svg]:size-4"><Icon d=ARROW_UP_RIGHT /></span>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Sent"</span><span class="block truncate font-mono text-xs text-muted-foreground">"to 0x91b2…04fa"</span></span>
                            <span class="text-right text-sm"><span class="block font-medium tabular-nums">"-0.42 ETH"</span><span class="block text-xs text-muted-foreground">"Confirmed · 2 min ago"</span></span>
                        </li>
                        <li class="flex items-center gap-3 py-3">
                            <span class="flex size-9 shrink-0 items-center justify-center rounded-full bg-emerald-500/15 text-emerald-600 [&_svg]:size-4"><Icon d=ARROW_DOWN /></span>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Received"</span><span class="block truncate font-mono text-xs text-muted-foreground">"from rina.eth"</span></span>
                            <span class="text-right text-sm"><span class="block font-medium tabular-nums">"+1,200 USDC"</span><span class="block text-xs text-muted-foreground">"Confirmed · 1 hour ago"</span></span>
                        </li>
                        <li class="flex items-center gap-3 py-3">
                            <span class="flex size-9 shrink-0 items-center justify-center rounded-full bg-primary/15 text-primary [&_svg]:size-4"><Icon d=ARROW_UP_DOWN /></span>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Swapped"</span><span class="block truncate font-mono text-xs text-muted-foreground">"0.8 ETH for 2,410 USDC"</span></span>
                            <span class="text-right text-sm"><span class="block font-medium tabular-nums">"2,410 USDC"</span><span class="block text-xs text-muted-foreground">"Confirmed · yesterday"</span></span>
                        </li>
                        <li class="flex items-center gap-3 py-3">
                            <span class="flex size-9 shrink-0 items-center justify-center rounded-full bg-amber-500/15 text-amber-600 [&_svg]:size-4"><Icon d=ARROW_UP_RIGHT /></span>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Sent"</span><span class="block truncate font-mono text-xs text-muted-foreground">"to 0x33c0…7d18"</span></span>
                            <span class="text-right text-sm"><span class="block font-medium tabular-nums">"-250 USDC"</span><span class="block text-xs text-amber-600">"Pending · 14 of 32 blocks"</span></span>
                        </li>
                        <li class="flex items-center gap-3 py-3">
                            <span class="flex size-9 shrink-0 items-center justify-center rounded-full bg-destructive/15 text-destructive [&_svg]:size-4"><Icon d=X /></span>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Failed"</span><span class="block truncate font-mono text-xs text-muted-foreground">"contract call, out of gas"</span></span>
                            <span class="text-right text-sm"><span class="block font-medium tabular-nums">"0 ETH"</span><span class="block text-xs text-destructive">"Reverted · Mon"</span></span>
                        </li>
                    </ul>
                </div>
            </div>
        </section>
    }
}
// </web3-activity-feed>

// <web3-address-book>
fn web3_address_book() -> impl IntoView {
    let contacts = [
        ("Rina", "0x91b2a7c40e5d8f1263b9a0c4d7e8f2a1b3c404fa", "Friend"),
        ("Treasury", "0x33c0f18e2b9d4a6c7e5f0a1b2c3d4e5f6a7b7d18", "Multisig"),
        ("Exchange", "0x5e7a9c1d3f2b4a6c8e0f1a2b3c4d5e6f7a8b9c0d", "Deposit"),
    ];
    let copied = RwSignal::new(None::<usize>);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Address book"</h2>
                            <p class="text-sm text-muted-foreground">"Addresses you send to often."</p>
                        </div>
                        <Button size=Size::Sm><Icon d=PLUS />"Add"</Button>
                    </div>
                    <ul class="mt-5 grid gap-2">
                        {contacts
                            .into_iter()
                            .enumerate()
                            .map(|(i, (name, address, note))| view! {
                                <li class="flex items-center gap-3 rounded-lg border border-border p-3">
                                    <span class="flex size-9 shrink-0 items-center justify-center rounded-full bg-muted text-sm font-medium">{name.chars().next().unwrap_or('?').to_string()}</span>
                                    <span class="min-w-0 flex-1 text-sm"><span class="flex items-center gap-2 font-medium">{name}<span class="rounded bg-muted px-1.5 py-0.5 text-xs font-normal text-muted-foreground">{note}</span></span><span class="block truncate font-mono text-xs text-muted-foreground">{address}</span></span>
                                    <Button variant=Variant::Ghost size=Size::Sm on:click=move |_| copied.set(Some(i))>
                                        {move || if copied.get() == Some(i) { view! { <Icon d=CHECK />"Copied" }.into_any() } else { view! { <Icon d=COPY />"Copy" }.into_any() }}
                                    </Button>
                                </li>
                            })
                            .collect_view()}
                    </ul>
                    <p class="mt-3 text-xs text-muted-foreground">"Check the first and last four characters before you send."</p>
                </div>
            </div>
        </section>
    }
}
// </web3-address-book>

// <web3-airdrop-claim>
fn web3_airdrop_claim() -> impl IntoView {
    let claimed = RwSignal::new(false);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="text-center">
                        <span class="mx-auto flex size-12 items-center justify-center rounded-full bg-primary/15 text-primary [&_svg]:size-6"><Icon d=PARTY_POPPER /></span>
                        <p class="mt-4 text-sm text-muted-foreground">"You are eligible for"</p>
                        <p class="text-4xl font-semibold tabular-nums tracking-tight">"1,840 ACME"</p>
                        <p class="text-sm text-muted-foreground">"About $312 at today's price"</p>
                    </div>
                    <ul class="mt-6 grid gap-2 border-t border-border pt-5 text-sm">
                        <li class="flex items-center justify-between gap-3"><span class="flex items-center gap-2"><span class="flex shrink-0 text-emerald-600 [&_svg]:size-4"><Icon d=CHECK /></span>"Used the bridge before March"</span><span class="tabular-nums text-muted-foreground">"1,000"</span></li>
                        <li class="flex items-center justify-between gap-3"><span class="flex items-center gap-2"><span class="flex shrink-0 text-emerald-600 [&_svg]:size-4"><Icon d=CHECK /></span>"Voted in two proposals"</span><span class="tabular-nums text-muted-foreground">"600"</span></li>
                        <li class="flex items-center justify-between gap-3"><span class="flex items-center gap-2"><span class="flex shrink-0 text-emerald-600 [&_svg]:size-4"><Icon d=CHECK /></span>"Held for 180 days"</span><span class="tabular-nums text-muted-foreground">"240"</span></li>
                    </ul>
                    <div class="mt-6" role="status">
                        {move || if claimed.get() {
                            view! { <p class="flex items-center justify-center gap-2 rounded-lg bg-emerald-500/15 py-3 text-sm font-medium text-emerald-700 dark:text-emerald-400"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span>"Claimed. It will arrive within a few blocks."</p> }.into_any()
                        } else {
                            view! { <Button class="w-full" size=Size::Lg on:click=move |_| claimed.set(true)>"Claim 1,840 ACME"</Button> }.into_any()
                        }}
                    </div>
                    <p class="mt-3 text-center text-xs text-muted-foreground">"Network fee about $0.80 · Claim closes July 31"</p>
                </div>
            </div>
        </section>
    }
}
// </web3-airdrop-claim>
