use crate::icons::*;
use crate::site::Doc;
use crate::ui::avatar::{Avatar, AvatarFallback, AvatarGroup, AvatarImage};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::*;
use crate::ui::empty::*;
use crate::ui::input_group::*;
use crate::ui::kbd::Kbd;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "empty",
    group: "Feedback",
    title: "Empty",
    icon: crate::icons::NAV_EMPTY,
    summary: "An empty state: an icon, a title, a line of help and a next step, for a list, a table or a search that came back with nothing.",
    intro: "An empty state takes the place of a list, a table or a page that loaded with nothing in it. It centers an icon, a short title, a line on why it's empty and the action that fills it, such as Create project, so the blank space tells people what to do next. While the data is still loading, show a Skeleton instead. When loading failed, an Alert with a way to retry is the clearer message.",
    file: "src/ui/empty.rs",
    source: include_str!("../ui/empty.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::empty::*;

view! {
    <Empty>
        <EmptyHeader>
            <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=FOLDER_CODE /></EmptyMedia>
            <EmptyTitle>"No data"</EmptyTitle>
            <EmptyDescription>"No data found"</EmptyDescription>
        </EmptyHeader>
        <EmptyContent><Button>"Add data"</Button></EmptyContent>
    </Empty>
}"#,
    a11y: "Empty and its parts are plain divs with no role, so a screen reader reads the title, the description and the actions in order, like any other text. EmptyTitle isn't a heading. When the empty state stands in for a section's content, put a heading element of the right level inside it, and the base styles let it keep the title's look. Icons are hidden from screen readers, since the title says the same. An empty state that replaces results after a search isn't announced, so render it inside an element with `role=\"status\"` that is already on the page.",
    keys: &[],
    demos: &[
        ("outline", "Outline", "An empty cloud storage area, with a cloud icon, one line about uploading and an Upload files button, inside a dashed outline. The outline comes from the `border` and `border-dashed` classes on Empty. Use it for a slot people are meant to fill, such as a drop zone or an empty column on a board, where a frame shows where things will go."),
        ("background", "Background", "A muted notification pane with a bell and a Refresh button. The minimum height gives the message room while letting the panel grow with its content."),
        ("avatar", "Avatar", "An offline user's avatar appears in the default media slot. Initials appear while the photo loads or if it fails."),
        ("avatar_group", "Avatar group", "Three overlapping grayscale avatars with initials for missing images and an Invite members button."),
        ("input_group", "Input group", "A 404 state with a named search field, a slash key hint and a Contact support link. Press slash when the support link has focus to jump to the search field."),
        ("no_filter_results", "No filter results", "A list whose filters matched nothing, with a filter icon, the title No items match your filters, a line suggesting looser filters and an outline Clear Filters button. The title says what happened and the button undoes it, rather than offering to create something. The button does nothing here, so wire it to reset your own filter state."),
        ("card", "Card", "A dashboard's Projects card whose body is an empty state: a folder icon, No projects yet, a Create project link and an Import project button in a row, and a muted Learn more link. Empty sits in CardContent with no classes of its own, so the card frames it. Use it for a dashboard tile with nothing to show yet, with the docs link quieter than both actions."),
        ("rtl", "RTL", "Choose Arabic or Hebrew for the empty-project message and actions. The trailing link arrow follows the reading direction."),
    ],
    demo_source: include_str!("empty.rs"),
    render,
    api: &[
        ("Empty", &[("class", "String", "\"\"", "Extra classes, such as `border border-dashed`.")]),
        ("EmptyHeader", &[("class", "String", "\"\"", "Extra classes.")]),
        ("EmptyMedia", &[("variant", "EmptyMediaVariant", "Default", "`Icon` puts the icon on a small muted tile."), ("class", "String", "\"\"", "Extra classes.")]),
        ("EmptyTitle", &[("class", "String", "\"\"", "Extra classes.")]),
        ("EmptyDescription", &[("class", "String", "\"\"", "Extra classes.")]),
        ("EmptyContent", &[("class", "String", "\"\"", "Extra classes. A `flex-row` wraps its actions when space is tight.")]),
    ],
};

