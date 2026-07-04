use crate::models::EventDef;
use dioxus::prelude::*;

#[component]
pub fn EventPicker(
    events:      Vec<EventDef>,
    selected_id: Signal<Option<u64>>,
    placeholder: String,
) -> Element {
    let mut query = use_signal(String::new);
    let mut open  = use_signal(|| false);

    let cur_id: Option<u64> = *selected_id.read();

    let selected_title: Option<String> = cur_id.and_then(|id| {
        events.iter().find(|e| e.id == id).map(|e| e.title.clone())
    });

    // 过滤：空输入时显示全部，有输入时做子串匹配（忽略大小写）
    let filtered: Vec<EventDef> = {
        let q = query.read().to_lowercase();
        if q.is_empty() {
            events.clone()
        } else {
            events.iter()
                .filter(|e| e.title.to_lowercase().contains(&q)
                         || e.detail.to_lowercase().contains(&q))
                .cloned()
                .collect()
        }
    };

    let show_drop = *open.read() && !filtered.is_empty();

    rsx! {
        div { class: "event-picker",
            if let Some(title) = selected_title {
                // 已选中 → 显示标签
                div { class: "picker-chip",
                    span { class: "picker-chip-label", "{title}" }
                    button {
                        class: "picker-chip-clear",
                        onclick: move |_| {
                            selected_id.set(None);
                            query.set(String::new());
                            open.set(false);
                        },
                        "×"
                    }
                }
            } else {
                // 未选中 → 显示搜索框
                input {
                    class: "field",
                    placeholder: "{placeholder}",
                    value: "{query}",
                    onfocus: move |_| open.set(true),
                    oninput: move |e| {
                        query.set(e.value());
                        open.set(true);
                    },
                }
                if show_drop {
                    div { class: "picker-results",
                        for ev in filtered {
                            {
                                let ev_id     = ev.id;
                                let ev_title  = ev.title.clone();
                                let ev_detail = ev.detail.clone();
                                rsx! {
                                    div {
                                        key: "{ev_id}",
                                        class: "picker-result",
                                        onmousedown: move |_| {   // mousedown 优先于 blur
                                            selected_id.set(Some(ev_id));
                                            query.set(String::new());
                                            open.set(false);
                                        },
                                        div { class: "picker-result-title",  "{ev_title}" }
                                        if !ev_detail.is_empty() {
                                            div { class: "picker-result-detail", "{ev_detail}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
