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
                // 已选中 → 标签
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
                // 未选中 → 搜索框 + 下拉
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
                    // 透明遮罩：铺满全屏、z-index 低于下拉框，点击即关闭
                    div {
                        class: "picker-backdrop",
                        onclick: move |_| open.set(false),
                    }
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
                                        // onmousedown 优先于 input onblur，防止下拉先消失再点击
                                        onmousedown: move |_| {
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
