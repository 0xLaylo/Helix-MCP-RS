//! Filesystem operations

use std::path::PathBuf;
use tokio::fs;

pub struct FilesystemOperations {
    root: PathBuf,
}

impl FilesystemOperations {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub async fn read_file(&self, path: &str) -> Result<String, std::io::Error> {
        let full_path = self.root.join(path);
        fs::read_to_string(full_path).await
    }

    pub async fn write_file(&self, path: &str, content: &str) -> Result<(), std::io::Error> {
        let full_path = self.root.join(path);
        fs::write(full_path, content).await
    }

    pub async fn list_directory(&self, path: &str) -> Result<Vec<String>, std::io::Error> {
        let full_path = self.root.join(path);
        let mut entries = vec![];
        let mut dir = fs::read_dir(full_path).await?;
        while let Some(entry) = dir.next_entry().await? {
            entries.push(entry.file_name().to_string_lossy().to_string());
        }
        Ok(entries)
    }
}

