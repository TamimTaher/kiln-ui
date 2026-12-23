//! Team blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::counting_number::CountingNumber;
use crate::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "team",
    title: "Team",
    summary: "The people behind the product: profiles that open, a board in a table, and the team in numbers.",
    examples: &[
        ("team-accordion-profiles", "Accordion Profiles Team", "Tabs and accordions", "Each person as a row with a face, a name and a role. Opening a row shows their story."),
        ("team-advisory-board", "Advisory Board Table Team", "Leaders and org charts", "The advisory board as a table: who they are, what they advise on and since when."),
        ("team-animated-counter", "Animated Counter Team", "Numbers and history", "The team in four figures that count up, over a row of faces."),
    ],
    source: include_str!("team.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "team-accordion-profiles" => team_accordion_profiles().into_any(),
        "team-advisory-board" => team_advisory_board().into_any(),
        "team-animated-counter" => team_animated_counter().into_any(),
        _ => ().into_any(),
    }
}

// <team-accordion-profiles>
fn team_accordion_profiles() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-2xl">
                <div class="mx-auto text-center max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Team"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"The people you will talk to"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Small on purpose: everyone here answers support."</p>
                </div>
                <Accordion class="mt-10" default_value=vec!["AO".to_string()]>
                    <AccordionItem value="AO">
                        <AccordionTrigger>
                            <span class="flex items-center gap-3 text-left">
                                <Avatar class="size-10"><AvatarFallback>"AO"</AvatarFallback></Avatar>
                                <span><span class="block font-medium">"Amara Okafor"</span><span class="block text-sm font-normal text-muted-foreground">"Chief Executive"</span></span>
                            </span>
                        </AccordionTrigger>
                        <AccordionContent><p class="pl-13 text-pretty text-muted-foreground">"Started Acme after running releases at two companies that kept breaking production on Fridays."</p></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="JK">
                        <AccordionTrigger>
                            <span class="flex items-center gap-3 text-left">
                                <Avatar class="size-10"><AvatarFallback>"JK"</AvatarFallback></Avatar>
                                <span><span class="block font-medium">"Jonas Keller"</span><span class="block text-sm font-normal text-muted-foreground">"Engineering"</span></span>
                            </span>
                        </AccordionTrigger>
                        <AccordionContent><p class="pl-13 text-pretty text-muted-foreground">"Wrote the first rollback engine on a train between Zurich and Berlin. Still maintains it."</p></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="RS">
                        <AccordionTrigger>
                            <span class="flex items-center gap-3 text-left">
                                <Avatar class="size-10"><AvatarFallback>"RS"</AvatarFallback></Avatar>
                                <span><span class="block font-medium">"Rina Sato"</span><span class="block text-sm font-normal text-muted-foreground">"Design"</span></span>
                            </span>
                        </AccordionTrigger>
                        <AccordionContent><p class="pl-13 text-pretty text-muted-foreground">"Believes a settings page is a failure of design, and has removed eleven of ours."</p></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="LT">
                        <AccordionTrigger>
                            <span class="flex items-center gap-3 text-left">
                                <Avatar class="size-10"><AvatarFallback>"LT"</AvatarFallback></Avatar>
                                <span><span class="block font-medium">"Leo Tran"</span><span class="block text-sm font-normal text-muted-foreground">"Customer Success"</span></span>
                            </span>
                        </AccordionTrigger>
                        <AccordionContent><p class="pl-13 text-pretty text-muted-foreground">"Has onboarded more than four hundred teams, and remembers what each of them ships."</p></AccordionContent>
                    </AccordionItem>
                </Accordion>
            </div>
        </section>
    }
}
// </team-accordion-profiles>

