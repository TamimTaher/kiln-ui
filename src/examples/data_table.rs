//! Live examples for Data Table.

use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Gallery;
use crate::ui::button::{Size, Variant};
use crate::ui::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger};
use crate::ui::popover::Align;
use std::collections::BTreeSet;
use crate::ui::data_table::{DataColumn, DataTable, DataTablePagination, DataTableViewOptions};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "data-table",
    title: "Data Table",
    summary: "Typed rows and columns with sorting, search, selection, and pagination.",
    examples: &[
        ("data-table-inventory", "Interactive Inventory Data Table", "Data Table", "Filter and sort sample stock, hide columns, or select rows across pages."),
        ("data-table-payments", "Payments", "Data Table", "Filter emails, format amounts, select rows, and use payment actions in one table."),
        ("data-table-basic-records", "Basic Table", "Data Table", "Render typed rows without filtering controls or pagination."),
        ("data-table-formatted-cells", "Cell Formatting", "Data Table", "Format amounts as currency and align the numeric column."),
        ("data-table-row-actions", "Row Actions", "Data Table", "Open an action menu for a particular item and inspect its location."),
        ("data-table-page-size", "Pagination", "Data Table", "Move between pages or choose how many rows show at once."),
        ("data-table-sortable-headers", "Sorting", "Data Table", "Cycle numeric sorting through ascending, descending, and the supplied order."),
        ("data-table-search", "Filtering", "Data Table", "Search two columns and see the empty state for queries with no matches."),
        ("data-table-column-visibility", "Column Visibility", "Data Table", "Reveal a column that starts hidden or hide an optional column."),
        ("data-table-row-selection", "Row Selection", "Data Table", "Select rows across pages and read stable selected keys outside the table."),
        ("data-table-column-menu", "Reusable Column Header", "Data Table", "Sort or hide a column from its header menu and restore it from Columns."),
        ("data-table-view-options", "View Options", "Data Table", "Toggle optional columns from a labeled View menu."),
        ("data-table-rtl-payments", "Right-to-Left Table", "Data Table", "Filter, sort, and select payments in Arabic or Hebrew. Open a row menu or show and hide a column."),
    ],
    source: include_str!("data_table.rs"),
    render,
};

pub(crate) fn render(id: &str) -> AnyView {
    match id {
        "hero" | "data-table-inventory" => example().into_any(),
        "data-table-payments" => data_table_payments().into_any(),
        "data-table-basic-records" => data_table_basic_records().into_any(),
        "data-table-formatted-cells" => data_table_formatted_cells().into_any(),
        "data-table-row-actions" => data_table_row_actions().into_any(),
        "data-table-page-size" => data_table_page_size().into_any(),
        "data-table-sortable-headers" => data_table_sortable_headers().into_any(),
        "data-table-search" => data_table_search().into_any(),
        "data-table-column-visibility" => data_table_column_visibility().into_any(),
        "data-table-row-selection" => data_table_row_selection().into_any(),
        "data-table-column-menu" => data_table_column_menu().into_any(),
        "data-table-view-options" => data_table_view_options().into_any(),
        "data-table-rtl-payments" => data_table_rtl_payments().into_any(),
        _ => ().into_any(),
    }
}

// <data-table-basic-records>
fn data_table_basic_records() -> impl IntoView {
    let rows = vec![("A12", "West Hall"), ("B28", "Studio"), ("C16", "Workshop")];
    let columns = vec![
        DataColumn::new("room", "Room", |row: (&str, &str)| row.0.into_any()).hideable(false),
        DataColumn::new("name", "Name", |row: (&str, &str)| row.1.into_any()).hideable(false),
    ];
    view! {
        <DataTable rows=rows columns=columns row_key=|row: &(&str, &str)| row.0.into()
            label="Rooms" paginate=false class="max-w-lg" />
    }
}
// </data-table-basic-records>