demos!(hero, outline, background, avatar, avatar_group, input_group, no_filter_results, card, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Empty>
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=FOLDER_CODE /></EmptyMedia>
                <EmptyTitle>"No Projects Yet"</EmptyTitle>
                <EmptyDescription>"You haven't created any projects yet. Get started by creating your first project."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent class="flex-row justify-center gap-2">
                <Button>"Create Project"</Button>
                <Button variant=Variant::Outline>"Import Project"</Button>
            </EmptyContent>
            <Button class="text-muted-foreground!" href="#" size=Size::Sm variant=Variant::Link>
                "Learn More "
                <Icon d=ARROW_UP_RIGHT attr:data-icon="inline-end" />
            </Button>
        </Empty>
    }
}
// </hero>

// <outline>
fn outline() -> impl IntoView {
    view! {
        <Empty class="border border-dashed">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=CLOUD /></EmptyMedia>
                <EmptyTitle>"Cloud Storage Empty"</EmptyTitle>
                <EmptyDescription>"Upload files to your cloud storage to access them anywhere."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button size=Size::Sm variant=Variant::Outline>"Upload Files"</Button>
            </EmptyContent>
        </Empty>
    }
}
// </outline>

// <background>
fn background() -> impl IntoView {
    view! {
        <Empty class="min-h-64 bg-muted/30">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=BELL /></EmptyMedia>
                <EmptyTitle>"No Notifications"</EmptyTitle>
                <EmptyDescription class="max-w-xs text-pretty">"You're all caught up. New notifications will appear here."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button variant=Variant::Outline>
                    <Icon d=REFRESH_CCW attr:data-icon="inline-start" />
                    "Refresh"
                </Button>
            </EmptyContent>
        </Empty>
    }
}
// </background>

// <avatar>
fn avatar() -> impl IntoView {
    view! {
        <Empty>
            <EmptyHeader>
                <EmptyMedia>
                    <Avatar class="size-12 grayscale">
                        <AvatarImage alt="" src="https://github.com/shadcn.png" width=48 height=48 />
                        <AvatarFallback>"SC"</AvatarFallback>
                    </Avatar>
                </EmptyMedia>
                <EmptyTitle>"User Offline"</EmptyTitle>
                <EmptyDescription>"This user is currently offline. You can leave a message to notify them or try again later."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button size=Size::Sm>"Leave Message"</Button>
            </EmptyContent>
        </Empty>
    }
}
// </avatar>

// <avatar_group>
fn avatar_group() -> impl IntoView {
    let people = [
        ("@shadcn", "https://github.com/shadcn.png", "SC"),
        ("@maxleiter", "https://github.com/maxleiter.png", "ML"),
        ("@evilrabbit", "https://github.com/evilrabbit.png", "ER"),
    ];
    view! {
        <Empty>
            <EmptyHeader>
                <EmptyMedia>
                    <AvatarGroup class="*:data-[slot=avatar]:grayscale">
                        {people
                            .map(|(name, src, initials)| {
                                view! {
                                    <Avatar class="size-12" attr:role="img" attr:aria-label=name>
                                        <AvatarImage alt="" src=src width=48 height=48 />
                                        <AvatarFallback>{initials}</AvatarFallback>
                                    </Avatar>
                                }
                            })
                            .collect_view()}
                    </AvatarGroup>
                </EmptyMedia>
                <EmptyTitle>"No Team Members"</EmptyTitle>
                <EmptyDescription>"Invite your team to collaborate on this project."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button size=Size::Sm>
                    <Icon d=PLUS attr:data-icon="inline-start" />
                    "Invite Members"
                </Button>
            </EmptyContent>
        </Empty>
    }
}
// </avatar_group>

