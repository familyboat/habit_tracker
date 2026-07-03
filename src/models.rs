use serde::{Deserialize, Serialize};

/// Unix 时间戳（秒）
pub type Timestamp = i64;

/// 一个"会重复执行的事件"的定义，例如「看牙医」「清理电脑屏幕」
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct EventDef {
    pub id: u64,
    pub title: String,
    pub detail: String,
}

/// 某个事件在某个时间段的一次具体发生记录（绑定到日历上）
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Occurrence {
    pub id: u64,
    pub event_id: u64,
    pub start: Timestamp,
    pub end: Timestamp,
    pub note: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct AppData {
    pub events: Vec<EventDef>,
    pub occurrences: Vec<Occurrence>,
    pub next_event_id: u64,
    pub next_occurrence_id: u64,
}

impl AppData {
    pub fn add_event(&mut self, title: String, detail: String) -> u64 {
        let id = self.next_event_id;
        self.next_event_id += 1;
        self.events.push(EventDef { id, title, detail });
        id
    }

    pub fn update_event(&mut self, event_id: u64, title: String, detail: String) {
        if let Some(e) = self.events.iter_mut().find(|e| e.id == event_id) {
            e.title = title;
            e.detail = detail;
        }
    }

    pub fn delete_event(&mut self, event_id: u64) {
        self.events.retain(|e| e.id != event_id);
        self.occurrences.retain(|o| o.event_id != event_id);
    }

    pub fn add_occurrence(&mut self, event_id: u64, start: Timestamp, end: Timestamp, note: String) -> u64 {
        let id = self.next_occurrence_id;
        self.next_occurrence_id += 1;
        self.occurrences.push(Occurrence { id, event_id, start, end, note });
        id
    }

    pub fn delete_occurrence(&mut self, occurrence_id: u64) {
        self.occurrences.retain(|o| o.id != occurrence_id);
    }

    /// 某个事件按时间排序的所有发生记录
    pub fn occurrences_for_event(&self, event_id: u64) -> Vec<&Occurrence> {
        let mut v: Vec<&Occurrence> = self
            .occurrences
            .iter()
            .filter(|o| o.event_id == event_id)
            .collect();
        v.sort_by_key(|o| o.start);
        v
    }

    /// 落在 [day_start, day_end) 区间内的所有记录（用于日历某一天的展示）
    pub fn occurrences_on_day(&self, day_start: Timestamp, day_end: Timestamp) -> Vec<&Occurrence> {
        self.occurrences
            .iter()
            .filter(|o| o.start < day_end && o.end > day_start)
            .collect()
    }
}
