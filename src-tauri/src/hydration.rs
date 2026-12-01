//! Hydration log: individual drink entries plus day-level summaries.
//!
//! Every drink is stored with its timestamp. "Today" is always derived from
//! the local calendar date, so the daily total resets at local midnight on its
//! own while the full history stays intact.

use chrono::{DateTime, Duration, Local, NaiveDate, TimeZone};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: u64,
    /// Unix time in milliseconds.
    pub ts: i64,
    pub ml: u32,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct HydrationLog {
    pub entries: Vec<Entry>,
    pub next_id: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DaySummary {
    pub date: String,
    pub total_ml: u32,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Today {
    pub date: String,
    pub total_ml: u32,
    pub goal_ml: u32,
    pub count: u32,
    pub entries: Vec<Entry>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    /// Last 30 days, oldest first, including empty days.
    pub history: Vec<DaySummary>,
    pub avg7_ml: u32,
    pub avg30_ml: u32,
    pub total_entries: u32,
    pub tracked_days: u32,
    pub streak_days: u32,
    pub best_day_ml: u32,
    pub goal_days_30: u32,
}

pub const MAX_SINGLE_ML: u32 = 3000;

fn local_date(ts_ms: i64) -> NaiveDate {
    match Local.timestamp_millis_opt(ts_ms) {
        chrono::LocalResult::Single(d) | chrono::LocalResult::Ambiguous(d, _) => d.date_naive(),
        chrono::LocalResult::None => DateTime::from_timestamp_millis(ts_ms)
            .map(|d| d.date_naive())
            .unwrap_or_default(),
    }
}

impl HydrationLog {
    pub fn repair(&mut self) {
        self.entries.retain(|e| e.ml > 0 && e.ml <= MAX_SINGLE_ML && e.ts > 0);
        self.entries.sort_by_key(|e| e.ts);
        let max_id = self.entries.iter().map(|e| e.id).max().unwrap_or(0);
        if self.next_id <= max_id {
            self.next_id = max_id + 1;
        }
    }

    pub fn add(&mut self, ml: u32, source: &str) -> Entry {
        let entry = Entry {
            id: self.next_id.max(1),
            ts: Local::now().timestamp_millis(),
            ml: ml.clamp(1, MAX_SINGLE_ML),
            source: source.chars().take(16).collect(),
        };
        self.next_id = entry.id + 1;
        self.entries.push(entry.clone());
        entry
    }

    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.id != id);
        before != self.entries.len()
    }

    /// Remove the most recent entry of today (undo).
    pub fn undo_today(&mut self) -> bool {
        let today = Local::now().date_naive();
        if let Some(pos) = self.entries.iter().rposition(|e| local_date(e.ts) == today) {
            self.entries.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn today(&self, goal_ml: u32) -> Today {
        let date = Local::now().date_naive();
        let entries: Vec<Entry> =
            self.entries.iter().filter(|e| local_date(e.ts) == date).cloned().collect();
        Today {
            date: date.to_string(),
            total_ml: entries.iter().map(|e| e.ml).sum(),
            goal_ml,
            count: entries.len() as u32,
            entries,
        }
    }

    pub fn stats(&self, goal_ml: u32) -> Stats {
        use std::collections::BTreeMap;
        let mut by_day: BTreeMap<NaiveDate, (u32, u32)> = BTreeMap::new();
        for e in &self.entries {
            let s = by_day.entry(local_date(e.ts)).or_default();
            s.0 += e.ml;
            s.1 += 1;
        }
        let today = Local::now().date_naive();
        let history: Vec<DaySummary> = (0..30)
            .rev()
            .map(|i| {
                let d = today - Duration::days(i);
                let (t, c) = by_day.get(&d).copied().unwrap_or_default();
                DaySummary { date: d.to_string(), total_ml: t, count: c }
            })
            .collect();

        // Averages only count days that have passed or today, and only days with data
        // inside the window, so a brand-new install is not dragged down by empty days
        // from before AQUA existed.
        let first_day = by_day.keys().next().copied();
        let avg = |n: i64| -> u32 {
            let Some(first) = first_day else { return 0 };
            let days: Vec<u32> = (0..n)
                .map(|i| today - Duration::days(i))
                .filter(|d| *d >= first)
                .map(|d| by_day.get(&d).map(|s| s.0).unwrap_or(0))
                .collect();
            if days.is_empty() {
                0
            } else {
                days.iter().sum::<u32>() / days.len() as u32
            }
        };

        // Streak: consecutive days meeting the goal, ending yesterday,
        // plus today if today's goal is already met.
        let mut streak = 0;
        let mut d = today;
        if by_day.get(&today).map(|s| s.0).unwrap_or(0) >= goal_ml {
            streak += 1;
        }
        loop {
            d -= Duration::days(1);
            if by_day.get(&d).map(|s| s.0).unwrap_or(0) >= goal_ml {
                streak += 1;
            } else {
                break;
            }
        }

        Stats {
            goal_days_30: history.iter().filter(|h| h.total_ml >= goal_ml).count() as u32,
            history,
            avg7_ml: avg(7),
            avg30_ml: avg(30),
            total_entries: self.entries.len() as u32,
            tracked_days: by_day.len() as u32,
            streak_days: streak,
            best_day_ml: by_day.values().map(|s| s.0).max().unwrap_or(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn today_sums_only_today() {
        let mut log = HydrationLog::default();
        log.add(250, "test");
        log.add(500, "test");
        log.entries.push(Entry {
            id: 99,
            ts: (Local::now() - Duration::days(1)).timestamp_millis(),
            ml: 1000,
            source: "test".into(),
        });
        log.repair();
        let t = log.today(2000);
        assert_eq!(t.total_ml, 750);
        assert_eq!(t.count, 2);
        assert_eq!(log.next_id, 100);
    }

    #[test]
    fn undo_removes_latest_today() {
        let mut log = HydrationLog::default();
        log.add(150, "a");
        log.add(250, "b");
        assert!(log.undo_today());
        assert_eq!(log.today(2000).total_ml, 150);
    }

    #[test]
    fn streak_counts_consecutive_days() {
        let mut log = HydrationLog::default();
        for i in 1..=3 {
            log.entries.push(Entry {
                id: i,
                ts: (Local::now() - Duration::days(i as i64)).timestamp_millis(),
                ml: 2000,
                source: String::new(),
            });
        }
        log.repair();
        assert_eq!(log.stats(2000).streak_days, 3);
    }
}
