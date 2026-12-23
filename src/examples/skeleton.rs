//! Examples of Skeleton: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::skeleton::Skeleton;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "skeleton",
    title: "Skeleton",
    summary: "Gray shapes that stand in for content while it loads: articles, cards, forms, lists, profiles and tables, each in the outline of what is coming.",
    examples: &[
        ("skeleton-article-preview", "Article Preview", "Content", "An author row, a title, three lines of text and three tags."),
        ("skeleton-blog-post", "Blog Post", "Content", "A large title, an author row, a wide picture and two paragraphs."),
        ("skeleton-card-with-avatar-and-content", "Card with Avatar and Content", "Card", "A bordered card: an avatar beside two lines, then three lines of text."),
        ("skeleton-card-with-badge-and-tags", "Card with Badge and Tags", "Card", "A bordered card: two tags, a title, two lines and two buttons."),
        ("skeleton-comment-thread", "Comment Thread", "Content", "Three comments, each an avatar, a name and time, two lines and two actions."),
        ("skeleton-content-with-sidebar", "Content with Sidebar", "Content", "A wide column for the article beside a narrow one with two cards."),
        ("skeleton-detailed-article", "Detailed Article", "Content", "A long article: a title, a picture, two sections with headings, and a second picture."),
        ("skeleton-expandable-rows", "Expandable Rows", "Table", "A header and two rows, the first opened to a detail panel under it."),
        ("skeleton-form-with-labels", "Form with Labels", "Form", "A bordered form: a heading, two fields, a taller box for text, and a full-width button."),
        ("skeleton-form-with-sections", "Form with Sections", "Form", "Two titled sections, each with a rule down its edge and two fields."),
        ("skeleton-hierarchical-list-items", "Hierarchical List Items", "List", "A tree: rows of an icon and a label, with children indented under their parents."),
        ("skeleton-horizontal-card-layout", "Horizontal Card Layout", "Card", "A card on its side: a square picture beside a title, two lines and two tags."),
        ("skeleton-input-fields", "Input Fields", "Form", "Three labels over three fields."),
        ("skeleton-list-with-avatars", "List with Avatars", "List", "Four people: a round avatar, a longer line and a shorter one under it."),
        ("skeleton-list-with-icons", "List with Icons", "List", "Five bordered rows, each an icon, two lines and something at the end."),
        ("skeleton-multi-column-form", "Multi-column Form", "Form", "A form in two columns: paired fields, one that spans both, and a button."),
        ("skeleton-multi-line-list-items", "Multi-line List Items", "List", "Three bordered items, each a title, two lines and a pair of tags."),
        ("skeleton-profile-card", "Profile Card", "Profile", "A profile card: an avatar, a name, two lines of bio and three figures."),
        ("skeleton-profile-settings-form", "Profile Settings Form", "Profile", "Profile settings: three labeled fields, a taller block for the bio, and a button to save."),
        ("skeleton-profile-with-stats", "Profile with Stats", "Profile", "A large avatar, three lines, three bordered boxes of figures and a button."),
        ("skeleton-search-form", "Search Form", "Form", "A search field with its button, a row of filters, a line, and a result."),
        ("skeleton-simple-card-with-image-and-text", "Simple Card with Image and Text", "Card", "A wide picture over two lines, the second one shorter."),
        ("skeleton-simple-list-items", "Simple List Items", "List", "Five one-line rows: a small square and a bar that fills the rest."),
        ("skeleton-simple-table-rows", "Simple Table Rows", "Table", "Four columns of bars: a header and five rows."),
        ("skeleton-table-with-actions", "Table with Actions", "Table", "Five columns, with two small blocks for buttons in the last cell of each row."),
        ("skeleton-table-with-avatars", "Table with Avatars", "Table", "A table of people: the first cell holds a round avatar and a name."),
        ("skeleton-table-with-pagination", "Table with Pagination", "Table", "Five rows, and a footer that keeps room for a page count and five page buttons."),
        ("skeleton-team-member-card", "Team Member Card", "Profile", "A centered card for a team member: an avatar, a name, a role, a bio and three round icons."),
        ("skeleton-user-profile-header", "User Profile Header", "Profile", "A centered header: a large avatar, a name, a line under it and two buttons."),
        ("skeleton-vertical-card-layout", "Vertical Card Layout", "Card", "An upright card: a picture edge to edge, three lines, a price and a button."),
    ],
    source: include_str!("skeleton.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "skeleton-article-preview" => skeleton_article_preview().into_any(),
        "skeleton-blog-post" => skeleton_blog_post().into_any(),
        "skeleton-card-with-avatar-and-content" => skeleton_card_with_avatar_and_content().into_any(),
        "skeleton-card-with-badge-and-tags" => skeleton_card_with_badge_and_tags().into_any(),
        "skeleton-comment-thread" => skeleton_comment_thread().into_any(),
        "skeleton-content-with-sidebar" => skeleton_content_with_sidebar().into_any(),
        "skeleton-detailed-article" => skeleton_detailed_article().into_any(),
        "skeleton-expandable-rows" => skeleton_expandable_rows().into_any(),
        "skeleton-form-with-labels" => skeleton_form_with_labels().into_any(),
        "skeleton-form-with-sections" => skeleton_form_with_sections().into_any(),
        "skeleton-hierarchical-list-items" => skeleton_hierarchical_list_items().into_any(),
        "skeleton-horizontal-card-layout" => skeleton_horizontal_card_layout().into_any(),
        "skeleton-input-fields" => skeleton_input_fields().into_any(),
        "skeleton-list-with-avatars" => skeleton_list_with_avatars().into_any(),
        "skeleton-list-with-icons" => skeleton_list_with_icons().into_any(),
        "skeleton-multi-column-form" => skeleton_multi_column_form().into_any(),
        "skeleton-multi-line-list-items" => skeleton_multi_line_list_items().into_any(),
        "skeleton-profile-card" => skeleton_profile_card().into_any(),
        "skeleton-profile-settings-form" => skeleton_profile_settings_form().into_any(),
        "skeleton-profile-with-stats" => skeleton_profile_with_stats().into_any(),
        "skeleton-search-form" => skeleton_search_form().into_any(),
        "skeleton-simple-card-with-image-and-text" => skeleton_simple_card_with_image_and_text().into_any(),
        "skeleton-simple-list-items" => skeleton_simple_list_items().into_any(),
        "skeleton-simple-table-rows" => skeleton_simple_table_rows().into_any(),
        "skeleton-table-with-actions" => skeleton_table_with_actions().into_any(),
        "skeleton-table-with-avatars" => skeleton_table_with_avatars().into_any(),
        "skeleton-table-with-pagination" => skeleton_table_with_pagination().into_any(),
        "skeleton-team-member-card" => skeleton_team_member_card().into_any(),
        "skeleton-user-profile-header" => skeleton_user_profile_header().into_any(),
        "skeleton-vertical-card-layout" => skeleton_vertical_card_layout().into_any(),
        _ => ().into_any(),
    }
}

