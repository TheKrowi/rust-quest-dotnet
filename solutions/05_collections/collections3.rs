// collections3 · The Grade Book (reference solution)

use std::collections::BTreeMap;

fn letter(score: u32) -> char {
    if score >= 90 {
        'A'
    } else if score >= 80 {
        'B'
    } else if score >= 70 {
        'C'
    } else if score >= 60 {
        'D'
    } else {
        'F'
    }
}

pub fn grade_report(scores: &[(&str, u32)]) -> String {
    let mut by_grade: BTreeMap<char, Vec<&str>> = BTreeMap::new();
    for &(name, score) in scores {
        by_grade.entry(letter(score)).or_default().push(name);
    }

    let mut lines = Vec::new();
    for (grade, names) in &mut by_grade {
        names.sort();
        lines.push(format!("{grade}: {}", names.join(", ")));
    }
    lines.join("\n")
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