// <data-table-formatted-cells>
fn data_table_formatted_cells() -> impl IntoView {
    let rows = vec![("Print order", 12_850_u32), ("Room hire", 7_500), ("Deposit", 2_000)];
    let columns = vec![
        DataColumn::new("charge", "Charge", |row: (&str, u32)| row.0.into_any()).hideable(false),
        DataColumn::new("amount", "Amount", |row: (&str, u32)| {
            let cents = row.1;
            view! { <span class="font-medium">{format!("$\u{2009}{}.{:02}", cents / 100, cents % 100)}</span> }.into_any()
        }).class("text-end tabular-nums").hideable(false),
    ];
    view! {
        <DataTable rows=rows columns=columns row_key=|row: &(&str, u32)| row.0.into()
            label="Charges" paginate=false class="max-w-lg" />
    }
}
// </data-table-formatted-cells>

// <data-table-row-actions>
fn data_table_row_actions() -> impl IntoView {
    let inspected = RwSignal::new(None::<(&str, &str)>);
    let rows = vec![("Adapter", "North shelf"), ("Cable", "South drawer"), ("Stand", "East rack")];
    let columns = vec![
        DataColumn::new("item", "Item", |row: (&str, &str)| row.0.into_any()).hideable(false),
        DataColumn::new("actions", "Actions", move |row: (&str, &str)| view! {
            <DropdownMenu>
                <DropdownMenuTrigger variant=Variant::Ghost size=Size::Sm attr:aria-label=format!("Actions for {}", row.0)>"Actions"</DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End>
                    <DropdownMenuItem on:click=move |_| inspected.set(Some(row))>"Inspect location"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        }.into_any()).hide_heading().hideable(false).class("text-end"),
    ];
    view! {
        <div class="grid w-full max-w-lg gap-2">
            <DataTable rows=rows columns=columns row_key=|row: &(&str, &str)| row.0.into()
                label="Storage items" paginate=false />
            <p class="min-h-5 text-sm text-muted-foreground" role="status">
                {move || inspected.get().map(|(item, location)| format!("{item} is in {location}.")).unwrap_or_default()}
            </p>
        </div>
    }
}
// </data-table-row-actions>

// <data-table-page-size>
fn data_table_page_size() -> impl IntoView {
    let rows = vec!["Alder", "Ash", "Beech", "Birch", "Cedar", "Elm", "Maple", "Oak"];
    let columns = vec![DataColumn::new("tree", "Tree", |row: &str| row.into_any()).hideable(false)];
    view! {
        <DataTable rows=rows columns=columns row_key=|row: &&str| (*row).into()
            label="Trees" page_size=3 page_sizes=vec![3, 5, 8] selectable=true
            pagination=DataTablePagination::Icons { first: "First page", last: "Last page" }
            class="max-w-lg" />
    }
}
// </data-table-page-size>

// <data-table-sortable-headers>
fn data_table_sortable_headers() -> impl IntoView {
    let rows = vec![("Harbor", 18_u32), ("Avenue", 7), ("Park", 34)];
    let columns = vec![
        DataColumn::new("route", "Route", |row: (&str, u32)| row.0.into_any()).hideable(false),
        DataColumn::new("minutes", "Minutes", |row: (&str, u32)| row.1.into_any())
            .sortable_by(|left, right| left.1.cmp(&right.1)).hideable(false).class("text-end tabular-nums"),
    ];
    view! {
        <DataTable rows=rows columns=columns row_key=|row: &(&str, u32)| row.0.into()
            label="Route times" paginate=false class="max-w-lg" />
    }
}
// </data-table-sortable-headers>

