use crate::site::Doc;
use crate::ui::json_tree_view::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "json-tree-view",
    group: "Utilities",
    title: "JSON Tree View",
    icon: crate::icons::NAV_JSON_TREE_VIEW,
    summary: "Show JSON as a tree people open level by level, from a starting depth you set, Maps and Sets included, when a raw dump is too long to read.",
    intro: "JSON Tree View shows a value as a tree: each object, array, Map or Set is a row that opens to its entries, and while closed it previews the first few, the way a browser console does. Set how many levels start open, and the rest wait for a click. Use it for an API response or a debug panel where a raw dump would be too long to read.",
    file: "src/ui/json_tree_view.rs",
    source: include_str!("../ui/json_tree_view.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::json_tree_view::*;

let data = obj([
    ("name", "John Doe".into()),
    ("age", 30.into()),
    ("address", obj([("city", "Anytown".into()), ("zip", "12345".into())])),
]);
view! { <JsonTreeView data=data default_expanded_depth=1 /> }"#,
    a11y: "The tree has role=\"tree\" and each row role=\"treeitem\" with its level and, for a branch, aria-expanded. A branch is named by its key, its kind and its size, such as address: Object, expandable with 5 properties, and an item by its key and value. One row is in the tab order at a time; the arrows move between them.",
    keys: &[
        ("ArrowDown", "Moves to the next row."),
        ("ArrowUp", "Moves to the previous row."),
        ("ArrowRight", "Opens a closed branch, or moves into an open one."),
        ("ArrowLeft", "Closes an open branch, or moves to the parent."),
        ("Home", "Moves to the first row."),
        ("End", "Moves to the last row on screen."),
        ("Enter", "Opens or closes the branch."),
        ("Space", "Opens or closes the branch."),
    ],
    demos: &[
        ("data_types", "Data Types", "Strings, numbers, booleans, null, undefined, Dates, arrays and nested objects, two levels open, each type in its own color."),
        ("expand_depth", "Expand Depth", "The same nested settings with `default_expanded_depth` 0, all closed, and 2, open down to the profile."),
        ("map_set", "Map Set", "A Map of preferences and a Set of visited pages, previewed as Map(3) and Set(3) with their entries."),
    ],
    demo_source: include_str!("json_tree_view.rs"),
    render,
    api: &[
        (
            "JsonTreeView",
            &[
                ("data", "JsonValue", "—", "The value to show."),
                ("default_expanded_depth", "usize", "0", "How many levels start open."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "JsonValue",
            &[
                ("Null / Undefined / Bool / Number / Str / Date", "variant", "—", "A single value; Date holds its ISO string."),
                ("Array / Object / Map / Set", "variant", "—", "A branch; obj([...]) and arr([...]) build the first two."),
            ],
        ),
    ],
};

demos!(hero, data_types, expand_depth, map_set);

// <hero>
fn hero() -> impl IntoView {
    let data = obj([
        ("address", obj([("city", "Anytown".into()), ("state", "CA".into()), ("street", "123 Main St".into()), ("zip", "12345".into())])),
        ("age", 30.into()),
        ("email", "john.doe@example.com".into()),
        ("name", "John Doe".into()),
    ]);
    view! {
        <div class="w-full max-w-md">
            <JsonTreeView data=data default_expanded_depth=1 />
        </div>
    }
}
// </hero>

// <data_types>
fn data_types() -> impl IntoView {
    let data = obj([
        (
            "address",
            obj([
                ("city", "Anytown".into()),
                ("coordinates", obj([("lat", 37.7749.into()), ("lng", (-122.4194).into())])),
                ("state", "CA".into()),
                ("street", "123 Main St".into()),
                ("zip", 12_345.into()),
            ]),
        ),
        ("age", 30.into()),
        ("avatar", JsonValue::Null),
        ("balance", 1234.56.into()),
        ("createdAt", JsonValue::Date("2024-01-15T14:22:00.000Z".into())),
        ("description", JsonValue::Undefined),
        ("email", "john.doe@example.com".into()),
        ("isActive", true.into()),
        ("isVerified", false.into()),
        ("lastLogin", JsonValue::Date("2024-01-12T00:00:00.000Z".into())),
        ("name", "John Doe".into()),
        ("score", (-42).into()),
        ("scores", arr([95, 87, 92, 78, 100])),
        ("tags", arr(["user", "premium", "verified"])),
    ]);
    view! { <JsonTreeView data=data default_expanded_depth=2 /> }
}
// </data_types>

// <expand_depth>
fn expand_depth() -> impl IntoView {
    let data = || {
        obj([(
            "user",
            obj([("profile", obj([("name", "Jane".into()), ("settings", obj([("notifications", true.into()), ("theme", "dark".into())]))]))]),
        )])
    };
    view! {
        <div class="flex flex-col gap-6">
            <div>
                <p class="mb-2 text-sm font-medium text-foreground">"default_expanded_depth=0 (all collapsed)"</p>
                <JsonTreeView data=data() default_expanded_depth=0 />
            </div>
            <div>
                <p class="mb-2 text-sm font-medium text-foreground">"default_expanded_depth=2"</p>
                <JsonTreeView data=data() default_expanded_depth=2 />
            </div>
        </div>
    }
}
// </expand_depth>

// <map_set>
fn map_set() -> impl IntoView {
    let preferences = JsonValue::Map(vec![("theme".into(), "dark".into()), ("language".into(), "en".into()), ("notifications".into(), "enabled".into())]);
    let visited = JsonValue::Set(vec!["/home".into(), "/profile".into(), "/settings".into()]);
    view! { <JsonTreeView data=obj([("preferences", preferences), ("visitedPages", visited)]) default_expanded_depth=1 /> }
}
// </map_set>
