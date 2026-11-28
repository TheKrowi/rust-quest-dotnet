// capstone2 · Sprint Board, part 2: reports
//
// Part 1's model is below, solved. Now the reports a team lead wants to see:
//
//   points_by_status(&tickets)          story points per status: all three statuses,
//                                       0 for a status without tickets. C#: GroupBy + Sum
//   open_points_by_assignee(&tickets)   points still open (not done) per person, most first,
//                                       ties alphabetical; tickets without an assignee count
//                                       for "(unassigned)". Done tickets don't count at all.
//   progress_percent(&tickets)          done points * 100 / all points, rounded down;
//                                       0 for an empty board
//   largest_open(&tickets)              the open ticket with the most points (first one on a tie)
//
// Iterators (filter, map, sum, max_by_key...) and collections (BTreeMap keeps
// statuses in their declared order, because Status derives Ord) do most of the work.
//
// ✅ Replace the todo!()s and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

// ─── From part 1 (solved) ────────────────────────────────────────────────────

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;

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

// ─── Part 2: your code ───────────────────────────────────────────────────────

pub fn points_by_status(tickets: &[Ticket]) -> BTreeMap<Status, u32> {
    todo!()
}

pub fn open_points_by_assignee(tickets: &[Ticket]) -> Vec<(String, u32)> {
    todo!()
}

pub fn progress_percent(tickets: &[Ticket]) -> u32 {
    todo!()
}

pub fn largest_open(tickets: &[Ticket]) -> Option<&Ticket> {
    todo!()
}

fn main() {
    let board = r#"[{"id":"RQ-1","title":"Set up CI","status":"done","points":3,"assignee":"Ada"},
                    {"id":"RQ-2","title":"Write docs","status":"todo","points":5}]"#;
    let tickets = parse_board(board).expect("valid board");
    println!("{:?} {}%", points_by_status(&tickets), progress_percent(&tickets));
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

    fn board() -> Vec<Ticket> {
        parse_board(BOARD).unwrap()
    }

    #[test]
    fn sums_points_per_status() {
        let points = points_by_status(&board());
        assert_eq!(points.into_iter().collect::<Vec<_>>(), vec![(Status::Todo, 10), (Status::InProgress, 5), (Status::Done, 3)]);
        assert_eq!(points_by_status(&[]).values().sum::<u32>(), 0);
        assert_eq!(points_by_status(&[]).len(), 3, "all statuses are always listed");
    }

    #[test]
    fn ranks_open_work_per_person() {
        assert_eq!(
            open_points_by_assignee(&board()),
            vec![("Ada".to_string(), 8), ("Linus".to_string(), 5), ("(unassigned)".to_string(), 2)]
        );
    }

    #[test]
    fn computes_progress() {
        assert_eq!(progress_percent(&board()), 16);
        assert_eq!(progress_percent(&[]), 0);
    }

    #[test]
    fn finds_the_largest_open_ticket() {
        let tickets = board();
        assert_eq!(largest_open(&tickets).map(|t| t.id.as_str()), Some("RQ-3"));
        let tie = parse_board(r#"[{"id":"A","title":"a","status":"todo","points":5},
                                 {"id":"B","title":"b","status":"todo","points":5}]"#).unwrap();
        assert_eq!(largest_open(&tie).map(|t| t.id.as_str()), Some("A"));
        let all_done = parse_board(r#"[{"id":"C","title":"c","status":"done","points":5}]"#).unwrap();
        assert_eq!(largest_open(&all_done), None);
    }
}