// <team-advisory-board>
fn team_advisory_board() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class=" max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Team"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Advisory board"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Five people who tell us when we are wrong."</p>
                </div>
                <div class="mt-8 overflow-x-auto rounded-xl border border-border">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>"Advisor"</TableHead>
                                <TableHead>"Advises on"</TableHead>
                                <TableHead>"Background"</TableHead>
                                <TableHead class="text-right">"Since"</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow>
                                <TableCell><span class="flex items-center gap-3"><Avatar class="size-8"><AvatarFallback>"MF"</AvatarFallback></Avatar><span class="font-medium">"Marta Figueroa"</span></span></TableCell>
                                <TableCell><Badge variant=BadgeVariant::Secondary>"Security"</Badge></TableCell>
                                <TableCell class="text-muted-foreground">"Former CISO at a payments company"</TableCell>
                                <TableCell class="text-right tabular-nums">"2023"</TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell><span class="flex items-center gap-3"><Avatar class="size-8"><AvatarFallback>"HB"</AvatarFallback></Avatar><span class="font-medium">"Henrik Berg"</span></span></TableCell>
                                <TableCell><Badge variant=BadgeVariant::Secondary>"Pricing"</Badge></TableCell>
                                <TableCell class="text-muted-foreground">"Ran monetization for a developer platform"</TableCell>
                                <TableCell class="text-right tabular-nums">"2023"</TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell><span class="flex items-center gap-3"><Avatar class="size-8"><AvatarFallback>"NA"</AvatarFallback></Avatar><span class="font-medium">"Nadia Aziz"</span></span></TableCell>
                                <TableCell><Badge variant=BadgeVariant::Secondary>"Reliability"</Badge></TableCell>
                                <TableCell class="text-muted-foreground">"Site reliability lead for a streaming service"</TableCell>
                                <TableCell class="text-right tabular-nums">"2024"</TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell><span class="flex items-center gap-3"><Avatar class="size-8"><AvatarFallback>"OC"</AvatarFallback></Avatar><span class="font-medium">"Oscar Chen"</span></span></TableCell>
                                <TableCell><Badge variant=BadgeVariant::Secondary>"Go to market"</Badge></TableCell>
                                <TableCell class="text-muted-foreground">"Took two B2B tools from seed to IPO"</TableCell>
                                <TableCell class="text-right tabular-nums">"2024"</TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell><span class="flex items-center gap-3"><Avatar class="size-8"><AvatarFallback>"EW"</AvatarFallback></Avatar><span class="font-medium">"Esi Wiredu"</span></span></TableCell>
                                <TableCell><Badge variant=BadgeVariant::Secondary>"Accessibility"</Badge></TableCell>
                                <TableCell class="text-muted-foreground">"Wrote the audit our design system follows"</TableCell>
                                <TableCell class="text-right tabular-nums">"2025"</TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </div>
            </div>
        </section>
    }
}
// </team-advisory-board>

// <team-animated-counter>
fn team_animated_counter() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="mx-auto text-center max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Team"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Forty-two people, eleven countries"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Remote since the first commit."</p>
                </div>
                <dl class="mt-10 grid grid-cols-2 gap-4 @3xl:grid-cols-4">
                    <div class="rounded-xl border border-border bg-card p-5 text-center">
                        <dd class="text-4xl font-semibold tabular-nums tracking-tight"><CountingNumber value=42.0 /></dd>
                        <dt class="mt-1 text-sm text-muted-foreground">"People"</dt>
                    </div>
                    <div class="rounded-xl border border-border bg-card p-5 text-center">
                        <dd class="text-4xl font-semibold tabular-nums tracking-tight"><CountingNumber value=11.0 /></dd>
                        <dt class="mt-1 text-sm text-muted-foreground">"Countries"</dt>
                    </div>
                    <div class="rounded-xl border border-border bg-card p-5 text-center">
                        <dd class="text-4xl font-semibold tabular-nums tracking-tight"><CountingNumber value=9.0 /></dd>
                        <dt class="mt-1 text-sm text-muted-foreground">"Time zones"</dt>
                    </div>
                    <div class="rounded-xl border border-border bg-card p-5 text-center">
                        <dd class="text-4xl font-semibold tabular-nums tracking-tight"><CountingNumber value=96.0 />"%"</dd>
                        <dt class="mt-1 text-sm text-muted-foreground">"Stayed past two years"</dt>
                    </div>
                </dl>
                <div class="mt-8 flex flex-wrap items-center justify-center gap-3">
                    <div class="flex -space-x-2"><Avatar class="size-10 ring-2 ring-background"><AvatarFallback>"AO"</AvatarFallback></Avatar><Avatar class="size-10 ring-2 ring-background"><AvatarFallback>"JK"</AvatarFallback></Avatar><Avatar class="size-10 ring-2 ring-background"><AvatarFallback>"RS"</AvatarFallback></Avatar><Avatar class="size-10 ring-2 ring-background"><AvatarFallback>"LT"</AvatarFallback></Avatar><Avatar class="size-10 ring-2 ring-background"><AvatarFallback>"DN"</AvatarFallback></Avatar><Avatar class="size-10 ring-2 ring-background"><AvatarFallback>"PS"</AvatarFallback></Avatar><Avatar class="size-10 ring-2 ring-background"><AvatarFallback>"MF"</AvatarFallback></Avatar><Avatar class="size-10 ring-2 ring-background"><AvatarFallback>"HB"</AvatarFallback></Avatar></div>
                    <p class="text-sm text-muted-foreground">"and 34 more"</p>
                    <Button variant=Variant::Outline size=Size::Sm>"See open roles"<Icon d=ARROW_RIGHT /></Button>
                </div>
            </div>
        </section>
    }
}
// </team-animated-counter>
