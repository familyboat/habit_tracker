mod components;
mod models;
mod storage;

use components::{CalendarView, EventListView, StatsView};
use dioxus::prelude::*;
// use models::AppData;

const STYLE: &str = include_str!("../assets/style.css");

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Events,
    Calendar,
    Stats,
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let data = use_signal(storage::load);
    let tab = use_signal(|| Tab::Events);

    // data 发生任何变化（增删改事件/记录）都会重新触发这里，从而自动保存到磁盘。
    use_effect(move || {
        storage::save(&data.read());
    });

    rsx! {
        style { "{STYLE}" }
        div { class: "app",
            header { class: "tabbar",
                button {
                    class: if *tab.read() == Tab::Events { "tab active" } else { "tab" },
                    onclick: move |_| tab.clone().set(Tab::Events),
                    "事件"
                }
                button {
                    class: if *tab.read() == Tab::Calendar { "tab active" } else { "tab" },
                    onclick: move |_| tab.clone().set(Tab::Calendar),
                    "日历"
                }
                button {
                    class: if *tab.read() == Tab::Stats { "tab active" } else { "tab" },
                    onclick: move |_| tab.clone().set(Tab::Stats),
                    "统计"
                }
            }
            main { class: "content",
                match *tab.read() {
                    Tab::Events => rsx! { EventListView { data } },
                    Tab::Calendar => rsx! { CalendarView { data } },
                    Tab::Stats => rsx! { StatsView { data } },
                }
            }
        }
    }
}
