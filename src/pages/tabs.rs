use crate::icons::*;
use crate::site::Doc;
use crate::ui::tabs::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "tabs",
    group: "Navigation",
    title: "Tabs",
    icon: crate::icons::NAV_TABS,
    summary: "Panels shown one at a time, with a filled or underlined list, a vertical layout and arrow-key navigation.",
    intro: "Tabs put a few views of one subject in the same spot and show one at a time: a project's overview, analytics and settings, or a snippet's preview and its code. Reach for them when people switch between views rather than read down the page. When the sections should stack and several may be open together, use an Accordion. To pick a value that changes the content in place, such as a list or grid view, a Segment Group fits better.",
    file: "src/ui/tabs.rs",
    source: include_str!("../ui/tabs.rs"),
    depends: &["dialog", "dropdown-menu", "popover"],
    extra_files: &[
        ("src/ui/motion_highlight.rs", include_str!("../ui/motion_highlight.rs")),
        ("src/ui/panel_size.rs", include_str!("../ui/panel_size.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::tabs::*;

view! {
    <Tabs default_value="overview">
        <TabsList>
            <TabsTrigger value="overview">"Overview"</TabsTrigger>
            <TabsTrigger value="settings">"Settings"</TabsTrigger>
        </TabsList>
        <TabsContent value="overview">"Your projects at a glance."</TabsContent>
        <TabsContent value="settings">"Notifications and themes."</TabsContent>
    </Tabs>
}"#,
    a11y: "TabsList is a `tablist`, each trigger a `tab` that reports `aria-selected`, and each panel a `tabpanel` named by its tab. Only the selected tab is in the tab order, and the arrow keys move between the rest. The open panel is always a tab stop, so Tab from the list lands on the panel itself before its first field or link. Give TabsList an `attr:aria-label` when no heading says what the tabs are for, and keep a text label in every trigger.",
    keys: &[
        ("Tab", "From outside the list, moves focus to the selected tab. From a tab, moves focus to the open panel."),
        ("ArrowRight", "In a horizontal list, moves focus to the next tab and selects it, wrapping from the last to the first. A disabled tab takes focus but isn't selected."),
        ("ArrowLeft", "In a horizontal list, moves focus to the previous tab and selects it, wrapping from the first to the last."),
        ("ArrowDown", "In a vertical list, moves focus to the next tab and selects it."),
        ("ArrowUp", "In a vertical list, moves focus to the previous tab and selects it."),
        ("Home", "Moves focus to the first tab and selects it."),
        ("End", "Moves focus to the last tab and selects it."),
        ("Enter", "Selects the focused tab."),
        ("Space", "Selects the focused tab."),
    ],
    demos: &[
        ("animated", "Animated", "The indicator follows the selected tab while the old panel fades out, then the next panel fades in and the panel region adjusts to its height."),
        ("sliding_track", "Sliding track", "The panels move as one strip. Inactive panels stay blurred and out of the tab order, and the frame follows the selected panel’s height."),
        ("line", "Line", "Overview, Analytics and Reports in a list with `variant` set to `Line` on TabsList, and no panels under them. The filled background goes and a 2px line marks the selected tab. Use the line style when the tabs sit on a page already full of cards, where one more filled box would crowd it."),
        ("vertical", "Vertical", "Account, Password and Notifications stacked in a column, with `orientation` set to `Vertical` on Tabs. The demo shows only the list, and on a real page the open panel sits beside it. Up and Down move between the tabs, and Left and Right do nothing. Pick it for a settings page with more sections, or longer names, than fit on one row."),
        ("disabled", "Disabled", "Home is selected, and the second tab, labelled Disabled, has `disabled` on its TabsTrigger, so clicking it does nothing. The arrow keys still stop on it but don't select it. Keep a disabled tab when the section exists but this account can't open it yet, and leave the tab out when it will never apply."),
        ("icons", "Icons", "Preview and Code, each with an icon before its label, the familiar switch between a rendered component and its source. The icons are hidden from screen readers, so only the words are announced. Use icons when they make a mode quicker to spot, and keep the text: a trigger with only an icon needs an `attr:aria-label` to have a name at all."),
        ("rtl", "RTL", "Navigate the four tabbed cards in Arabic or Hebrew. ArrowLeft selects the next tab."),
    ],
    demo_source: include_str!("tabs.rs"),
    render,
    api: &[
        (
            "Tabs",
            &[
                ("value", "Option<RwSignal<String>>", "None", "The selected tab's value, when you keep it."),
                ("default_value", "String", "\"\"", "The tab selected at first."),
                ("animated", "bool", "false", "Glides the selected surface and fades each panel out before showing the next."),
                ("orientation", "Orientation", "Horizontal", "`Vertical` stacks the list and uses Up and Down."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("TabsList", &[("variant", "TabsVariant", "Default", "`Line` drops the fill and underlines the selected tab.")]),
        ("TabsTrigger", &[("value", "String", "required", "Ties it to its panel."), ("disabled", "bool", "false", "Takes focus but can't be selected.")]),
        ("TabsContent", &[("value", "String", "required", "The tab it belongs to.")]),
        ("TabsPanels", &[("sliding_track", "bool", "false", "Slides the panels together in one continuous row or column.")]),
    ],
};

demos!(hero, animated, sliding_track, line, vertical, disabled, icons, rtl);

// <hero>
fn hero() -> impl IntoView {
    let panels = [
        ("overview", "Overview", "View your key metrics and recent project activity. Track progress across all your active projects.", "You have 12 active projects and 3 pending tasks."),
        ("analytics", "Analytics", "Track performance and user engagement metrics. Monitor trends and identify growth opportunities.", "Page views are up 25% compared to last month."),
        ("reports", "Reports", "Generate and download your detailed reports. Export data in multiple formats for analysis.", "You have 5 reports ready and available to export."),
        ("settings", "Settings", "Manage your account preferences and options. Customize your experience to fit your needs.", "Configure notifications, security, and themes."),
    ];
    view! {
        <Tabs class="w-full max-w-sm" default_value="overview">
            <TabsList>
                {panels.map(|(value, title, _, _)| view! { <TabsTrigger value=value>{title}</TabsTrigger> }).collect_view()}
            </TabsList>
            {panels
                .map(|(value, title, description, body)| {
                    view! {
                        <TabsContent value=value>
                            <div class="flex flex-col gap-4 rounded-[14px] bg-card py-4 text-sm ring-1 ring-foreground/10">
                                <div class="grid gap-1 px-4">
                                    <h3 class="text-base font-medium leading-snug">{title}</h3>
                                    <p class="text-muted-foreground">{description}</p>
                                </div>
                                <div class="px-4 text-muted-foreground">{body}</div>
                            </div>
                        </TabsContent>
                    }
                })
                .collect_view()}
        </Tabs>
    }
}
// </hero>

// <line>
fn line() -> impl IntoView {
    view! {
        <Tabs default_value="overview">
            <TabsList variant=TabsVariant::Line>
                <TabsTrigger value="overview">"Overview"</TabsTrigger>
                <TabsTrigger value="analytics">"Analytics"</TabsTrigger>
                <TabsTrigger value="reports">"Reports"</TabsTrigger>
            </TabsList>
        </Tabs>
    }
}
// </line>

// <vertical>
fn vertical() -> impl IntoView {
    view! {
        <Tabs default_value="account" orientation=Orientation::Vertical>
            <TabsList>
                <TabsTrigger value="account">"Account"</TabsTrigger>
                <TabsTrigger value="password">"Password"</TabsTrigger>
                <TabsTrigger value="notifications">"Notifications"</TabsTrigger>
            </TabsList>
        </Tabs>
    }
}
// </vertical>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <Tabs default_value="home">
            <TabsList>
                <TabsTrigger value="home">"Home"</TabsTrigger>
                <TabsTrigger value="settings" disabled=true>"Disabled"</TabsTrigger>
            </TabsList>
        </Tabs>
    }
}
// </disabled>

// <icons>
fn icons() -> impl IntoView {
    view! {
        <Tabs default_value="preview">
            <TabsList>
                <TabsTrigger value="preview"><Icon d=APP_WINDOW />"Preview"</TabsTrigger>
                <TabsTrigger value="code"><Icon d=CODE />"Code"</TabsTrigger>
            </TabsList>
        </Tabs>
    }
}
// </icons>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
    let panels = [
        ("overview", lang.text("نظرة عامة", "סקירה כללית"), lang.text("تابع تقدم المشاريع ومهام الفريق.", "עקבו אחר התקדמות הפרויקטים והמשימות בצוות."), lang.text("لديك ١٢ مشروعًا نشطًا و٣ مهام معلقة.", "יש 12 פרויקטים פעילים ו־3 משימות בהמתנה.")),
        ("analytics", lang.text("التحليلات", "ניתוח נתונים"), lang.text("راجع مؤشرات الأداء ومشاركة المستخدمين.", "בדקו מגמות בביצועים ובמעורבות משתמשים."), lang.text("زادت مشاهدات الصفحة بنسبة ٢٥٪ مقارنة بالشهر الماضي.", "מספר הצפיות עלה ב־25% לעומת החודש הקודם.")),
        ("reports", lang.text("التقارير", "דוחות"), lang.text("أنشئ التقارير وصدّر البيانات.", "צרו דוחות וייצאו נתונים."), lang.text("لديك ٥ تقارير جاهزة للتصدير.", "5 דוחות מוכנים לייצוא.")),
        ("settings", lang.text("الإعدادات", "הגדרות"), lang.text("اضبط تفضيلات حسابك.", "התאימו את העדפות החשבון."), lang.text("يمكن تعديل الإشعارات والأمان والمظهر.", "אפשר לשנות התראות, אבטחה ומראה.")),
    ];
    view! {
        <div dir="rtl" class="w-full max-w-sm">
            <Tabs class="w-full" default_value="overview">
                <TabsList attr:aria-label=lang.text("أقسام مساحة العمل", "חלקי סביבת העבודה") class="h-auto! flex-wrap">
                    {panels.map(|(value, title, _, _)| view! { <TabsTrigger value=value>{title}</TabsTrigger> }).collect_view()}
                </TabsList>
                {panels
                    .map(|(value, title, description, body)| {
                        view! {
                            <TabsContent value=value>
                                <Card>
                                    <CardHeader><CardTitle>{title}</CardTitle><CardDescription>{description}</CardDescription></CardHeader>
                                    <CardContent class="text-sm text-muted-foreground">{body}</CardContent>
                                </Card>
                            </TabsContent>
                        }
                    })
                    .collect_view()}
            </Tabs>
        </div>
    }
}
// </rtl>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <Tabs animated=true default_value="drafts" class="w-full max-w-sm">
            <TabsList><TabsTrigger value="drafts">"Drafts"</TabsTrigger><TabsTrigger value="shared">"Shared with me"</TabsTrigger><TabsTrigger value="archive">"Archive"</TabsTrigger></TabsList>
            <TabsPanels>
                <TabsContent value="drafts" class="rounded-xl border border-border p-4">"Two documents are waiting for review."</TabsContent>
                <TabsContent value="shared" class="rounded-xl border border-border p-4">
                    <ul class="grid gap-2"><li>"Research brief"</li><li>"Launch checklist"</li><li>"Workshop schedule"</li></ul>
                </TabsContent>
                <TabsContent value="archive" class="rounded-xl border border-border p-4">"Past projects appear here."</TabsContent>
            </TabsPanels>
        </Tabs>
    }
}
// </animated>

