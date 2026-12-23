//! Tables blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, DOWNLOAD, MAIL};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::progress::Progress;
use crate::ui::table::{Table, TableBody, TableCell, TableFooter, TableHead, TableHeader, TableRow};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "tables",
    title: "Tables",
    summary: "Rows and columns that do some work: a log to read, rows to act on together, and a budget tracked in the cells.",
    examples: &[
        ("tables-activity-log", "Activity Log Table", "Logs and histories", "A log as a table: who did what, to what, and when, with the kind of action as a badge."),
        ("tables-bulk-actions", "Bulk Actions Table", "Select and act", "A table with a checkbox on every row. Ticking rows brings up a bar with what can be done to all of them."),
        ("tables-budget-tracker", "Budget Tracker Table", "Marks in cells", "A budget by department with a bar in each row for how much is spent. A row over its budget is marked."),
    ],
    source: include_str!("tables.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "tables-activity-log" => tables_activity_log().into_any(),
        "tables-bulk-actions" => tables_bulk_actions().into_any(),
        "tables-budget-tracker" => tables_budget_tracker().into_any(),
        _ => ().into_any(),
    }
}

// <tables-activity-log>
fn tables_activity_log() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h2 class="font-semibold">"Activity"</h2>
                        <p class="text-sm text-muted-foreground">"Everything that changed this week."</p>
                    </div>
                    <Button variant=Variant::Outline size=Size::Sm><Icon d=DOWNLOAD />"Export"</Button>
                </div>
                <div class="mt-5 overflow-x-auto rounded-xl border border-border">
                    <Table>
                        <TableHeader>
                            <TableRow><TableHead>"Who"</TableHead><TableHead>"Action"</TableHead><TableHead>"Target"</TableHead><TableHead class="text-right">"When"</TableHead></TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow>
                                <TableCell><span class="flex items-center gap-2"><Avatar class="size-6"><AvatarFallback>"AO"</AvatarFallback></Avatar>"Amara"</span></TableCell>
                                <TableCell><Badge variant=BadgeVariant::Success>"Deployed"</Badge></TableCell>
                                <TableCell class="font-mono text-xs">"api@2.8.1"</TableCell>
                                <TableCell class="text-right text-muted-foreground">"2 min ago"</TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell><span class="flex items-center gap-2"><Avatar class="size-6"><AvatarFallback>"JK"</AvatarFallback></Avatar>"Jonas"</span></TableCell>
                                <TableCell><Badge variant=BadgeVariant::Warning>"Rolled back"</Badge></TableCell>
                                <TableCell class="font-mono text-xs">"web@4.1.0"</TableCell>
                                <TableCell class="text-right text-muted-foreground">"1 hour ago"</TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell><span class="flex items-center gap-2"><Avatar class="size-6"><AvatarFallback>"RS"</AvatarFallback></Avatar>"Rina"</span></TableCell>
                                <TableCell><Badge variant=BadgeVariant::Secondary>"Invited"</Badge></TableCell>
                                <TableCell class="font-mono text-xs">"leo@northline.dev"</TableCell>
                                <TableCell class="text-right text-muted-foreground">"Yesterday"</TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell><span class="flex items-center gap-2"><Avatar class="size-6"><AvatarFallback>"LT"</AvatarFallback></Avatar>"Leo"</span></TableCell>
                                <TableCell><Badge variant=BadgeVariant::Destructive>"Deleted"</Badge></TableCell>
                                <TableCell class="font-mono text-xs">"staging-db"</TableCell>
                                <TableCell class="text-right text-muted-foreground">"Mon"</TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell><span class="flex items-center gap-2"><Avatar class="size-6"><AvatarFallback>"DN"</AvatarFallback></Avatar>"Dana"</span></TableCell>
                                <TableCell><Badge variant=BadgeVariant::Secondary>"Changed"</Badge></TableCell>
                                <TableCell class="font-mono text-xs">"billing plan"</TableCell>
                                <TableCell class="text-right text-muted-foreground">"Mon"</TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </div>
            </div>
        </section>
    }
}
// </tables-activity-log>

