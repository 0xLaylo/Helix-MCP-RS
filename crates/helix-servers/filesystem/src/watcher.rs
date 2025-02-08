//! File system watcher

use std::path::PathBuf;
use notify::{Watcher, RecommendedWatcher, RecursiveMode};

pub struct FileWatcher {
    watcher: RecommendedWatcher,
    root: PathBuf,
}

impl FileWatcher {
    pub fn new(root: PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        let watcher = notify::recommended_watcher(|_| {})?;
        Ok(Self { watcher, root })
    }

    pub fn watch(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.watcher.watch(&self.root, RecursiveMode::Recursive)?;
        Ok(())
    }
}

