// collections3 · 👹 BOSS: The Grade Book
//
// 🟦 C#    scores.GroupBy(s => Letter(s.Score))
//                .OrderBy(g => g.Key)
//                .Select(g => $"{g.Key}: {string.Join(", ", g.Select(s => s.Name).OrderBy(n => n))}");
// 🦀 Rust  BTreeMap<char, Vec<&str>>: a map that keeps its keys sorted
//          (SortedDictionary), plus Vec::sort and join.
//
// Letter grades: 90+ A, 80-89 B, 70-79 C, 60-69 D, below 60 F.
//
// Build a report with one line per grade that has students, grades in order
// A, B, C, D, F, names sorted alphabetically, lines joined with '\n' and no
// trailing newline:
//     A: Aaron, Ada, Alan
//     B: Grace
//     C: Linus
//
// Do it with collections and loops. Iterator chains are next chapter's topic.
//
// ✅ Replace the todo!()s and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::collections::BTreeMap;

fn letter(score: u32) -> char {
    todo!()
}

pub fn grade_report(scores: &[(&str, u32)]) -> String {
    todo!()
}

fn main() {
    println!("{}", grade_report(&[("Ada", 93), ("Linus", 78)]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grades_boundaries() {
        assert_eq!(letter(100), 'A');
        assert_eq!(letter(90), 'A');
        assert_eq!(letter(89), 'B');
        assert_eq!(letter(70), 'C');
        assert_eq!(letter(69), 'D');
        assert_eq!(letter(59), 'F');
        assert_eq!(letter(0), 'F');
    }

    #[test]
    fn builds_the_report() {
        let scores = [
            ("Ada", 93),
            ("Linus", 78),
            ("Grace", 88),
            ("Alan", 95),
            ("Barbara", 61),
            ("Dennis", 42),
            ("Aaron", 90),
        ];
        assert_eq!(
            grade_report(&scores),
            "A: Aaron, Ada, Alan\nB: Grace\nC: Linus\nD: Barbara\nF: Dennis"
        );
    }

    #[test]
    fn skips_empty_grades() {
        assert_eq!(grade_report(&[("Ken", 55), ("Rob", 99)]), "A: Rob\nF: Ken");
        assert_eq!(grade_report(&[]), "");
    }
}
