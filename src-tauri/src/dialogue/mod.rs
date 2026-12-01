//! AQUA's dialogue library and message selection.
//!
//! The text lives in `messages.json` (data, not code). Users can add their own
//! lines in `messages.custom.json` inside the AQUA data folder.

use chrono::{Datelike, Local, Timelike};
use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

const BUILTIN: &str = include_str!("messages.json");

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Message {
    pub id: String,
    pub category: String,
    pub text: String,
    #[serde(default)]
    pub time: Option<String>,
    #[serde(default)]
    pub months: Option<Vec<u32>>,
}

#[derive(Debug, Default, Deserialize)]
struct Library {
    #[serde(default)]
    greetings: HashMap<String, Vec<String>>,
    #[serde(default)]
    celebration: Vec<String>,
    #[serde(default)]
    messages: Vec<Message>,
}

pub struct Dialogue {
    lib: Library,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Picked {
    pub id: String,
    pub category: String,
    pub greeting: String,
    pub text: String,
}

pub const CATEGORIES: [&str; 8] =
    ["friendly", "funny", "motivational", "work", "playful_ai", "health", "creative", "short"];

/// Relative weight of each category per personality.
fn weights(personality: &str) -> [u32; 8] {
    //                friendly funny motiv work  ai  health creative short
    match personality {
        "playful" => [2, 5, 1, 2, 5, 1, 4, 1],
        "gentle" => [5, 1, 4, 1, 1, 5, 2, 1],
        "focused" => [1, 1, 2, 5, 1, 1, 0, 6],
        _ => [3, 3, 3, 3, 3, 3, 3, 2],
    }
}

pub fn part_of_day(hour: u32) -> &'static str {
    match hour {
        4..=11 => "morning",
        12..=17 => "afternoon",
        _ => "evening",
    }
}

impl Dialogue {
    pub fn load(data_dir: &Path) -> Self {
        let mut lib: Library = serde_json::from_str(BUILTIN).unwrap_or_else(|e| {
            log::error!("built-in dialogue failed to parse: {e}");
            Library::default()
        });
        let custom = data_dir.join("messages.custom.json");
        if custom.exists() {
            match std::fs::read_to_string(&custom)
                .map_err(|e| e.to_string())
                .and_then(|t| serde_json::from_str::<Library>(&t).map_err(|e| e.to_string()))
            {
                Ok(extra) => {
                    let known: HashSet<String> = lib.messages.iter().map(|m| m.id.clone()).collect();
                    let n = extra.messages.len();
                    lib.messages.extend(extra.messages.into_iter().filter(|m| !known.contains(&m.id)));
                    for (k, v) in extra.greetings {
                        lib.greetings.entry(k).or_default().extend(v);
                    }
                    lib.celebration.extend(extra.celebration);
                    log::info!("loaded {n} custom messages");
                }
                Err(e) => log::warn!("messages.custom.json ignored: {e}"),
            }
        }
        lib.messages.retain(|m| !m.text.trim().is_empty());
        log::info!("dialogue library: {} messages", lib.messages.len());
        Self { lib }
    }

    pub fn count(&self) -> usize {
        self.lib.messages.len()
    }

    /// How many recent ids to avoid repeating: about half the library, so even a
    /// small custom library keeps rotating.
    pub fn history_len(&self) -> usize {
        (self.lib.messages.len() / 2).clamp(1, 60)
    }

    pub fn greeting(&self, first_today: bool) -> String {
        let now = Local::now();
        let pod = part_of_day(now.hour());
        let mut rng = rand::thread_rng();
        let pool = if first_today || rng.gen_bool(0.6) {
            self.lib.greetings.get(pod)
        } else {
            self.lib.greetings.get("any")
        };
        pool.and_then(|p| p.choose(&mut rng))
            .cloned()
            .unwrap_or_else(|| "Hi there.".into())
    }

    pub fn celebration(&self) -> String {
        self.lib
            .celebration
            .choose(&mut rand::thread_rng())
            .cloned()
            .unwrap_or_else(|| "You reached today's goal. Nicely done.".into())
    }

    /// Pick a message for this moment, avoiding everything in `recent`.
    pub fn pick(&self, personality: &str, recent: &[String], first_today: bool) -> Picked {
        let now = Local::now();
        let pod = part_of_day(now.hour());
        let month = now.month();
        let recent: HashSet<&str> = recent.iter().map(|s| s.as_str()).collect();
        let mut rng = rand::thread_rng();

        let fits = |m: &&Message| {
            m.time.as_deref().map_or(true, |t| t == pod)
                && m.months.as_ref().map_or(true, |ms| ms.contains(&month))
        };
        let fresh: Vec<&Message> =
            self.lib.messages.iter().filter(fits).filter(|m| !recent.contains(m.id.as_str())).collect();
        let pool: Vec<&Message> = if fresh.is_empty() {
            self.lib.messages.iter().filter(fits).collect()
        } else {
            fresh
        };

        // Timely lines (morning, seasonal) get a gentle preference when available.
        let timely: Vec<&Message> =
            pool.iter().copied().filter(|m| m.time.is_some() || m.months.is_some()).collect();
        let prefer_timely = !timely.is_empty() && (first_today || rng.gen_bool(0.18));

        let chosen: Option<&Message> = if prefer_timely {
            timely.choose(&mut rng).copied()
        } else {
            let w = weights(personality);
            let weight_of = |cat: &str| {
                CATEGORIES.iter().position(|c| *c == cat).map(|i| w[i]).unwrap_or(2)
            };
            pool.choose_weighted(&mut rng, |m| weight_of(&m.category).max(0) as f64 + 0.0001)
                .ok()
                .copied()
        };

        match chosen {
            Some(m) => Picked {
                id: m.id.clone(),
                category: m.category.clone(),
                greeting: self.greeting(first_today),
                text: m.text.clone(),
            },
            None => Picked {
                id: "fallback".into(),
                category: "friendly".into(),
                greeting: self.greeting(first_today),
                text: "A quick sip break? You've earned it.".into(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_is_large_and_unique() {
        let d = Dialogue::load(Path::new("does-not-exist"));
        assert!(d.count() >= 100, "only {} messages", d.count());
        let ids: HashSet<_> = d.lib.messages.iter().map(|m| &m.id).collect();
        assert_eq!(ids.len(), d.count(), "duplicate ids");
        let texts: HashSet<_> = d.lib.messages.iter().map(|m| m.text.to_lowercase()).collect();
        assert_eq!(texts.len(), d.count(), "duplicate texts");
        for m in &d.lib.messages {
            assert!(CATEGORIES.contains(&m.category.as_str()), "bad category {}", m.category);
            assert!(m.text.len() <= 120, "too long: {}", m.text);
        }
    }

    #[test]
    fn no_repeats_within_history() {
        let d = Dialogue::load(Path::new("does-not-exist"));
        let mut recent: Vec<String> = Vec::new();
        for _ in 0..200 {
            let p = d.pick("balanced", &recent, false);
            assert!(!recent.contains(&p.id), "repeated {}", p.id);
            recent.push(p.id);
            if recent.len() > d.history_len() {
                recent.remove(0);
            }
        }
    }
}
