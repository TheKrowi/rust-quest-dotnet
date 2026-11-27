// iterators3 · 👹 BOSS: The Log Analyzer
//
// 🟦 C#    var entries = lines.Select(Parse).Where(e => e != null).ToList();
//          var avg = entries.Average(e => e.Ms);
//          var perStatus = entries.GroupBy(e => e.Status).ToDictionary(g => g.Key, g => g.Count());
// 🦀 Rust  filter_map, map, sum, count, max_by_key, fold
//
// Each log line has six space-separated fields:
//     2026-11-27T10:00:00 INFO GET /api/users 200 15ms
//     timestamp           level method path   status duration
// Skip any line that doesn't have exactly 6 fields, or whose status isn't a
// number, or whose duration isn't "<number>ms".
//
// Compute:
//   total         number of valid lines
//   errors        valid lines with status >= 500
//   avg_ms        average duration (0.0 when there are no valid lines)
//   slowest_path  path of the single slowest request (None when empty)
//   per_status    how many requests per status code, sorted by status
//
// Tip: write `fn parse(line: &str) -> Option<Entry>` first, with a small private
// `struct Entry`. Returning Option and using `?` keeps the parser short.
//
// ✅ Replace the todo!() and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
pub struct Stats {
    pub total: usize,
    pub errors: usize,
    pub avg_ms: f64,
    pub slowest_path: Option<String>,
    pub per_status: BTreeMap<u16, usize>,
}

pub fn analyze(lines: &[&str]) -> Stats {
    todo!()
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
