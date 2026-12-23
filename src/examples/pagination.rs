//! Examples of Pagination: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::Size;
use crate::ui::pagination::{Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink, PaginationNext, PaginationPrevious};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "pagination",
    title: "Pagination",
    summary: "Links from page to page: numbers alone, with Previous and Next, with ellipses for long runs, with First and Last, as a counter, and in three sizes.",
    examples: &[
        ("pagination-both-ellipsis", "Both Ellipsis", "Advanced", "The middle of a long run: page 6 of 20, with an ellipsis on each side of the pages around it."),
        ("pagination-compact", "Compact", "Sizes", "Three page numbers set tight together, with no Previous or Next."),
        ("complete-pagination", "Complete Pagination", "Basic", "Everything at once: Previous and Next, the first pages, an ellipsis, and the last page."),
        ("pagination-default-size", "Default Size", "Sizes", "Previous, three pages and Next at the default size and spacing."),
        ("pagination-disabled-state", "Disabled State", "Advanced", "On the first page there is nowhere to go back to: Previous is faded, can't be pressed and is skipped by Tab."),
        ("pagination-end-ellipsis", "End Ellipsis", "Advanced", "Near the start of ten pages: the first three, then an ellipsis and the last."),
        ("pagination-first-and-last", "First and Last", "Navigation", "Only the ends and where you are: First, the current page, Last."),
        ("pagination-five-page-numbers", "Five Page Numbers", "Basic", "Five numbers in a row with the third current."),
        ("pagination-large-size", "Large Size", "Sizes", "Larger buttons with a wider gap, for touch."),
        ("pagination-many-pages", "Many Pages", "Advanced", "Ten numbers in one row with the fifth current. Past this many, use an ellipsis."),
        ("pagination-previous-and-next-only", "Previous and Next Only", "Navigation", "Two buttons and no numbers, for a list whose length isn't known or doesn't matter."),
        ("pagination-simple-page-numbers", "Simple Page Numbers", "Basic", "Three numbers with the second current, and nothing else."),
        ("pagination-small-size", "Small Size", "Sizes", "Smaller buttons with a tight gap, for a table's footer."),
        ("pagination-spacious", "Spacious", "Sizes", "Three numbers set further apart than usual."),
        ("pagination-start-ellipsis", "Start Ellipsis", "Advanced", "Near the end of ten pages: the first, an ellipsis, then the last three."),
        ("pagination-with-ellipsis", "With Ellipsis", "Basic", "The first three pages, an ellipsis and the last, with no Previous or Next."),
        ("pagination-with-first-and-last", "With First and Last", "Navigation", "First and Last at the ends, Previous and Next inside them, and the current page in the middle."),
        ("pagination-with-page-counter", "With Page Counter", "Navigation", "Previous and Next around a line of text that says which page of how many."),
        ("pagination-with-previous-and-next", "With Previous and Next", "Basic", "The usual short row: Previous and Next with three pages between them."),
    ],
    source: include_str!("pagination.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "pagination-both-ellipsis" => pagination_both_ellipsis().into_any(),
        "pagination-compact" => pagination_compact().into_any(),
        "complete-pagination" => complete_pagination().into_any(),
        "pagination-default-size" => pagination_default_size().into_any(),
        "pagination-disabled-state" => pagination_disabled_state().into_any(),
        "pagination-end-ellipsis" => pagination_end_ellipsis().into_any(),
        "pagination-first-and-last" => pagination_first_and_last().into_any(),
        "pagination-five-page-numbers" => pagination_five_page_numbers().into_any(),
        "pagination-large-size" => pagination_large_size().into_any(),
        "pagination-many-pages" => pagination_many_pages().into_any(),
        "pagination-previous-and-next-only" => pagination_previous_and_next_only().into_any(),
        "pagination-simple-page-numbers" => pagination_simple_page_numbers().into_any(),
        "pagination-small-size" => pagination_small_size().into_any(),
        "pagination-spacious" => pagination_spacious().into_any(),
        "pagination-start-ellipsis" => pagination_start_ellipsis().into_any(),
        "pagination-with-ellipsis" => pagination_with_ellipsis().into_any(),
        "pagination-with-first-and-last" => pagination_with_first_and_last().into_any(),
        "pagination-with-page-counter" => pagination_with_page_counter().into_any(),
        "pagination-with-previous-and-next" => pagination_with_previous_and_next().into_any(),
        _ => ().into_any(),
    }
}

// <pagination-both-ellipsis>
fn pagination_both_ellipsis() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationPrevious href="#" /></PaginationItem>
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationEllipsis /></PaginationItem>
                <PaginationItem><PaginationLink href="#">"5"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"6"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"7"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationEllipsis /></PaginationItem>
                <PaginationItem><PaginationLink href="#">"20"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationNext href="#" /></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-both-ellipsis>

