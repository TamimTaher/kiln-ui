//! A typed, client-side table for caller-provided rows and columns.

use super::button::{Button, Size, Variant};
use super::checkbox::Checkbox;
use super::class::merge;
use super::dropdown_menu::{next_id, DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger};
use super::icon::Icon;
use super::input::Input;
use super::popover::Align;
use super::select::Select;
use super::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use leptos::prelude::*;
use std::{cmp::Ordering, collections::{BTreeMap, BTreeSet}, sync::Arc};

const SORT: &str = "M21 16l-4 4-4-4M17 20V4M3 8l4-4 4 4M7 4v16";
const UP: &str = "M12 20V4M5 11l7-7 7 7";
const DOWN: &str = "M12 4v16M5 13l7 7 7-7";
const CHEVRON_DOWN: &str = "M6 9l6 6 6-6";
const PREVIOUS: &str = "M15 18l-6-6 6-6";
const NEXT: &str = "M9 18l6-6-6-6";
const FIRST: &str = "M11 17l-5-5 5-5m7 10-5-5 5-5";
const LAST: &str = "M6 17l5-5-5-5m7 10 5-5-5-5";
const VIEW: &str = "M14 17H5M19 7h-9M14 17a3 3 0 1 0 6 0a3 3 0 1 0-6 0M4 7a3 3 0 1 0 6 0a3 3 0 1 0-6 0";

/// Text buttons or compact icon buttons with first and last page controls.
#[derive(Clone, Copy, Default)]
pub enum DataTablePagination {
    #[default]
    Text,
    Icons { first: &'static str, last: &'static str },
}

/// Labels for the optional View button and its column checklist.
#[derive(Clone, Copy)]
pub struct DataTableViewOptions {
    pub trigger: &'static str,
    pub heading: &'static str,
}

/// The table's interactive labels. The default keeps the English UI.
#[derive(Clone, Copy)]
pub struct DataTableLabels {
    pub columns: &'static str,
    pub select_all: &'static str,
    pub select_row: fn(&str) -> String,
    pub rows: &'static str,
    pub sort_ascending: &'static str,
    pub sort_descending: &'static str,
    pub hide_column: &'static str,
    pub choose_column: &'static str,
    pub empty: &'static str,
    pub selection_count: fn(usize, usize) -> String,
    pub page_size: &'static str,
    pub page_count: fn(usize, usize) -> String,
    pub previous: &'static str,
    pub next: &'static str,
}

impl Default for DataTableLabels {
    fn default() -> Self {
        Self {
            columns: "Columns",
            select_all: "Select all rows",
            select_row: |row| format!("Select {row}"),
            rows: "Rows",
            sort_ascending: "Sort ascending",
            sort_descending: "Sort descending",
            hide_column: "Hide column",
            choose_column: "Choose a column to show.",
            empty: "No results.",
            selection_count: |count, total| format!("{count} of {total} row(s) selected."),
            page_size: "Rows per page",
            page_count: |page, count| format!("Page {page} of {count}"),
            previous: "Previous",
            next: "Next",
        }
    }
}

type Compare<T> = Arc<dyn Fn(&T, &T) -> Ordering + Send + Sync>;
type SearchText<T> = Arc<dyn Fn(&T) -> String + Send + Sync>;

#[derive(Clone)]
pub struct DataColumn<T> {
    id: &'static str,
    label: &'static str,
    cell: Arc<dyn Fn(T) -> AnyView + Send + Sync>,
    compare: Option<Compare<T>>,
    search: Option<SearchText<T>>,
    hideable: bool,
    initially_visible: bool,
    hidden_heading: bool,
    class: &'static str,
}

impl<T> DataColumn<T> {
    /// Column IDs must be unique within a table.
    pub fn new(
        id: &'static str,
        label: &'static str,
        cell: impl Fn(T) -> AnyView + Send + Sync + 'static,
    ) -> Self {
        Self {
            id, label, cell: Arc::new(cell), compare: None, search: None,
            hideable: true, initially_visible: true, hidden_heading: false, class: "",
        }
    }

