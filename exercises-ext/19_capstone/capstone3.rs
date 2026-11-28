// capstone3 · 👹 FINAL BOSS: Sprint Board, part 3: the command-line tool
//
// Parts 1 and 2 are below, solved. Now turn them into a tool your team can use:
//
//   sprint board.json summary              todo: 10 / in_progress: 5 / done: 3 / progress: 16%
//   sprint board.json who                  open points per person
//   sprint board.json move RQ-2 done       change a ticket's status (saves the file)
//   sprint board.json assign RQ-4 Grace    change a ticket's assignee (saves the file)
//
// main (given) reads the file and calls your `run` with the command words,
// the file's contents and stdout. run writes its report to `out` and returns:
//   Ok(None)          nothing changed (summary, who)
//   Ok(Some(json))    the updated board, which main saves (move, assign)
//   Err(message)      something's wrong; main prints it
//
// Exact output, one line each (writeln!):
//   summary   "todo: 10", "in_progress: 5", "done: 3", "progress: 16%"
//   who       "Ada: 8", "Linus: 5", "(unassigned): 2"
//   move      "RQ-2: in_progress -> done"
//   assign    "RQ-4 assigned to Grace"
// Errors (exact texts):
//   the board doesn't parse         -> the BoardError's Display text
//   no command / missing arguments  -> USAGE
//   an unknown command              -> "unknown command: <word>"
//   an unknown ticket id            -> "no ticket <id>"
//   an unknown status               -> "unknown status: <word> (use todo, in_progress or done)"
//
// Also write parse_status ("todo" -> Some(Status::Todo), ...). Status::name
// gives the text for a status.
//
// Tip: match on the command as a slice of &str, like the game's own main.rs does:
//   let words: Vec<&str> = command.iter().map(String::as_str).collect();
//   match words.as_slice() { ["summary"] => ..., ["move", id, status] => ..., ... }
//
// ✅ Replace the todo!()s and make the tests pass. Then try it for real:
//    cargo run -q --manifest-path exercises-ext/Cargo.toml --bin capstone3 -- board.json summary
//    (with a board.json like the one in the tests)
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP. Congratulations, Rustacean!

// I AM NOT DONE

// ─── From parts 1 and 2 (solved) ─────────────────────────────────────────────

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::io::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Todo,
    InProgress,
    Done,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ticket {
    pub id: String,
    pub title: String,
    pub status: Status,
    pub points: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignee: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BoardError {
    InvalidJson(String),
    DuplicateId(String),
    ZeroPoints(String),
}

impl fmt::Display for BoardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BoardError::InvalidJson(message) => write!(f, "invalid board JSON: {message}"),
            BoardError::DuplicateId(id) => write!(f, "duplicate ticket id {id}"),
            BoardError::ZeroPoints(id) => write!(f, "ticket {id} has 0 points"),
        }
    }
}

pub fn parse_board(json: &str) -> Result<Vec<Ticket>, BoardError> {
    let tickets: Vec<Ticket> =
        serde_json::from_str(json).map_err(|e| BoardError::InvalidJson(e.to_string()))?;
    let mut seen = HashSet::new();
    for ticket in &tickets {
        if !seen.insert(ticket.id.as_str()) {
            return Err(BoardError::DuplicateId(ticket.id.clone()));
        }
        if ticket.points == 0 {
            return Err(BoardError::ZeroPoints(ticket.id.clone()));
        }
    }
    Ok(tickets)
}

pub fn to_json(tickets: &[Ticket]) -> String {
    serde_json::to_string_pretty(tickets).expect("tickets always serialize")
}

pub fn find<'a>(tickets: &'a [Ticket], id: &str) -> Option<&'a Ticket> {
    tickets.iter().find(|ticket| ticket.id == id)
}

// ─── Part 2 ──────────────────────────────────────────────────────────────────

pub fn points_by_status(tickets: &[Ticket]) -> BTreeMap<Status, u32> {
    let mut points = BTreeMap::from([(Status::Todo, 0), (Status::InProgress, 0), (Status::Done, 0)]);
    for ticket in tickets {
        *points.entry(ticket.status).or_insert(0) += ticket.points;
    }
    points
}

pub fn open_points_by_assignee(tickets: &[Ticket]) -> Vec<(String, u32)> {
    let mut open: HashMap<String, u32> = HashMap::new();
    for ticket in tickets.iter().filter(|t| t.status != Status::Done) {
        let who = ticket.assignee.clone().unwrap_or_else(|| "(unassigned)".to_string());
        *open.entry(who).or_insert(0) += ticket.points;
    }
    let mut ranked: Vec<(String, u32)> = open.into_iter().collect();
    ranked.sort_by(|(name_a, points_a), (name_b, points_b)| {
        points_b.cmp(points_a).then_with(|| name_a.cmp(name_b))
    });
    ranked
}