// <data-table-search>
fn data_table_search() -> impl IntoView {
    let rows = vec![("Clay", "Studio"), ("Ink", "Workshop"), ("Paper", "Studio"), ("Tape", "Storage")];
    let columns = vec![
        DataColumn::new("supply", "Supply", |row: (&str, &str)| row.0.into_any()).searchable(|row| row.0.into()).hideable(false),
        DataColumn::new("room", "Room", |row: (&str, &str)| row.1.into_any()).searchable(|row| row.1.into()).hideable(false),
    ];
    view! {
        <DataTable rows=rows columns=columns row_key=|row: &(&str, &str)| row.0.into()
            label="Supplies" filter_label="Filter supplies" paginate=false class="max-w-lg" />
    }
}
// </data-table-search>

// <data-table-column-visibility>
fn data_table_column_visibility() -> impl IntoView {
    let rows = vec![("North", "Lena", "N14"), ("East", "Mika", "E08"), ("South", "Jo", "S32")];
    let columns = vec![
        DataColumn::new("section", "Section", |row: (&str, &str, &str)| row.0.into_any()).hideable(false),
        DataColumn::new("guide", "Guide", |row: (&str, &str, &str)| row.1.into_any()),
        DataColumn::new("reference", "Reference", |row: (&str, &str, &str)| row.2.into_any()).initially_visible(false),
    ];
    view! {
        <DataTable rows=rows columns=columns row_key=|row: &(&str, &str, &str)| row.0.into()
            label="Sections" paginate=false class="max-w-lg" />
    }
}
// </data-table-column-visibility>

// <data-table-row-selection>
fn data_table_row_selection() -> impl IntoView {
    let selected = RwSignal::new(BTreeSet::new());
    let rows = vec!["Adapter", "Cable", "Case", "Stand"];
    let columns = vec![DataColumn::new("item", "Item", |row: &str| row.into_any()).hideable(false)];
    view! {
        <div class="grid w-full max-w-lg gap-2">
            <DataTable rows=rows columns=columns row_key=|row: &&str| (*row).into()
                label="Items to pack" selectable=true selection=selected page_size=2 />
            <p class="text-sm" aria-live="polite">{move || selected.with(|keys| {
                if keys.is_empty() { "No items in the packing list.".into() }
                else { format!("Packing list: {}", keys.iter().cloned().collect::<Vec<_>>().join(", ")) }
            })}</p>
        </div>
    }
}
// </data-table-row-selection>

// <data-table-column-menu>
fn data_table_column_menu() -> impl IntoView {
    let rows = vec![("Wednesday", 23_u32), ("Monday", 14), ("Tuesday", 36)];
    let columns = vec![
        DataColumn::new("day", "Day", |row: (&str, u32)| row.0.into_any()).hideable(false),
        DataColumn::new("bookings", "Bookings", |row: (&str, u32)| row.1.into_any())
            .sortable_by(|left, right| left.1.cmp(&right.1)).class("text-end tabular-nums"),
    ];
    view! {
        <DataTable rows=rows columns=columns row_key=|row: &(&str, u32)| row.0.into()
            label="Daily bookings" header_menus=true paginate=false class="max-w-lg" />
    }
}
// </data-table-column-menu>

// <data-table-view-options>
fn data_table_view_options() -> impl IntoView {
    let rows = vec![("Orchard", "Open", 18_u32), ("Meadow", "Closed", 12), ("Creek", "Open", 25)];
    let columns = vec![
        DataColumn::new("site", "Site", |row: (&str, &str, u32)| row.0.into_any()).hideable(false),
        DataColumn::new("status", "Status", |row: (&str, &str, u32)| row.1.into_any()),
        DataColumn::new("capacity", "Capacity", |row: (&str, &str, u32)| row.2.into_any())
            .class("text-end tabular-nums"),
    ];
    view! {
        <DataTable rows=rows columns=columns row_key=|row: &(&str, &str, u32)| row.0.into()
            label="Sites" paginate=false class="max-w-lg"
            view_options=DataTableViewOptions { trigger: "View", heading: "Toggle columns" } />
    }
}
// </data-table-view-options>

