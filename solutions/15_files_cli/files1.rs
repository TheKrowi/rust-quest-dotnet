// files1 · Reading and writing files (reference solution)

use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// Writes one note per line, replacing the file if it exists.
pub fn save_notes(path: &Path, notes: &[&str]) -> io::Result<()> {
    let mut text = notes.join("\n");
    text.push('\n');
    fs::write(path, text)
}

/// Reads the notes back, one per line, skipping empty lines.
pub fn load_notes(path: &Path) -> io::Result<Vec<String>> {
    let text = fs::read_to_string(path)?;
    Ok(text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.to_string())
        .collect())
}

/// Adds one note at the end of the file (creating the file if needed).
pub fn append_note(path: &Path, note: &str) -> io::Result<()> {
    let mut file = fs::OpenOptions::new().append(true).create(true).open(path)?;
    writeln!(file, "{note}")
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