pub fn progress_percent(tickets: &[Ticket]) -> u32 {
    let total: u32 = tickets.iter().map(|t| t.points).sum();
    if total == 0 {
        return 0;
    }
    let done: u32 = tickets.iter().filter(|t| t.status == Status::Done).map(|t| t.points).sum();
    done * 100 / total
}

pub fn largest_open(tickets: &[Ticket]) -> Option<&Ticket> {
    // max_by_key would return the LAST of equal maximums; a fold keeps the first.
    tickets
        .iter()
        .filter(|t| t.status != Status::Done)
        .fold(None, |best: Option<&Ticket>, ticket| match best {
            Some(b) if b.points >= ticket.points => Some(b),
            _ => Some(ticket),
        })
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Status::Todo => "todo",
            Status::InProgress => "in_progress",
            Status::Done => "done",
        }
    }
}

pub const USAGE: &str = "usage: sprint <board.json> summary | who | move <id> <status> | assign <id> <name>";

// ─── Part 3: your code ───────────────────────────────────────────────────────

pub fn parse_status(text: &str) -> Option<Status> {
    todo!()
}

pub fn run(command: &[String], board_json: &str, out: &mut impl Write) -> Result<Option<String>, String> {
    todo!()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((path, command)) = args.split_first() else {
        eprintln!("{USAGE}");
        std::process::exit(2);
    };
    let board = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("cannot read {path}: {error}");
            std::process::exit(1);
        }
    };
    match run(command, &board, &mut std::io::stdout()) {
        Ok(Some(updated)) => {
            if let Err(error) = std::fs::write(path, updated) {
                eprintln!("cannot save {path}: {error}");
                std::process::exit(1);
            }
        }
        Ok(None) => {}
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOARD: &str = r#"[
        {"id":"RQ-1","title":"Set up CI","status":"done","points":3,"assignee":"Ada"},
        {"id":"RQ-2","title":"Write the tutorial","status":"in_progress","points":5,"assignee":"Linus"},
        {"id":"RQ-3","title":"Add warm-ups","status":"todo","points":8,"assignee":"Ada"},
        {"id":"RQ-4","title":"Design the map","status":"todo","points":2}
    ]"#;

    fn run_command(words: &[&str], board: &str) -> (Result<Option<String>, String>, String) {
        let command: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        let mut out = Vec::new();
        let result = run(&command, board, &mut out);
        (result, String::from_utf8(out).unwrap())
    }

    #[test]
    fn parses_statuses() {
        assert_eq!(parse_status("in_progress"), Some(Status::InProgress));
        assert_eq!(parse_status("Done"), None);
    }

    #[test]
    fn prints_a_summary() {
        let (result, out) = run_command(&["summary"], BOARD);
        assert_eq!(result, Ok(None));
        assert_eq!(out, "todo: 10\nin_progress: 5\ndone: 3\nprogress: 16%\n");
    }

    #[test]
    fn shows_who_has_open_work() {
        let (result, out) = run_command(&["who"], BOARD);
        assert_eq!(result, Ok(None));
        assert_eq!(out, "Ada: 8\nLinus: 5\n(unassigned): 2\n");
    }

    #[test]
    fn moves_tickets() {
        let (result, out) = run_command(&["move", "RQ-2", "done"], BOARD);
        assert_eq!(out, "RQ-2: in_progress -> done\n");
        let updated = parse_board(&result.unwrap().expect("the board changed")).unwrap();
        assert_eq!(find(&updated, "RQ-2").unwrap().status, Status::Done);
        assert_eq!(progress_percent(&updated), 44);
    }

    #[test]
    fn assigns_tickets() {
        let (result, out) = run_command(&["assign", "RQ-4", "Grace"], BOARD);
        assert_eq!(out, "RQ-4 assigned to Grace\n");
        let updated = parse_board(&result.unwrap().expect("the board changed")).unwrap();
        assert_eq!(find(&updated, "RQ-4").unwrap().assignee.as_deref(), Some("Grace"));
    }

    #[test]
    fn reports_mistakes() {
        assert_eq!(run_command(&[], BOARD).0, Err(USAGE.to_string()));
        assert_eq!(run_command(&["move", "RQ-2"], BOARD).0, Err(USAGE.to_string()));
        assert_eq!(run_command(&["dance"], BOARD).0, Err("unknown command: dance".to_string()));
        assert_eq!(run_command(&["move", "RQ-9", "done"], BOARD).0, Err("no ticket RQ-9".to_string()));
        assert_eq!(
            run_command(&["move", "RQ-2", "finished"], BOARD).0,
            Err("unknown status: finished (use todo, in_progress or done)".to_string())
        );
        assert_eq!(
            run_command(&["summary"], "[{").0.unwrap_err().split(':').next(),
            Some("invalid board JSON")
        );
    }
}