// <skeleton-article-preview>
fn skeleton_article_preview() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-4" role="status" aria-label="Loading">
            <div class="flex items-center gap-3">
                <Skeleton class="size-10 shrink-0 rounded-full" />
                <div class="flex flex-1 flex-col gap-2">
                    <Skeleton class="h-4 w-32" />
                    <Skeleton class="h-3 w-20" />
                </div>
            </div>
            <Skeleton class="h-6 w-3/4" />
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-2/3" />
            </div>
            <div class="flex gap-2">
                <Skeleton class="h-6 w-16 rounded-full" />
                <Skeleton class="h-6 w-20 rounded-full" />
                <Skeleton class="h-6 w-14 rounded-full" />
            </div>
        </div>
    }
}
// </skeleton-article-preview>

// <skeleton-blog-post>
fn skeleton_blog_post() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-4" role="status" aria-label="Loading">
            <Skeleton class="h-8 w-4/5" />
            <div class="flex items-center gap-3">
                <Skeleton class="size-10 shrink-0 rounded-full" />
                <div class="flex flex-1 flex-col gap-2">
                    <Skeleton class="h-4 w-32" />
                    <Skeleton class="h-3 w-20" />
                </div>
            </div>
            <Skeleton class="aspect-video w-full rounded-xl" />
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-2/3" />
            </div>
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-2/3" />
            </div>
        </div>
    }
}
// </skeleton-blog-post>

// <skeleton-card-with-avatar-and-content>
fn skeleton_card_with_avatar_and_content() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-4 rounded-xl border border-border p-4" role="status" aria-label="Loading">
            <div class="flex items-center gap-3">
                <Skeleton class="size-10 shrink-0 rounded-full" />
                <div class="flex flex-1 flex-col gap-2">
                    <Skeleton class="h-4 w-32" />
                    <Skeleton class="h-3 w-20" />
                </div>
            </div>
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-2/3" />
            </div>
        </div>
    }
}
// </skeleton-card-with-avatar-and-content>

