// iterators3 · The Log Analyzer (reference solution)

use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
pub struct Stats {
    pub total: usize,
    pub errors: usize,
    pub avg_ms: f64,
    pub slowest_path: Option<String>,
    pub per_status: BTreeMap<u16, usize>,
}

struct Entry<'a> {
    path: &'a str,
    status: u16,
    ms: u32,
}

fn parse(line: &str) -> Option<Entry<'_>> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 6 {
        return None;
    }
    let status = parts[4].parse().ok()?;
    let ms = parts[5].strip_suffix("ms")?.parse().ok()?;
    Some(Entry {
        path: parts[3],
        status,
        ms,
    })
}

pub fn analyze(lines: &[&str]) -> Stats {
    let entries: Vec<Entry> = lines.iter().filter_map(|line| parse(line)).collect();

    let total = entries.len();
    let errors = entries.iter().filter(|e| e.status >= 500).count();
    let avg_ms = if total == 0 {
        0.0
    } else {
        entries.iter().map(|e| f64::from(e.ms)).sum::<f64>() / total as f64
    };
    let slowest_path = entries
        .iter()
        .max_by_key(|e| e.ms)
        .map(|e| e.path.to_string());
    let per_status = entries
        .iter()
        .fold(BTreeMap::<u16, usize>::new(), |mut counts, e| {
            *counts.entry(e.status).or_insert(0) += 1;
            counts
        });

    Stats {
        total,
        errors,
        avg_ms,
        slowest_path,
        per_status,
    }
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: [&str; 6] = [
        "2026-11-27T10:00:00 INFO GET /api/users 200 15ms",
        "2026-11-27T10:00:01 ERROR POST /api/orders 500 120ms",
        "garbage line",
        "2026-11-27T10:00:02 INFO GET /api/users 200 25ms",
        "2026-11-27T10:00:03 WARN GET /api/health 404 5ms",
        "2026-11-27T10:00:04 INFO GET /api/x abc 5ms",
    ];

    #[test]
    fn counts_valid_lines_and_errors() {
        let stats = analyze(&LOG);
        assert_eq!(stats.total, 4);
        assert_eq!(stats.errors, 1);
    }

    #[test]
    fn averages_and_finds_the_slowest() {
        let stats = analyze(&LOG);
        assert!((stats.avg_ms - 41.25).abs() < 1e-9, "avg was {}", stats.avg_ms);
        assert_eq!(stats.slowest_path.as_deref(), Some("/api/orders"));
    }

    #[test]
    fn groups_by_status() {
        let stats = analyze(&LOG);
        assert_eq!(stats.per_status, BTreeMap::from([(200, 2), (404, 1), (500, 1)]));
    }

    #[test]
    fn handles_an_empty_log() {
        assert_eq!(
            analyze(&[]),
            Stats {
                total: 0,
                errors: 0,
                avg_ms: 0.0,
                slowest_path: None,
                per_status: BTreeMap::new(),
            }
        );
    }
}
