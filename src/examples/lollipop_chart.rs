//! Examples of Lollipop Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::bar_chart::{BarXAxis, BarYAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{ChartTooltip, Grid, Orientation, Row, Status};
use crate::ui::lollipop_chart::{Lollipop, LollipopChart};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "lollipop-chart",
    title: "Lollipop Chart",
    summary: "A stem and a head per category: upright or horizontal, with labels, with values below zero, and a loading state.",
    examples: &[
        ("lollipop-default", "Lollipop Chart", "Lollipop chart", "Active users by weekday, with the day's value on hover."),
        ("lollipop-horizontal", "Horizontal Lollipop Chart", "Lollipop chart", "A ranking read top to bottom, each head labeled with its value."),
        ("lollipop-change", "Lollipop Chart with Negative Values", "Lollipop chart", "Changes by channel: stems run up for gains and down for losses."),
        ("lollipop-loading", "Lollipop Chart Loading State", "Lollipop chart", "Placeholder stems until the values arrive, then the real ones grow from zero."),
    ],
    source: include_str!("lollipop_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "lollipop-default" => lollipop_default().into_any(),
        "lollipop-horizontal" => lollipop_horizontal().into_any(),
        "lollipop-change" => lollipop_change().into_any(),
        "lollipop-loading" => lollipop_loading().into_any(),
        _ => ().into_any(),
    }
}

// <lollipop-default>
fn lollipop_default() -> impl IntoView {
    let rows = Row::categories(&["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"], &[("users", &[4820.0, 5140.0, 5390.0, 5210.0, 4760.0, 3180.0, 2940.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Lollipop Chart"</CardTitle>
                <CardDescription>"Active users by weekday"</CardDescription>
            </CardHeader>
            <CardContent>
                <LollipopChart data=rows aria_label="Active users by weekday">
                    <Grid horizontal=true />
                    <Lollipop data_key="users" label="Active users" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </LollipopChart>
            </CardContent>
        </Card>
    }
}
// </lollipop-default>

// <lollipop-horizontal>
fn lollipop_horizontal() -> impl IntoView {
    let rows = Row::categories(&["Billing", "Login and SSO", "Integrations", "Exports", "Mobile app", "Permissions", "Other"], &[("tickets", &[412.0, 356.0, 298.0, 187.0, 164.0, 121.0, 73.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Support tickets"</CardTitle>
                <CardDescription>"By topic, this month"</CardDescription>
            </CardHeader>
            <CardContent>
                <LollipopChart data=rows orientation=Orientation::Horizontal aspect_ratio="16 / 10" aria_label="Support tickets by topic this month">
                    <Grid vertical=true />
                    <Lollipop data_key="tickets" label="Tickets" show_values=true />
                    <BarXAxis />
                    <BarYAxis width=112.0 />
                    <ChartTooltip />
                </LollipopChart>
            </CardContent>
        </Card>
    }
}
// </lollipop-horizontal>

// <lollipop-change>
fn lollipop_change() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[("change", &[12.0, 18.0, -6.0, 4.0, -14.0, -9.0, 7.0, 21.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Change in sign-ups"</CardTitle>
                <CardDescription>"Against the same month last year, in percent"</CardDescription>
            </CardHeader>
            <CardContent>
                <LollipopChart data=rows aria_label="Change in sign-ups by month against last year">
                    <Grid horizontal=true highlight_row_values=vec![0.0] />
                    <Lollipop data_key="change" label="Change" show_values=true format_value=|value| format!("{value:+.0}%") />
                    <BarXAxis />
                    <ChartTooltip />
                </LollipopChart>
            </CardContent>
        </Card>
    }
}
// </lollipop-change>

// <lollipop-loading>
fn lollipop_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"], &[("users", &[4820.0, 5140.0, 5390.0, 5210.0, 4760.0, 3180.0, 2940.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Active users"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LollipopChart data=rows status=status loading_label="Loading" aria_label="Active users by weekday">
                    <Grid horizontal=true />
                    <Lollipop data_key="users" label="Active users" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </LollipopChart>
            </CardContent>
        </Card>
    }
}
// </lollipop-loading>
