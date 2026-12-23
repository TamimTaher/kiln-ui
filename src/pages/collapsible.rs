use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::*;
use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardSize, CardTitle};
use crate::ui::collapsible::*;
use crate::ui::field::*;
use crate::ui::input::*;
use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "collapsible",
    group: "Disclosure",
    title: "Collapsible",
    icon: crate::icons::NAV_COLLAPSIBLE,
    summary: "A button that shows or hides one section under it, like the details of an order or a form's advanced fields.",
    intro: "A collapsible is one button and the section it shows or hides: the shipping details under an order status, the advanced fields at the end of a form, the rest of a long description. It opens and closes on its own, and nothing else on the page changes when it does. For several sections that read as one list, such as an FAQ, use an Accordion, which can close one section when another opens. A nested outline that people browse and select from belongs in a Tree View.",
    file: "src/ui/collapsible.rs",
    source: include_str!("../ui/collapsible.rs"),
    depends: &["button", "dialog", "dropdown-menu"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::collapsible::*;

view! {
    <Collapsible class="w-full max-w-sm">
        <CollapsibleTrigger class="flex w-full items-center justify-between py-2 text-sm font-medium">
            "Order #4189"
        </CollapsibleTrigger>
        <CollapsibleContent>
            <p class="pb-2 text-sm text-muted-foreground">"Shipped to 100 Market St, San Francisco."</p>
        </CollapsibleContent>
    </Collapsible>
}"#,
    a11y: "The trigger is a native button with `aria-expanded` and a stable `aria-controls` link to its panel. Give an icon-only trigger an accessible name using hidden text or `attr:aria-label`. Closed panels stay out of the tab order.",
    keys: &[("Space", "Opens or closes the collapsible."), ("Enter", "Opens or closes the collapsible.")],
    demos: &[
        ("animated", "Animated", "The panel starts open, expands with a soft edge, and reverses smoothly if toggled while moving."),
        ("basic", "Basic", "A full-width product details button reveals supporting text. Its chevron and the panel background follow the open state."),
        ("controlled_state", "Controlled state", "The disclosure and a separate button share one Rust signal. The status counts changes made with the disclosure trigger."),
        ("settings", "Settings Panel", "Expand the radius settings to edit the two bottom corners. The values stay in place when the extra fields close."),
        ("file_tree", "File tree", "Explorer has independently expandable folders. Outline gives a compact view of the same project folders."),
        ("rtl", "RTL", "An order summary in Arabic or Hebrew. Open the disclosure to see the shipping address and order items."),
    ],
    demo_source: include_str!("collapsible.rs"),
    render,
    api: &[
        (
            "Collapsible",
            &[
                ("open", "Option<RwSignal<bool>>", "None", "A shared signal. The trigger and your code can both update it."),
                ("on_open_change", "Option<Callback<bool>>", "None", "Reports the new state after the trigger toggles the panel."),
                ("default_open", "bool", "false", "Whether it starts open, when you don't keep `open`."),
                ("animated", "bool", "false", "Eases the panel to its content height."),
                ("duration_ms", "u32", "350", "Duration of an animated expansion or collapse."),
                ("disabled", "bool", "false", "The trigger does nothing."),
                ("class", "String", "\"\"", "Extra classes. `data-open:` classes apply while it is open."),
            ],
        ),
        (
            "CollapsibleTrigger",
            &[
                ("variant", "Option<Variant>", "None", "Draws it as a Button with this look instead of a plain button."),
                ("size", "Size", "Size::Md", "The Button's size, with a `variant`."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("CollapsibleContent", &[("class", "String", "\"\"", "Extra classes. The panel stays mounted when closed and carries `data-open` while visible.")]),
    ],
};

demos!(hero, animated, basic, controlled_state, settings, file_tree, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Collapsible class="flex w-[350px] max-w-full flex-col gap-2">
            <div class="flex items-center justify-between gap-2 px-4">
                <h4 class="text-sm font-semibold">"Order #4189"</h4>
                <CollapsibleTrigger variant=Variant::Ghost size=Size::Icon>
                    <Icon d=CHEVRONS_UP_DOWN />
                    <span class="sr-only">"Toggle details"</span>
                </CollapsibleTrigger>
            </div>
            <div class="flex items-center justify-between rounded-md border border-border px-4 py-2 text-sm">
                <span class="text-muted-foreground">"Status"</span>
                <span class="font-medium">"Shipped"</span>
            </div>
            <CollapsibleContent class="flex flex-col gap-2">
                <div class="rounded-md border border-border px-4 py-2 text-sm">
                    <p class="font-medium">"Shipping address"</p>
                    <p class="text-muted-foreground">"100 Market St, San Francisco"</p>
                </div>
                <div class="rounded-md border border-border px-4 py-2 text-sm">
                    <p class="font-medium">"Items"</p>
                    <p class="text-muted-foreground">"2x Studio Headphones"</p>
                </div>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </hero>

// <basic>
fn basic() -> impl IntoView {
    view! {
        <Card class="mx-auto w-full max-w-sm">
            <CardContent>
                <Collapsible class="rounded-md data-open:bg-muted">
                    <CollapsibleTrigger variant=Variant::Ghost class="group/details w-full [&>span:first-child]:flex-1 [&>span:first-child]:justify-between">
                        "Product details"
                        <span class="flex motion-safe:transition-transform group-data-[panel-open]/details:rotate-180"><Icon d=CHEVRON_DOWN /></span>
                    </CollapsibleTrigger>
                    <CollapsibleContent>
                        <div class="flex flex-col items-start gap-2 p-2.5 pt-0 text-sm">
                            <p>"The desk stand fits displays up to 27 inches. Its base has a channel for cables."</p>
                            <Button size=Size::Xs href="/collapsible#usage">"View usage"</Button>
                        </div>
                    </CollapsibleContent>
                </Collapsible>
            </CardContent>
        </Card>
    }
}
// </basic>

// <controlled_state>
fn controlled_state() -> impl IntoView {
    let open = RwSignal::new(false);
    let changes = RwSignal::new(0_u32);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <Collapsible open=open on_open_change=move |_| changes.update(|count| *count += 1) class="rounded-control border border-border p-2">
                <CollapsibleTrigger variant=Variant::Ghost class="w-full [&>span:first-child]:flex-1 [&>span:first-child]:justify-start">
                    "Release notes"
                </CollapsibleTrigger>
                <CollapsibleContent class="px-2.5 pb-2 pt-1 text-sm text-muted-foreground">
                    "Saved filters are now available on the exports page."
                </CollapsibleContent>
            </Collapsible>
            <div class="flex flex-wrap items-center gap-2">
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| open.update(|value| *value = !*value)>
                    {move || if open.get() { "Close from outside" } else { "Open from outside" }}
                </Button>
                <span role="status" class="text-sm text-muted-foreground">
                    {move || format!("{} · {} trigger changes", if open.get() { "Open" } else { "Closed" }, changes.get())}
                </span>
            </div>
        </div>
    }
}
// </controlled_state>

// <settings>
fn settings() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Card size=CardSize::Sm class="mx-auto w-full max-w-xs">
            <CardHeader>
                <CardTitle>"Radius"</CardTitle>
                <CardDescription>"Adjust the corner radius in pixels."</CardDescription>
            </CardHeader>
            <CardContent>
                <Collapsible open=open class="grid grid-cols-[repeat(2,minmax(0,1fr))_auto] items-start gap-2">
                    <Field>
                        <FieldLabel class="sr-only" html_for="radius-x">"Radius X"</FieldLabel>
                        <Input attr:id="radius-x" attr:value="0" attr:inputmode="numeric" />
                    </Field>
                    <Field>
                        <FieldLabel class="sr-only" html_for="radius-y">"Radius Y"</FieldLabel>
                        <Input attr:id="radius-y" attr:value="0" attr:inputmode="numeric" />
                    </Field>
                    <CollapsibleTrigger
                        variant=Variant::Outline
                        size=Size::Icon
                        attr:aria-label=move || if open.get() { "Hide extra radius fields" } else { "Show extra radius fields" }
                    >
                        {move || if open.get() { view! { <Icon d=MINIMIZE /> } } else { view! { <Icon d=MAXIMIZE /> } }}
                    </CollapsibleTrigger>
                    <CollapsibleContent class="col-span-2 grid grid-cols-2 gap-2">
                        <Field>
                            <FieldLabel class="sr-only" html_for="radius-bottom-left">"Radius bottom left"</FieldLabel>
                            <Input attr:id="radius-bottom-left" attr:value="0" attr:inputmode="numeric" />
                        </Field>
                        <Field>
                            <FieldLabel class="sr-only" html_for="radius-bottom-right">"Radius bottom right"</FieldLabel>
                            <Input attr:id="radius-bottom-right" attr:value="0" attr:inputmode="numeric" />
                        </Field>
                    </CollapsibleContent>
                </Collapsible>
            </CardContent>
        </Card>
    }
}
// </settings>

// <file_tree>
enum Node {
    File(&'static str),
    Folder(&'static str, &'static [Node]),
}

const PROJECT: &[Node] = &[
    Node::Folder("src", &[
        Node::Folder("ui", &[Node::File("button.rs"), Node::File("collapsible.rs"), Node::File("panel.rs")]),
        Node::File("app.rs"),
        Node::File("main.rs"),
    ]),
    Node::Folder("assets", &[Node::File("theme.css"), Node::File("logo.svg")]),
    Node::Folder("tests", &[Node::File("controls.rs")]),
    Node::File("Cargo.toml"),
    Node::File("README.md"),
];

fn row(node: &'static Node) -> AnyView {
    match node {
        Node::Folder(name, children) => view! {
            <li>
                <Collapsible>
                    <CollapsibleTrigger
                        variant=Variant::Ghost
                        size=Size::Sm
                        class="group/folder w-full text-start [&>span:first-child]:min-w-0 [&>span:first-child]:flex-1 [&>span:first-child]:justify-start [&_svg]:size-3.5"
                    >
                        <span class="flex shrink-0 rtl:rotate-180 motion-safe:transition-transform group-data-[panel-open]/folder:rotate-90 rtl:group-data-[panel-open]/folder:rotate-90">
                            <Icon d=CHEVRON_RIGHT />
                        </span>
                        <Icon d=FOLDER />
                        <span class="min-w-0 truncate" title=*name>{*name}</span>
                    </CollapsibleTrigger>
                    <CollapsibleContent>
                        <ul class="ms-2.5 flex min-w-0 flex-col gap-0.5 border-s border-border ps-1">{children.iter().map(row).collect_view()}</ul>
                    </CollapsibleContent>
                </Collapsible>
            </li>
        }.into_any(),
        Node::File(name) => view! {
            <li class="flex min-w-0 items-start gap-1.5 py-1 ps-3 text-xs leading-5 text-muted-foreground [&_svg]:mt-0.5 [&_svg]:size-3.5 [&_svg]:shrink-0">
                <Icon d=FILE />
                <span class="min-w-0 wrap-anywhere">{*name}</span>
            </li>
        }.into_any(),
    }
}

fn file_tree() -> impl IntoView {
    view! {
        <Card size=CardSize::Sm class="mx-auto w-full max-w-64">
            <CardContent>
                <Tabs default_value="explorer">
                    <TabsList class="w-full" attr:aria-label="Project views">
                        <TabsTrigger value="explorer">"Explorer"</TabsTrigger>
                        <TabsTrigger value="outline">"Outline"</TabsTrigger>
                    </TabsList>
                    <TabsContent value="explorer">
                        <ul class="flex flex-col gap-0.5">{PROJECT.iter().map(row).collect_view()}</ul>
                    </TabsContent>
                    <TabsContent value="outline">
                        <ul class="flex flex-col gap-1">
                            {PROJECT.iter().filter_map(|node| {
                                let Node::Folder(name, children) = node else { return None };
                                let count = children.len();
                                Some(view! {
                                    <li class="flex flex-wrap items-center justify-between gap-x-2 rounded-md px-2 py-1.5">
                                        <span class="flex items-center gap-2 [&_svg]:size-3.5"><Icon d=FOLDER />{*name}</span>
                                        <span class="text-xs text-muted-foreground">{format!("{count} {}", if count == 1 { "entry" } else { "entries" })}</span>
                                    </li>
                                })
                            }).collect_view()}
                        </ul>
                    </TabsContent>
                </Tabs>
            </CardContent>
        </Card>
    }
}
// </file_tree>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <div dir="rtl" lang=lang.code() class="w-full max-w-sm">
            <Collapsible class="flex w-[350px] max-w-full flex-col gap-2">
                <div class="flex items-center justify-between gap-2 px-4">
                    <h4 class="text-sm font-semibold">{lang.text("الطلب ", "הזמנה ")}<bdi dir="ltr">"#4189"</bdi></h4>
                    <CollapsibleTrigger variant=Variant::Ghost size=Size::Icon>
                        <Icon d=CHEVRONS_UP_DOWN />
                        <span class="sr-only">{lang.text("إظهار أو إخفاء التفاصيل", "הצגה או הסתרה של הפרטים")}</span>
                    </CollapsibleTrigger>
                </div>
                <div class="flex items-center justify-between rounded-md border border-border px-4 py-2 text-sm">
                    <span class="text-muted-foreground">{lang.text("الحالة", "מצב")}</span>
                    <span class="font-medium">{lang.text("تم الشحن", "נשלחה")}</span>
                </div>
                <CollapsibleContent class="flex flex-col gap-2">
                    <div class="rounded-md border border-border px-4 py-2 text-sm">
                        <p class="font-medium">{lang.text("عنوان الشحن", "כתובת למשלוח")}</p>
                        <p class="text-muted-foreground"><bdi dir="ltr">"100 Market St, San Francisco"</bdi></p>
                    </div>
                    <div class="rounded-md border border-border px-4 py-2 text-sm">
                        <p class="font-medium">{lang.text("العناصر", "פריטים")}</p>
                        <p class="text-muted-foreground">{lang.text("زوجان من سماعات الاستوديو", "שני זוגות אוזניות אולפן")}</p>
                    </div>
                </CollapsibleContent>
            </Collapsible>
        </div>
    }
}
// </rtl>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <Collapsible animated=true default_open=true duration_ms=420 class="w-full max-w-sm">
            <CollapsibleTrigger variant=Variant::Outline>"Shipping details"</CollapsibleTrigger>
            <CollapsibleContent class="mt-2 rounded-control border border-border p-3 text-sm">
                "Orders ship Monday through Friday. "
                <a class="underline" href="/accordion">"See frequently asked questions"</a>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </animated>
