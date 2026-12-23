use crate::site::Doc;

pub const DOC: Doc = Doc {
    slug: "data-table",
    group: "Data",
    title: "Data Table",
    icon: crate::icons::NAV_TABLE,
    summary: "Sort, filter, page, and select typed rows using reusable column definitions.",
    intro: "DataTable builds on the native Table components and owns client-side sorting, filtering, pagination, and column visibility. Define columns for your row type and return a stable, unique key for each row. Search matches any column marked searchable. Selection stays with the row key across sorting, filtering, and pagination.",
    file: "src/ui/data_table.rs",
    source: include_str!("../ui/data_table.rs"),
    depends: &["table", "button", "checkbox", "dropdown-menu", "input", "select"],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"
use crate::ui::data_table::{DataColumn, DataTable};
use leptos::prelude::*;

let rows = vec![("sku-1", "Adapter"), ("sku-2", "Cable")];
let columns = vec![
    DataColumn::new("item", "Item", |row: (&str, &str)| row.1.into_any())
        .searchable(|row| row.1.to_string())
        .sortable_by(|a, b| a.1.cmp(b.1)),
];

view! {
    <DataTable rows=rows columns=columns row_key=|row| row.0.to_string() label="Inventory" />
}
"#,
    a11y: "The table uses native headings and cells. Sortable headers are buttons that expose the current direction. Checkboxes label each row, and the header checkbox distinguishes a partial selection from a full page selection. Tab to the named table region and use the arrow keys to scroll wide tables on narrow screens.",
    keys: &[("Tab", "Moves between search, column controls, sortable headers, row controls, and pagination.")],
    demos: &[
        ("data-table-payments", "Payments", "Filter by email, sort and select payments, and inspect a customer or payment from the row menu."),
        ("data-table-page-size", "Pagination", "Choose a page size, jump to the first or last page, and select rows across pages."),
        ("data-table-view-options", "View Options", "Open the View menu to show or hide columns."),
        ("data-table-rtl-payments", "RTL", "Search, sort, select, and page through payments in Arabic or Hebrew. Change column visibility or open a row menu."),
    ],
    demo_source: include_str!("../examples/data_table.rs"),
    render: crate::examples::data_table::render,
    api: &[
        ("DataTable", &[
            ("rows", "Signal<Vec<T>>", "required", "Caller-provided records. T implements Clone, PartialEq, Send, and Sync."),
            ("columns", "Vec<DataColumn<T>>", "required", "Unique column definitions and cell renderers."),
            ("row_key", "fn(&T) -> String", "required", "Stable, unique key per record."),
            ("row_label", "Option<fn(&T) -> String>", "None", "Accessible row name. Defaults to the row key."),
            ("selectable", "bool", "false", "Shows row selection."),
            ("selection", "Option<RwSignal<BTreeSet<String>>>", "None", "Shares selected row keys with the caller."),
            ("page_size", "usize", "5", "Initial rows per page."),
            ("page_sizes", "Vec<usize>", "empty", "Optional choices in the rows-per-page control."),
            ("paginate", "bool", "true", "Shows pagination controls and limits the visible rows to one page."),
            ("pagination", "DataTablePagination", "Text", "Use Icons with first and last page labels for compact buttons and page jumps."),
            ("header_menus", "bool", "false", "Provides sort and hide actions from column headers."),
            ("view_options", "Option<DataTableViewOptions>", "None", "Use an icon button with a custom trigger label and a heading in the column checklist."),
            ("dir", "Option<String>", "None", "Overrides the inherited text direction."),
            ("label / filter_label", "String", "Records / Filter rows", "Table and filter names."),
            ("labels", "DataTableLabels", "English", "Labels and formatters for column controls, selection, pagination, and empty states."),
        ]),
        ("DataColumn", &[
            ("new(id, label, cell)", "DataColumn<T>", "required", "Stable ID, header text, and a cell renderer."),
            ("sortable_by(compare) / searchable(text)", "DataColumn<T>", "—", "Adds a comparator or searchable text."),
            ("hideable / initially_visible", "DataColumn<T>", "true", "Configures column visibility controls."),
            ("hide_heading / class", "DataColumn<T>", "—", "Visually hides the header label or adds cell and header classes."),
        ]),
    ],
};