// <pagination-compact>
fn pagination_compact() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent class="gap-0">
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"3"</PaginationLink></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-compact>

// <complete-pagination>
fn complete_pagination() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationPrevious href="#" /></PaginationItem>
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"3"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationEllipsis /></PaginationItem>
                <PaginationItem><PaginationLink href="#">"10"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationNext href="#" /></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </complete-pagination>

// <pagination-default-size>
fn pagination_default_size() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationPrevious href="#" /></PaginationItem>
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"3"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationNext href="#" /></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-default-size>

// <pagination-disabled-state>
fn pagination_disabled_state() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><span class="pointer-events-none opacity-50" aria-disabled="true"><PaginationPrevious href="#" attr:tabindex="-1" attr:aria-disabled="true" /></span></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"3"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationNext href="#" /></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-disabled-state>

// <pagination-end-ellipsis>
fn pagination_end_ellipsis() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationPrevious href="#" /></PaginationItem>
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"3"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationEllipsis /></PaginationItem>
                <PaginationItem><PaginationLink href="#">"10"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationNext href="#" /></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-end-ellipsis>

// <pagination-first-and-last>
fn pagination_first_and_last() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationLink href="#" size=Size::Md attr:aria-label="Go to first page">"First"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"5"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" size=Size::Md attr:aria-label="Go to last page">"Last"</PaginationLink></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-first-and-last>

// <pagination-five-page-numbers>
fn pagination_five_page_numbers() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"3"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"4"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"5"</PaginationLink></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-five-page-numbers>

// <pagination-large-size>
fn pagination_large_size() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent class="gap-2">
                <PaginationItem><PaginationLink href="#" size=Size::Lg attr:aria-label="Go to previous page">"Previous"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" size=Size::IconLg>"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true size=Size::IconLg>"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" size=Size::IconLg>"3"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" size=Size::Lg attr:aria-label="Go to next page">"Next"</PaginationLink></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-large-size>

// <pagination-many-pages>
fn pagination_many_pages() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"3"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"4"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"5"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"6"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"7"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"8"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"9"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"10"</PaginationLink></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-many-pages>

// <pagination-previous-and-next-only>
fn pagination_previous_and_next_only() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent class="gap-2">
                <PaginationItem><PaginationPrevious href="#" /></PaginationItem>
                <PaginationItem><PaginationNext href="#" /></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-previous-and-next-only>

// <pagination-simple-page-numbers>
fn pagination_simple_page_numbers() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"3"</PaginationLink></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-simple-page-numbers>

// <pagination-small-size>
fn pagination_small_size() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent class="gap-0">
                <PaginationItem><PaginationLink href="#" size=Size::Sm attr:aria-label="Go to previous page">"Previous"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" size=Size::IconSm>"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true size=Size::IconSm>"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" size=Size::IconSm>"3"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" size=Size::Sm attr:aria-label="Go to next page">"Next"</PaginationLink></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-small-size>

// <pagination-spacious>
fn pagination_spacious() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent class="gap-3">
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"3"</PaginationLink></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-spacious>

// <pagination-start-ellipsis>
fn pagination_start_ellipsis() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationPrevious href="#" /></PaginationItem>
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationEllipsis /></PaginationItem>
                <PaginationItem><PaginationLink href="#">"8"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"9"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"10"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationNext href="#" /></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-start-ellipsis>

// <pagination-with-ellipsis>
fn pagination_with_ellipsis() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"3"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationEllipsis /></PaginationItem>
                <PaginationItem><PaginationLink href="#">"10"</PaginationLink></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-with-ellipsis>

// <pagination-with-first-and-last>
fn pagination_with_first_and_last() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationLink href="#" size=Size::Md attr:aria-label="Go to first page">"First"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationPrevious href="#" /></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"5"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationNext href="#" /></PaginationItem>
                <PaginationItem><PaginationLink href="#" size=Size::Md attr:aria-label="Go to last page">"Last"</PaginationLink></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-with-first-and-last>

// <pagination-with-page-counter>
fn pagination_with_page_counter() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationPrevious href="#" /></PaginationItem>
                <PaginationItem><span class="px-3 text-sm tabular-nums text-muted-foreground">"Page 2 of 10"</span></PaginationItem>
                <PaginationItem><PaginationNext href="#" /></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-with-page-counter>

// <pagination-with-previous-and-next>
fn pagination_with_previous_and_next() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem><PaginationPrevious href="#" /></PaginationItem>
                <PaginationItem><PaginationLink href="#">"1"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#" active=true>"2"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationLink href="#">"3"</PaginationLink></PaginationItem>
                <PaginationItem><PaginationNext href="#" /></PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
// </pagination-with-previous-and-next>
