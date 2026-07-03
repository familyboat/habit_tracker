use crate::models::AppData;
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, TimeZone};
use dioxus::prelude::*;

fn day_range_ts(date: NaiveDate) -> (i64, i64) {
    let start = Local
        .from_local_datetime(&date.and_hms_opt(0, 0, 0).unwrap())
        .unwrap();
    let end = start + Duration::days(1);
    (start.timestamp(), end.timestamp())
}

fn parse_time_on(date: NaiveDate, hm: &str) -> Option<i64> {
    let parts: Vec<&str> = hm.split(':').collect();
    if parts.len() != 2 {
        return None;
    }
    let h: u32 = parts[0].parse().ok()?;
    let m: u32 = parts[1].parse().ok()?;
    let dt = date.and_hms_opt(h, m, 0)?;
    Some(Local.from_local_datetime(&dt).single()?.timestamp())
}

fn fmt_hm(ts: i64) -> String {
    DateTime::from_timestamp(ts, 0)
        .map(|d| d.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_default()
}

#[component]
pub fn CalendarView(data: Signal<AppData>) -> Element {
    let today = Local::now().date_naive();
    let mut cursor = use_signal(|| (today.year(), today.month()));
    let mut selected_day: Signal<Option<NaiveDate>> = use_signal(|| None);
    let mut selected_event_id: Signal<Option<u64>> = use_signal(|| None);
    let mut start_hm = use_signal(|| "09:00".to_string());
    let mut end_hm = use_signal(|| "09:30".to_string());
    let mut note = use_signal(String::new);

    let (year, month) = *cursor.read();
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let next_month_first = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .unwrap();
    let days_in_month = (next_month_first - first).num_days();
    let lead_blank = first.weekday().num_days_from_monday();

    let events = data.read().events.clone();

    rsx! {
        div { class: "panel",
            div { class: "calendar-header",
                button {
                    onclick: move |_| {
                        let (y, m) = *cursor.read();
                        cursor.set(if m == 1 { (y - 1, 12) } else { (y, m - 1) });
                    },
                    "‹"
                }
                h2 { "{year} 年 {month} 月" }
                button {
                    onclick: move |_| {
                        let (y, m) = *cursor.read();
                        cursor.set(if m == 12 { (y + 1, 1) } else { (y, m + 1) });
                    },
                    "›"
                }
            }

            div { class: "calendar-grid",
                for wd in ["一", "二", "三", "四", "五", "六", "日"] {
                    div { class: "calendar-weekday", "{wd}" }
                }
                for _ in 0..lead_blank {
                    div { class: "calendar-cell empty" }
                }
                for day in 1..=days_in_month {
                    {
                        let date = NaiveDate::from_ymd_opt(year, month, day as u32).unwrap();
                        let (ds, de) = day_range_ts(date);
                        let occ_count = data.read().occurrences_on_day(ds, de).len();
                        let is_today = date == today;
                        let cell_class = if is_today { "calendar-cell today" } else { "calendar-cell" };
                        rsx! {
                            div {
                                key: "{day}",
                                class: "{cell_class}",
                                onclick: move |_| selected_day.set(Some(date)),
                                div { class: "cell-day", "{day}" }
                                if occ_count > 0 {
                                    div { class: "cell-dot", "{occ_count}" }
                                }
                            }
                        }
                    }
                }
            }

            if let Some(date) = *selected_day.read() {
                {
                    let (ds, de) = day_range_ts(date);
                    let day_occs = data
                        .read()
                        .occurrences_on_day(ds, de)
                        .into_iter()
                        .cloned()
                        .collect::<Vec<_>>();
                    let date_label = date.format("%Y-%m-%d").to_string();
                    rsx! {
                        div { class: "day-detail",
                            h3 { "{date_label} 的记录" }
                            ul {
                                for o in day_occs {
                                    {
                                        let title = data
                                            .read()
                                            .events
                                            .iter()
                                            .find(|e| e.id == o.event_id)
                                            .map(|e| e.title.clone())
                                            .unwrap_or_else(|| "（已删除的事件）".to_string());
                                        let time_label = format!("{} - {}", fmt_hm(o.start), fmt_hm(o.end));
                                        rsx! {
                                            li { key: "{o.id}",
                                                span { class: "stats-date", "{title}：{time_label}" }
                                                if !o.note.is_empty() {
                                                    span { " 备注：{o.note}" }
                                                }
                                                button {
                                                    class: "danger small",
                                                    onclick: move |_| { data.write().delete_occurrence(o.id); },
                                                    "删除"
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "form-row",
                                select {
                                    onchange: move |e| {
                                        selected_event_id.set(e.value().parse::<u64>().ok());
                                    },
                                    option { value: "", "选择事件" }
                                    for ev in events.iter() {
                                        option { value: "{ev.id}", "{ev.title}" }
                                    }
                                }
                                input {
                                    r#type: "time",
                                    value: "{start_hm}",
                                    oninput: move |e| start_hm.set(e.value()),
                                }
                                input {
                                    r#type: "time",
                                    value: "{end_hm}",
                                    oninput: move |e| end_hm.set(e.value()),
                                }
                                input {
                                    placeholder: "备注（可选）",
                                    value: "{note}",
                                    oninput: move |e| note.set(e.value()),
                                }
                                button {
                                    onclick: move |_| {
                                        if let Some(eid) = *selected_event_id.read() {
                                            let s = parse_time_on(date, &start_hm.read());
                                            let e = parse_time_on(date, &end_hm.read());
                                            if let (Some(s), Some(e)) = (s, e) {
                                                data.write().add_occurrence(eid, s, e, note.read().clone());
                                                note.set(String::new());
                                            }
                                        }
                                    },
                                    "绑定到该日期"
                                }
                            }

                            if events.is_empty() {
                                p { class: "hint", "还没有事件，请先到「事件」页签创建。" }
                            }

                            button { onclick: move |_| selected_day.set(None), "关闭" }
                        }
                    }
                }
            }
        }
    }
}
