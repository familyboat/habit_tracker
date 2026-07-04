use crate::models::AppData;
use dioxus::prelude::*;

#[component]
pub fn EventListView(data: Signal<AppData>) -> Element {
    let mut new_title  = use_signal(String::new);
    let mut new_detail = use_signal(String::new);
    let mut editing_id: Signal<Option<u64>> = use_signal(|| None);
    let mut edit_title  = use_signal(String::new);
    let mut edit_detail = use_signal(String::new);

    let events      = data.read().events.clone();
    let has_events  = !events.is_empty();

    rsx! {
        div { class: "panel",
            h1 { class: "page-title", "事件" }
            p  { class: "page-sub",   "管理会重复发生的事情，例如「看牙医」「清理屏幕」。" }

            // ── 新增表单 ────────────────────────
            div { class: "field-stack",
                input {
                    class: "field",
                    placeholder: "事件名称，例如：看牙医",
                    value: "{new_title}",
                    oninput: move |e| new_title.set(e.value()),
                }
                input {
                    class: "field",
                    placeholder: "详情说明（可选）",
                    value: "{new_detail}",
                    oninput: move |e| new_detail.set(e.value()),
                }
                button {
                    class: "btn btn-primary btn-full",
                    onclick: move |_| {
                        let title = new_title.read().trim().to_string();
                        if !title.is_empty() {
                            data.write().add_event(title, new_detail.read().clone());
                            new_title.set(String::new());
                            new_detail.set(String::new());
                        }
                    },
                    "+ 新增事件"
                }
            }

            // ── 事件列表 ────────────────────────
            if has_events {
                p { class: "section-title", "已有事件" }
                ul { class: "event-list",
                    for ev in events {
                        li { key: "{ev.id}",
                            div { class: "event-card",
                                if *editing_id.read() == Some(ev.id) {
                                    // 编辑模式
                                    div { class: "edit-stack",
                                        input {
                                            class: "field",
                                            value: "{edit_title}",
                                            oninput: move |e| edit_title.set(e.value()),
                                        }
                                        input {
                                            class: "field",
                                            value: "{edit_detail}",
                                            oninput: move |e| edit_detail.set(e.value()),
                                        }
                                        div { class: "edit-actions",
                                            button {
                                                class: "btn btn-primary btn-sm",
                                                onclick: move |_| {
                                                    let id = ev.id;
                                                    let t  = edit_title.read().clone();
                                                    let d  = edit_detail.read().clone();
                                                    data.write().update_event(id, t, d);
                                                    editing_id.set(None);
                                                },
                                                "保存"
                                            }
                                            button {
                                                class: "btn btn-ghost btn-sm",
                                                onclick: move |_| editing_id.set(None),
                                                "取消"
                                            }
                                        }
                                    }
                                } else {
                                    // 展示模式
                                    div { class: "event-card-top",
                                        div {
                                            div { class: "event-name", "{ev.title}" }
                                            if !ev.detail.is_empty() {
                                                div { class: "event-desc", "{ev.detail}" }
                                            }
                                        }
                                        div { class: "event-btns",
                                            button {
                                                class: "btn btn-ghost btn-sm",
                                                onclick: move |_| {
                                                    editing_id.set(Some(ev.id));
                                                    edit_title.set(ev.title.clone());
                                                    edit_detail.set(ev.detail.clone());
                                                },
                                                "编辑"
                                            }
                                            button {
                                                class: "btn btn-danger btn-sm",
                                                onclick: move |_| { data.write().delete_event(ev.id); },
                                                "删除"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                div { class: "empty-state",
                    div { class: "empty-icon", "🗒️" }
                    div { class: "empty-text", "还没有事件" }
                    div { class: "empty-sub",  "在上方输入名称，创建第一个事件吧。" }
                }
            }
        }
    }
}
