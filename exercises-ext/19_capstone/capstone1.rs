// capstone1 · Sprint Board, part 1: the data model
//
// The capstone: a small command-line sprint board, like a tiny Jira, built in
// three steps. It uses almost everything from the course: enums and structs,
// serde, error enums with Display, Option and Result, lifetimes, iterators,
// collections, and in part 3 a command-line interface.
//
// The board is a JSON file:
//   [{"id":"RQ-1","title":"Set up CI","status":"done","points":3,"assignee":"Ada"},
//    {"id":"RQ-4","title":"Design the map","status":"todo","points":2}]
// "assignee" is optional; status is one of "todo", "in_progress", "done".
//
// Part 1, build:
//   parse_board(json)   the tickets, after checking them, in this order:
//                         JSON that doesn't parse          -> BoardError::InvalidJson(serde's message)
//                         an id that was already used      -> BoardError::DuplicateId(that id)
//                         a ticket with 0 points           -> BoardError::ZeroPoints(its id)
//                       (report the first problem, walking the tickets in order)
//   to_json(&tickets)   pretty-printed JSON (serde_json::to_string_pretty)
//   find(&tickets, id)  the ticket with that id, borrowed from the slice
//
// ✅ Replace the todo!()s and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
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
    todo!()
}

pub fn to_json(tickets: &[Ticket]) -> String {
    todo!()
}

pub fn find<'a>(tickets: &'a [Ticket], id: &str) -> Option<&'a Ticket> {
    todo!()
}

fn main() {
    let board = r#"[{"id":"RQ-1","title":"Set up CI","status":"done","points":3,"assignee":"Ada"}]"#;
    match parse_board(board) {
        Ok(tickets) => println!("{}", to_json(&tickets)),
        Err(error) => println!("error: {error}"),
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

    #[test]
    fn parses_the_board() {
        let tickets = parse_board(BOARD).unwrap();
        assert_eq!(tickets.len(), 4);
        assert_eq!(tickets[1].status, Status::InProgress);
        assert_eq!(tickets[3].assignee, None);
    }

    #[test]
    fn finds_tickets_by_id() {
        let tickets = parse_board(BOARD).unwrap();
        assert_eq!(find(&tickets, "RQ-3").map(|t| t.title.as_str()), Some("Add warm-ups"));
        assert_eq!(find(&tickets, "RQ-99"), None);
    }

    #[test]
    fn writes_json_that_reads_back() {
        let tickets = parse_board(BOARD).unwrap();
        let json = to_json(&tickets);
        assert!(json.contains("\n"), "pretty-printed JSON has line breaks");
        assert!(!json.contains("\"assignee\": null"), "no assignee means no assignee field");
        assert_eq!(parse_board(&json).unwrap(), tickets);
    }

    #[test]
    fn rejects_broken_boards() {
        assert!(matches!(parse_board("[{"), Err(BoardError::InvalidJson(_))));
        let duplicate = r#"[{"id":"A","title":"x","status":"todo","points":1},
                            {"id":"A","title":"y","status":"todo","points":2}]"#;
        assert_eq!(parse_board(duplicate), Err(BoardError::DuplicateId("A".into())));
        let zero = r#"[{"id":"B","title":"x","status":"done","points":0}]"#;
        assert_eq!(parse_board(zero), Err(BoardError::ZeroPoints("B".into())));
        assert_eq!(parse_board(zero).unwrap_err().to_string(), "ticket B has 0 points");
    }
}
