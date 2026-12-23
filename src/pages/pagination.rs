use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::field::*;
use crate::ui::pagination::*;
use crate::ui::select::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "pagination",
    group: "Navigation",
    title: "Pagination",
    icon: crate::icons::ELLIPSIS,
    summary: "Page links: previous, next, the numbered pages and an ellipsis for the gaps, with the current page marked for screen readers.",
    intro: "Pagination splits a long list across numbered pages and gives people the controls to move through them: previous and next, the page numbers, and an ellipsis where the run is cut short. When each page is a link, page 12 has an address that can be bookmarked, shared and crawled. It sits under search results, a table of orders or a blog archive. For the steps of a single task, such as a checkout, use Steps instead.",
    file: "src/ui/pagination.rs",
    source: include_str!("../ui/pagination.rs"),
    depends: &["button"],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
        ("src/ui/dialog.rs", include_str!("../ui/dialog.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
        ("src/ui/motion_highlight.rs", include_str!("../ui/motion_highlight.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r##"use crate::ui::pagination::*;

view! {
    <Pagination>
        <PaginationContent>
            <PaginationItem><PaginationPrevious href="?page=1" /></PaginationItem>
            <PaginationItem><PaginationLink href="?page=2" active=true>"2"</PaginationLink></PaginationItem>
            <PaginationItem><PaginationNext href="?page=3" /></PaginationItem>
        </PaginationContent>
    </Pagination>
}"##,
    a11y: "Pagination renders a `nav` landmark labeled pagination, and each page is a link in the tab order. `active` on a PaginationLink sets `aria-current=\"page\"`, which a screen reader announces, and PaginationEllipsis is hidden from screen readers. PaginationPrevious and PaginationNext are named Go to previous page and Go to next page whatever their text says, and below the `sm` breakpoint, where the words hide, that name is their only label. On a page in another language, pass each a translated `label`.",
    keys: &[("Tab", "Moves to the next page link."), ("Enter", "Follows the focused link.")],
    demos: &[
        ("animated", "Animated", "The current page outline travels between links while each link keeps its own focus ring."),
        ("simple", "Simple", "Five numbered links and nothing else, with page 2 marked by `active`, which outlines it and sets `aria-current`. A row of numbers suits a short run of five or six pages, where Previous and Next would only add width. Once the pages run past what fits, add Previous, Next and an ellipsis, as the preview at the top does."),
        ("icons_only", "Icons only", "Previous and Next arrows beside a Rows per page select set to 25. Setting `icon_only` keeps the controls square at every width. The controls wrap below the select where space is limited, and each arrow keeps its accessible label."),
        ("rtl", "RTL", "The default row in Arabic, with `dir` set to `rtl`, Arabic-Indic numerals and Arabic text on Previous and Next. The row starts at the right, and the arrows turn to point the way it reads. Those two keep their English names unless you pass a translated `label` alongside `text`."),
    ],
    demo_source: include_str!("pagination.rs"),
    render,
    api: &[
        ("Pagination", &[("label", "String", "\"pagination\"", "The landmark's name."), ("class", "String", "\"\"", "Extra classes.")]),
        (
            "PaginationLink",
            &[
                ("href", "String", "required", "The page's address."),
                ("active", "MaybeProp<bool>", "false", "Marks the current page and can follow a signal."),
                ("size", "Size", "Size::Icon", "Any `Button` size."),
            ],
        ),
        (
            "PaginationPrevious / PaginationNext",
            &[
                ("href", "String", "required", "The page's address."),
                ("text", "String", "\"Previous\" / \"Next\"", "The word beside the arrow."),
                ("label", "String", "\"Go to previous page\" / \"Go to next page\"", "The accessible name."),
                ("icon_only", "bool", "false", "Keeps only the arrow visible and makes the link square."),
            ],
        ),
        ("PaginationContent", &[("animated", "bool", "false", "Moves one outline to the current link.")]),
        ("PaginationContent / PaginationEllipsis", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, animated, simple, icons_only, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationPrevious href="#" /></PaginationItem>
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"3"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationEllipsis /></PaginationItem>
                <PaginationItem><PaginationNext href="#" /></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </hero>

// <simple>
fn simple() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"3"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"4"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"5"</PaginationLink></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </simple>

// <icons_only>
fn icons_only() -> impl IntoView {
    view! {
        <div class="flex max-w-full flex-wrap items-center justify-center gap-x-4 gap-y-2">
            <Field class="w-fit" orientation=FieldOrientation::Horizontal>
                <FieldLabel html_for="pagination-rows-per-page" class="whitespace-nowrap">"Rows per page"</FieldLabel>
                <Select label="Rows per page" id="pagination-rows-per-page" class="w-20">
                    <option value="10">"10"</option>
                    <option value="25" selected=true>"25"</option>
                    <option value="50">"50"</option>
                    <option value="100">"100"</option>
                </Select>
            </Field>
            <Pagination class="mx-0 w-auto">
                <PaginationContent>
                    <PaginationItem><PaginationPrevious href="#" icon_only=true /></PaginationItem>
                    <PaginationItem><PaginationNext href="#" icon_only=true /></PaginationItem>
                </PaginationContent>
            </Pagination>
        </div>
    }
}
// </icons_only>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let selected = RwSignal::new(2usize);
    let pages = lang.text(["١", "٢", "٣"], ["1", "2", "3"]);
    view! {
        <div dir="rtl" lang=lang.code() class="w-full">
            <Pagination label=lang.text("ترقيم الصفحات", "ניווט בין עמודים")>
                <PaginationContent class="flex-wrap justify-center">
                    <PaginationItem>
                        <PaginationPrevious href="#rtl" text=lang.text("السابق", "הקודם")
                            label=lang.text("الصفحة السابقة", "לעמוד הקודם")
                            attr:aria-disabled=move || (selected.get() == 1).then_some("true")
                            on:click=move |event: leptos::ev::MouseEvent| {
                                event.prevent_default();
                                selected.update(|page| *page = page.saturating_sub(1).max(1));
                            } />
                    </PaginationItem>
                    {pages.into_iter().enumerate().map(|(index, label)| {
                        let page = index + 1;
                        view! {
                            <PaginationItem>
                                <PaginationLink href="#rtl" class="aria-[current=page]:border-border aria-[current=page]:bg-muted"
                                    attr:aria-current=move || (selected.get() == page).then_some("page")
                                    on:click=move |event: leptos::ev::MouseEvent| {
                                        event.prevent_default();
                                        selected.set(page);
                                    }>
                                    {label}
                                </PaginationLink>
                            </PaginationItem>
                        }
                    }).collect_view()}
                    <PaginationItem><PaginationEllipsis /></PaginationItem>
                    <PaginationItem>
                        <PaginationNext href="#rtl" text=lang.text("التالي", "הבא")
                            label=lang.text("الصفحة التالية", "לעמוד הבא")
                            attr:aria-disabled=move || (selected.get() == 3).then_some("true")
                            on:click=move |event: leptos::ev::MouseEvent| {
                                event.prevent_default();
                                selected.update(|page| *page = (*page + 1).min(3));
                            } />
                    </PaginationItem>
                </PaginationContent>
            </Pagination>
        </div>
    }
}
// </rtl>

// <animated>
fn animated() -> impl IntoView {
    let page = RwSignal::new(1usize);
    view! {
        <Pagination label="Animated pagination">
            <PaginationContent animated=true>
                <PaginationItem><PaginationPrevious href="#animated" on:click=move |ev: leptos::ev::MouseEvent| {
                    ev.prevent_default(); page.update(|page| *page = page.saturating_sub(1).max(1));
                } /></PaginationItem>
                {(1..=3).map(|index| view! {
                    <PaginationItem><PaginationLink href="#animated" active=Signal::derive(move || page.get() == index)
                        on:click=move |ev: leptos::ev::MouseEvent| { ev.prevent_default(); page.set(index); }>{index}</PaginationLink></PaginationItem>
                }).collect_view()}
                <PaginationItem><PaginationNext href="#animated" on:click=move |ev: leptos::ev::MouseEvent| {
                    ev.prevent_default(); page.update(|page| *page = (*page + 1).min(3));
                } /></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </animated>
