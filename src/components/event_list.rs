use crate::models::AppData;
use dioxus::prelude::*;

#[component]
pub fn EventListView(data: Signal<AppData>) -> Element {
    let mut new_title = use_signal(String::new);
    let mut new_detail = use_signal(String::new);
    let mut editing_id: Signal<Option<u64>> = use_signal(|| None);
    let mut edit_title = use_signal(String::new);
    let mut edit_detail = use_signal(String::new);

    let events = data.read().events.clone();
    let has_events = !events.is_empty();

    rsx! {
        div { class: "panel",
            h2 { "事件" }
            p { class: "hint", "在这里创建会反复发生的事情，例如「看牙医」「清理电脑屏幕」。" }

            div { class: "form-row",
                input {
                    placeholder: "标题，例如：看牙医",
                    value: "{new_title}",
                    oninput: move |e| new_title.set(e.value()),
                }
                input {
                    placeholder: "详情（可选）",
                    value: "{new_detail}",
                    oninput: move |e| new_detail.set(e.value()),
                }
                button {
                    onclick: move |_| {
                        let title = new_title.read().trim().to_string();
                        if !title.is_empty() {
                            data.write().add_event(title, new_detail.read().clone());
                            new_title.set(String::new());
                            new_detail.set(String::new());
                        }
                    },
                    "新增事件"
                }
            }

            ul { class: "event-list",
                for ev in events {
                    li { key: "{ev.id}", class: "event-item",
                        if *editing_id.read() == Some(ev.id) {
                            div { class: "form-row",
                                input { value: "{edit_title}", oninput: move |e| edit_title.set(e.value()) }
                                input { value: "{edit_detail}", oninput: move |e| edit_detail.set(e.value()) }
                                button {
                                    onclick: move |_| {
                                        let id = ev.id;
                                        let t = edit_title.read().clone();
                                        let d = edit_detail.read().clone();
                                        data.write().update_event(id, t, d);
                                        editing_id.set(None);
                                    },
                                    "保存"
                                }
                                button { onclick: move |_| editing_id.set(None), "取消" }
                            }
                        } else {
                            div { class: "event-row",
                                div { class: "event-info",
                                    div { class: "event-title", "{ev.title}" }
                                    if !ev.detail.is_empty() {
                                        div { class: "event-detail", "{ev.detail}" }
                                    }
                                }
                                div { class: "event-actions",
                                    button {
                                        onclick: move |_| {
                                            editing_id.set(Some(ev.id));
                                            edit_title.set(ev.title.clone());
                                            edit_detail.set(ev.detail.clone());
                                        },
                                        "编辑"
                                    }
                                    button {
                                        class: "danger",
                                        onclick: move |_| {
                                            data.write().delete_event(ev.id);
                                        },
                                        "删除"
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if !has_events {
                p { class: "hint", "还没有事件，先在上面创建一个吧。" }
            }
        }
    }
}
