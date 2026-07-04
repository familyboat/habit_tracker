use crate::models::{AppData, Occurrence};
use chrono::{DateTime, Local};
use dioxus::prelude::*;

// SVG 图表参数
const W: f64    = 340.0;
const H: f64    = 190.0;
const PAD_L: f64 = 38.0;
const PAD_R: f64 = 14.0;
const PAD_T: f64 = 18.0;
const PAD_B: f64 = 32.0;
const PW: f64   = W - PAD_L - PAD_R;   // plot width
const PH: f64   = H - PAD_T - PAD_B;   // plot height

struct ChartPoints {
    line:     String,   // polyline points
    area:     String,   // polygon points (fills below the line)
    dots:     Vec<(f64, f64)>,
    x_labels: Vec<(f64, String)>,   // (x, label)
    y_labels: Vec<(f64, String)>,   // (y, label)
}

fn build_chart(occs: &[Occurrence]) -> Option<ChartPoints> {
    let n = occs.len();
    if n == 0 { return None; }

    let min_ts = occs.first().unwrap().start;
    let max_ts = occs.last().unwrap().start;
    let ts_span = if max_ts == min_ts { 1 } else { max_ts - min_ts };

    // 每个点：x = 时间轴位置, y = 累计次数（从底部往上）
    let pts: Vec<(f64, f64)> = occs.iter().enumerate().map(|(i, o)| {
        let x = PAD_L + (o.start - min_ts) as f64 / ts_span as f64 * PW;
        let y = PAD_T + PH - (i + 1) as f64 / n as f64 * PH;
        (x, y)
    }).collect();

    let line = pts.iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");

    let first_x = pts.first().map(|(x, _)| *x).unwrap_or(PAD_L);
    let last_x  = pts.last().map(|(x, _)| *x).unwrap_or(PAD_L + PW);
    let bottom  = PAD_T + PH;
    let area = format!(
        "{:.1},{:.1} {line} {:.1},{:.1}",
        first_x, bottom, last_x, bottom
    );

    // X 轴标签：首尾日期
    let fmt_md = |ts: i64| -> String {
        DateTime::from_timestamp(ts, 0)
            .map(|d| d.with_timezone(&Local).format("%m/%d").to_string())
            .unwrap_or_default()
    };
    let mut x_labels = vec![(PAD_L, fmt_md(min_ts))];
    if min_ts != max_ts {
        x_labels.push((PAD_L + PW, fmt_md(max_ts)));
    }

    // Y 轴标签：0 和 total
    let y_labels = vec![
        (PAD_T + PH, "0".to_string()),
        (PAD_T,      n.to_string()),
    ];

    Some(ChartPoints { line, area, dots: pts, x_labels, y_labels })
}

fn fmt_dt(ts: i64) -> String {
    DateTime::from_timestamp(ts, 0)
        .map(|d| d.with_timezone(&Local).format("%Y-%m-%d  %H:%M").to_string())
        .unwrap_or_default()
}

fn fmt_date_short(ts: i64) -> String {
    DateTime::from_timestamp(ts, 0)
        .map(|d| d.with_timezone(&Local).format("%m/%d").to_string())
        .unwrap_or_default()
}