// <input_group>
fn input_group() -> impl IntoView {
    use leptos::wasm_bindgen::JsCast;

    let focus_search = move |event: leptos::ev::KeyboardEvent| {
        if event.key() != "/" || event.ctrl_key() || event.alt_key() || event.meta_key() || event.is_composing() {
            return;
        }
        let Some(input) = event.current_target()
            .and_then(|link| link.dyn_into::<web_sys::Element>().ok())
            .and_then(|link| link.closest("[data-slot=empty]").ok().flatten())
            .and_then(|empty| empty.query_selector("[data-slot=input-group-control]").ok().flatten())
            .and_then(|input| input.dyn_into::<web_sys::HtmlElement>().ok())
        else { return };
        event.prevent_default();
        let _ = input.focus();
    };
    view! {
        <Empty>
            <EmptyHeader>
                <EmptyTitle>"404 - Not Found"</EmptyTitle>
                <EmptyDescription>"The page you're looking for doesn't exist. Try searching for what you need below."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <InputGroup class="min-w-0 max-w-xs">
                    <InputGroupInput attr:aria-label="Search pages" attr:aria-keyshortcuts="/" attr:placeholder="Search pages…" attr:r#type="search" />
                    <InputGroupAddon><Icon d=SEARCH /></InputGroupAddon>
                    <InputGroupAddon align=AddonAlign::InlineEnd><Kbd attr:aria-hidden="true">"/"</Kbd></InputGroupAddon>
                </InputGroup>
                <EmptyDescription>"Need help? " <a href="#" on:keydown=focus_search>"Contact support"</a></EmptyDescription>
            </EmptyContent>
        </Empty>
    }
}
// </input_group>

// <no_filter_results>
fn no_filter_results() -> impl IntoView {
    view! {
        <Empty>
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=FILTER /></EmptyMedia>
                <EmptyTitle>"No items match your filters"</EmptyTitle>
                <EmptyDescription>"Try adjusting your filters to see more results."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button variant=Variant::Outline>"Clear Filters"</Button>
            </EmptyContent>
        </Empty>
    }
}
// </no_filter_results>

// <card>
fn card() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Projects"</CardTitle>
                <CardDescription>"Everything your team is building."</CardDescription>
            </CardHeader>
            <CardContent>
                <Empty>
                    <EmptyHeader>
                        <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=FOLDER /></EmptyMedia>
                        <EmptyTitle>"No projects yet"</EmptyTitle>
                        <EmptyDescription>"Projects you create or import show up here."</EmptyDescription>
                    </EmptyHeader>
                    <EmptyContent>
                        <div class="flex max-w-full flex-wrap justify-center gap-2">
                            <Button href="#" size=Size::Sm>"Create project"</Button>
                            <Button size=Size::Sm variant=Variant::Outline>"Import project"</Button>
                        </div>
                        <Button class="text-muted-foreground!" href="#" size=Size::Sm variant=Variant::Link>
                            "Learn more "
                            <Icon d=ARROW_UP_RIGHT attr:data-icon="inline-end" />
                        </Button>
                    </EmptyContent>
                </Empty>
            </CardContent>
        </Card>
    }
}
// </card>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    view! {
        <Empty attr:dir="rtl">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=FOLDER_CODE /></EmptyMedia>
                <EmptyTitle>{lang.text("لا توجد مشاريع بعد", "אין עדיין פרויקטים")}</EmptyTitle>
                <EmptyDescription>{lang.text("لم تقم بإنشاء أي مشاريع بعد. ابدأ بإنشاء مشروعك الأول.", "צרו את הפרויקט הראשון כדי להתחיל.")}</EmptyDescription>
            </EmptyHeader>
            <EmptyContent class="flex-row justify-center gap-2">
                <Button>{lang.text("إنشاء مشروع", "יצירת פרויקט")}</Button>
                <Button variant=Variant::Outline>{lang.text("استيراد مشروع", "ייבוא פרויקט")}</Button>
            </EmptyContent>
            <Button class="text-muted-foreground!" href="#" size=Size::Sm variant=Variant::Link>
                {lang.text("تعرف على المزيد ", "מידע נוסף ")}
                <span data-icon="inline-end" class="flex rtl:rotate-270"><Icon d=ARROW_UP_RIGHT /></span>
            </Button>
        </Empty>
    }
}
// </rtl>