// <payments-table>
fn payments_table(lang: Option<&'static str>) -> impl IntoView {
    use crate::icons::{Icon, ELLIPSIS};
    use crate::ui::clipboard::use_clipboard;
    use crate::ui::data_table::DataTableLabels;

    type Payment = (&'static str, &'static str, &'static str, u32);
    let text = move |en: &'static str, ar, he| match lang {
        Some("ar") => ar,
        Some("he") => he,
        _ => en,
    };
    let done = text("Confirmed", "مؤكد", "אושר");
    let processing = text("Processing", "قيد المعالجة", "בעיבוד");
    let refunded = text("Refunded", "مسترد", "הוחזר");
    let pending = text("Pending", "قيد الانتظار", "בהמתנה");
    let rows = vec![
        ("PM-104", "nora@example.com", done, 240),
        ("PM-109", "mika@example.com", processing, 85),
        ("PM-112", "dan@example.com", refunded, 120),
        ("PM-116", "salma@example.com", pending, 75),
        ("PM-120", "noam@example.com", done, 310),
    ];
    let defaults = DataTableLabels::default();
    let labels = DataTableLabels {
        columns: text(defaults.columns, "الأعمدة", "עמודות"),
        select_all: text(defaults.select_all, "تحديد كل الصفوف", "בחירת כל השורות"),
        select_row: match lang {
            Some("ar") => |row| format!("تحديد {row}"),
            Some("he") => |row| format!("בחירת {row}"),
            _ => defaults.select_row,
        },
        rows: text(defaults.rows, "الصفوف", "שורות"),
        sort_ascending: text(defaults.sort_ascending, "ترتيب تصاعدي", "מיון בסדר עולה"),
        sort_descending: text(defaults.sort_descending, "ترتيب تنازلي", "מיון בסדר יורד"),
        hide_column: text(defaults.hide_column, "إخفاء العمود", "הסתרת העמודה"),
        choose_column: text(defaults.choose_column, "اختر عمودًا لعرضه.", "בחרו עמודה להצגה."),
        empty: text(defaults.empty, "لا توجد نتائج.", "אין תוצאות."),
        selection_count: match lang {
            Some("ar") => |count, total| format!("تم تحديد {count} من {total}"),
            Some("he") => |count, total| format!("נבחרו {count} מתוך {total}"),
            _ => defaults.selection_count,
        },
        page_size: text(defaults.page_size, "الصفوف في الصفحة", "שורות בעמוד"),
        page_count: match lang {
            Some("ar") => |page, total| format!("الصفحة {page} من {total}"),
            Some("he") => |page, total| format!("עמוד {page} מתוך {total}"),
            _ => defaults.page_count,
        },
        previous: text(defaults.previous, "السابق", "הקודם"),
        next: text(defaults.next, "التالي", "הבא"),
    };
    let feedback = RwSignal::new(None::<String>);
    let status = DataColumn::new("status", text("Status", "الحالة", "מצב"), |row: Payment| row.2.into_any());
    let status = if lang.is_some() { status.searchable(|row| row.2.into()) } else { status };
    let columns = vec![
        status,
        DataColumn::new("email", text("Email", "البريد الإلكتروني", "דוא״ל"), |row: Payment| {
            view! { <bdi>{row.1}</bdi> }.into_any()
        }).searchable(|row| row.1.into()).sortable_by(|a, b| a.1.cmp(b.1)).hideable(lang.is_none()),
        DataColumn::new("amount", text("Amount", "المبلغ", "סכום"), |row: Payment| {
            view! { <bdi>{format!("${}.00", row.3)}</bdi> }.into_any()
        }).sortable_by(|a, b| a.3.cmp(&b.3)).class("text-end tabular-nums"),
        DataColumn::new("actions", text("Actions", "الإجراءات", "פעולות"), move |row: Payment| {
            let (_, copy) = use_clipboard(Signal::derive(move || row.0.to_owned()), 2_000, Some(Callback::new(move |_| {
                feedback.set(Some(text("Payment ID copied", "تم نسخ رقم الدفعة", "מספר התשלום הועתק").into()));
            })));
            view! {
                <DropdownMenu>
                    <DropdownMenuTrigger variant=Variant::Ghost size=Size::IconSm
                        attr:aria-label=format!("{} {}", text("Actions for payment", "إجراءات الدفعة", "פעולות לתשלום"), row.0)>
                        <Icon d=ELLIPSIS />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::End>
                        <DropdownMenuItem on:click=move |_| {
                            feedback.set(None);
                            copy();
                        }>{text("Copy payment ID", "نسخ رقم الدفعة", "העתקת מספר התשלום")}</DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem on:click=move |_| {
                            feedback.set(Some(format!("{} \u{2068}{}\u{2069}", text("Customer", "العميل", "לקוח"), row.1)));
                        }>{text("View customer", "عرض العميل", "הצגת לקוח")}</DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| {
                            feedback.set(Some(format!("\u{2068}{}\u{2069} · {} · \u{2068}${}.00\u{2069}", row.0, row.2, row.3)));
                        }>{text("View payment details", "عرض تفاصيل الدفعة", "פרטי התשלום")}</DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            }.into_any()
        }).hideable(false).hide_heading(),
    ];
    view! {
        <div lang=lang dir=lang.map(|_| "rtl") class="w-full min-w-0 max-w-xl">
            <DataTable rows=rows columns=columns row_key=|row: &Payment| row.0.into() row_label=|row: &Payment| row.1.into()
                label=text("Payments", "المدفوعات", "תשלומים") filter_label=text("Filter emails", "تصفية المدفوعات", "סינון תשלומים")
                labels=labels page_size=3 page_sizes=vec![3, 5] selectable=true header_menus=lang.is_some() />
            <p role="status" class="mt-2 empty:mt-0 break-words text-sm text-muted-foreground">{move || feedback.get()}</p>
        </div>
    }
}
// </payments-table>

