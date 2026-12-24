//! Folders of MIDI files, for the Files screen.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub path: PathBuf,
    /// Without the extension.
    pub name: String,
    pub is_folder: bool,
}

/// The folders, then the MIDI files. A folder that cannot be read is empty.
pub fn list(folder: &Path) -> Vec<Entry> {
    let Ok(items) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut entries: Vec<Entry> = items
        .flatten()
        .filter_map(|item| {
            let path = item.path();
            let is_folder = path.is_dir();
            let is_midi = path.extension().is_some_and(|extension| {
                extension.eq_ignore_ascii_case("mid") || extension.eq_ignore_ascii_case("midi")
            });
            let name = if is_folder {
                path.file_name()
            } else {
                path.file_stem()
            };
            let name = name?.to_string_lossy().into_owned();
            let is_shown = (is_folder || is_midi) && !name.starts_with('.');
            is_shown.then_some(Entry {
                path,
                name,
                is_folder,
            })
        })
        .collect();
    entries.sort_by(|a, b| {
        b.is_folder
            .cmp(&a.is_folder)
            .then_with(|| natural_order(&a.name, &b.name))
    });
    entries
}

/// `No. 2` before `No. 10`.
fn natural_order(a: &str, b: &str) -> Ordering {
    split_numbers(a).cmp(&split_numbers(b))
}

fn split_numbers(name: &str) -> Vec<(String, u64)> {
    let mut parts = vec![(String::new(), 0u64)];
    let mut is_number = false;
    for letter in name.chars() {
        let last = parts.last_mut().expect("never empty");
        if let Some(digit) = letter.to_digit(10) {
            last.1 = last.1.saturating_mul(10).saturating_add(digit.into());
            is_number = true;
        } else if is_number {
            parts.push((letter.to_lowercase().collect(), 0));
            is_number = false;
        } else {
            last.0.extend(letter.to_lowercase());
        }
    }
    parts
}

/// True when the folder has no file and no subfolder, hidden names ignored.
pub fn is_empty_folder(folder: &Path) -> bool {
    let Ok(items) = std::fs::read_dir(folder) else {
        return false;
    };
    items.flatten().all(|item| {
        item.file_name()
            .to_str()
            .is_some_and(|name| name.starts_with('.'))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_in_order() {
        let mut names = [
            "Etude Op. 10 No. 12",
            "Waltz",
            "etude Op. 10 No. 2",
            "Etude Op. 9",
        ];
        names.sort_by(|a, b| natural_order(a, b));
        assert_eq!(
            names,
            [
                "Etude Op. 9",
                "etude Op. 10 No. 2",
                "Etude Op. 10 No. 12",
                "Waltz"
            ]
        );
    }

    #[test]
    fn only_folders_and_midi_files_are_listed() {
        let folder = std::env::temp_dir().join(format!("usbdisk-test-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("Satie")).unwrap();
        for name in ["b.MID", "a.midi", "notes.txt", ".hidden.mid"] {
            std::fs::write(folder.join(name), "").unwrap();
        }
        let names: Vec<_> = list(&folder).into_iter().map(|entry| entry.name).collect();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(names, ["Satie", "a", "b"]);
    }

    #[test]
    fn a_folder_with_only_hidden_files_is_empty() {
        let folder = std::env::temp_dir().join(format!("usbdisk-empty-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(".hidden"), "").unwrap();
        assert!(is_empty_folder(&folder));
        std::fs::write(folder.join("song.mid"), "").unwrap();
        assert!(!is_empty_folder(&folder));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