// <skeleton-card-with-badge-and-tags>
fn skeleton_card_with_badge_and_tags() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-4 rounded-xl border border-border p-4" role="status" aria-label="Loading">
            <div class="flex gap-2">
                <Skeleton class="h-5 w-16 rounded-full" />
                <Skeleton class="h-5 w-20 rounded-full" />
            </div>
            <Skeleton class="h-6 w-2/3" />
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-4/5" />
            </div>
            <div class="flex gap-2">
                <Skeleton class="h-9 w-24" />
                <Skeleton class="h-9 w-24" />
            </div>
        </div>
    }
}
// </skeleton-card-with-badge-and-tags>

// <skeleton-comment-thread>
fn skeleton_comment_thread() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-6" role="status" aria-label="Loading">
            {(0..3)
                .map(|_| view! {
                    <div class="flex gap-3">
                        <Skeleton class="size-8 shrink-0 rounded-full" />
                        <div class="flex flex-1 flex-col gap-2">
                            <div class="flex gap-2">
                                <Skeleton class="h-4 w-24" />
                                <Skeleton class="h-4 w-12" />
                            </div>
                            <Skeleton class="h-4 w-full" />
                            <Skeleton class="h-4 w-3/4" />
                            <div class="flex gap-3">
                                <Skeleton class="h-3 w-10" />
                                <Skeleton class="h-3 w-10" />
                            </div>
                        </div>
                    </div>
                })
                .collect_view()}
        </div>
    }
}
// </skeleton-comment-thread>

// <skeleton-content-with-sidebar>
fn skeleton_content_with_sidebar() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-lg gap-6" role="status" aria-label="Loading">
            <div class="flex flex-1 flex-col gap-3">
                <Skeleton class="h-7 w-3/4" />
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-5/6" />
                <Skeleton class="h-32 w-full rounded-xl" />
            </div>
            <div class="flex w-32 shrink-0 flex-col gap-3">
                <Skeleton class="h-24 w-full rounded-xl" />
                <Skeleton class="h-24 w-full rounded-xl" />
            </div>
        </div>
    }
}
// </skeleton-content-with-sidebar>

// <skeleton-detailed-article>
fn skeleton_detailed_article() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-4" role="status" aria-label="Loading">
            <Skeleton class="h-8 w-3/4" />
            <Skeleton class="aspect-video w-full rounded-xl" />
            <Skeleton class="h-5 w-1/3" />
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-2/3" />
            </div>
            <Skeleton class="h-5 w-2/5" />
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-2/3" />
            </div>
            <Skeleton class="h-40 w-full rounded-xl" />
        </div>
    }
}
// </skeleton-detailed-article>

// <skeleton-expandable-rows>
fn skeleton_expandable_rows() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-lg flex-col gap-4" role="status" aria-label="Loading">
            <div class="grid grid-cols-4 gap-4 border-b border-border pb-3">
                {(0..4).map(|_| view! { <Skeleton class="h-4 w-16" /> }).collect_view()}
            </div>
            <div class="grid grid-cols-4 gap-4">
                {(0..4).map(|_| view! { <Skeleton class="h-4 w-full" /> }).collect_view()}
            </div>
            <div class="flex flex-col gap-2 rounded-lg bg-muted/40 p-4">
                <Skeleton class="h-4 w-1/3" />
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-2/3" />
            </div>
            <div class="grid grid-cols-4 gap-4">
                {(0..4).map(|_| view! { <Skeleton class="h-4 w-full" /> }).collect_view()}
            </div>
        </div>
    }
}
// </skeleton-expandable-rows>

// <skeleton-form-with-labels>
fn skeleton_form_with_labels() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-4 rounded-xl border border-border p-4" role="status" aria-label="Loading">
            <Skeleton class="h-6 w-1/2" />
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-9 w-full" />
            </div>
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-9 w-full" />
            </div>
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-24 w-full" />
            </div>
            <Skeleton class="h-9 w-full" />
        </div>
    }
}
// </skeleton-form-with-labels>

// <skeleton-form-with-sections>
fn skeleton_form_with_sections() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-8" role="status" aria-label="Loading">
            {(0..2)
                .map(|_| view! {
                    <div class="flex flex-col gap-4 border-s-2 border-border ps-4">
                        <Skeleton class="h-5 w-32" />
                        <div class="flex flex-col gap-2">
                            <Skeleton class="h-4 w-24" />
                            <Skeleton class="h-9 w-full" />
                        </div>
                        <div class="flex flex-col gap-2">
                            <Skeleton class="h-4 w-24" />
                            <Skeleton class="h-9 w-full" />
                        </div>
                    </div>
                })
                .collect_view()}
        </div>
    }
}
// </skeleton-form-with-sections>