// <tables-bulk-actions>
fn tables_bulk_actions() -> impl IntoView {
    let invoices = [("INV-1042", "Northline", "$4,200", "Paid"), ("INV-1041", "Meridian", "$1,850", "Due"), ("INV-1040", "Quanta", "$960", "Paid"), ("INV-1039", "Halcyon", "$7,310", "Overdue"), ("INV-1038", "Kestrel", "$2,400", "Paid")];
    let picked = RwSignal::new(vec![false; 5]);
    let count = move || picked.with(|rows| rows.iter().filter(|on| **on).count());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="flex min-h-9 flex-wrap items-center justify-between gap-3">
                    <h2 class="font-semibold">"Invoices"</h2>
                    <div class="flex items-center gap-2" class:hidden=move || count() == 0 role="toolbar" aria-label="Actions for the selected invoices">
                        <span class="text-sm text-muted-foreground">{move || format!("{} selected", count())}</span>
                        <Button variant=Variant::Outline size=Size::Sm><Icon d=DOWNLOAD />"Download"</Button>
                        <Button variant=Variant::Outline size=Size::Sm><Icon d=MAIL />"Send reminder"</Button>
                        <Button variant=Variant::Ghost size=Size::Sm on:click=move |_| picked.set(vec![false; 5])>"Clear"</Button>
                    </div>
                </div>
                <div class="mt-4 overflow-x-auto rounded-xl border border-border">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead class="w-10"><Checkbox label="Select every invoice" checked=Signal::derive(move || count() == 5) on_checked_change=Callback::new(move |on| picked.set(vec![on; 5])) /></TableHead>
                                <TableHead>"Invoice"</TableHead><TableHead>"Customer"</TableHead><TableHead>"Status"</TableHead><TableHead class="text-right">"Amount"</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {invoices
                                .into_iter()
                                .enumerate()
                                .map(|(i, (number, customer, amount, status))| view! {
                                    <TableRow>
                                        <TableCell><Checkbox label=format!("Select {number}") checked=Signal::derive(move || picked.with(|rows| rows[i])) on_checked_change=Callback::new(move |on| picked.update(|rows| rows[i] = on)) /></TableCell>
                                        <TableCell class="font-mono text-xs">{number}</TableCell>
                                        <TableCell>{customer}</TableCell>
                                        <TableCell><Badge variant={match status { "Paid" => BadgeVariant::Success, "Overdue" => BadgeVariant::Destructive, _ => BadgeVariant::Secondary }}>{status}</Badge></TableCell>
                                        <TableCell class="text-right tabular-nums">{amount}</TableCell>
                                    </TableRow>
                                })
                                .collect_view()}
                        </TableBody>
                    </Table>
                </div>
            </div>
        </section>
    }
}
// </tables-bulk-actions>

// <tables-budget-tracker>
fn tables_budget_tracker() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h2 class="font-semibold">"Budget, second quarter"</h2>
                        <p class="text-sm text-muted-foreground">"Spent against plan, by department."</p>
                    </div>

                </div>
                <div class="mt-5 overflow-x-auto rounded-xl border border-border">
                    <Table>
                        <TableHeader>
                            <TableRow><TableHead>"Department"</TableHead><TableHead class="text-right">"Budget"</TableHead><TableHead class="text-right">"Spent"</TableHead><TableHead class="w-2/5">"Used"</TableHead></TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow>
                                <TableCell class="font-medium">"Engineering"</TableCell>
                                <TableCell class="text-right tabular-nums">"$240k"</TableCell>
                                <TableCell class="text-right tabular-nums">"$198k"</TableCell>
                                <TableCell><span class="flex items-center gap-3"><Progress aria_label="Engineering budget used" value=82.5 class="flex-1" /><span class="w-12 text-right text-xs tabular-nums text-muted-foreground">"82%"</span></span></TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"Marketing"</TableCell>
                                <TableCell class="text-right tabular-nums">"$120k"</TableCell>
                                <TableCell class="text-right tabular-nums">"$131k"</TableCell>
                                <TableCell><span class="flex items-center gap-3"><Progress aria_label="Marketing budget used" value=100.0 class="flex-1 [&_[data-slot=progress-indicator]]:bg-destructive" /><span class="w-12 text-right text-xs tabular-nums font-medium text-destructive">"109%"</span></span></TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"Sales"</TableCell>
                                <TableCell class="text-right tabular-nums">"$90k"</TableCell>
                                <TableCell class="text-right tabular-nums">"$61k"</TableCell>
                                <TableCell><span class="flex items-center gap-3"><Progress aria_label="Sales budget used" value=67.8 class="flex-1" /><span class="w-12 text-right text-xs tabular-nums text-muted-foreground">"68%"</span></span></TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"Support"</TableCell>
                                <TableCell class="text-right tabular-nums">"$60k"</TableCell>
                                <TableCell class="text-right tabular-nums">"$44k"</TableCell>
                                <TableCell><span class="flex items-center gap-3"><Progress aria_label="Support budget used" value=73.3 class="flex-1" /><span class="w-12 text-right text-xs tabular-nums text-muted-foreground">"73%"</span></span></TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"Design"</TableCell>
                                <TableCell class="text-right tabular-nums">"$45k"</TableCell>
                                <TableCell class="text-right tabular-nums">"$45k"</TableCell>
                                <TableCell><span class="flex items-center gap-3"><Progress aria_label="Design budget used" value=100.0 class="flex-1" /><span class="w-12 text-right text-xs tabular-nums text-muted-foreground">"100%"</span></span></TableCell>
                            </TableRow>
                        </TableBody>
                        <TableFooter>
                            <TableRow><TableCell class="font-medium">"Total"</TableCell><TableCell class="text-right tabular-nums">"$555k"</TableCell><TableCell class="text-right tabular-nums">"$479k"</TableCell><TableCell class="text-xs text-muted-foreground">"86% used, 11 days left"</TableCell></TableRow>
                        </TableFooter>
                    </Table>
                </div>
            </div>
        </section>
    }
}
// </tables-budget-tracker>
