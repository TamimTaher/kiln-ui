use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::*;
use crate::site::Doc;
use crate::ui::menubar::*;
use crate::ui::select::Select;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "menubar",
    group: "Menus",
    title: "Menubar",
    icon: crate::icons::NAV_LINES,
    summary: "File, Edit and View menus in one row, as in a desktop app, with submenus, checkbox and radio items and shortcut hints.",
    intro: "A menubar is the row of menus across the top of a desktop app, File, Edit and View, each opening a list of commands for the whole window. It suits a web app that works like one: a document editor, a design tool, a code playground, where people expect every command to sit in the same place each time. For one button that opens a few actions, use a Dropdown Menu. Links that move around a site belong in a Navigation Menu.",
    file: "src/ui/menubar.rs",
    source: include_str!("../ui/menubar.rs"),
    depends: &["dropdown-menu"],
    extra_files: &[("src/ui/overlay_motion.css", include_str!("../ui/overlay_motion.css"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::menubar::*;

view! {
    <Menubar class="w-72">
        <MenubarMenu>
            <MenubarTrigger>"File"</MenubarTrigger>
            <MenubarContent>
                <MenubarItem>"New Tab"<MenubarShortcut>"⌘T"</MenubarShortcut></MenubarItem>
                <MenubarSeparator />
                <MenubarItem>"Print..."</MenubarItem>
            </MenubarContent>
        </MenubarMenu>
    </Menubar>
}"#,
    a11y: "Menubar has `role=\"menubar\"` and its triggers `role=\"menuitem\"`, so the bar is one tab stop and the arrow keys move between triggers. Once a menu is open, ArrowLeft and ArrowRight open the neighboring menu, and so does hovering another trigger. The bar's name is Menu bar unless you pass a `label` that says whose menus these are.",
    keys: &[
        ("Tab", "Moves focus into the bar and out of it, since the bar is one tab stop."),
        ("ArrowRight", "On a trigger, moves focus to the next trigger, and from the last back to the first. In an open menu, opens the next menu, or the submenu when focus is on a submenu trigger."),
        ("ArrowLeft", "On a trigger, moves focus to the previous trigger. In an open menu, opens the previous menu, or closes the submenu that has focus."),
        ("ArrowDown", "On a trigger, opens its menu. In a menu, moves focus to the next item, and from the last one back to the first."),
        ("ArrowUp", "In a menu, moves focus to the previous item, and from the first one to the last."),
        ("Enter", "On a trigger, opens or closes its menu. On an item, chooses it and closes the menu, while a checkbox or radio item toggles and the menu stays open."),
        ("Space", "On a trigger, opens or closes its menu. On an item, chooses it and closes the menu, while a checkbox or radio item toggles and the menu stays open."),
        ("Home", "Moves focus to the first trigger, or to the first item in an open menu."),
        ("End", "Moves focus to the last trigger, or to the last item in an open menu."),
        ("Esc", "Closes the menu, or only the submenu that has focus, and moves focus back to the trigger that opened it."),
    ],
    demos: &[
        ("animated", "Animated", "Menus scale into view and their rows stagger on entry. Import `overlay_motion.css` when using the variant in your app."),
        ("checkbox", "Checkbox", "View holds Always Show Bookmarks Bar and Always Show Full URLs above Reload and a disabled Force Reload, and Format holds Strikethrough, Code and Superscript. Each `MenubarCheckboxItem` takes `checked` from a signal, and the menu stays open while people toggle rows. The plain items carry `inset`, which indents their labels to line up with the checked rows."),
        ("radio", "Radio", "Profiles picks one of Andy, Benoit and Luis, with Edit and Add Profile under a separator, and Theme picks Light, Dark or System. Each `MenubarRadioGroup` holds its value in a signal, so one choice never clears the other, and the menu stays open after a pick. Keep commands such as Edit outside the group, with `inset` so they line up."),
        ("submenu", "Submenu", "In File, a Share submenu with Email link, Messages and Notes sits above Print. In Edit, a Find submenu with Find, Find Next and Find Previous sits between Undo and Redo and the clipboard commands. A submenu holds a cluster that doesn't earn a menu of its own in the bar. Hovering its trigger opens it, and so does ArrowRight."),
        ("icons", "Icons", "File puts a page, a folder and a disk in front of New File, Open Folder and Save, with ⌘N and ⌘S still at the end of their rows, and More holds Settings, Help and a destructive Delete. Icons are hidden from screen readers, since the label already names the command. Icons help in a menu people open many times a day."),
        ("rtl", "RTL", "The whole bar in Arabic or Hebrew, File to Profiles, in a div with `dir` set to `rtl`, so the triggers run from the right and ArrowLeft moves to the next one. The menus take the direction from the page: their text and chevrons turn around, and submenus open to the left, where ArrowLeft opens them."),
    ],
    demo_source: include_str!("menubar.rs"),
    render,
    api: &[
        (
            "Menubar",
            &[
                ("label", "String", "\"Menu bar\"", "Names the bar for screen readers."),
                ("class", "String", "\"\"", "Extra classes, such as a width."),
            ],
        ),
        ("MenubarMenu", &[("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that.")]),
        ("MenubarTrigger", &[("class", "String", "\"\"", "Extra classes.")]),
        (
            "MenubarContent",
            &[
                ("side", "Side", "Bottom", "Which side of the bar it opens on."),
                ("align", "Align", "Align::Start", "Which edge of the trigger it lines up with."),
                ("class", "String", "\"\"", "Extra classes, such as a width."),
            ],
        ),
        (
            "MenubarItem",
            &[
                ("variant", "ItemVariant", "Default", "`Destructive` colors the row as a warning."),
                ("disabled", "bool", "false", "Shown dimmed; it can't be chosen."),
                ("inset", "bool", "false", "Indents the label to line up with checked rows."),
            ],
        ),
        (
            "MenubarCheckboxItem",
            &[
                ("checked", "Option<RwSignal<bool>>", "None", "Whether it is checked, when you keep that."),
                ("default_checked", "bool", "false", "Whether it starts checked."),
            ],
        ),
        ("MenubarRadioGroup", &[("value", "RwSignal<String>", "required", "The chosen row's value.")]),
        ("MenubarRadioItem", &[("value", "String", "required", "What the group's `value` becomes when it is chosen.")]),
    ],
};

demos!(hero, animated, checkbox, radio, submenu, icons, rtl);

// <hero>
fn hero() -> impl IntoView {
    let profile = RwSignal::new("benoit".to_string());
    view! {
        <Menubar class="w-72 max-w-full">
            <MenubarMenu>
                <MenubarTrigger>"File"</MenubarTrigger>
                <MenubarContent>
                    <MenubarGroup>
                        <MenubarItem>"New Tab"<MenubarShortcut>"⌘T"</MenubarShortcut></MenubarItem>
                        <MenubarItem>"New Window"<MenubarShortcut>"⌘N"</MenubarShortcut></MenubarItem>
                        <MenubarItem disabled=true>"New Incognito Window"</MenubarItem>
                    </MenubarGroup>
                    <MenubarSeparator />
                    <MenubarSub>
                        <MenubarSubTrigger>"Share"</MenubarSubTrigger>
                        <MenubarSubContent>
                            <MenubarItem>"Email link"</MenubarItem>
                            <MenubarItem>"Messages"</MenubarItem>
                            <MenubarItem>"Notes"</MenubarItem>
                        </MenubarSubContent>
                    </MenubarSub>
                    <MenubarSeparator />
                    <MenubarItem>"Print..."<MenubarShortcut>"⌘P"</MenubarShortcut></MenubarItem>
                </MenubarContent>
            </MenubarMenu>
            <MenubarMenu>
                <MenubarTrigger>"Edit"</MenubarTrigger>
                <MenubarContent>
                    <MenubarItem>"Undo"<MenubarShortcut>"⌘Z"</MenubarShortcut></MenubarItem>
                    <MenubarItem>"Redo"<MenubarShortcut>"⇧⌘Z"</MenubarShortcut></MenubarItem>
                    <MenubarSeparator />
                    <MenubarSub>
                        <MenubarSubTrigger>"Find"</MenubarSubTrigger>
                        <MenubarSubContent>
                            <MenubarItem>"Search the web"</MenubarItem>
                            <MenubarSeparator />
                            <MenubarItem>"Find..."</MenubarItem>
                            <MenubarItem>"Find Next"</MenubarItem>
                            <MenubarItem>"Find Previous"</MenubarItem>
                        </MenubarSubContent>
                    </MenubarSub>
                    <MenubarSeparator />
                    <MenubarItem>"Cut"</MenubarItem>
                    <MenubarItem>"Copy"</MenubarItem>
                    <MenubarItem>"Paste"</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
            <MenubarMenu>
                <MenubarTrigger>"View"</MenubarTrigger>
                <MenubarContent class="w-44 max-w-full">
                    <MenubarCheckboxItem>"Bookmarks Bar"</MenubarCheckboxItem>
                    <MenubarCheckboxItem default_checked=true>"Full URLs"</MenubarCheckboxItem>
                    <MenubarSeparator />
                    <MenubarItem inset=true>"Reload"<MenubarShortcut>"⌘R"</MenubarShortcut></MenubarItem>
                    <MenubarItem disabled=true inset=true>"Force Reload"<MenubarShortcut>"⇧⌘R"</MenubarShortcut></MenubarItem>
                    <MenubarSeparator />
                    <MenubarItem inset=true>"Toggle Fullscreen"</MenubarItem>
                    <MenubarSeparator />
                    <MenubarItem inset=true>"Hide Sidebar"</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
            <MenubarMenu>
                <MenubarTrigger>"Profiles"</MenubarTrigger>
                <MenubarContent>
                    <MenubarRadioGroup value=profile>
                        <MenubarRadioItem value="andy">"Andy"</MenubarRadioItem>
                        <MenubarRadioItem value="benoit">"Benoit"</MenubarRadioItem>
                        <MenubarRadioItem value="luis">"Luis"</MenubarRadioItem>
                    </MenubarRadioGroup>
                    <MenubarSeparator />
                    <MenubarItem inset=true>"Edit..."</MenubarItem>
                    <MenubarSeparator />
                    <MenubarItem inset=true>"Add Profile..."</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    let animation = RwSignal::new(MenuCheckAnimation::Draw);
    let density = RwSignal::new("comfortable".to_string());
    view! {
        <div class="flex max-w-full flex-col items-center gap-3">
            <div class="flex flex-wrap items-center justify-center gap-2">
                <label for="menubar-check-animation" class="text-sm font-medium">"Check animation"</label>
                <Select id="menubar-check-animation" label="Check animation" class="min-w-20"
                    on_change=move |value: String| animation.set(if value == "pop" { MenuCheckAnimation::Pop } else { MenuCheckAnimation::Draw })>
                    <option value="draw">"Draw"</option>
                    <option value="pop">"Pop"</option>
                </Select>
            </div>
            <Menubar animated=true check_animation=animation>
            <MenubarMenu>
                <MenubarTrigger>"File"</MenubarTrigger>
                <MenubarContent>
                    <MenubarItem>"New document"</MenubarItem>
                    <MenubarItem>"Duplicate"</MenubarItem>
                    <MenubarItem>"Export"</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
            <MenubarMenu>
                <MenubarTrigger>"View"</MenubarTrigger>
                <MenubarContent>
                    <MenubarCheckboxItem>"Sidebar"</MenubarCheckboxItem>
                    <MenubarCheckboxItem>"Grid"</MenubarCheckboxItem>
                    <MenubarSeparator />
                    <MenubarRadioGroup value=density>
                        <MenubarRadioItem value="comfortable">"Comfortable"</MenubarRadioItem>
                        <MenubarRadioItem value="compact">"Compact"</MenubarRadioItem>
                    </MenubarRadioGroup>
                </MenubarContent>
            </MenubarMenu>
            </Menubar>
        </div>
    }
}
// </animated>

// <checkbox>
fn checkbox() -> impl IntoView {
    let bookmarks = RwSignal::new(false);
    let full_urls = RwSignal::new(true);
    let strikethrough = RwSignal::new(true);
    let code = RwSignal::new(false);
    let superscript = RwSignal::new(false);
    view! {
        <Menubar class="w-72 max-w-full">
            <MenubarMenu>
                <MenubarTrigger>"View"</MenubarTrigger>
                <MenubarContent class="w-64 max-w-full">
                    <MenubarCheckboxItem checked=bookmarks>"Always Show Bookmarks Bar"</MenubarCheckboxItem>
                    <MenubarCheckboxItem checked=full_urls>"Always Show Full URLs"</MenubarCheckboxItem>
                    <MenubarSeparator />
                    <MenubarItem inset=true>"Reload"<MenubarShortcut>"⌘R"</MenubarShortcut></MenubarItem>
                    <MenubarItem disabled=true inset=true>"Force Reload"<MenubarShortcut>"⇧⌘R"</MenubarShortcut></MenubarItem>
                </MenubarContent>
            </MenubarMenu>
            <MenubarMenu>
                <MenubarTrigger>"Format"</MenubarTrigger>
                <MenubarContent>
                    <MenubarCheckboxItem checked=strikethrough>"Strikethrough"</MenubarCheckboxItem>
                    <MenubarCheckboxItem checked=code>"Code"</MenubarCheckboxItem>
                    <MenubarCheckboxItem checked=superscript>"Superscript"</MenubarCheckboxItem>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </checkbox>

// <radio>
fn radio() -> impl IntoView {
    let user = RwSignal::new("benoit".to_string());
    let theme = RwSignal::new("system".to_string());
    view! {
        <Menubar class="w-72 max-w-full">
            <MenubarMenu>
                <MenubarTrigger>"Profiles"</MenubarTrigger>
                <MenubarContent>
                    <MenubarRadioGroup value=user>
                        <MenubarRadioItem value="andy">"Andy"</MenubarRadioItem>
                        <MenubarRadioItem value="benoit">"Benoit"</MenubarRadioItem>
                        <MenubarRadioItem value="luis">"Luis"</MenubarRadioItem>
                    </MenubarRadioGroup>
                    <MenubarSeparator />
                    <MenubarItem inset=true>"Edit..."</MenubarItem>
                    <MenubarItem inset=true>"Add Profile..."</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
            <MenubarMenu>
                <MenubarTrigger>"Theme"</MenubarTrigger>
                <MenubarContent>
                    <MenubarRadioGroup value=theme>
                        <MenubarRadioItem value="light">"Light"</MenubarRadioItem>
                        <MenubarRadioItem value="dark">"Dark"</MenubarRadioItem>
                        <MenubarRadioItem value="system">"System"</MenubarRadioItem>
                    </MenubarRadioGroup>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </radio>

// <submenu>
fn submenu() -> impl IntoView {
    view! {
        <Menubar class="w-72 max-w-full">
            <MenubarMenu>
                <MenubarTrigger>"File"</MenubarTrigger>
                <MenubarContent>
                    <MenubarSub>
                        <MenubarSubTrigger>"Share"</MenubarSubTrigger>
                        <MenubarSubContent>
                            <MenubarItem>"Email link"</MenubarItem>
                            <MenubarItem>"Messages"</MenubarItem>
                            <MenubarItem>"Notes"</MenubarItem>
                        </MenubarSubContent>
                    </MenubarSub>
                    <MenubarSeparator />
                    <MenubarItem>"Print..."<MenubarShortcut>"⌘P"</MenubarShortcut></MenubarItem>
                </MenubarContent>
            </MenubarMenu>
            <MenubarMenu>
                <MenubarTrigger>"Edit"</MenubarTrigger>
                <MenubarContent>
                    <MenubarItem>"Undo"<MenubarShortcut>"⌘Z"</MenubarShortcut></MenubarItem>
                    <MenubarItem>"Redo"<MenubarShortcut>"⇧⌘Z"</MenubarShortcut></MenubarItem>
                    <MenubarSeparator />
                    <MenubarSub>
                        <MenubarSubTrigger>"Find"</MenubarSubTrigger>
                        <MenubarSubContent>
                            <MenubarItem>"Find..."</MenubarItem>
                            <MenubarItem>"Find Next"</MenubarItem>
                            <MenubarItem>"Find Previous"</MenubarItem>
                        </MenubarSubContent>
                    </MenubarSub>
                    <MenubarSeparator />
                    <MenubarItem>"Cut"</MenubarItem>
                    <MenubarItem>"Copy"</MenubarItem>
                    <MenubarItem>"Paste"</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </submenu>

// <icons>
fn icons() -> impl IntoView {
    view! {
        <Menubar class="w-72 max-w-full">
            <MenubarMenu>
                <MenubarTrigger>"File"</MenubarTrigger>
                <MenubarContent>
                    <MenubarItem><Icon d=FILE />"New File"<MenubarShortcut>"⌘N"</MenubarShortcut></MenubarItem>
                    <MenubarItem><Icon d=FOLDER />"Open Folder"</MenubarItem>
                    <MenubarSeparator />
                    <MenubarItem><Icon d=SAVE />"Save"<MenubarShortcut>"⌘S"</MenubarShortcut></MenubarItem>
                </MenubarContent>
            </MenubarMenu>
            <MenubarMenu>
                <MenubarTrigger>"More"</MenubarTrigger>
                <MenubarContent>
                    <MenubarItem><Icon d=SETTINGS />"Settings"</MenubarItem>
                    <MenubarItem><Icon d=CIRCLE_HELP />"Help"</MenubarItem>
                    <MenubarSeparator />
                    <MenubarItem variant=ItemVariant::Destructive><Icon d=TRASH />"Delete"</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
// </icons>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let profile = RwSignal::new("benoit".to_string());
    view! {
        <div dir="rtl" lang=lang.code() class="w-full min-w-0 max-w-72">
            <Menubar class="w-full">
                <MenubarMenu>
                    <MenubarTrigger>{lang.text("ملف", "קובץ")}</MenubarTrigger>
                    <MenubarContent>
                        <MenubarItem>{lang.text("علامة تبويب جديدة", "כרטיסייה חדשה")}<MenubarShortcut><bdi dir="ltr">"⌘T"</bdi></MenubarShortcut></MenubarItem>
                        <MenubarItem>{lang.text("نافذة جديدة", "חלון חדש")}<MenubarShortcut><bdi dir="ltr">"⌘N"</bdi></MenubarShortcut></MenubarItem>
                        <MenubarItem disabled=true>{lang.text("نافذة التصفح المتخفي الجديدة", "חלון גלישה בסתר חדש")}</MenubarItem>
                        <MenubarSeparator />
                        <MenubarSub>
                            <MenubarSubTrigger>{lang.text("مشاركة", "שיתוף")}</MenubarSubTrigger>
                            <MenubarSubContent>
                                <MenubarItem>{lang.text("رابط البريد الإلكتروني", "שליחת קישור בדוא״ל")}</MenubarItem>
                                <MenubarItem>{lang.text("الرسائل", "הודעות")}</MenubarItem>
                                <MenubarItem>{lang.text("الملاحظات", "פתקים")}</MenubarItem>
                            </MenubarSubContent>
                        </MenubarSub>
                        <MenubarSeparator />
                        <MenubarItem>{lang.text("طباعة...", "הדפסה…")}<MenubarShortcut><bdi dir="ltr">"⌘P"</bdi></MenubarShortcut></MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu>
                    <MenubarTrigger>{lang.text("تعديل", "עריכה")}</MenubarTrigger>
                    <MenubarContent>
                        <MenubarItem>{lang.text("تراجع", "ביטול פעולה")}<MenubarShortcut><bdi dir="ltr">"⌘Z"</bdi></MenubarShortcut></MenubarItem>
                        <MenubarItem>{lang.text("إعادة", "ביצוע מחדש")}<MenubarShortcut><bdi dir="ltr">"⇧⌘Z"</bdi></MenubarShortcut></MenubarItem>
                        <MenubarSeparator />
                        <MenubarSub>
                            <MenubarSubTrigger>{lang.text("بحث", "חיפוש")}</MenubarSubTrigger>
                            <MenubarSubContent>
                                <MenubarItem>{lang.text("البحث على الويب", "חיפוש באינטרנט")}</MenubarItem>
                                <MenubarSeparator />
                                <MenubarItem>{lang.text("بحث...", "חיפוש…")}</MenubarItem>
                                <MenubarItem>{lang.text("البحث التالي", "חיפוש ההתאמה הבאה")}</MenubarItem>
                                <MenubarItem>{lang.text("البحث السابق", "חיפוש ההתאמה הקודמת")}</MenubarItem>
                            </MenubarSubContent>
                        </MenubarSub>
                        <MenubarSeparator />
                        <MenubarItem>{lang.text("قص", "גזירה")}</MenubarItem>
                        <MenubarItem>{lang.text("نسخ", "העתקה")}</MenubarItem>
                        <MenubarItem>{lang.text("لصق", "הדבקה")}</MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu>
                    <MenubarTrigger>{lang.text("عرض", "תצוגה")}</MenubarTrigger>
                    <MenubarContent class="w-44 max-w-full">
                        <MenubarCheckboxItem>{lang.text("شريط الإشارات المرجعية", "סרגל סימניות")}</MenubarCheckboxItem>
                        <MenubarCheckboxItem default_checked=true>{lang.text("عناوين URL الكاملة", "כתובות מלאות")}</MenubarCheckboxItem>
                        <MenubarSeparator />
                        <MenubarItem inset=true>{lang.text("إعادة تحميل", "טעינה מחדש")}<MenubarShortcut><bdi dir="ltr">"⌘R"</bdi></MenubarShortcut></MenubarItem>
                        <MenubarItem disabled=true inset=true>{lang.text("إعادة تحميل قسري", "טעינה מחדש ללא מטמון")}<MenubarShortcut><bdi dir="ltr">"⇧⌘R"</bdi></MenubarShortcut></MenubarItem>
                        <MenubarSeparator />
                        <MenubarItem inset=true>{lang.text("تبديل وضع ملء الشاشة", "מעבר למסך מלא")}</MenubarItem>
                        <MenubarSeparator />
                        <MenubarItem inset=true>{lang.text("إخفاء الشريط الجانبي", "הסתרת סרגל הצד")}</MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu>
                    <MenubarTrigger>{lang.text("الملفات الشخصية", "פרופילים")}</MenubarTrigger>
                    <MenubarContent>
                        <MenubarRadioGroup value=profile>
                            <MenubarRadioItem value="andy"><bdi>"Andy"</bdi></MenubarRadioItem>
                            <MenubarRadioItem value="benoit"><bdi>"Benoit"</bdi></MenubarRadioItem>
                            <MenubarRadioItem value="luis"><bdi>"Luis"</bdi></MenubarRadioItem>
                        </MenubarRadioGroup>
                        <MenubarSeparator />
                        <MenubarItem inset=true>{lang.text("تعديل...", "עריכה…")}</MenubarItem>
                        <MenubarSeparator />
                        <MenubarItem inset=true>{lang.text("إضافة ملف شخصي...", "הוספת פרופיל…")}</MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
            </Menubar>
        </div>
    }
}
// </rtl>
