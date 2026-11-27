//! Warm-ups: small bonus questions next to an exercise.
//!
//! The ground truth is always the real compiler: `outcome` compiles and runs a
//! program and describes what happened in the same words the options use.

use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

pub const DOESNT_COMPILE: &str = "It doesn't compile";
pub const PANICS: &str = "It panics";
const START: &str = "// arrange:start";
const END: &str = "// arrange:end";

static RUN_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Compiles and runs `source`, describing the result like a predict option:
/// "Prints:\n<output>", "It doesn't compile" or "It panics".
pub fn outcome(root: &Path, source: &str) -> crate::Result<String> {
    let dir = root.join("target").join("warmups");
    fs::create_dir_all(&dir)?;
    let id = format!(
        "w{}_{}",
        std::process::id(),
        RUN_COUNTER.fetch_add(1, Ordering::Relaxed)
    );
    let file = dir.join(format!("{id}.rs"));
    let exe = dir.join(format!("{id}{}", std::env::consts::EXE_SUFFIX));
    fs::write(&file, source)?;

    let compiled = Command::new("rustc")
        .args(["--edition", "2024", "-A", "warnings", "-o"])
        .arg(&exe)
        .arg(&file)
        .current_dir(root)
        .output()
        .map_err(|e| format!("could not run rustc: {e}"))?;
    let result = if !compiled.status.success() {
        DOESNT_COMPILE.to_string()
    } else {
        let run = Command::new(&exe).current_dir(&dir).output()?;
        if run.status.success() {
            let stdout = String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n");
            format!("Prints:\n{}", stdout.trim_end())
        } else {
            PANICS.to_string()
        }
    };
    let _ = fs::remove_file(&file);
    let _ = fs::remove_file(&exe);
    let _ = fs::remove_file(dir.join(format!("{id}.pdb")));
    Ok(result)
}

/// An arrange puzzle: fixed code around a block of lines to put in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Arrangement {
    pub before: String,
    /// The lines in their correct (canonical) order, without indentation changes.
    pub lines: Vec<String>,
    pub after: String,
}

impl Arrangement {
    pub fn parse(source: &str) -> Option<Arrangement> {
        let source = source.replace("\r\n", "\n");
        let all: Vec<&str> = source.lines().collect();
        let start = all.iter().position(|l| l.trim() == START)?;
        let end = all.iter().position(|l| l.trim() == END)?;
        if end <= start + 2 {
            return None; // fewer than two lines: nothing to arrange
        }
        Some(Arrangement {
            before: all[..start].join("\n"),
            lines: all[start + 1..end].iter().map(|l| l.to_string()).collect(),
            after: all[end + 1..].join("\n"),
        })
    }

    /// The program with the lines in `order` (indices into `self.lines`).
    pub fn assemble(&self, order: &[usize]) -> String {
        let middle: Vec<&str> = order.iter().map(|&i| self.lines[i].as_str()).collect();
        format!("{}\n{}\n{}\n", self.before, middle.join("\n"), self.after)
    }
}

/// A deterministic shuffle of `0..n` for this puzzle, never the identity.
pub fn shuffled_order(n: usize, seed: &str) -> Vec<usize> {
    let mut hasher = DefaultHasher::new();
    seed.hash(&mut hasher);
    let mut state = hasher.finish() | 1;
    let mut order: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        // xorshift: a tiny pseudo-random generator, plenty for shuffling 5 lines
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let j = (state % (i as u64 + 1)) as usize;
        order.swap(i, j);
    }
    if n > 1 && order.iter().enumerate().all(|(i, &v)| i == v) {
        order.rotate_left(1);
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    const PUZZLE: &str = "fn main() {\n    // arrange:start\n    let a = 1;\n    let b = a + 1;\n    println!(\"{b}\");\n    // arrange:end\n}\n";

    #[test]
    fn parses_and_assembles() {
        let arrangement = Arrangement::parse(PUZZLE).unwrap();
        assert_eq!(arrangement.lines.len(), 3);
        assert_eq!(
            arrangement.assemble(&[0, 1, 2]),
            "fn main() {\n    let a = 1;\n    let b = a + 1;\n    println!(\"{b}\");\n}\n"
        );
    }

    #[test]
    fn shuffles_are_permutations_and_never_identity() {
        for seed in ["a", "b", "tutorial3#0", "basics3#0"] {
            for n in 2..8 {
                let order = shuffled_order(n, seed);
                let mut sorted = order.clone();
                sorted.sort();
                assert_eq!(sorted, (0..n).collect::<Vec<_>>());
                assert_ne!(order, (0..n).collect::<Vec<_>>());
            }
        }
    }

    #[test]
    fn outcomes_come_from_the_real_compiler() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let arrangement = Arrangement::parse(PUZZLE).unwrap();
        assert_eq!(
            outcome(root, &arrangement.assemble(&[0, 1, 2])).unwrap(),
            "Prints:\n2"
        );
        assert_eq!(
            outcome(root, &arrangement.assemble(&[1, 0, 2])).unwrap(),
            DOESNT_COMPILE
        );
        assert_eq!(
            outcome(
                root,
                "fn main() { let v: Vec<i32> = vec![]; println!(\"{}\", v[1]); }"
            )
            .unwrap(),
            PANICS
        );
    }
}
