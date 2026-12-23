//! Examples of Table: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CHECK, X};
use crate::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "table",
    title: "Table",
    summary: "Tables for rows of records: plain, striped, dense, with avatars, with vertical lines, without dividers, turned on its side, and a grid of checks.",
    examples: &[
        ("basic-table", "Basic Table", "Standard", "People in a bordered table: name, email, location, status and balance, with the amounts aligned to the end."),
        ("compatibility-table", "Compatibility Table", "Advanced", "CSS features against six browsers, with a check or a cross in every cell and the words for a screen reader."),
        ("dense-table", "Dense Table", "Advanced", "An activity log with short rows and small type, for when many rows should fit on screen."),
        ("striped-table", "Striped Table", "Standard", "Transactions with every other row shaded, which helps the eye stay on a row across wide columns."),
        ("table-with-avatar", "Table with Avatar", "Standard", "A team list where each name has the person's avatar before it."),
        ("table-with-vertical-lines", "Table with Vertical Lines", "Advanced", "Projects in a table with a line between every column as well as every row."),
        ("table-without-dividers", "Table Without Dividers", "Standard", "Products with no lines between the rows: spacing alone keeps them apart."),
        ("vertical-table", "Vertical Table", "Advanced", "One record turned on its side: field names down the first column as row headers, values in the second."),
    ],
    source: include_str!("table.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "basic-table" => basic_table().into_any(),
        "compatibility-table" => compatibility_table().into_any(),
        "dense-table" => dense_table().into_any(),
        "striped-table" => striped_table().into_any(),
        "table-with-avatar" => table_with_avatar().into_any(),
        "table-with-vertical-lines" => table_with_vertical_lines().into_any(),
        "table-without-dividers" => table_without_dividers().into_any(),
        "vertical-table" => vertical_table().into_any(),
        _ => ().into_any(),
    }
}

// <basic-table>
fn basic_table() -> impl IntoView {
    let people = [
        ("John Doe", "john@example.com", "New York", "Active", "$1,250.00"),
        ("Jane Smith", "jane@example.com", "London", "Active", "$600.00"),
        ("Robert Brown", "robert@example.com", "Berlin", "Inactive", "$0.00"),
        ("Emily Davis", "emily@example.com", "Tokyo", "Active", "$2,340.00"),
        ("Michael Wilson", "michael@example.com", "Sydney", "Pending", "$85.50"),
    ];
    view! {
        <div class="w-full max-w-2xl overflow-hidden rounded-lg border">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"Name"</TableHead>
                        <TableHead>"Email"</TableHead>
                        <TableHead>"Location"</TableHead>
                        <TableHead>"Status"</TableHead>
                        <TableHead class="text-end">"Balance"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {people
                        .map(|(name, email, location, status, balance)| view! {
                            <TableRow>
                                <TableCell class="font-medium">{name}</TableCell>
                                <TableCell>{email}</TableCell>
                                <TableCell>{location}</TableCell>
                                <TableCell>{status}</TableCell>
                                <TableCell class="text-end tabular-nums">{balance}</TableCell>
                            </TableRow>
                        })
                        .collect_view()}
                </TableBody>
            </Table>
        </div>
    }
}
// </basic-table>

// <compatibility-table>
fn compatibility_table() -> impl IntoView {
    let browsers = ["Chrome", "Firefox", "Safari", "Edge", "Chrome Android", "Safari iOS"];
    let features = [
        ("Container queries", [true, true, true, true, true, true]),
        ("Anchor positioning", [true, false, true, true, true, true]),
        ("Scroll-driven animations", [true, false, true, true, true, true]),
        ("View transitions", [true, true, true, true, true, true]),
        ("Masonry layout", [false, false, false, false, false, false]),
    ];
    view! {
        <div class="w-full max-w-3xl overflow-hidden rounded-lg border">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"Feature"</TableHead>
                        {browsers.map(|browser| view! { <TableHead class="text-center">{browser}</TableHead> }).collect_view()}
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {features
                        .map(|(feature, support)| view! {
                            <TableRow>
                                <TableCell class="font-medium">{feature}</TableCell>
                                {support
                                    .map(|yes| view! {
                                        <TableCell class="text-center">
                                            <span class=if yes { "inline-flex text-emerald-600 [&_svg]:size-4" } else { "inline-flex text-destructive [&_svg]:size-4" }>
                                                <Icon d=if yes { CHECK } else { X } />
                                                <span class="sr-only">{if yes { "Supported" } else { "Not supported" }}</span>
                                            </span>
                                        </TableCell>
                                    })
                                    .collect_view()}
                            </TableRow>
                        })
                        .collect_view()}
                </TableBody>
            </Table>
        </div>
    }
}
// </compatibility-table>