// <sliding_track>
fn sliding_track() -> impl IntoView {
    view! {
        <Tabs animated=true default_value="overview" class="w-full max-w-sm">
            <TabsList variant=TabsVariant::Line attr:aria-label="Project activity">
                <TabsTrigger value="overview">"Overview"</TabsTrigger>
                <TabsTrigger value="activity">"Activity"</TabsTrigger>
                <TabsTrigger value="settings">"Settings"</TabsTrigger>
            </TabsList>
            <div class="overflow-hidden rounded-xl border border-border bg-card">
                <TabsPanels sliding_track=true>
                    <TabsContent value="overview" class="p-4">
                        <h4 class="font-medium">"Project status"</h4>
                        <p class="text-muted-foreground">"Two milestones are ready for review."</p>
                    </TabsContent>
                    <TabsContent value="activity" class="p-4">
                        <h4 class="mb-2 font-medium">"Recent changes"</h4>
                        <ul class="grid gap-2 text-muted-foreground">
                            <li>"The design review finished Monday."</li>
                            <li>"Three issues moved into development."</li>
                            <li>"The next workshop is on Thursday."</li>
                        </ul>
                    </TabsContent>
                    <TabsContent value="settings" class="p-4">
                        <h4 class="font-medium">"Preferences"</h4>
                        <p class="text-muted-foreground">"Project notifications are enabled."</p>
                    </TabsContent>
                </TabsPanels>
            </div>
        </Tabs>
    }
}
// </sliding_track>
