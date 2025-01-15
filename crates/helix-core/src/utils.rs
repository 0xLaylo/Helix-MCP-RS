//! Utility functions

use serde_json::Value;

pub fn validate_json_schema(schema: &Value) -> bool {
    // Basic JSON schema validation
    schema.is_object()
}

pub fn sanitize_path(path: &str) -> String {
    // Sanitize file paths
    path.replace("..", "").replace("~", "")
}