// <skeleton-hierarchical-list-items>
fn skeleton_hierarchical_list_items() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3" role="status" aria-label="Loading">
            <div class="flex items-center gap-2"><Skeleton class="size-4" /><Skeleton class="h-4 w-32" /></div>
            <div class="ms-6 flex items-center gap-2"><Skeleton class="size-4" /><Skeleton class="h-4 w-28" /></div>
            <div class="ms-6 flex items-center gap-2"><Skeleton class="size-4" /><Skeleton class="h-4 w-36" /></div>
            <div class="ms-12 flex items-center gap-2"><Skeleton class="size-4" /><Skeleton class="h-4 w-24" /></div>
            <div class="flex items-center gap-2"><Skeleton class="size-4" /><Skeleton class="h-4 w-40" /></div>
            <div class="ms-6 flex items-center gap-2"><Skeleton class="size-4" /><Skeleton class="h-4 w-28" /></div>
        </div>
    }
}
// </skeleton-hierarchical-list-items>

// <skeleton-horizontal-card-layout>
fn skeleton_horizontal_card_layout() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md gap-4 rounded-xl border border-border p-4" role="status" aria-label="Loading">
            <Skeleton class="size-24 shrink-0 rounded-lg" />
            <div class="flex flex-1 flex-col gap-2">
                <Skeleton class="h-5 w-3/4" />
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-2/3" />
                <div class="flex gap-2 pt-1">
                    <Skeleton class="h-5 w-14 rounded-full" />
                    <Skeleton class="h-5 w-14 rounded-full" />
                </div>
            </div>
        </div>
    }
}
// </skeleton-horizontal-card-layout>

// <skeleton-input-fields>
fn skeleton_input_fields() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-4" role="status" aria-label="Loading">
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-9 w-full" />
            </div>
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-9 w-full" />
            </div>
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-9 w-full" />
            </div>
        </div>
    }
}
// </skeleton-input-fields>

// <skeleton-list-with-avatars>
fn skeleton_list_with_avatars() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-4" role="status" aria-label="Loading">
            {(0..4)
                .map(|_| view! {
                    <div class="flex items-center gap-3">
                        <Skeleton class="size-10 shrink-0 rounded-full" />
                        <div class="flex flex-1 flex-col gap-2">
                            <Skeleton class="h-4 w-32" />
                            <Skeleton class="h-3 w-20" />
                        </div>
                    </div>
                })
                .collect_view()}
        </div>
    }
}
// </skeleton-list-with-avatars>

// <skeleton-list-with-icons>
fn skeleton_list_with_icons() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-2" role="status" aria-label="Loading">
            {(0..5)
                .map(|_| view! {
                    <div class="flex items-center gap-3 rounded-lg border border-border p-3">
                        <Skeleton class="size-8 shrink-0 rounded-md" />
                        <div class="flex flex-1 flex-col gap-2">
                            <Skeleton class="h-4 w-2/3" />
                            <Skeleton class="h-3 w-1/3" />
                        </div>
                        <Skeleton class="size-6 shrink-0" />
                    </div>
                })
                .collect_view()}
        </div>
    }
}
// </skeleton-list-with-icons>

// <skeleton-multi-column-form>
fn skeleton_multi_column_form() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-4" role="status" aria-label="Loading">
            <div class="grid grid-cols-2 gap-4">
                {(0..4)
                    .map(|_| view! {
                        <div class="flex flex-col gap-2">
                            <Skeleton class="h-4 w-20" />
                            <Skeleton class="h-9 w-full" />
                        </div>
                    })
                    .collect_view()}
            </div>
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-9 w-full" />
            </div>
            <Skeleton class="h-9 w-28" />
        </div>
    }
}
// </skeleton-multi-column-form>

// <skeleton-multi-line-list-items>
fn skeleton_multi_line_list_items() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-3" role="status" aria-label="Loading">
            {(0..3)
                .map(|_| view! {
                    <div class="flex flex-col gap-2 rounded-lg border border-border p-4">
                        <Skeleton class="h-5 w-1/2" />
                        <Skeleton class="h-4 w-full" />
                        <Skeleton class="h-4 w-3/4" />
                        <div class="flex gap-2 pt-1">
                            <Skeleton class="h-5 w-14 rounded-full" />
                            <Skeleton class="h-5 w-16 rounded-full" />
                        </div>
                    </div>
                })
                .collect_view()}
        </div>
    }
}
// </skeleton-multi-line-list-items>

