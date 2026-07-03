use crate::models::AppData;
use chrono::{DateTime, Local};
use dioxus::prelude::*;

fn fmt_dt(ts: i64) -> String {
    DateTime::from_timestamp(ts, 0)
        .map(|d| d.with_timezone(&Local).format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default()
}

#[component]
pub fn StatsView(data: Signal<AppData>) -> Element {
    let mut selected: Signal<Option<u64>> = use_signal(|| None);
    let events = data.read().events.clone();

    // 先把 Ref<Option<u64>> 解引用拿到 Option<u64>，再用 Option 的方法
    let selected_id: Option<u64> = *selected.read();

    let occs: Option<Vec<_>> = selected_id.map(|id| {
        data.read()
            .occurrences_for_event(id)
            .into_iter()
            .cloned()
            .collect::<Vec<_>>()
    });

    let selected_title: Option<String> = selected_id.and_then(|id| {
        events.iter().find(|e| e.id == id).map(|e| e.title.clone())
    });

    rsx! {
        div { class: "panel",
            h2 { "统计" }
            p { class: "hint", "选择一个事件，查看它历史上都发生在哪些时间。" }

            div { class: "form-row",
                select {
                    onchange: move |e| {
                        selected.set(e.value().parse::<u64>().ok());
                    },
                    option { value: "", "选择事件" }
                    for ev in events.iter() {
                        option { value: "{ev.id}", "{ev.title}" }
                    }
                }
            }

            if let (Some(title), Some(list)) = (selected_title, occs) {
                {
                    let count = list.len();
                    rsx! {
                        div { class: "stats-summary",
                            h3 { "{title}" }
                            p { "共发生 {count} 次" }
                            ul {
                                for o in list {
                                    {
                                        let start = fmt_dt(o.start);
                                        let end = fmt_dt(o.end);
                                        rsx! {
                                            li { key: "{o.id}", class: "stats-row",
                                                span { class: "stats-date", "{start} ~ {end}" }
                                                if !o.note.is_empty() {
                                                    span { class: "stats-note", " {o.note}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            if count == 0 {
                                p { class: "hint", "这个事件还没有任何发生记录，去日历页签绑定一个时间吧。" }
                            }
                        }
                    }
                }
            } else {
                p { class: "hint", "请选择一个事件。" }
            }
        }
    }
}
