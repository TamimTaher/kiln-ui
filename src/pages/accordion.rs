use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::accordion::*;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::label::Label;
use crate::ui::switch::Switch;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "accordion",
    group: "Disclosure",
    title: "Accordion",
    icon: crate::icons::NAV_ACCORDION,
    summary: "Stacked headings that each open the section under them, one at a time or several at once, for FAQs and settings.",
    intro: "An accordion stacks headings in a column, and each heading opens the section under it. One section is open at a time unless you allow several. It suits an FAQ or a long settings page, where most of the content can stay folded away until someone needs it. For one section that opens and closes on its own, use a Collapsible. When every section matters as much as the next and people move between them, Tabs keep one in view at all times.",
    file: "src/ui/accordion.rs",
    source: include_str!("../ui/accordion.rs"),
    depends: &["dialog", "dropdown-menu"],
    extra_files: &[("src/ui/accordion_motion.css", include_str!("../ui/accordion_motion.css"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::accordion::*;

view! {
    <Accordion class="max-w-sm" default_value=vec!["shipping".to_string()]>
        <AccordionItem value="shipping">
            <AccordionTrigger>"What are your shipping options?"</AccordionTrigger>
            <AccordionContent>"Standard, express and overnight."</AccordionContent>
        </AccordionItem>
    </Accordion>
}"#,
    a11y: "Each heading contains a button with `aria-expanded`, and each region is named by its heading. When the open section must stay open, its trigger reports `aria-disabled` and stays in the tab order. Closed animated panels are inert, so their controls are skipped during collapse. With reduced motion enabled, the panel and chevron change instantly.",
    keys: &[
        ("Space", "Opens the focused section, or closes it when closing is allowed."),
        ("Enter", "Opens the focused section, or closes it when closing is allowed."),
        ("Tab", "Moves focus to the next focusable element, which is the next trigger unless an open section holds one."),
        ("Shift+Tab", "Moves focus to the previous focusable element."),
    ],
    demos: &[
        ("animated", "Animated", "Let several panels unfold together, or keep one open at a time. The first panel unfolds on reset, and panels fold back a little faster."),
        ("basic", "Basic", "Account questions, one open at a time, with the password item starting open. The rows come from a list, so another question is another entry rather than a fresh block of markup. Use this for a short FAQ where two answers on screen at once would be noise. If people compare sections, let more than one stay open."),
        ("multiple", "Multiple", "Three groups of account settings, with notifications open from the start and privacy or billing free to open beside it. Allow several sections at once with `multiple` when people compare them or check related settings in one pass. In a single-open list, opening the next group folds away the one they were still reading."),
        ("disabled", "Disabled", "Premium feature information, the middle of three account questions, has `disabled` on its AccordionItem, so its trigger does nothing while the questions about account history and email open as usual. Leave a disabled row when the heading should stay visible as a locked feature and the upgrade path lives elsewhere on the page. If the plan will never include it, omit the row."),
        ("borders", "Borders", "The root gets a border and a radius. Each item gets a bottom border and horizontal padding, and the last item drops its border so it does not double up with the outline. Use the bordered list when the accordion is the surface, sitting on a plain page. Skip the extra edges when a card already supplies them."),
        ("card", "Card", "The questions sit in a card, under a title and a short description about subscription and billing. Plans starts open. Use the card when this FAQ is one block among others, on a pricing or billing screen, and it needs a heading that is not itself a trigger. A bare accordion is enough when the page heading already names the topic."),
        ("rtl", "RTL", "Account questions in Arabic or Hebrew. The first section starts open, and the labels and chevrons follow the reading direction."),
    ],
    demo_source: include_str!("accordion.rs"),
    render,
    api: &[
        (
            "Accordion",
            &[
                ("value", "Option<RwSignal<Vec<String>>>", "None", "The open sections' values, when you keep that."),
                ("default_value", "Vec<String>", "[]", "The sections open at first, when you don't keep `value`."),
                ("multiple", "Signal<bool>", "false", "Lets several sections stay open at once. A signal can switch modes while the accordion is mounted."),
                ("collapsible", "MaybeProp<bool>", "true", "Set to false in single mode to keep the active section open until another is chosen. Set an initial value to start with one open."),
                ("animated", "bool", "false", "Animates panel height, fade, and the chevron. Respects reduced motion."),
                ("animate_initial", "bool", "false", "Unfolds panels that are already expanded when an animated accordion mounts."),
                ("disabled", "bool", "false", "Turns every section off."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "AccordionItem",
            &[
                ("value", "String", "required", "Names the section in the Accordion's list."),
                ("disabled", "bool", "false", "Its trigger does nothing and is dimmed."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("AccordionTrigger", &[("class", "String", "\"\"", "Extra classes for the button.")]),
        ("AccordionContent", &[
            ("class", "String", "\"\"", "Extra classes for the section's inner box."),
            ("enter_ms", "Option<u32>", "350", "The unfolding duration in milliseconds."),
            ("exit_ms", "Option<u32>", "enter_ms", "The folding duration in milliseconds."),
        ]),
    ],
};

demos!(hero, animated, basic, multiple, disabled, borders, card, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Accordion class="w-full max-w-sm" default_value=vec!["shipping".to_string()]>
            <AccordionItem value="shipping">
                <AccordionTrigger>"What are your shipping options?"</AccordionTrigger>
                <AccordionContent>
                    "We offer standard (5-7 days), express (2-3 days), and overnight shipping. Free shipping on international orders."
                </AccordionContent>
            </AccordionItem>
            <AccordionItem value="returns">
                <AccordionTrigger>"What is your return policy?"</AccordionTrigger>
                <AccordionContent>
                    "Returns accepted within 30 days. Items must be unused and in original packaging. Refunds processed within 5-7 business days."
                </AccordionContent>
            </AccordionItem>
            <AccordionItem value="support">
                <AccordionTrigger>"How can I contact customer support?"</AccordionTrigger>
                <AccordionContent>
                    "Reach us via email, live chat, or phone. We respond within 24 hours during business days."
                </AccordionContent>
            </AccordionItem>
        </Accordion>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    let open = RwSignal::new(vec!["delivery".to_string()]);
    let keep_open = RwSignal::new(true);
    let multiple = RwSignal::new(false);
    let set_keep_open = move |keep| {
        if keep && open.with_untracked(Vec::is_empty) {
            open.set(vec!["delivery".to_string()]);
        }
        keep_open.set(keep);
    };
    let set_multiple = move |allow: bool| {
        if !allow && keep_open.get_untracked() && open.with_untracked(Vec::is_empty) {
            open.set(vec!["delivery".to_owned()]);
        }
        multiple.set(allow);
    };
    let questions = [
        ("delivery", "When will my order arrive?", "Standard delivery takes three to five business days. Your tracking link will show when the package is out for delivery."),
        ("address", "Can I change my delivery address?", "You can edit the address until the order ships. Open your order confirmation and choose Manage order."),
        ("returns", "How do I start a return?", "Open your order history, choose the item, and create a return label."),
    ];
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <div class="grid gap-2">
                <div class="flex items-center justify-between gap-2">
                    <Label html_for="accordion-multiple">"Allow multiple panels"</Label>
                    <Switch id="accordion-multiple" checked=multiple on_checked_change=set_multiple />
                </div>
                <div class="flex items-center justify-between gap-2">
                    <Label html_for="accordion-keep-open">"Keep one panel open"</Label>
                    <Switch id="accordion-keep-open" checked=keep_open disabled=multiple on_checked_change=set_keep_open />
                </div>
            </div>
            <Accordion animated=true animate_initial=true value=open multiple=multiple collapsible=Signal::derive(move || !keep_open.get())>
                {questions.map(|(value, question, answer)| view! {
                    <AccordionItem value=value>
                        <AccordionTrigger>{question}</AccordionTrigger>
                        <AccordionContent enter_ms=350 exit_ms=240>{answer}</AccordionContent>
                    </AccordionItem>
                }).collect_view()}
            </Accordion>
        </div>
    }
}
// </animated>

// <basic>
const ACCOUNT: [(&str, &str, &str); 3] = [
    ("item-1", "How do I reset my password?", "Click on 'Forgot Password' on the login page, enter your email address, and we'll send you a link to reset your password. The link will expire in 24 hours."),
    ("item-2", "Can I change my subscription plan?", "Yes, you can upgrade or downgrade your plan at any time from your account settings. Changes will be reflected in your next billing cycle."),
    ("item-3", "What payment methods do you accept?", "We accept all major credit cards, PayPal, and bank transfers. All payments are processed securely through our payment partners."),
];

fn basic() -> impl IntoView {
    view! {
        <Accordion class="w-full max-w-sm" default_value=vec!["item-1".to_string()]>
            {ACCOUNT
                .map(|(value, trigger, content)| {
                    view! {
                        <AccordionItem value=value>
                            <AccordionTrigger>{trigger}</AccordionTrigger>
                            <AccordionContent>{content}</AccordionContent>
                        </AccordionItem>
                    }
                })
                .collect_view()}
        </Accordion>
    }
}
// </basic>

// <multiple>
const SETTINGS: [(&str, &str, &str); 3] = [
    ("notifications", "Notification Settings", "Manage how you receive notifications. You can enable email alerts for updates or push notifications for mobile devices."),
    ("privacy", "Privacy & Security", "Control your privacy settings and security preferences. Enable two-factor authentication, manage connected devices, review active sessions, and configure data sharing preferences. You can also download your data or delete your account."),
    ("billing", "Billing & Subscription", "View your current plan, payment history, and upcoming invoices. Update your payment method, change your subscription tier, or cancel your subscription."),
];

fn multiple() -> impl IntoView {
    view! {
        <Accordion class="w-full max-w-sm" default_value=vec!["notifications".to_string()] multiple=true>
            {SETTINGS
                .map(|(value, trigger, content)| {
                    view! {
                        <AccordionItem value=value>
                            <AccordionTrigger>{trigger}</AccordionTrigger>
                            <AccordionContent>{content}</AccordionContent>
                        </AccordionItem>
                    }
                })
                .collect_view()}
        </Accordion>
    }
}
// </multiple>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <Accordion class="w-full max-w-sm">
            <AccordionItem value="item-1">
                <AccordionTrigger>"Can I access my account history?"</AccordionTrigger>
                <AccordionContent>
                    "Yes, you can view your complete account history including all transactions, plan changes, and support tickets in the Account History section of your dashboard."
                </AccordionContent>
            </AccordionItem>
            <AccordionItem value="item-2" disabled=true>
                <AccordionTrigger>"Premium feature information"</AccordionTrigger>
                <AccordionContent>
                    "This section contains information about premium features. Upgrade your plan to access this content."
                </AccordionContent>
            </AccordionItem>
            <AccordionItem value="item-3">
                <AccordionTrigger>"How do I update my email address?"</AccordionTrigger>
                <AccordionContent>
                    "You can update your email address in your account settings. You'll receive a verification email at your new address to confirm the change."
                </AccordionContent>
            </AccordionItem>
        </Accordion>
    }
}
// </disabled>

// <borders>
const PRODUCT: [(&str, &str, &str); 3] = [
    ("billing", "How does billing work?", "We offer monthly and annual subscription plans. Billing is charged at the beginning of each cycle, and you can cancel anytime. All plans include automatic backups, 24/7 support, and unlimited team members."),
    ("security", "Is my data secure?", "Yes. We use end-to-end encryption, SOC 2 Type II compliance, and regular third-party security audits. All data is encrypted at rest and in transit using industry-standard protocols."),
    ("integration", "What integrations do you support?", "We integrate with 500+ popular tools including Slack, Zapier, Salesforce, HubSpot, and more. You can also build custom integrations using our REST API and webhooks."),
];

fn borders() -> impl IntoView {
    view! {
        <Accordion class="w-full max-w-sm rounded-lg border border-border" default_value=vec!["billing".to_string()]>
            {PRODUCT
                .map(|(value, trigger, content)| {
                    view! {
                        <AccordionItem value=value class="border-b px-4 last:border-b-0">
                            <AccordionTrigger>{trigger}</AccordionTrigger>
                            <AccordionContent>{content}</AccordionContent>
                        </AccordionItem>
                    }
                })
                .collect_view()}
        </Accordion>
    }
}
// </borders>

// <card>
const BILLING: [(&str, &str, &str); 3] = [
    ("plans", "What subscription plans do you offer?", "We offer three subscription tiers: Starter ($9/month), Professional ($29/month), and Enterprise ($99/month). Each plan includes increasing storage limits, API access, priority support, and team collaboration features."),
    ("billing", "How does billing work?", "Billing occurs automatically at the start of each billing cycle. We accept all major credit cards, PayPal, and ACH transfers for enterprise customers. You'll receive an invoice via email after each payment."),
    ("cancel", "How do I cancel my subscription?", "You can cancel your subscription anytime from your account settings. There are no cancellation fees or penalties. Your access will continue until the end of your current billing period."),
];

fn card() -> impl IntoView {
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle class="text-base">"Subscription & Billing"</CardTitle>
                <CardDescription>"Common questions about your account, plans, payments and cancellations."</CardDescription>
            </CardHeader>
            <CardContent>
                <Accordion class="w-full" default_value=vec!["plans".to_string()]>
                    {BILLING
                        .map(|(value, trigger, content)| {
                            view! {
                                <AccordionItem value=value>
                                    <AccordionTrigger>{trigger}</AccordionTrigger>
                                    <AccordionContent>{content}</AccordionContent>
                                </AccordionItem>
                            }
                        })
                        .collect_view()}
                </Accordion>
            </CardContent>
        </Card>
    }
}
// </card>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let questions = [
        (
            "item-1",
            lang.text("كيف يمكنني إعادة تعيين كلمة المرور؟", "איך אפשר לאפס סיסמה?"),
            lang.text(
                "انقر على «نسيت كلمة المرور» في صفحة تسجيل الدخول وأدخل بريدك الإلكتروني. ستتلقى رابطًا صالحًا لمدة 24 ساعة.",
                "בחרו באפשרות ״שכחתי סיסמה״ במסך הכניסה והזינו את כתובת הדוא״ל שלכם. יישלח אליכם קישור התקף ל־24 שעות.",
            ),
        ),
        (
            "item-2",
            lang.text("هل يمكنني تغيير خطة الاشتراك؟", "האם אפשר לשנות את תוכנית המינוי?"),
            lang.text(
                "يمكنك تغيير الخطة من إعدادات الحساب. يسري التغيير في دورة الفوترة التالية.",
                "אפשר לשנות את התוכנית בהגדרות החשבון. השינוי ייכנס לתוקף במחזור החיוב הבא.",
            ),
        ),
        (
            "item-3",
            lang.text("ما طرق الدفع المتاحة؟", "אילו אמצעי תשלום זמינים?"),
            lang.text(
                "نقبل بطاقات الائتمان الرئيسية والتحويلات المصرفية.",
                "אפשר לשלם בכרטיסי אשראי נפוצים ובהעברה בנקאית.",
            ),
        ),
    ];
    view! {
        <div dir="rtl" lang=lang.code() class="w-full max-w-sm">
            <Accordion class="w-full" default_value=vec!["item-1".to_string()]>
                {questions
                    .map(|(value, trigger, content)| {
                        view! {
                            <AccordionItem value=value>
                                <AccordionTrigger>{trigger}</AccordionTrigger>
                                <AccordionContent>{content}</AccordionContent>
                            </AccordionItem>
                        }
                    })
                    .collect_view()}
            </Accordion>
        </div>
    }
}
// </rtl>