#[component]
pub fn StatsView(data: Signal<AppData>) -> Element {
    let mut selected: Signal<Option<u64>> = use_signal(|| None);
    let events = data.read().events.clone();

    let selected_id: Option<u64> = *selected.read();

    let occs: Option<Vec<Occurrence>> = selected_id.map(|id| {
        data.read()
            .occurrences_for_event(id)
            .into_iter()
            .cloned()
            .collect()
    });

    let selected_title: Option<String> = selected_id.and_then(|id| {
        events.iter().find(|e| e.id == id).map(|e| e.title.clone())
    });

    rsx! {
        div { class: "panel",
            h1 { class: "page-title", "统计" }
            p  { class: "page-sub",   "选择一个事件，查看它的历史发生趋势。" }

            // ── 事件选择器 ──────────────────────
            select {
                class: "field",
                style: "margin-bottom: 6px;",
                onchange: move |e| { selected.set(e.value().parse::<u64>().ok()); },
                option { value: "", "选择事件…" }
                for ev in events.iter() {
                    option { value: "{ev.id}", "{ev.title}" }
                }
            }

            // ── 有数据时展示 ─────────────────────
            if let (Some(title), Some(list)) = (selected_title, occs) {
                {
                    let count = list.len();
                    let first_date = list.first().map(|o| fmt_date_short(o.start)).unwrap_or_default();
                    let last_date  = list.last().map(|o| fmt_date_short(o.start)).unwrap_or_default();
                    let chart = build_chart(&list);

                    rsx! {
                        // ── KPI 行 ──────────────────
                        div { class: "kpi-row",
                            div { class: "kpi-card",
                                div { class: "kpi-value", "{count}" }
                                div { class: "kpi-label", "总次数" }
                            }
                            if count > 0 {
                                div { class: "kpi-card",
                                    div { class: "kpi-value", "{first_date}" }
                                    div { class: "kpi-label", "首次" }
                                }
                                div { class: "kpi-card",
                                    div { class: "kpi-value", "{last_date}" }
                                    div { class: "kpi-label", "最近" }
                                }
                            }
                        }

                        // ── SVG 折线图 ───────────────
                        if let Some(cp) = chart {
                            div { class: "chart-wrap",
                                div { class: "chart-title", "{title} · 累计发生次数" }
                                svg {
                                    width: "100%",
                                    view_box: "0 0 {W} {H}",
                                    // 水平网格线（4 条）
                                    for i in 0..=4_u32 {
                                        {
                                            let y = PAD_T + i as f64 * PH / 4.0;
                                            rsx! {
                                                line {
                                                    key: "hg{i}",
                                                    x1: "{PAD_L}", y1: "{y}",
                                                    x2: "{PAD_L + PW}", y2: "{y}",
                                                    stroke: "#EBEBF0", stroke_width: "1"
                                                }
                                            }
                                        }
                                    }
                                    // Y 轴
                                    line {
                                        x1: "{PAD_L}", y1: "{PAD_T}",
                                        x2: "{PAD_L}", y2: "{PAD_T + PH}",
                                        stroke: "#DCDCE0", stroke_width: "1"
                                    }
                                    // X 轴
                                    line {
                                        x1: "{PAD_L}", y1: "{PAD_T + PH}",
                                        x2: "{PAD_L + PW}", y2: "{PAD_T + PH}",
                                        stroke: "#DCDCE0", stroke_width: "1"
                                    }
                                    // 面积填充
                                    polygon {
                                        points: "{cp.area}",
                                        fill: "rgba(0,122,255,0.08)"
                                    }
                                    // 折线
                                    polyline {
                                        points: "{cp.line}",
                                        fill: "none",
                                        stroke: "#007AFF",
                                        stroke_width: "2.5",
                                        stroke_linejoin: "round",
                                        stroke_linecap: "round"
                                    }
                                    // 数据点
                                    for (i, (px, py)) in cp.dots.iter().enumerate() {
                                        circle {
                                            key: "dot{i}",
                                            cx: "{px}", cy: "{py}",
                                            r: "4",
                                            fill: "#007AFF",
                                            stroke: "#fff",
                                            stroke_width: "2"
                                        }
                                    }
                                    // X 轴标签
                                    for (lx, label) in cp.x_labels.iter() {
                                        text {
                                            key: "xl{lx}",
                                            x: "{lx}", y: "{H - 4.0}",
                                            font_size: "10",
                                            fill: "#8E8E93",
                                            text_anchor: if *lx < PAD_L + PW / 2.0 { "start" } else { "end" },
                                            "{label}"
                                        }
                                    }
                                    // Y 轴标签
                                    for (ly, label) in cp.y_labels.iter() {
                                        text {
                                            key: "yl{ly}",
                                            x: "{PAD_L - 5.0}", y: "{ly + 4.0}",
                                            font_size: "10",
                                            fill: "#8E8E93",
                                            text_anchor: "end",
                                            "{label}"
                                        }
                                    }
                                }
                            }
                        }

                        // ── 发生记录列表 ─────────────
                        if count > 0 {
                            p { class: "section-title", "发生记录" }
                            ul { class: "occ-log",
                                for o in list.iter().rev() {
                                    li { key: "{o.id}", class: "occ-log-item",
                                        div { class: "occ-log-time",
                                            "{fmt_dt(o.start)}  –  {fmt_dt(o.end)}"
                                        }
                                        if !o.note.is_empty() {
                                            div { class: "occ-log-note", "备注：{o.note}" }
                                        }
                                    }
                                }
                            }
                        } else {
                            div { class: "empty-state",
                                div { class: "empty-icon", "📭" }
                                div { class: "empty-text", "还没有记录" }
                                div { class: "empty-sub", "去日历页签，把这个事件绑定到具体日期吧。" }
                            }
                        }
                    }
                }
            } else if !events.is_empty() {
                div { class: "empty-state",
                    div { class: "empty-icon", "☝️" }
                    div { class: "empty-text", "选择一个事件" }
                    div { class: "empty-sub", "从上方下拉框中选择，查看趋势图表。" }
                }
            } else {
                div { class: "empty-state",
                    div { class: "empty-icon", "📋" }
                    div { class: "empty-text", "还没有事件" }
                    div { class: "empty-sub", "请先到「事件」页签创建事件。" }
                }
            }
        }
    }
}
