use crate::icons::*;
use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::resizable::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "resizable",
    group: "Layout",
    title: "Resizable",
    icon: crate::icons::NAV_RESIZABLE,
    summary: "Panels that trade space when people drag the handle between them or press an arrow key, for a file tree beside an editor.",
    intro: "Resizable splits an area into panels with a handle between them, and dragging the handle gives one panel the space it takes from the other. Reach for it when people should choose the split themselves: a file tree beside an editor, a list of messages beside the open one, a query over its results. For an app's main navigation that folds away, use a Sidebar.",
    file: "src/ui/resizable.rs",
    source: include_str!("../ui/resizable.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::resizable::*;

view! {
    <Resizable>
        <ResizablePanel default_size=50.0>"One"</ResizablePanel>
        <ResizableResizeTrigger />
        <ResizablePanel default_size=50.0>"Two"</ResizablePanel>
    </Resizable>
}"#,
    a11y: "Each handle is a focusable element with the separator role and the label Resize. It reports the size of the panel before it, as a percentage of the group, in `aria-valuenow`, with that panel's limits in `aria-valuemin` and `aria-valuemax`. Every handle gets the same label, so where a layout has more than one, pass `label` to each ResizableResizeTrigger to name what it resizes, such as Resize file tree. A collapsed panel goes inert, so Tab skips the links nobody can see.",
    keys: &[
        ("Tab", "Moves focus to the next handle or focusable element, in page order."),
        ("ArrowLeft", "In a horizontal group, moves the handle left by 5% of the group."),
        ("ArrowRight", "In a horizontal group, moves the handle right by 5% of the group."),
        ("ArrowUp", "In a vertical group, moves the handle up by 5% of the group's height."),
        ("ArrowDown", "In a vertical group, moves the handle down by 5% of the group's height."),
        ("Home", "Moves the handle to the left or top end, as far as the panels' limits allow."),
        ("End", "Moves the handle to the right or bottom end, as far as the panels' limits allow."),
        ("Enter", "Collapses the panel before the handle, or expands it again, when that panel is collapsible."),
        ("F6", "Moves focus to the next handle in the same group, wrapping from the last to the first."),
        ("Shift+F6", "Moves focus to the previous handle in the same group."),
    ],
    demos: &[
        ("vertical", "Vertical", "A header pane over a content pane, split a quarter to three quarters, with `orientation` set to `Vertical` and a plain line for the handle. The group has `min-h-[200px]`, because a vertical split divides whatever height its container gives it. Use this for a toolbar over a canvas, or a query editor over its results."),
        ("handle", "Handle", "A sidebar pane and a content pane, a quarter and three quarters wide, with `with_handle` drawing a small grip on the line between them. The grip tells people the edge moves, which a 1px line on a light page doesn't. Leave it off where the panels' own borders already read as a split, as in the Vertical demo."),
        ("collapsible", "Collapsible", "A file tree beside an editor, with `collapsible` and a `min_size` of 25% on the tree's panel. The Hide files button in the editor's toolbar calls `collapse()` and `expand()` through a PanelHandle, and dragging the handle past half the minimum snaps the tree shut. While it is collapsed the panel is inert, so Tab skips its files."),
        ("rtl", "RTL", "Resize the panels in Arabic or Hebrew. The first panel starts at the right and the arrow keys move the handle in their physical direction."),
    ],
    demo_source: include_str!("resizable.rs"),
    render,
    api: &[
        ("Resizable", &[("orientation", "ResizableOrientation", "Horizontal", "`Horizontal` or `Vertical`."), ("class", "String", "\"\"", "Extra classes.")]),
        (
            "ResizablePanel",
            &[
                ("default_size", "Option<f64>", "None", "Its starting share, in percent. Unsized panels split the rest."),
                ("min_size", "f64", "0.0", "The smallest share, in percent."),
                ("max_size", "f64", "100.0", "The largest share, in percent."),
                ("collapsible", "bool", "false", "Snaps shut when dragged under half of `min_size`."),
                ("handle", "Option<PanelHandle>", "None", "Lets the page collapse or expand it."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("ResizableResizeTrigger", &[("with_handle", "bool", "false", "Draws a small grip on the line."), ("label", "String", "\"Resize\"", "What it resizes."), ("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, vertical, handle, collapsible, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Resizable class="max-w-sm rounded-[10px] border">
            <ResizablePanel default_size=50.0>
                <div class="flex h-[200px] items-center justify-center p-6"><span class="font-semibold">"One"</span></div>
            </ResizablePanel>
            <ResizableResizeTrigger with_handle=true />
            <ResizablePanel default_size=50.0>
                <Resizable orientation=ResizableOrientation::Vertical>
                    <ResizablePanel default_size=25.0>
                        <div class="flex h-full items-center justify-center p-6"><span class="font-semibold">"Two"</span></div>
                    </ResizablePanel>
                    <ResizableResizeTrigger with_handle=true />
                    <ResizablePanel default_size=75.0>
                        <div class="flex h-full items-center justify-center p-6"><span class="font-semibold">"Three"</span></div>
                    </ResizablePanel>
                </Resizable>
            </ResizablePanel>
        </Resizable>
    }
}
// </hero>

// <vertical>
fn vertical() -> impl IntoView {
    view! {
        <Resizable class="min-h-[200px] max-w-sm rounded-[10px] border" orientation=ResizableOrientation::Vertical>
            <ResizablePanel default_size=25.0>
                <div class="flex h-full items-center justify-center p-6"><span class="font-semibold">"Header"</span></div>
            </ResizablePanel>
            <ResizableResizeTrigger />
            <ResizablePanel default_size=75.0>
                <div class="flex h-full items-center justify-center p-6"><span class="font-semibold">"Content"</span></div>
            </ResizablePanel>
        </Resizable>
    }
}
// </vertical>

// <handle>
fn handle() -> impl IntoView {
    view! {
        <Resizable class="min-h-[200px] max-w-sm rounded-[10px] border">
            <ResizablePanel default_size=25.0>
                <div class="flex h-full items-center justify-center p-6"><span class="font-semibold">"Sidebar"</span></div>
            </ResizablePanel>
            <ResizableResizeTrigger with_handle=true />
            <ResizablePanel default_size=75.0>
                <div class="flex h-full items-center justify-center p-6"><span class="font-semibold">"Content"</span></div>
            </ResizablePanel>
        </Resizable>
    }
}
// </handle>

// <collapsible>
fn collapsible() -> impl IntoView {
    let files = PanelHandle::new();
    let collapsed = move || files.is_collapsed();
    view! {
        <Resizable class="min-h-[200px] max-w-md rounded-[10px] border">
            <ResizablePanel collapsible=true default_size=35.0 min_size=25.0 handle=files>
                <ul class="flex flex-col gap-0.5 p-2">
                    {["layout.tsx", "page.tsx", "globals.css", "README.md"]
                        .map(|file| {
                            view! {
                                <li>
                                    <button type="button" class="w-full truncate rounded-lg px-2 py-1 text-start text-sm hover:bg-muted">{file}</button>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </ResizablePanel>
            <ResizableResizeTrigger with_handle=true />
            <ResizablePanel min_size=40.0>
                <div class="flex h-full flex-col">
                    <div class="border-b p-1">
                        <Button
                            attr:aria-expanded=move || (!collapsed()).to_string()
                            size=Size::Sm
                            variant=Variant::Ghost
                            on:click=move |_| if collapsed() { files.expand() } else { files.collapse() }
                        >
                            {move || if collapsed() {
                                view! { <Icon d=PANEL_LEFT_OPEN />"Show files" }.into_any()
                            } else {
                                view! { <Icon d=PANEL_LEFT_CLOSE />"Hide files" }.into_any()
                            }}
                        </Button>
                    </div>
                    <div class="flex flex-1 items-center justify-center p-6"><span class="font-semibold">"Editor"</span></div>
                </div>
            </ResizablePanel>
        </Resizable>
    }
}
// </collapsible>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    view! {
        <div class="w-full max-w-sm" dir="rtl">
            <Resizable class="rounded-[10px] border">
                <ResizablePanel default_size=50.0>
                    <div class="flex h-[200px] items-center justify-center p-6"><span class="font-semibold">{lang.text("واحد", "אחד")}</span></div>
                </ResizablePanel>
                <ResizableResizeTrigger with_handle=true />
                <ResizablePanel default_size=50.0>
                    <Resizable orientation=ResizableOrientation::Vertical>
                        <ResizablePanel default_size=25.0>
                            <div class="flex h-full items-center justify-center p-6"><span class="font-semibold">{lang.text("اثنان", "שניים")}</span></div>
                        </ResizablePanel>
                        <ResizableResizeTrigger with_handle=true />
                        <ResizablePanel default_size=75.0>
                            <div class="flex h-full items-center justify-center p-6"><span class="font-semibold">{lang.text("ثلاثة", "שלושה")}</span></div>
                        </ResizablePanel>
                    </Resizable>
                </ResizablePanel>
            </Resizable>
        </div>
    }
}
// </rtl>