    pub fn sortable_by(mut self, compare: impl Fn(&T, &T) -> Ordering + Send + Sync + 'static) -> Self {
        self.compare = Some(Arc::new(compare));
        self
    }

    pub fn searchable(mut self, text: impl Fn(&T) -> String + Send + Sync + 'static) -> Self {
        self.search = Some(Arc::new(text));
        self
    }

    pub fn hideable(mut self, hideable: bool) -> Self {
        self.hideable = hideable;
        self
    }

    pub fn initially_visible(mut self, visible: bool) -> Self {
        self.initially_visible = visible;
        self
    }

    pub fn hide_heading(mut self) -> Self {
        self.hidden_heading = true;
        self
    }

    pub fn class(mut self, class: &'static str) -> Self {
        self.class = class;
        self
    }
}

/// Sorts and filters the supplied data, and keeps selection by stable row key.
#[component]
pub fn DataTable<T>(
    #[prop(into)] rows: Signal<Vec<T>>,
    columns: Vec<DataColumn<T>>,
    row_key: fn(&T) -> String,
    #[prop(optional)] row_label: Option<fn(&T) -> String>,
    #[prop(default = "Records".to_string(), into)] label: String,
    #[prop(default = "Filter rows".to_string(), into)] filter_label: String,
    #[prop(default = 5)] page_size: usize,
    #[prop(optional)] page_sizes: Vec<usize>,
    #[prop(default = true)] paginate: bool,
    #[prop(optional)] pagination: DataTablePagination,
    #[prop(optional)] selectable: bool,
    #[prop(optional)] selection: Option<RwSignal<BTreeSet<String>>>,
    #[prop(optional)] header_menus: bool,
    #[prop(optional)] view_options: Option<DataTableViewOptions>,
    #[prop(optional, into)] dir: Option<String>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] labels: DataTableLabels,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let allow_filter = columns.iter().any(|column| column.search.is_some());
    let allow_columns = columns.iter().any(|column| column.hideable);
    let visibility = StoredValue::new(columns.iter().map(|column| {
        RwSignal::new(column.initially_visible || !column.hideable)
    }).collect::<Vec<_>>());
    let columns = StoredValue::new(columns);
    let visible = Memo::new(move |_| visibility.with_value(|columns| {
        columns.iter().enumerate().filter_map(|(index, visible)| visible.get().then_some(index)).collect::<Vec<_>>()
    }));
    let filter = RwSignal::new(String::new());
    let sort = RwSignal::new(None::<(&'static str, bool)>);
    let selected = selection.unwrap_or_else(|| RwSignal::new(BTreeSet::new()));
    let page = RwSignal::new(0usize);
    let page_sizes = page_sizes.into_iter().filter(|size| *size > 0).collect::<BTreeSet<_>>();
    let page_size = page_size.max(1);
    let size_choices = if page_sizes.is_empty() { None } else {
        Some(page_sizes.into_iter().chain([page_size]).collect::<BTreeSet<_>>())
    };
    let size = RwSignal::new(page_size);

    if selectable {
        Effect::new(move |_| {
            let keys = rows.with(|rows| rows.iter().map(row_key).collect::<BTreeSet<_>>());
            if !selected.with_untracked(|selected| selected.is_subset(&keys)) {
                selected.update(|selected| selected.retain(|key| keys.contains(key)));
            }
        });
    }

    let filtered = Memo::new(move |_| {
        let needle = filter.get().trim().to_lowercase();
        let sort = sort.get();
        columns.with_value(|columns| {
            let mut filtered = rows.with(|rows| rows.iter().filter(|row| {
                needle.is_empty() || columns.iter().filter_map(|column| column.search.as_ref())
                    .any(|text| text(row).to_lowercase().contains(&needle))
            }).cloned().collect::<Vec<_>>());
            if let Some((column, ascending)) = sort {
                if let Some(compare) = columns.iter().find(|spec| spec.id == column).and_then(|spec| spec.compare.as_ref()) {
                    filtered.sort_by(|a, b| if ascending { compare(a, b) } else { compare(b, a) });
                }
            }
            filtered
        })
    });
    let page_count = Memo::new(move |_| if paginate {
        filtered.with(|rows| rows.len().div_ceil(size.get()).max(1))
    } else { 1 });
    let page_index = move || page.get().min(page_count.get() - 1);
    let at_first_page = Signal::derive(move || page_index() == 0);
    let at_last_page = Signal::derive(move || page_index() + 1 == page_count.get());
    let previous_page = move || page.set(page_index().saturating_sub(1));
    let next_page = move || page.set((page_index() + 1).min(page_count.get() - 1));
    Effect::new(move |_| {
        let last = page_count.get() - 1;
        if page.get_untracked() > last {
            page.set(last);
        }
    });
    let page_rows = Memo::new(move |_| filtered.with(|rows| {
        if paginate {
            rows.iter().skip(page_index() * size.get()).take(size.get()).cloned().collect::<Vec<_>>()
        } else {
            rows.clone()
        }
    }));
    let rows_by_key = Memo::new(move |_| page_rows.with(|rows| {
        rows.iter().map(|row| (row_key(row), row.clone())).collect::<BTreeMap<_, _>>()
    }));
    let page_keys = Memo::new(move |_| page_rows.with(|rows| rows.iter().map(row_key).collect::<BTreeSet<_>>()));
    let selected_on_page = Memo::new(move |_| page_keys.with(|keys| {
        selected.with(|selected| keys.intersection(selected).count())
    }));
    let all_on_page = Signal::derive(move || page_keys.with(|keys| !keys.is_empty() && selected_on_page.get() == keys.len()));
    let partial_page = Signal::derive(move || selected_on_page.get() > 0 && !all_on_page.get());

    view! {
        <div data-slot="data-table" dir=dir class=merge("w-full min-w-0", &class)>
            {(allow_filter || allow_columns).then(|| view! {
                <div data-slot="data-table-toolbar" class="flex flex-wrap items-center gap-2 pb-3">
                    {allow_filter.then(|| view! {
                        <Input
                            attr:aria-label=filter_label.clone()
                            attr:placeholder=filter_label
                            attr:r#type="search"
                            class="min-w-[min(7rem,100%)] max-w-sm flex-1"
                            on:input=move |event| {
                                filter.set(event_target_value(&event));
                                page.set(0);
                            }
                        />
                    })}
                    {allow_columns.then(|| view! {
                        <DropdownMenu>
                            <DropdownMenuTrigger class="ms-auto shrink-0">
                                {view_options.map(|_| view! { <Icon d=VIEW /> })}
                                {view_options.map_or(labels.columns, |options| options.trigger)}
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align=Align::End>
                                <DropdownMenuGroup>
                                    {view_options.map(|options| view! {
                                        <DropdownMenuGroupLabel>{options.heading}</DropdownMenuGroupLabel>
                                        <DropdownMenuSeparator />
                                    })}
                                    {columns.with_value(|columns| columns.iter().enumerate().filter(|(_, column)| column.hideable).map(|(index, column)| {
                                        let shown = visibility.with_value(|visibility| visibility[index]);
                                        let name = column.label;
                                        view! { <DropdownMenuCheckboxItem checked=shown>{name}</DropdownMenuCheckboxItem> }
                                    }).collect_view())}
                                </DropdownMenuGroup>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    })}
                </div>
            })}
            <div class="overflow-hidden rounded-lg border border-border">
            <Table label=label focusable=true>
                <TableHeader>
                    <TableRow>
                        {selectable.then(|| view! {
                            <TableHead attr:scope="col" class="w-9">
                                <Checkbox
                                    label=labels.select_all
                                    checked=all_on_page
                                    indeterminate=partial_page
                                    on_checked_change=move |on| {
                                        let keys = page_keys.get_untracked();
                                        selected.update(|selected| {
                                            if on {
                                                selected.extend(keys);
                                            } else {
                                                selected.retain(|key| !keys.contains(key));
                                            }
                                        });
                                    }
                                />
                            </TableHead>
                        })}
                        {move || {
                            let indices = visible.get();
                            if indices.is_empty() {
                                return view! { <TableHead attr:scope="col">{labels.rows}</TableHead> }.into_any();
                            }
                            columns.with_value(|columns| indices.into_iter().map(|index| {
                                let column=&columns[index];
                                let name=column.label;
                                let id=column.id;
                                let direction=move || sort.get().and_then(|(active, ascending)| (active==id).then_some(ascending));
                                let sortable = column.compare.is_some();
                                let aria_sort = move || direction().map(|ascending| if ascending { "ascending" } else { "descending" });
                                let set_sort = move |ascending| {
                                    sort.set(Some((id, ascending)));
                                    page.set(0);
                                };
                                if header_menus && (sortable || column.hideable) {
                                    let shown = visibility.with_value(|visibility| visibility[index]);
                                    let can_hide = column.hideable;
                                    view! {
                                        <TableHead class=column.class attr:scope="col" attr:aria-sort=aria_sort>
                                            <DropdownMenu>
                                                <DropdownMenuTrigger variant=Variant::Ghost size=Size::Sm class="-ms-2">
                                                    {name}
                                                    {move || view! { <Icon d=match direction() { Some(true) => UP, Some(false) => DOWN, None if sortable => SORT, None => CHEVRON_DOWN } /> }}
                                                </DropdownMenuTrigger>
                                                <DropdownMenuContent>
                                                    {sortable.then(|| view! {
                                                        <DropdownMenuItem on:click=move |_| set_sort(true)>{labels.sort_ascending}</DropdownMenuItem>
                                                        <DropdownMenuItem on:click=move |_| set_sort(false)>{labels.sort_descending}</DropdownMenuItem>
                                                    })}
                                                    {can_hide.then(|| view! { <DropdownMenuItem on:click=move |_| shown.set(false)>{labels.hide_column}</DropdownMenuItem> })}
                                                </DropdownMenuContent>
                                            </DropdownMenu>
                                        </TableHead>
                                    }.into_any()
                                } else if sortable {
                                    view! {
                                        <TableHead class=column.class attr:scope="col" attr:aria-sort=aria_sort>
                                            <Button variant=Variant::Ghost size=Size::Sm class="-ms-2" on:click=move |_| {
                                                sort.update(|current| {
                                                    *current = match *current {
                                                        Some((active, true)) if active == id => Some((id, false)),
                                                        Some((active, false)) if active == id => None,
                                                        _ => Some((id, true)),
                                                    };
                                                });
                                                page.set(0);
                                            }>
                                                {name}
                                                {move || view! { <Icon d=match direction() { Some(true) => UP, Some(false) => DOWN, None => SORT } /> }}
                                            </Button>
                                        </TableHead>
                                    }.into_any()
                                } else {
                                    let heading_class = if column.hidden_heading { "sr-only" } else { "" };
                                    view! { <TableHead class=column.class attr:scope="col"><span class=heading_class>{name}</span></TableHead> }.into_any()
                                }
                            }).collect_view()).into_any()
                        }}
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <Show when=move || !visible.with(Vec::is_empty) && !page_rows.with(Vec::is_empty)
                        fallback=move || {
                            let count = visible.with(Vec::len);
                            let span = (count.max(1) + usize::from(selectable)) as u32;
                            let message = if count == 0 { labels.choose_column } else { labels.empty };
                            view! { <TableRow><TableCell col_span=span class="h-24 text-center">{message}</TableCell></TableRow> }
                        }
                    >
                      <For each=move || page_rows.with(|rows| rows.iter().map(row_key).collect::<Vec<_>>())
                        key=|key| key.clone()
                        children=move |key: String| {
                            let key = Arc::new(key);
                            let display_key = key.clone();
                            let checked = Signal::derive(move || selected.with(|keys| keys.contains(display_key.as_str())));
                            let row_id = key.clone();
                            let row = Memo::new(move |_| rows_by_key.with(|rows| rows.get(row_id.as_str()).cloned()));
                            let select_label = (labels.select_row)(&row.with_untracked(|row| {
                                row_label.zip(row.as_ref()).map_or_else(|| key.as_ref().clone(), |(name, row)| name(row))
                            }));
                            let cells = move || {
                                row.get().map(|row| columns.with_value(|columns| {
                                    visible.get().into_iter().map(|index| {
                                        let column = &columns[index];
                                        let class = column.class;
                                        let content = (column.cell)(row.clone());
                                        view! { <TableCell class=class>{content}</TableCell> }
                                    }).collect_view()
                                }))
                            };
                            view! {
                                <TableRow attr:data-state=move || (selectable && checked.get()).then_some("selected")>
                                    {selectable.then(|| view! {
                                        <TableCell>
                                            <Checkbox label=select_label checked=checked on_checked_change=move |on| {
                                                selected.update(|keys| {
                                                    if on { keys.insert(key.as_ref().clone()); }
                                                    else { keys.remove(key.as_str()); }
                                                });
                                            } />
                                        </TableCell>
                                    })}
                                    {cells}
                                </TableRow>
                            }
                        } />
                    </Show>
                </TableBody>
            </Table>
            </div>
            {(paginate || selectable).then(|| view! {
            <div data-slot="data-table-footer" class="flex flex-wrap items-center gap-x-4 gap-y-2 pt-3 text-sm">
                {selectable.then(|| view! {
                    <p role="status" class="min-w-0 text-muted-foreground">
                        {move || filtered.with(|rows| {
                            let count = selected.with(|keys| rows.iter().filter(|row| keys.contains(&row_key(row))).count());
                            (labels.selection_count)(count, rows.len())
                        })}
                    </p>
                })}
                {paginate.then(|| view! {
                    <div data-slot="data-table-pagination" class="ms-auto flex max-w-full flex-wrap items-center justify-end gap-2">
                    {size_choices.map(|choices| {
                        let size_id = next_id("data-table-page-size");
                        view! {
                            <div class="flex items-center gap-1.5">
                                <label for=size_id.clone() class="text-muted-foreground">{labels.page_size}</label>
                                <Select id=size_id label=labels.page_size class="bg-background"
                                    value=Signal::derive(move || size.get().to_string()) on_change=move |value: String| {
                                        if let Ok(chosen) = value.parse::<usize>() {
                                            size.set(chosen.max(1));
                                            page.set(0);
                                        }
                                    }>
                                    {choices.into_iter().map(|choice| view! {
                                        <option value=choice.to_string()>{choice}</option>
                                    }).collect_view()}
                                </Select>
                            </div>
                        }
                    })}
                    <span class="shrink-0 whitespace-nowrap text-muted-foreground tabular-nums">{move || (labels.page_count)(page_index() + 1, page_count.get())}</span>
                    <div class="flex items-center gap-1.5">
                        {match pagination {
                            DataTablePagination::Text => view! {
                                <Button variant=Variant::Outline size=Size::Sm disabled=at_first_page on:click=move |_| previous_page()>{labels.previous}</Button>
                                <Button variant=Variant::Outline size=Size::Sm disabled=at_last_page on:click=move |_| next_page()>{labels.next}</Button>
                            }.into_any(),
                            DataTablePagination::Icons { first, last } => view! {
                                <PageButton label=first icon=FIRST disabled=at_first_page go=move |_| page.set(0) />
                                <PageButton label=labels.previous icon=PREVIOUS disabled=at_first_page go=move |_| previous_page() />
                                <PageButton label=labels.next icon=NEXT disabled=at_last_page go=move |_| next_page() />
                                <PageButton label=last icon=LAST disabled=at_last_page go=move |_| page.set(page_count.get() - 1) />
                            }.into_any(),
                        }}
                    </div>
                    </div>
                })}
            </div>
            })}
        </div>
    }
}

#[component]
fn PageButton(
    label: &'static str,
    icon: &'static str,
    disabled: Signal<bool>,
    #[prop(into)] go: Callback<()>,
) -> impl IntoView {
    view! {
        <Button variant=Variant::Outline size=Size::IconSm attr:aria-label=label disabled=disabled on:click=move |_| go.run(())>
            <span class="flex rtl:rotate-180"><Icon d=icon /></span>
        </Button>
    }
}