// <skeleton-profile-card>
fn skeleton_profile_card() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col items-center gap-3 rounded-xl border border-border p-6" role="status" aria-label="Loading">
            <Skeleton class="size-16 rounded-full" />
            <Skeleton class="h-5 w-32" />
            <div class="flex w-full flex-col items-center gap-2">
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-2/3" />
            </div>
            <div class="grid w-full grid-cols-3 gap-4 pt-2">
                {(0..3)
                    .map(|_| view! {
                        <div class="flex flex-col items-center gap-2">
                            <Skeleton class="h-5 w-10" />
                            <Skeleton class="h-3 w-14" />
                        </div>
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
// </skeleton-profile-card>

// <skeleton-profile-settings-form>
fn skeleton_profile_settings_form() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-4" role="status" aria-label="Loading">
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-9 w-full" />
            </div>
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-9 w-full" />
            </div>
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-9 w-full" />
            </div>
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-16" />
                <Skeleton class="h-24 w-full" />
            </div>
            <Skeleton class="h-9 w-32" />
        </div>
    }
}
// </skeleton-profile-settings-form>

// <skeleton-profile-with-stats>
fn skeleton_profile_with_stats() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col items-center gap-3" role="status" aria-label="Loading">
            <Skeleton class="size-20 rounded-full" />
            <Skeleton class="h-6 w-40" />
            <Skeleton class="h-4 w-28" />
            <Skeleton class="h-4 w-56 max-w-full" />
            <div class="grid w-full grid-cols-3 gap-3">
                {(0..3)
                    .map(|_| view! {
                        <div class="flex flex-col items-center gap-2 rounded-lg border border-border p-3">
                            <Skeleton class="h-5 w-10" />
                            <Skeleton class="h-3 w-12" />
                        </div>
                    })
                    .collect_view()}
            </div>
            <Skeleton class="h-9 w-full" />
        </div>
    }
}
// </skeleton-profile-with-stats>

// <skeleton-search-form>
fn skeleton_search_form() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-4" role="status" aria-label="Loading">
            <div class="flex gap-2">
                <Skeleton class="h-9 flex-1" />
                <Skeleton class="h-9 w-20" />
            </div>
            <div class="flex gap-2">
                <Skeleton class="h-6 w-16 rounded-full" />
                <Skeleton class="h-6 w-20 rounded-full" />
                <Skeleton class="h-6 w-14 rounded-full" />
            </div>
            <Skeleton class="h-px w-full" />
            <div class="flex items-center gap-3">
                <Skeleton class="size-10 shrink-0 rounded-full" />
                <div class="flex flex-1 flex-col gap-2">
                    <Skeleton class="h-4 w-32" />
                    <Skeleton class="h-3 w-20" />
                </div>
            </div>
        </div>
    }
}
// </skeleton-search-form>

// <skeleton-simple-card-with-image-and-text>
fn skeleton_simple_card_with_image_and_text() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3" role="status" aria-label="Loading">
            <Skeleton class="aspect-video w-full rounded-xl" />
            <Skeleton class="h-4 w-full" />
            <Skeleton class="h-4 w-2/3" />
        </div>
    }
}
// </skeleton-simple-card-with-image-and-text>

// <skeleton-simple-list-items>
fn skeleton_simple_list_items() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3" role="status" aria-label="Loading">
            {(0..5)
                .map(|_| view! {
                    <div class="flex items-center gap-3">
                        <Skeleton class="size-5 shrink-0" />
                        <Skeleton class="h-4 flex-1" />
                    </div>
                })
                .collect_view()}
        </div>
    }
}
// </skeleton-simple-list-items>

// <skeleton-simple-table-rows>
fn skeleton_simple_table_rows() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-lg flex-col gap-4" role="status" aria-label="Loading">
            <div class="grid grid-cols-4 items-center gap-4 border-b border-border pb-3">
                {(0..4).map(|_| view! { <Skeleton class="h-4 w-20" /> }).collect_view()}
            </div>
            {(0..5)
                .map(|_| view! {
                    <div class="grid grid-cols-4 items-center gap-4">
                        {(0..4).map(|_| view! { <Skeleton class="h-4 w-full" /> }).collect_view()}
                    </div>
                })
                .collect_view()}
        </div>
    }
}
// </skeleton-simple-table-rows>

