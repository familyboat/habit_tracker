use crate::models::AppData;
use dioxus::prelude::*;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[component]
pub fn AboutView(data: Signal<AppData>) -> Element {

    rsx! {
        div { class: "panel",

            // ── App 标识 ────────────────────────
            div { class: "about-hero",
                div { class: "about-app-icon", "🗂️" }
                div { class: "about-name", "Habit Tracker" }
                div { class: "about-version", "版本 v{VERSION}" }
                p   { class: "about-desc",
                    "用 Rust & Dioxus 构建的轻量重复事件追踪工具。"
                }
            }

            // ── 项目信息 ────────────────────────
            div { class: "info-group",
                div { class: "info-row",
                    span { class: "info-label", "开源地址" }
                    a {
                        class: "info-link",
                        href: "https://github.com/familyboat/habit_tracker",
                        target: "_blank",
                        "github.com/familyboat/habit_tracker ↗"
                    }
                }
                div { class: "info-row",
                    span { class: "info-label", "License" }
                    span { class: "info-badge", "MIT" }
                }
                div { class: "info-row",
                    span { class: "info-label", "技术栈" }
                    span { class: "info-value", "Rust · Dioxus 0.7" }
                }
            }
        }
    }
}