// <dense-table>
fn dense_table() -> impl IntoView {
    let log = [
        ("001", "User login", "john@example.com", "192.168.1.10", "10:23 AM"),
        ("002", "File uploaded", "jane@example.com", "192.168.1.24", "10:25 AM"),
        ("003", "Password changed", "robert@example.com", "192.168.1.31", "10:31 AM"),
        ("004", "Settings updated", "emily@example.com", "192.168.1.8", "10:40 AM"),
        ("005", "User logout", "john@example.com", "192.168.1.10", "10:52 AM"),
        ("006", "API key created", "michael@example.com", "192.168.1.77", "11:04 AM"),
        ("007", "User login", "sarah@example.com", "192.168.1.52", "11:09 AM"),
    ];
    view! {
        <div class="w-full max-w-2xl overflow-hidden rounded-lg border">
            <Table class="text-xs [&_td]:px-3 [&_td]:py-1 [&_th]:h-8 [&_th]:px-3">
                <TableHeader>
                    <TableRow>
                        <TableHead>"ID"</TableHead>
                        <TableHead>"Event"</TableHead>
                        <TableHead>"User"</TableHead>
                        <TableHead>"IP Address"</TableHead>
                        <TableHead class="text-end">"Time"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {log
                        .map(|(id, event, user, ip, time)| view! {
                            <TableRow>
                                <TableCell class="font-mono">{id}</TableCell>
                                <TableCell>{event}</TableCell>
                                <TableCell>{user}</TableCell>
                                <TableCell class="font-mono">{ip}</TableCell>
                                <TableCell class="text-end tabular-nums">{time}</TableCell>
                            </TableRow>
                        })
                        .collect_view()}
                </TableBody>
            </Table>
        </div>
    }
}
// </dense-table>

// <striped-table>
fn striped_table() -> impl IntoView {
    let transactions = [
        ("TXN-001", "Payment received", "Jan 15, 2026", "$1,200.00"),
        ("TXN-002", "Subscription renewal", "Jan 16, 2026", "-$49.00"),
        ("TXN-003", "Refund issued", "Jan 18, 2026", "-$120.00"),
        ("TXN-004", "Payment received", "Jan 20, 2026", "$860.00"),
        ("TXN-005", "Service fee", "Jan 21, 2026", "-$12.50"),
        ("TXN-006", "Payment received", "Jan 24, 2026", "$430.00"),
    ];
    view! {
        <div class="w-full max-w-2xl overflow-hidden rounded-lg border">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"ID"</TableHead>
                        <TableHead>"Description"</TableHead>
                        <TableHead>"Date"</TableHead>
                        <TableHead class="text-end">"Amount"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody class="[&_tr:nth-child(even)]:bg-muted/50">
                    {transactions
                        .map(|(id, what, date, amount)| view! {
                            <TableRow>
                                <TableCell class="font-medium">{id}</TableCell>
                                <TableCell>{what}</TableCell>
                                <TableCell>{date}</TableCell>
                                <TableCell class="text-end tabular-nums">{amount}</TableCell>
                            </TableRow>
                        })
                        .collect_view()}
                </TableBody>
            </Table>
        </div>
    }
}
// </striped-table>

