use std::io::{self, BufRead, Write};

use anyhow::Result;
use serde_json::{json, Value};

use crate::analyze_diff_with_config;
use crate::config::{Config, Profile};
use crate::rules::RULES;

/// Handle a single JSON-RPC 2.0 MCP message line. Returns `None` for notifications.
pub fn handle_mcp_request(line: &str) -> Option<Value> {
    let req: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(err) => {
            return Some(json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": format!("parse error: {err}") }
            }));
        }
    };

    let id = req.get("id").cloned();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(Value::Null);

    // Notifications have no `id` and expect no response.
    let id = id?;

    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": "2025-11-25",
            "capabilities": { "tools": {} },
            "serverInfo": {
                "name": "testwash",
                "version": env!("CARGO_PKG_VERSION"),
            }
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({
            "tools": [
                {
                    "name": "check_diff",
                    "description": "Scan a unified git diff for skipped/deleted tests, weakened assertions, tautologies, and CI/policy tampering.",
                    "inputSchema": {
                        "type": "object",
                        "required": ["diff"],
                        "properties": {
                            "diff": { "type": "string", "description": "Unified git diff text" },
                            "profile": {
                                "type": "string",
                                "enum": ["fast", "standard", "strict"],
                                "description": "Optional scan depth profile (default: standard)"
                            }
                        }
                    }
                },
                {
                    "name": "list_rules",
                    "description": "List all testwash rule IDs, default severities, and descriptions.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {}
                    }
                }
            ]
        })),
        "tools/call" => handle_tool_call(&params),
        _ => Err((-32601, format!("method not found: {method}"))),
    };

    Some(match result {
        Ok(res) => json!({ "jsonrpc": "2.0", "id": id, "result": res }),
        Err((code, msg)) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": code, "message": msg }
        }),
    })
}

fn handle_tool_call(params: &Value) -> std::result::Result<Value, (i32, String)> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or((-32602, "missing tool name".to_string()))?;
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));

    match name {
        "check_diff" => {
            let diff = args
                .get("diff")
                .and_then(Value::as_str)
                .ok_or((-32602, "missing string argument `diff`".to_string()))?;
            let mut cfg = Config::default();
            if let Some(p) = args.get("profile").and_then(Value::as_str) {
                cfg.profile = Some(match p {
                    "fast" => Profile::Fast,
                    "standard" => Profile::Standard,
                    "strict" => Profile::Strict,
                    _ => return Err((-32602, format!("invalid profile: {p}"))),
                });
            }
            let report = analyze_diff_with_config(diff, &cfg)
                .map_err(|e| (-32603, format!("analysis error: {e:#}")))?;
            let text =
                serde_json::to_string_pretty(&report).map_err(|e| (-32603, e.to_string()))?;
            Ok(json!({
                "content": [{ "type": "text", "text": text }],
                "isError": false
            }))
        }
        "list_rules" => {
            let rules: Vec<Value> = RULES
                .iter()
                .map(|r| {
                    json!({
                        "id": r.id,
                        "default_severity": r.default_severity.as_str(),
                        "description": r.short_description,
                    })
                })
                .collect();
            let text = serde_json::to_string_pretty(&rules).map_err(|e| (-32603, e.to_string()))?;
            Ok(json!({
                "content": [{ "type": "text", "text": text }],
                "isError": false
            }))
        }
        _ => Err((-32602, format!("unknown tool: {name}"))),
    }
}

/// Run a minimal zero-dependency MCP server over stdio (newline-delimited JSON-RPC 2.0).
pub fn run_stdio() -> Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(resp) = handle_mcp_request(&line) {
            serde_json::to_writer(&mut out, &resp)?;
            out.write_all(b"\n")?;
            out.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_initialize_and_list_rules() {
        let init =
            handle_mcp_request(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#)
                .unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "testwash");

        let tools =
            handle_mcp_request(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap();
        assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 2);

        assert!(
            handle_mcp_request(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
                .is_none()
        );
    }

    #[test]
    fn mcp_check_diff_flags_weakened_test() {
        let req = json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "check_diff",
                "arguments": {
                    "diff": "diff --git a/src/a.rs b/src/a.rs\nindex 1111111..2222222 100644\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1,2 +1,3 @@\n #[test]\n+#[ignore]\n fn t() {}\n"
                }
            }
        });
        let resp = handle_mcp_request(&req.to_string()).unwrap();
        let text = resp["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("rust/added-ignore"), "got: {text}");
    }
}
