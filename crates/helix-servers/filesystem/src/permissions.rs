//! File permissions handling

use std::path::Path;

pub struct PermissionChecker {
    allowed_paths: Vec<String>,
}

impl PermissionChecker {
    pub fn new(allowed_paths: Vec<String>) -> Self {
        Self { allowed_paths }
    }

    pub fn is_allowed(&self, path: &str) -> bool {
        let path_buf = Path::new(path);
        for allowed in &self.allowed_paths {
            if path_buf.starts_with(allowed) {
                return true;
            }
        }
        false
    }
}

