mod components;
mod models;
mod storage;

use components::{AboutView, CalendarView, EventListView, StatsView};
use dioxus::prelude::*;

const STYLE: &str = include_str!("../assets/style.css");

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Events,
    Calendar,
    Stats,
    About,
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let data    = use_signal(storage::load);
    let mut tab = use_signal(|| Tab::Events);

    use_effect(move || {
        storage::save(&data.read());
    });

    rsx! {
        style { "{STYLE}" }
        div { class: "app",
            main { class: "content",
                match *tab.read() {
                    Tab::Events   => rsx! { EventListView { data } },
                    Tab::Calendar => rsx! { CalendarView  { data } },
                    Tab::Stats    => rsx! { StatsView     { data } },
                    Tab::About    => rsx! { AboutView     { data } },
                }
            }
            nav { class: "tabbar",
                button {
                    class: if *tab.read() == Tab::Events   { "tab active" } else { "tab" },
                    onclick: move |_| tab.set(Tab::Events),
                    span { class: "tab-icon", "📋" }
                    span { "事件" }
                }
                button {
                    class: if *tab.read() == Tab::Calendar { "tab active" } else { "tab" },
                    onclick: move |_| tab.set(Tab::Calendar),
                    span { class: "tab-icon", "📅" }
                    span { "日历" }
                }
                button {
                    class: if *tab.read() == Tab::Stats    { "tab active" } else { "tab" },
                    onclick: move |_| tab.set(Tab::Stats),
                    span { class: "tab-icon", "📊" }
                    span { "统计" }
                }
                button {
                    class: if *tab.read() == Tab::About    { "tab active" } else { "tab" },
                    onclick: move |_| tab.set(Tab::About),
                    span { class: "tab-icon", "ℹ️" }
                    span { "关于" }
                }
            }
        }
    }
}
