use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use once_cell::sync::Lazy;
use rusqlite::Connection;
use std::collections::HashMap;

static MATCHER: Lazy<SkimMatcherV2> = Lazy::new(|| SkimMatcherV2::default().ignore_case());

/// Fuzzy score of `query` against `target`. Higher is better; None if no match.
pub fn fuzzy(target: &str, query: &str) -> Option<i64> {
    let mut score = MATCHER.fuzzy_match(target, query)?;
    let t = target.to_lowercase();
    let q = query.to_lowercase();
    // Alfred-like boosts: exact and prefix matches dominate.
    if t == q {
        score += 200;
    } else if t.starts_with(&q) {
        score += 100;
    } else if t.split([' ', '-', '_', '.']).any(|w| w.starts_with(&q)) {
        score += 50;
    }
    Some(score)
}

/// Frecency boosts loaded from the usage table: item_id -> boost (0..=160).
pub fn load_frecency(conn: &Connection) -> HashMap<String, i64> {
    let now = chrono::Utc::now().timestamp();
    let mut map = HashMap::new();
    let mut stmt = match conn.prepare("SELECT item_id, count, last_used FROM usage") {
        Ok(s) => s,
        Err(_) => return map,
    };
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?, row.get::<_, i64>(2)?))
    });
    if let Ok(rows) = rows {
        for row in rows.flatten() {
            let (id, count, last_used) = row;
            let freq = count.min(30) * 4; // up to 120
            let age_days = ((now - last_used).max(0)) / 86_400;
            let recency = match age_days {
                0 => 40,
                1..=3 => 25,
                4..=14 => 12,
                15..=60 => 5,
                _ => 0,
            };
            map.insert(id, freq + recency);
        }
    }
    map
}

pub fn record_usage(conn: &Connection, item_id: &str, category: &str) {
    let now = chrono::Utc::now().timestamp();
    let _ = conn.execute(
        "INSERT INTO usage (item_id, count, last_used) VALUES (?1, 1, ?2)
         ON CONFLICT(item_id) DO UPDATE SET count = count + 1, last_used = ?2",
        rusqlite::params![item_id, now],
    );
    let _ = conn.execute(
        "INSERT INTO executions (ts, item_id, category) VALUES (?1, ?2, ?3)",
        rusqlite::params![now, item_id, category],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_beats_prefix_beats_fuzzy() {
        let exact = fuzzy("Safari", "safari").unwrap();
        let prefix = fuzzy("Safari Technology Preview", "safari").unwrap();
        let scattered = fuzzy("System File Auditor Rig", "sfar").unwrap_or(0);
        assert!(exact > prefix);
        assert!(prefix > scattered);
    }

    #[test]
    fn no_match_returns_none() {
        assert!(fuzzy("Calculator", "xyz").is_none());
    }

    #[test]
    fn word_boundary_boost() {
        let word = fuzzy("Visual Studio Code", "code").unwrap();
        let inner = fuzzy("Barcodes", "code").unwrap();
        assert!(word > inner);
    }
}