// <skeleton-table-with-actions>
fn skeleton_table_with_actions() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xl flex-col gap-4" role="status" aria-label="Loading">
            <div class="grid grid-cols-5 items-center gap-4 border-b border-border pb-3">
                {(0..5).map(|_| view! { <Skeleton class="h-4 w-20" /> }).collect_view()}
            </div>
            {(0..4)
                .map(|_| view! {
                    <div class="grid grid-cols-5 items-center gap-4">
                        {(0..4).map(|_| view! { <Skeleton class="h-4 w-full" /> }).collect_view()}
                        <div class="flex gap-2"><Skeleton class="size-7" /><Skeleton class="size-7" /></div>
                    </div>
                })
                .collect_view()}
        </div>
    }
}
// </skeleton-table-with-actions>

// <skeleton-table-with-avatars>
fn skeleton_table_with_avatars() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-lg flex-col gap-4" role="status" aria-label="Loading">
            <div class="grid grid-cols-4 items-center gap-4 border-b border-border pb-3">
                {(0..4).map(|_| view! { <Skeleton class="h-4 w-20" /> }).collect_view()}
            </div>
            {(0..4)
                .map(|_| view! {
                    <div class="grid grid-cols-4 items-center gap-4">
                        <div class="flex items-center gap-2"><Skeleton class="size-8 shrink-0 rounded-full" /><Skeleton class="h-4 flex-1" /></div>
                        {(0..3).map(|_| view! { <Skeleton class="h-4 w-full" /> }).collect_view()}
                    </div>
                })
                .collect_view()}
        </div>
    }
}
// </skeleton-table-with-avatars>

// <skeleton-table-with-pagination>
fn skeleton_table_with_pagination() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-lg flex-col gap-4" role="status" aria-label="Loading">
            <div class="grid grid-cols-4 items-center gap-4 border-b border-border pb-3">
                {(0..4).map(|_| view! { <Skeleton class="h-4 w-20" /> }).collect_view()}
            </div>
            {(0..5)
                .map(|_| view! {
                    <div class="grid grid-cols-4 items-center gap-4">
                        {(0..4).map(|_| view! { <Skeleton class="h-4 w-full" /> }).collect_view()}
                    </div>
                })
                .collect_view()}
            <div class="flex items-center justify-between border-t border-border pt-3">
                <Skeleton class="h-4 w-24" />
                <div class="flex gap-1">
                    {(0..5).map(|_| view! { <Skeleton class="size-8" /> }).collect_view()}
                </div>
            </div>
        </div>
    }
}
// </skeleton-table-with-pagination>

// <skeleton-team-member-card>
fn skeleton_team_member_card() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col items-center gap-3 rounded-xl border border-border p-6" role="status" aria-label="Loading">
            <Skeleton class="size-20 rounded-full" />
            <Skeleton class="h-5 w-32" />
            <Skeleton class="h-4 w-24" />
            <div class="flex w-full flex-col items-center gap-2">
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-3/4" />
            </div>
            <div class="flex gap-2">
                <Skeleton class="size-8 rounded-full" />
                <Skeleton class="size-8 rounded-full" />
                <Skeleton class="size-8 rounded-full" />
            </div>
        </div>
    }
}
// </skeleton-team-member-card>

// <skeleton-user-profile-header>
fn skeleton_user_profile_header() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col items-center gap-3" role="status" aria-label="Loading">
            <Skeleton class="size-24 rounded-full" />
            <Skeleton class="h-6 w-40" />
            <Skeleton class="h-4 w-56 max-w-full" />
            <div class="flex gap-2">
                <Skeleton class="h-9 w-24" />
                <Skeleton class="h-9 w-24" />
            </div>
        </div>
    }
}
// </skeleton-user-profile-header>

// <skeleton-vertical-card-layout>
fn skeleton_vertical_card_layout() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col overflow-hidden rounded-xl border border-border" role="status" aria-label="Loading">
            <Skeleton class="aspect-video w-full rounded-none" />
            <div class="flex flex-col gap-3 p-4">
                <Skeleton class="h-5 w-3/4" />
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-2/3" />
                <div class="flex items-center justify-between pt-1">
                    <Skeleton class="h-6 w-16" />
                    <Skeleton class="h-9 w-24" />
                </div>
            </div>
        </div>
    }
}
// </skeleton-vertical-card-layout>
