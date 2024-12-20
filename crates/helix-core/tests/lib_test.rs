#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mcp_request() {
        let request = MCPRequest {
            method: "test".to_string(),
            params: serde_json::json!({}),
        };
        assert_eq!(request.method, "test");
    }
}

