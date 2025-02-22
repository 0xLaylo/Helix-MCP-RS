//! File search functionality

use std::path::PathBuf;
use walkdir::WalkDir;

pub struct FileSearcher {
    root: PathBuf,
}

impl FileSearcher {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn search(&self, pattern: &str) -> Vec<PathBuf> {
        let mut results = vec![];
        for entry in WalkDir::new(&self.root) {
            if let Ok(entry) = entry {
                if entry.file_name().to_string_lossy().contains(pattern) {
                    results.push(entry.path().to_path_buf());
                }
            }
        }
        results
    }
}

