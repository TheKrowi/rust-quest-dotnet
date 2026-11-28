// files1 · Reading and writing files
//
// 🟦 C#    File.WriteAllLines(path, notes);
//          var lines = File.ReadAllLines(path);       // throws IOException / FileNotFoundException
//          File.AppendAllText(path, note + "\n");
// 🦀 Rust  fs::write(path, text)?;
//          let text = fs::read_to_string(path)?;      // returns io::Result<String>
//          OpenOptions::new().append(true).create(true).open(path)?  then writeln!(file, ...)?
//
// File operations return io::Result<T>, so failures are values you handle or
// pass up with `?`, not exceptions. The error tells you what went wrong:
// err.kind() == io::ErrorKind::NotFound, PermissionDenied, ...
// Paths are &Path (like C#'s string paths, but a proper type): Path::new("notes.txt").
//
// ✅ Replace the todo!()s and make the tests pass.
//    (The tests write small files in your temp folder and clean them up.)
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// Writes one note per line, replacing the file if it exists.
pub fn save_notes(path: &Path, notes: &[&str]) -> io::Result<()> {
    todo!()
}

/// Reads the notes back, one per line, skipping empty lines.
pub fn load_notes(path: &Path) -> io::Result<Vec<String>> {
    todo!()
}

/// Adds one note at the end of the file (creating the file if needed).
pub fn append_note(path: &Path, note: &str) -> io::Result<()> {
    todo!()
}

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join("rust-quest-notes.txt");
    save_notes(&path, &["learn ownership", "beat a boss"])?;
    append_note(&path, "share my card")?;
    println!("{:?}", load_notes(&path)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("rust-quest-tests");
        fs::create_dir_all(&dir).unwrap();
        dir.join(format!("{name}-{}.txt", std::process::id()))
    }

    #[test]
    fn saves_and_loads() -> io::Result<()> {
        let path = temp_path("save");
        save_notes(&path, &["buy milk", "learn rust"])?;
        assert_eq!(load_notes(&path)?, vec!["buy milk", "learn rust"]);
        fs::remove_file(&path)
    }

    #[test]
    fn appends() -> io::Result<()> {
        let path = temp_path("append");
        save_notes(&path, &["one"])?;
        append_note(&path, "two")?;
        assert_eq!(load_notes(&path)?, vec!["one", "two"]);
        fs::remove_file(&path)
    }

    #[test]
    fn skips_empty_lines() -> io::Result<()> {
        let path = temp_path("blank");
        fs::write(&path, "a\n\nb\n")?;
        assert_eq!(load_notes(&path)?, vec!["a", "b"]);
        fs::remove_file(&path)
    }

    #[test]
    fn missing_files_are_errors_not_crashes() {
        let error = load_notes(Path::new("no/such/folder/notes.txt")).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
    }
}
