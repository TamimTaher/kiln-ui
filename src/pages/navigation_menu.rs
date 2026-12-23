use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::{Icon, CIRCLE_ALERT, CIRCLE_CHECK, CLOCK};
use crate::site::Doc;
use crate::ui::navigation_menu::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "navigation-menu",
    group: "Navigation",
    title: "Navigation Menu",
    icon: crate::icons::BOOK_OPEN,
    summary: "A header navigation bar: top-level links in a row, some opening a panel of related pages, for docs and marketing sites.",
    intro: "A navigation menu is the row of links across a site's header. Some items go straight to a page, and others open a panel of related pages under their trigger: product areas, a grid of docs sections, a list of resources. It renders a `nav` element, so screen reader users can jump straight to it. For the many destinations of an app, use a Sidebar. Actions such as Export or Delete belong in a Dropdown Menu.",
    file: "src/ui/navigation_menu.rs",
    source: include_str!("../ui/navigation_menu.rs"),
    depends: &["dialog", "dropdown-menu", "popover"],
    extra_files: &[("src/ui/overlay_motion.css", include_str!("../ui/overlay_motion.css"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r##"use crate::ui::navigation_menu::*;

view! {
    <NavigationMenu>
        <NavigationMenuList>
            <NavigationMenuItem>
                <NavigationMenuTrigger>"Getting started"</NavigationMenuTrigger>
                <NavigationMenuContent>
                    <NavigationMenuLink href="#docs">"Introduction"</NavigationMenuLink>
                </NavigationMenuContent>
            </NavigationMenuItem>
            <NavigationMenuItem>
                <NavigationMenuLink href="#docs" class=NAVIGATION_MENU_TRIGGER>"Docs"</NavigationMenuLink>
            </NavigationMenuItem>
        </NavigationMenuList>
    </NavigationMenu>
}"##,
    a11y: "NavigationMenu renders a `nav` element. Each trigger reports `aria-expanded`, its panel opens on hover after a short delay, on click or with ArrowDown, and the arrow keys move along the bar and between the links of an open panel. Escape closes a panel and returns focus to its trigger, and choosing a link closes it too. Add a `label` to NavigationMenu when the page has a second nav, such as one in the footer.",
    keys: &[
        ("Enter", "On a trigger, opens or closes its panel. On a link, follows it and closes the panel."),
        ("Space", "On a trigger, opens or closes its panel."),
        ("ArrowDown", "On a trigger, opens its panel. Inside an open panel, moves focus to the next link."),
        ("ArrowUp", "Inside an open panel, moves focus to the previous link."),
        ("ArrowRight", "Moves focus to the next trigger or link in the bar, stopping at the last one. Inside an open panel, moves to the next link."),
        ("ArrowLeft", "Moves focus to the previous trigger or link in the bar, stopping at the first one. Inside an open panel, moves to the previous link."),
        ("Tab", "Moves focus to the next trigger or link, passing through an open panel's links after its trigger."),
        ("Esc", "Closes the open panel and returns focus to its trigger."),
    ],
    demos: &[
        ("animated", "Animated", "Hover a trigger or use ArrowDown to reveal its links in sequence. Import `overlay_motion.css` when using the variant in your app."),
        (
        "rtl",
        "RTL",
        "The default header in Arabic, inside a wrapper with `dir` set to `rtl`. The bar, the arrow keys and the panels all follow it, since the panels stay inside the wrapper. Start from it for an Arabic or Hebrew header.",
    )],
    demo_source: include_str!("navigation_menu.rs"),
    render,
    api: &[
        ("NavigationMenu", &[("label", "Option<String>", "None", "The landmark's name."), ("class", "String", "\"\"", "Extra classes.")]),
        ("NavigationMenuLink", &[("href", "String", "required", "Where it goes."), ("class", "String", "\"\"", "`NAVIGATION_MENU_TRIGGER` for a link in the bar.")]),
        ("NavigationMenuList / NavigationMenuItem / NavigationMenuTrigger / NavigationMenuContent", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, animated, rtl);

// <hero>
fn hero() -> impl IntoView {
    let shown = RwSignal::new(None::<&'static str>);
    let components = [
        ("Alert Dialog", "/alert-dialog", "Ask for confirmation before deleting or replacing something."),
        ("Hover Card", "/hover-card", "Preview content behind a link."),
        ("Progress", "/progress", "Display how much of a task is complete."),
        ("Scroll Area", "/scroll-area", "Scroll through content in a bounded area."),
        ("Tabs", "/tabs", "Switch between related views."),
        ("Tooltip", "/tooltip", "Explain a control on hover or focus."),
    ];
    let starting = [
        ("Introduction", "/", "Explore the Kiln UI component library."),
        ("Installation", "/direction#installation", "Add a component to a Leptos project."),
        ("Typography", "/prose", "Styles for headings, paragraphs, and lists."),
    ];
    let statuses = [(CIRCLE_ALERT, "Backlog"), (CLOCK, "To do"), (CIRCLE_CHECK, "Done")];
    let item = |(title, href, text): (&'static str, &'static str, &'static str)| {
        view! {
            <li>
                <NavigationMenuLink href=href>
                    <div class="flex flex-col gap-1 text-sm">
                        <div class="font-medium leading-none">{title}</div>
                        <div class="line-clamp-2 text-muted-foreground">{text}</div>
                    </div>
                </NavigationMenuLink>
            </li>
        }
    };
    view! {
        <div class="grid min-w-0 max-w-full justify-items-center gap-2">
            <NavigationMenu label="Kiln documentation" class="max-w-full">
                <NavigationMenuList class="flex-wrap">
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>"Getting started"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="w-96 max-w-full">{starting.map(item).collect_view()}</ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem class="hidden md:flex">
                        <NavigationMenuTrigger>"Components"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="grid w-[400px] max-w-full gap-2 md:w-[500px] md:grid-cols-2 lg:w-[600px]">{components.map(item).collect_view()}</ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>"With Icon"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="grid w-44 max-w-full">
                                {statuses.map(|(icon, label)| view! {
                                    <li>
                                        <NavigationMenuLink href="#top" on:click=move |event: leptos::ev::MouseEvent| {
                                            event.prevent_default();
                                            shown.set(Some(label));
                                        }>
                                            <Icon d=icon />{label}
                                        </NavigationMenuLink>
                                    </li>
                                }).collect_view()}
                            </ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem>
                        <NavigationMenuLink href="/" class=NAVIGATION_MENU_TRIGGER>"Docs"</NavigationMenuLink>
                    </NavigationMenuItem>
                </NavigationMenuList>
            </NavigationMenu>
            <p role="status" class="text-sm text-muted-foreground">
                {move || shown.get().map(|label| format!("Status: {label}"))}
            </p>
        </div>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <NavigationMenu label="Animated navigation" animated=true>
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Inputs"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <NavigationMenuLink href="/input">"Input"</NavigationMenuLink>
                        <NavigationMenuLink href="/combobox">"Combobox"</NavigationMenuLink>
                        <NavigationMenuLink href="/select">"Select"</NavigationMenuLink>
                    </NavigationMenuContent>
                </NavigationMenuItem>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Feedback"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <NavigationMenuLink href="/alert">"Alert"</NavigationMenuLink>
                        <NavigationMenuLink href="/toast">"Toast"</NavigationMenuLink>
                    </NavigationMenuContent>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
// </animated>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let shown = RwSignal::new(None::<&'static str>);
    let components = [
        (lang.text("حوار التنبيه", "תיבת דו־שיח"), "/alert-dialog", lang.text("اطلب تأكيد إجراء مهم.", "בקשו אישור לפעולה חשובה.")),
        (lang.text("بطاقة التحويم", "כרטיס ריחוף"), "/hover-card", lang.text("اعرض معاينة لمحتوى الرابط.", "הציגו תצוגה מקדימה של קישור.")),
        (lang.text("التقدم", "התקדמות"), "/progress", lang.text("اعرض مقدار العمل المنجز.", "הציגו כמה מהמשימה כבר הושלם.")),
        (lang.text("منطقة التمرير", "אזור גלילה"), "/scroll-area", lang.text("احتوِ قائمة طويلة في مساحة محددة.", "הציגו רשימה ארוכה בתוך שטח מוגדר.")),
        (lang.text("التبويبات", "לשוניות"), "/tabs", lang.text("تنقّل بين أقسام مترابطة.", "עברו בין חלקים קשורים.")),
        (lang.text("تلميح", "טיפ"), "/tooltip", lang.text("اشرح وظيفة أداة عند التركيز عليها.", "הציגו הסבר על כלי כשהוא במיקוד.")),
    ];
    let starting = [
        (lang.text("مقدمة", "מבוא"), "/", lang.text("تعرّف على مكونات الواجهة في المكتبة.", "הכירו את רכיבי הממשק בספרייה.")),
        (lang.text("التثبيت", "התקנה"), "/direction#installation", lang.text("أضف اتجاه القراءة إلى تطبيقك.", "הוסיפו את כיוון הקריאה ליישום.")),
        (lang.text("تنسيق النصوص", "טיפוגרפיה"), "/prose", lang.text("نسّق العناوين والفقرات والقوائم.", "עצבו כותרות, פסקאות ורשימות.")),
    ];
    let statuses = [
        (CIRCLE_ALERT, lang.text("قائمة الانتظار", "משימות ממתינות")),
        (CLOCK, lang.text("قيد التنفيذ", "בתהליך")),
        (CIRCLE_CHECK, lang.text("مكتملة", "הושלמו")),
    ];
    let item = |(title, href, text): (&'static str, &'static str, &'static str)| {
        view! {
            <li>
                <NavigationMenuLink href=href>
                    <div class="flex flex-col gap-1 text-sm">
                        <div class="font-medium leading-none">{title}</div>
                        <div class="line-clamp-2 text-muted-foreground">{text}</div>
                    </div>
                </NavigationMenuLink>
            </li>
        }
    };
    view! {
        <div dir="rtl" lang=lang.code() class="grid min-w-0 justify-items-center gap-2">
            <NavigationMenu label=lang.text("تنقّل المكتبة", "ניווט בספרייה") class="max-w-full">
                <NavigationMenuList class="flex-wrap">
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>{lang.text("البدء", "התחלה")}</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="w-96 max-w-[calc(100vw-2rem)]">{starting.map(item).collect_view()}</ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>{lang.text("المكونات", "רכיבים")}</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="grid w-[400px] max-w-[calc(100vw-2rem)] gap-2 md:grid-cols-2">{components.map(item).collect_view()}</ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>{lang.text("الحالة", "מצב")}</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="grid w-44 max-w-[calc(100vw-2rem)]">
                                {statuses.map(|(icon, label)| view! {
                                    <li>
                                        <NavigationMenuLink href="#rtl" on:click=move |event: leptos::ev::MouseEvent| {
                                            event.prevent_default();
                                            shown.set(Some(label));
                                        }>
                                            <Icon d=icon />{label}
                                        </NavigationMenuLink>
                                    </li>
                                }).collect_view()}
                            </ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem>
                        <NavigationMenuLink href="/direction" class=NAVIGATION_MENU_TRIGGER>{lang.text("الوثائق", "תיעוד")}</NavigationMenuLink>
                    </NavigationMenuItem>
                </NavigationMenuList>
            </NavigationMenu>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">
                {move || shown.get().map(|label| format!("{} {label}", lang.text("الحالة المختارة:", "מצב שנבחר:")))}
            </p>
        </div>
    }
}
// </rtl>