// <data-table-payments>
// Include demo: payments-table
fn data_table_payments() -> impl IntoView {
    payments_table(None)
}
// </data-table-payments>

// <data-table-rtl-payments>
// Include demo: payments-table
fn data_table_rtl_payments() -> impl IntoView {
    payments_table(Some(RtlLanguage::current().code()))
}
// </data-table-rtl-payments>

// <data-table-inventory>
// <hero>
fn example() -> impl IntoView {
    #[derive(Clone, PartialEq)]
    struct Stock {
        id: &'static str,
        item: &'static str,
        location: &'static str,
        units: u32,
    }

    let rows = vec![
        Stock { id: "A14", item: "Adapter", location: "North", units: 32 },
        Stock { id: "A08", item: "Cable", location: "South", units: 19 },
        Stock { id: "A21", item: "Case", location: "North", units: 3 },
        Stock { id: "A16", item: "Charger", location: "East", units: 47 },
        Stock { id: "A42", item: "Display", location: "South", units: 8 },
        Stock { id: "A32", item: "Hub", location: "East", units: 12 },
        Stock { id: "A03", item: "Stand", location: "North", units: 26 },
    ];
    let columns = vec![
        DataColumn::new("item", "Item", |row: Stock| row.item.into_any())
            .searchable(|row| row.item.into()).sortable_by(|left, right| left.item.cmp(right.item)),
        DataColumn::new("location", "Location", |row: Stock| row.location.into_any())
            .searchable(|row| row.location.into()),
        DataColumn::new("units", "Units", |row: Stock| row.units.into_any())
            .sortable_by(|left, right| left.units.cmp(&right.units)).class("text-end tabular-nums"),
    ];
    view! {
        <DataTable rows=rows columns=columns row_key=|row: &Stock| row.id.into()
            label="Inventory" filter_label="Filter inventory" selectable=true page_size=4 class="max-w-xl" />
    }
}
// </hero>
// </data-table-inventory>
