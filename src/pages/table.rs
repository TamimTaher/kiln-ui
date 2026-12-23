use crate::icons::*;
use crate::site::Doc;
use crate::ui::button::{Size, Variant};
use crate::ui::data_table::{DataColumn, DataTable};
use crate::ui::dropdown_menu::*;
use crate::ui::popover::Align;
use crate::ui::table::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "table",
    group: "Data",
    title: "Table",
    icon: crate::icons::NAV_TABLE,
    summary: "Rows and columns for invoices, payments and other records people compare, with a caption, a totals footer and sideways scroll.",
    intro: "A table lays out records that share the same fields, such as invoices or payments, so people can compare values down a column. These parts are the HTML table elements with styles: a caption, a footer for totals, and a container that scrolls sideways when the columns don't fit. Sorting, filtering and paging are yours to add. For the fields of a single record, an order or a profile, use a Data List. When the rows are items people reorder or drag between groups, a List fits better.",
    file: "src/ui/table.rs",
    source: include_str!("../ui/table.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::table::*;

view! {
    <Table>
        <TableCaption>"A list of your recent invoices."</TableCaption>
        <TableHeader>
            <TableRow><TableHead>"Invoice"</TableHead><TableHead>"Amount"</TableHead></TableRow>
        </TableHeader>
        <TableBody>
            <TableRow><TableCell>"INV001"</TableCell><TableCell>"$250.00"</TableCell></TableRow>
        </TableBody>
    </Table>
}"#,
    a11y: "The parts render the HTML table elements, so a screen reader announces how many rows and columns there are, reads each cell with its column header and offers its table commands for moving cell by cell. Name the table with TableCaption, which renders a caption, or with `label` on Table. A table wider than its container scrolls inside it, and not every browser puts that box in the tab order. Set `focusable` on Table so the keyboard always reaches it, along with a `label`, which makes the box a region with the same name.",
    keys: &[
        ("Tab", "Moves focus to the next focusable element, such as a button in a cell. With `focusable` set, the scroll container is one of them, ahead of anything inside it."),
        ("Shift+Tab", "Moves focus to the previous focusable element."),
        ("ArrowRight", "While the scroll container has focus, scrolls a table wider than it to the right."),
        ("ArrowLeft", "While the scroll container has focus, scrolls it back to the left."),
    ],
    demos: &[
        ("footer", "Footer", "Three invoices sit above a TableFooter, whose one row stretches Total across the first three columns and puts the amount under Amount. The footer has a muted background and a top border, so it reads as a summary of the rows and not as a fourth invoice. Use a footer for a sum, a count or a balance, and work it out from the same rows you render."),
        ("actions", "Actions", "Three products, each ending in a ghost icon button that opens a menu with Edit, Duplicate and a destructive Delete. Each button's `aria-label` names its product, Open menu for Wireless Mouse, and the row keeps its hover tint while its menu is open. Reach for a row menu when the actions belong to one record and a row of buttons would crowd the cell."),
        ("data_table", "Data table", "The reusable Data Table filters payments by email, sorts by the Email header, and shows columns on demand. Checkboxes select rows, and Previous and Next page through five at a time."),
        ("rtl", "RTL", "Read invoices in Arabic or Hebrew. The invoice number is on the right; a narrow table can scroll left to the amount."),
    ],
    demo_source: include_str!("table.rs"),
    render,
    api: &[
        (
            "Table",
            &[
                ("focusable", "bool", "false", "Puts the scroll container in the tab order."),
                ("label", "Option<String>", "None", "Names the table, and the region when focusable."),
                ("dir", "Option<String>", "None", "Set on the table and its container."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("TableCell", &[("col_span", "Option<u32>", "None", "Columns it spans."), ("class", "String", "\"\"", "Extra classes.")]),
        ("TableHeader / TableBody / TableFooter / TableRow / TableHead / TableCaption", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, footer, actions, data_table, rtl);

const INVOICES: [(&str, &str, &str, &str); 7] = [
    ("INV001", "Paid", "Credit Card", "$250.00"),
    ("INV002", "Pending", "PayPal", "$150.00"),
    ("INV003", "Unpaid", "Bank Transfer", "$350.00"),
    ("INV004", "Paid", "Credit Card", "$450.00"),
    ("INV005", "Paid", "PayPal", "$550.00"),
    ("INV006", "Pending", "Bank Transfer", "$200.00"),
    ("INV007", "Unpaid", "Credit Card", "$300.00"),
];

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Table>
            <TableCaption>"A list of your recent invoices."</TableCaption>
            <TableHeader>
                <TableRow>
                    <TableHead class="w-[100px]">"Invoice"</TableHead>
                    <TableHead>"Status"</TableHead>
                    <TableHead>"Method"</TableHead>
                    <TableHead class="text-end">"Amount"</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {INVOICES
                    .map(|(invoice, status, method, amount)| {
                        view! {
                            <TableRow>
                                <TableCell class="font-medium">{invoice}</TableCell>
                                <TableCell>{status}</TableCell>
                                <TableCell>{method}</TableCell>
                                <TableCell class="text-end">{amount}</TableCell>
                            </TableRow>
                        }
                    })
                    .collect_view()}
            </TableBody>
            <TableFooter>
                <TableRow>
                    <TableCell col_span=3>"Total"</TableCell>
                    <TableCell class="text-end"><bdi>"$2,250.00"</bdi></TableCell>
                </TableRow>
            </TableFooter>
        </Table>
    }
}
// </hero>

// <footer>
fn footer() -> impl IntoView {
    view! {
        <Table>
            <TableCaption>"A list of your recent invoices."</TableCaption>
            <TableHeader>
                <TableRow>
                    <TableHead class="w-[100px]">"Invoice"</TableHead>
                    <TableHead>"Status"</TableHead>
                    <TableHead>"Method"</TableHead>
                    <TableHead class="text-end">"Amount"</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {INVOICES[..3]
                    .iter()
                    .map(|&(invoice, status, method, amount)| {
                        view! {
                            <TableRow>
                                <TableCell class="font-medium">{invoice}</TableCell>
                                <TableCell>{status}</TableCell>
                                <TableCell>{method}</TableCell>
                                <TableCell class="text-end">{amount}</TableCell>
                            </TableRow>
                        }
                    })
                    .collect_view()}
            </TableBody>
            <TableFooter>
                <TableRow>
                    <TableCell col_span=3>"Total"</TableCell>
                    <TableCell class="text-end">"$750.00"</TableCell>
                </TableRow>
            </TableFooter>
        </Table>
    }
}
// </footer>

// <actions>
fn actions() -> impl IntoView {
    let products = [("Wireless Mouse", "$29.99"), ("Mechanical Keyboard", "$129.99"), ("USB-C Hub", "$49.99")];
    view! {
        <Table>
            <TableHeader>
                <TableRow>
                    <TableHead>"Product"</TableHead>
                    <TableHead>"Price"</TableHead>
                    <TableHead class="text-end">"Actions"</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {products
                    .map(|(name, price)| {
                        view! {
                            <TableRow>
                                <TableCell class="font-medium">{name}</TableCell>
                                <TableCell>{price}</TableCell>
                                <TableCell class="text-end">
                                    <DropdownMenu>
                                        <DropdownMenuTrigger attr:aria-label=format!("Open menu for {name}") class="size-8" size=Size::Icon variant=Variant::Ghost>
                                            <Icon d=ELLIPSIS />
                                        </DropdownMenuTrigger>
                                        <DropdownMenuContent align=Align::End>
                                            <DropdownMenuItem>"Edit"</DropdownMenuItem>
                                            <DropdownMenuItem>"Duplicate"</DropdownMenuItem>
                                            <DropdownMenuSeparator />
                                            <DropdownMenuItem variant=ItemVariant::Destructive>"Delete"</DropdownMenuItem>
                                        </DropdownMenuContent>
                                    </DropdownMenu>
                                </TableCell>
                            </TableRow>
                        }
                    })
                    .collect_view()}
            </TableBody>
        </Table>
    }
}
// </actions>

// <data_table>
#[derive(Clone, Copy, PartialEq)]
struct Payment {
    id: &'static str,
    amount: f64,
    status: &'static str,
    email: &'static str,
}

const PAYMENTS: [Payment; 8] = [
    Payment { id: "m5gr84i9", amount: 316.0, status: "success", email: "ken99@example.com" },
    Payment { id: "3u1reuv4", amount: 242.0, status: "success", email: "abe45@example.com" },
    Payment { id: "derv1ws0", amount: 837.0, status: "processing", email: "monserrat44@example.com" },
    Payment { id: "5kma53ae", amount: 874.0, status: "success", email: "silas22@example.com" },
    Payment { id: "bhqecj4p", amount: 721.0, status: "failed", email: "carmella@example.com" },
    Payment { id: "p0x7c2kd", amount: 158.0, status: "pending", email: "noah.lee@example.com" },
    Payment { id: "r8t2m6qa", amount: 495.0, status: "success", email: "ivy.chen@example.com" },
    Payment { id: "w3n9b1ze", amount: 63.0, status: "failed", email: "omar.k@example.com" },
];

fn data_table() -> impl IntoView {
    let columns = vec![
        DataColumn::new("status", "Status", |payment: Payment| {
            view! { <span class="capitalize">{payment.status}</span> }.into_any()
        }),
        DataColumn::new("email", "Email", |payment: Payment| payment.email.into_any())
            .searchable(|payment| payment.email.to_string())
            .sortable_by(|left, right| left.email.cmp(right.email)),
        DataColumn::new("amount", "Amount", |payment: Payment| {
            view! { <span class="font-medium">{format!("${:.2}", payment.amount)}</span> }.into_any()
        }).class("text-end"),
        DataColumn::new("actions", "Actions", |payment: Payment| view! {
            <DropdownMenu>
                <DropdownMenuTrigger attr:aria-label=format!("Open menu for {}", payment.email) class="size-8" size=Size::Icon variant=Variant::Ghost>
                    <Icon d=ELLIPSIS />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End>
                    <DropdownMenuGroup>
                        <DropdownMenuGroupLabel>"Actions"</DropdownMenuGroupLabel>
                        <DropdownMenuItem on:click=move |_| {
                            let _ = window().navigator().clipboard().write_text(payment.id);
                        }>"Copy payment ID"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>"View customer"</DropdownMenuItem>
                    <DropdownMenuItem>"View payment details"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        }.into_any()).hide_heading().hideable(false),
    ];
    view! {
        <DataTable rows=PAYMENTS.to_vec() columns=columns row_key=|payment: &Payment| payment.id.to_string()
            row_label=|payment: &Payment| payment.email.to_string()
            label="Payments" filter_label="Filter emails" selectable=true />
    }
}
// </data_table>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    let paid = lang.text("مدفوع", "שולם");
    let pending = lang.text("قيد الانتظار", "בהמתנה");
    let unpaid = lang.text("غير مدفوع", "טרם שולם");
    let card = lang.text("بطاقة ائتمانية", "כרטיס אשראי");
    let transfer = lang.text("تحويل بنكي", "העברה בנקאית");
    let invoices = [
        ("INV001", paid, card, "$250.00"),
        ("INV002", pending, "PayPal", "$150.00"),
        ("INV003", unpaid, transfer, "$350.00"),
        ("INV004", paid, card, "$450.00"),
        ("INV005", paid, "PayPal", "$550.00"),
        ("INV006", pending, transfer, "$200.00"),
        ("INV007", unpaid, card, "$300.00"),
    ];
    view! {
        <Table dir="rtl">
            <TableCaption>{lang.text("قائمة بفواتيرك الأخيرة.", "רשימת החשבוניות האחרונות שלך.")}</TableCaption>
            <TableHeader>
                <TableRow>
                    <TableHead class="w-[100px]">{lang.text("الفاتورة", "חשבונית")}</TableHead>
                    <TableHead>{lang.text("الحالة", "מצב")}</TableHead>
                    <TableHead>{lang.text("الطريقة", "אמצעי תשלום")}</TableHead>
                    <TableHead class="text-end">{lang.text("المبلغ", "סכום")}</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {invoices
                    .map(|(invoice, status, method, amount)| {
                        view! {
                            <TableRow>
                                <TableCell class="font-medium"><bdi>{invoice}</bdi></TableCell>
                                <TableCell>{status}</TableCell>
                                <TableCell>{method}</TableCell>
                                <TableCell class="text-end"><bdi>{amount}</bdi></TableCell>
                            </TableRow>
                        }
                    })
                    .collect_view()}
            </TableBody>
            <TableFooter>
                <TableRow>
                    <TableCell col_span=3>{lang.text("المجموع", "סך הכול")}</TableCell>
                    <TableCell class="text-end">"$2,250.00"</TableCell>
                </TableRow>
            </TableFooter>
        </Table>
    }
}
// </rtl>