// <table-with-avatar>
fn table_with_avatar() -> impl IntoView {
    let team = [
        ("Hayden Bleasel", "HB", "hayden@example.com", "Product Designer"),
        ("Ada Lindqvist", "AL", "ada@example.com", "Frontend Engineer"),
        ("Marcus Oyelaran", "MO", "marcus@example.com", "Backend Engineer"),
        ("Priya Raman", "PR", "priya@example.com", "Product Manager"),
    ];
    view! {
        <div class="w-full max-w-2xl overflow-hidden rounded-lg border">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"User"</TableHead>
                        <TableHead>"Email"</TableHead>
                        <TableHead>"Role"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {team
                        .map(|(name, initials, email, role)| view! {
                            <TableRow>
                                <TableCell>
                                    <div class="flex items-center gap-3">
                                        <Avatar>
                                            <AvatarImage alt="" src=format!("https://avatar.vercel.sh/{email}") />
                                            <AvatarFallback>{initials}</AvatarFallback>
                                        </Avatar>
                                        <span class="font-medium">{name}</span>
                                    </div>
                                </TableCell>
                                <TableCell>{email}</TableCell>
                                <TableCell>{role}</TableCell>
                            </TableRow>
                        })
                        .collect_view()}
                </TableBody>
            </Table>
        </div>
    }
}
// </table-with-avatar>

// <table-with-vertical-lines>
fn table_with_vertical_lines() -> impl IntoView {
    let projects = [
        ("Website Redesign", "In Progress", "High", "Ada Lindqvist"),
        ("Mobile App", "Planning", "Medium", "Marcus Oyelaran"),
        ("API Migration", "Done", "High", "Priya Raman"),
        ("Docs Refresh", "In Review", "Low", "Hayden Bleasel"),
    ];
    view! {
        <div class="w-full max-w-2xl overflow-hidden rounded-lg border">
            <Table class="[&_td]:border-e [&_td:last-child]:border-e-0 [&_th]:border-e [&_th:last-child]:border-e-0">
                <TableHeader>
                    <TableRow>
                        <TableHead>"Project"</TableHead>
                        <TableHead>"Status"</TableHead>
                        <TableHead>"Priority"</TableHead>
                        <TableHead>"Assignee"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {projects
                        .map(|(project, status, priority, assignee)| view! {
                            <TableRow>
                                <TableCell class="font-medium">{project}</TableCell>
                                <TableCell>{status}</TableCell>
                                <TableCell>{priority}</TableCell>
                                <TableCell>{assignee}</TableCell>
                            </TableRow>
                        })
                        .collect_view()}
                </TableBody>
            </Table>
        </div>
    }
}
// </table-with-vertical-lines>

// <table-without-dividers>
fn table_without_dividers() -> impl IntoView {
    let products = [
        ("Laptop", "Electronics", "$999.00", 24),
        ("Desk Chair", "Furniture", "$249.00", 12),
        ("Notebook", "Stationery", "$4.50", 310),
        ("Monitor", "Electronics", "$329.00", 18),
        ("Desk Lamp", "Furniture", "$39.00", 57),
    ];
    view! {
        <Table class="w-full max-w-xl [&_tr]:border-0">
            <TableHeader>
                <TableRow>
                    <TableHead>"Product"</TableHead>
                    <TableHead>"Category"</TableHead>
                    <TableHead class="text-end">"Price"</TableHead>
                    <TableHead class="text-end">"Stock"</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {products
                    .map(|(product, category, price, stock)| view! {
                        <TableRow>
                            <TableCell class="font-medium">{product}</TableCell>
                            <TableCell>{category}</TableCell>
                            <TableCell class="text-end tabular-nums">{price}</TableCell>
                            <TableCell class="text-end tabular-nums">{stock}</TableCell>
                        </TableRow>
                    })
                    .collect_view()}
            </TableBody>
        </Table>
    }
}
// </table-without-dividers>

// <vertical-table>
fn vertical_table() -> impl IntoView {
    let profile = [
        ("Full Name", "John Doe"),
        ("Email", "john@example.com"),
        ("Phone", "+1 (555) 010-2030"),
        ("Location", "New York, USA"),
        ("Member Since", "March 2022"),
        ("Role", "Administrator"),
    ];
    view! {
        <div class="w-full max-w-md overflow-hidden rounded-lg border">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"Field"</TableHead>
                        <TableHead>"Value"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {profile
                        .map(|(field, value)| view! {
                            <TableRow>
                                <th scope="row" class="w-40 bg-muted/50 p-2 text-start align-middle font-medium">{field}</th>
                                <TableCell>{value}</TableCell>
                            </TableRow>
                        })
                        .collect_view()}
                </TableBody>
            </Table>
        </div>
    }
}
// </vertical-table>
