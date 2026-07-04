use crate::models::AppData;
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, TimeZone};
use dioxus::prelude::*;
use super::EventPicker;

fn day_range_ts(date: NaiveDate) -> (i64, i64) {
    let start = Local
        .from_local_datetime(&date.and_hms_opt(0, 0, 0).unwrap())
        .unwrap();
    (start.timestamp(), (start + Duration::days(1)).timestamp())
}

fn parse_time_on(date: NaiveDate, hm: &str) -> Option<i64> {
    let parts: Vec<&str> = hm.split(':').collect();
    if parts.len() != 2 { return None; }
    let h: u32 = parts[0].parse().ok()?;
    let m: u32 = parts[1].parse().ok()?;
    Some(Local.from_local_datetime(&date.and_hms_opt(h, m, 0)?).single()?.timestamp())
}

fn fmt_hm(ts: i64) -> String {
    DateTime::from_timestamp(ts, 0)
        .map(|d| d.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_default()
}

#[component]
pub fn CalendarView(data: Signal<AppData>) -> Element {
    let today   = Local::now().date_naive();
    let mut cursor                            = use_signal(|| (today.year(), today.month()));
    let mut selected_day: Signal<Option<NaiveDate>> = use_signal(|| None);
    // sel_event_id 是传给 EventPicker 的受控信号
    let sel_event_id: Signal<Option<u64>>     = use_signal(|| None);
    let mut start_hm  = use_signal(|| "09:00".to_string());
    let mut end_hm    = use_signal(|| "09:30".to_string());
    let mut note      = use_signal(String::new);
    // 绑定成功后的提示文字
    let mut last_added: Signal<Option<String>> = use_signal(|| None);

    let (year, month) = *cursor.read();
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let next_first = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }.unwrap();
    let days_in_month = (next_first - first).num_days();
    let lead   = first.weekday().num_days_from_monday();
    let events = data.read().events.clone();

    rsx! {
        div { class: "panel",
            h1 { class: "page-title", "日历" }
            p  { class: "page-sub",   "点击某天，将事件绑定到具体时间段。" }

            // ── 月份导航 ────────────────────────
            div { class: "cal-nav",
                button {
                    class: "cal-nav-btn",
                    onclick: move |_| {
                        let (y, m) = *cursor.read();
                        cursor.set(if m == 1 { (y - 1, 12) } else { (y, m - 1) });
                    },
                    "‹"
                }
                span { class: "cal-month", "{year} 年 {month} 月" }
                button {
                    class: "cal-nav-btn",
                    onclick: move |_| {
                        let (y, m) = *cursor.read();
                        cursor.set(if m == 12 { (y + 1, 1) } else { (y, m + 1) });
                    },
                    "›"
                }
            }

            // ── 星期标题 ───────────────────────
            div { class: "cal-weekdays",
                for wd in ["一","二","三","四","五","六","日"] {
                    div { class: "cal-wd", "{wd}" }
                }
            }

            // ── 日期格子 ───────────────────────
            div { class: "cal-grid",
                for _ in 0..lead {
                    div { class: "cal-cell empty" }
                }
                for day in 1..=days_in_month {
                    {
                        let date        = NaiveDate::from_ymd_opt(year, month, day as u32).unwrap();
                        let (ds, de)    = day_range_ts(date);
                        let has_occ     = !data.read().occurrences_on_day(ds, de).is_empty();
                        let is_today    = date == today;
                        let is_selected = *selected_day.read() == Some(date);

                        let mut cls = "cal-cell".to_string();
                        if is_today    { cls.push_str(" today"); }
                        if is_selected { cls.push_str(" selected"); }
                        if has_occ     { cls.push_str(" has-occ"); }

                        rsx! {
                            div {
                                key: "{day}",
                                class: "{cls}",
                                onclick: move |_| {
                                    selected_day.set(Some(date));
                                    last_added.set(None); // 切换日期时清除上次提示
                                },
                                "{day}"
                            }
                        }
                    }
                }
            }

            // ── 选中日详情 ─────────────────────
            if let Some(date) = *selected_day.read() {
                {
                    let (ds, de) = day_range_ts(date);
                    let day_occs = data
                        .read()
                        .occurrences_on_day(ds, de)
                        .into_iter()
                        .cloned()
                        .collect::<Vec<_>>();
                    let label = date.format("%m 月 %d 日").to_string();

                    rsx! {
                        div { class: "day-sheet",
                            div { class: "day-sheet-header",
                                span { class: "day-sheet-title", "📅 {label}" }
                                button {
                                    class: "btn btn-ghost btn-sm",
                                    onclick: move |_| {
                                        selected_day.set(None);
                                        last_added.set(None);
                                    },
                                    "关闭"
                                }
                            }

                            // 当日已有记录
                            for o in day_occs {
                                {
                                    let ev_title = data
                                        .read()
                                        .events
                                        .iter()
                                        .find(|e| e.id == o.event_id)
                                        .map(|e| e.title.clone())
                                        .unwrap_or_else(|| "（已删除）".to_string());
                                    let time_str = format!("{} – {}", fmt_hm(o.start), fmt_hm(o.end));
                                    rsx! {
                                        div { key: "{o.id}", class: "occ-row",
                                            div {
                                                div { class: "occ-name",  "{ev_title}" }
                                                div { class: "occ-time",  "{time_str}" }
                                                if !o.note.is_empty() {
                                                    div { class: "occ-time", "备注：{o.note}" }
                                                }
                                            }
                                            button {
                                                class: "btn btn-danger btn-sm",
                                                onclick: move |_| { data.write().delete_occurrence(o.id); },
                                                "删除"
                                            }
                                        }
                                    }
                                }
                            }

                            // 新增记录表单
                            div { class: "add-form",
                                p { class: "add-form-title", "绑定新记录" }

                                // 模糊搜索事件选择器
                                EventPicker {
                                    events:      events.clone(),
                                    selected_id: sel_event_id,
                                    placeholder: "搜索事件名称…".to_string(),
                                }

                                // 时间区间
                                div { class: "field-row", style: "margin-bottom: 8px;",
                                    input {
                                        r#type: "time", class: "field",
                                        value: "{start_hm}",
                                        oninput: move |e| {
                                            start_hm.set(e.value());
                                            last_added.set(None);
                                        },
                                    }
                                    input {
                                        r#type: "time", class: "field",
                                        value: "{end_hm}",
                                        oninput: move |e| {
                                            end_hm.set(e.value());
                                            last_added.set(None);
                                        },
                                    }
                                }

                                // 备注
                                input {
                                    class: "field",
                                    placeholder: "备注（可选）",
                                    value: "{note}",
                                    style: "margin-bottom: 8px;",
                                    oninput: move |e| {
                                        note.set(e.value());
                                        last_added.set(None);
                                    },
                                }

                                // 绑定成功提示
                                if let Some(msg) = last_added.read().as_ref() {
                                    div { class: "add-success", "{msg}" }
                                }

                                // 提交按钮
                                button {
                                    class: "btn btn-primary btn-full",
                                    onclick: move |_| {
                                        if let Some(eid) = *sel_event_id.read() {
                                            let s_ts = parse_time_on(date, &start_hm.read());
                                            let e_ts = parse_time_on(date, &end_hm.read());
                                            if let (Some(s_ts), Some(e_ts)) = (s_ts, e_ts) {
                                                // 读取需要展示的值（在 write 之前）
                                                let ev_title = data.read()
                                                    .events.iter()
                                                    .find(|ev| ev.id == eid)
                                                    .map(|ev| ev.title.clone())
                                                    .unwrap_or_default();
                                                let s_hm      = start_hm.read().clone();
                                                let e_hm      = end_hm.read().clone();
                                                let note_val  = note.read().clone();
                                                let prev_end  = e_hm.clone();

                                                data.write().add_occurrence(eid, s_ts, e_ts, note_val);

                                                // 重置：保留事件选择，start → 上次 end，清空备注
                                                note.set(String::new());
                                                start_hm.set(prev_end);
                                                last_added.set(Some(
                                                    format!("✓ 已绑定「{}」{} – {}", ev_title, s_hm, e_hm)
                                                ));
                                            }
                                        }
                                    },
                                    "确认绑定"
                                }

                                if events.is_empty() {
                                    p { class: "hint", "还没有事件，请先到「事件」页签创建。" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
