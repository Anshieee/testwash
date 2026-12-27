use anyhow::Result;
use serde_json::{json, Value};

use crate::model::{Report, Severity};
use crate::rules::RULES;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Json,
    Sarif,
    Html,
    Markdown,
    Hook,
}

pub fn render(report: &Report, format: OutputFormat) -> Result<String> {
    match format {
        OutputFormat::Text => Ok(render_text(report)),
        OutputFormat::Json => Ok(serde_json::to_string_pretty(report)?),
        OutputFormat::Sarif => Ok(serde_json::to_string_pretty(&render_sarif(report))?),
        OutputFormat::Html => Ok(render_html(report)),
        OutputFormat::Markdown => Ok(render_markdown(report)),
        OutputFormat::Hook => render_hook(report, report.summary.total > 0),
    }
}

/// Render a compact, single-line JSON decision payload designed for AI coding agent hooks.
/// `blocked` should match the process exit decision (`false` -> exit 0, `true` -> exit 1).
pub fn render_hook(report: &Report, blocked: bool) -> Result<String> {
    let decision = if blocked { "block" } else { "allow" };
    let note = format_counts_note(report.summary.suppressed, report.summary.baselined, false);
    let summary = if report.findings.is_empty() {
        format!(
            "testwash: clean (0 findings across {} file(s)){note}",
            report.summary.files_scanned
        )
    } else if blocked {
        format!(
            "testwash: blocked — {} finding(s) ({} error(s), {} warning(s)){note}. Fix weakened, skipped, or deleted tests before continuing.",
            report.summary.total, report.summary.errors, report.summary.warnings
        )
    } else {
        format!(
            "testwash: allowed — {} finding(s) ({} error(s), {} warning(s)) within configured threshold{note}",
            report.summary.total, report.summary.errors, report.summary.warnings
        )
    };
    let findings: Vec<Value> = report
        .findings
        .iter()
        .map(|f| {
            json!({
                "rule_id": f.rule_id,
                "severity": f.severity.as_str(),
                "file": f.file,
                "line": f.line,
                "message": f.message,
            })
        })
        .collect();
    let payload = json!({
        "decision": decision,
        "summary": summary,
        "errors": report.summary.errors,
        "warnings": report.summary.warnings,
        "suppressed": report.summary.suppressed,
        "baselined": report.summary.baselined,
        "findings": findings,
    });
    let mut out = serde_json::to_string(&payload)?;
    out.push('\n');
    Ok(out)
}

/// Target agent hook schema and exit-code contract for `--format hook`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HookTarget {
    #[default]
    Generic,
    ClaudeCode,
    Codex,
    Cursor,
    Copilot,
    Aider,
}

/// Rendered stdout, stderr, and exit code for an agent hook target.
pub struct HookRendered {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: u8,
}

/// Render a hook response tailored to the target AI coding agent's blocking contract.
pub fn render_hook_for(report: &Report, blocked: bool, target: HookTarget) -> Result<HookRendered> {
    match target {
        HookTarget::Generic => Ok(HookRendered {
            stdout: render_hook(report, blocked)?,
            stderr: String::new(),
            exit_code: if blocked { 1 } else { 0 },
        }),
        HookTarget::ClaudeCode | HookTarget::Codex => {
            if blocked {
                Ok(HookRendered {
                    stdout: String::new(),
                    stderr: render_text(report),
                    exit_code: 2,
                })
            } else {
                Ok(HookRendered {
                    stdout: String::new(),
                    stderr: String::new(),
                    exit_code: 0,
                })
            }
        }
        HookTarget::Cursor => {
            let payload = if blocked {
                let msg = render_text(report);
                json!({
                    "permission": "deny",
                    "user_message": msg,
                    "agent_message": msg,
                })
            } else {
                json!({ "permission": "allow" })
            };
            let mut out = serde_json::to_string(&payload)?;
            out.push('\n');
            Ok(HookRendered {
                stdout: out,
                stderr: String::new(),
                exit_code: if blocked { 2 } else { 0 },
            })
        }
        HookTarget::Copilot => {
            let payload = if blocked {
                json!({
                    "permissionDecision": "deny",
                    "permissionDecisionReason": render_text(report),
                })
            } else {
                json!({ "permissionDecision": "allow" })
            };
            let mut out = serde_json::to_string(&payload)?;
            out.push('\n');
            Ok(HookRendered {
                stdout: out,
                stderr: String::new(),
                exit_code: 0,
            })
        }
        HookTarget::Aider => Ok(HookRendered {
            stdout: if blocked {
                render_text(report)
            } else {
                String::new()
            },
            stderr: String::new(),
            exit_code: if blocked { 1 } else { 0 },
        }),
    }
}

fn escape_md_cell(s: &str) -> String {
    s.replace('|', "\\|")
        .replace(['\r', '\n'], " ")
        .replace('`', "\\`")
}

fn format_counts_note(suppressed: usize, baselined: usize, markdown: bool) -> String {
    let mut parts = Vec::new();
    if suppressed > 0 {
        if markdown {
            parts.push(format!("{suppressed} suppressed by `testwash:allow`"));
        } else {
            parts.push(format!("{suppressed} suppressed by testwash:allow"));
        }
    }
    if baselined > 0 {
        parts.push(format!("{baselined} baselined"));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!(" ({})", parts.join(", "))
    }
}

/// Render a compact, GitHub-PR-comment-ready Markdown summary table.
fn render_markdown(report: &Report) -> String {
    let note = format_counts_note(report.summary.suppressed, report.summary.baselined, true);
    if report.findings.is_empty() {
        return format!(
            "### testwash: clean\n\n0 findings across {} file(s){note}.\n",
            report.summary.files_scanned
        );
    }

    let mut out = format!(
        "### testwash: {} finding(s) ({} error(s), {} warning(s)){note}\n\n",
        report.summary.total, report.summary.errors, report.summary.warnings
    );
    out.push_str("| Level | Rule | Location | Message |\n");
    out.push_str("| --- | --- | --- | --- |\n");
    for f in &report.findings {
        let level = f.severity.as_str().to_ascii_uppercase();
        out.push_str(&format!(
            "| {level} | `{}` | `{}:{}` | {} |\n",
            escape_md_cell(&f.rule_id),
            escape_md_cell(&f.file),
            f.line,
            escape_md_cell(&f.message),
        ));
    }
    out
}

fn render_text(report: &Report) -> String {
    let note = format_counts_note(report.summary.suppressed, report.summary.baselined, false);
    if report.findings.is_empty() {
        return format!(
            "testwash: clean (0 findings across {} file(s)){note}\n",
            report.summary.files_scanned
        );
    }

    let mut out = String::new();
    for f in &report.findings {
        let level = match f.severity {
            Severity::Error => "ERROR",
            Severity::Warning => "WARN ",
        };
        out.push_str(&format!(
            "{level} [{}] {}:{}: {}\n  {}\n",
            f.rule_id, f.file, f.line, f.message, f.evidence
        ));
    }
    out.push_str(&format!(
        "\ntestwash: {} finding(s) ({} error(s), {} warning(s)) across {} file(s){note}\n",
        report.summary.total,
        report.summary.errors,
        report.summary.warnings,
        report.summary.files_scanned
    ));
    out
}

fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Render a standalone, offline, zero-JS HTML report with a strict Content-Security-Policy.
fn render_html(report: &Report) -> String {
    let status_label = if report.findings.is_empty() {
        "CLEAN"
    } else if report.summary.errors > 0 {
        "ERRORS FOUND"
    } else {
        "WARNINGS FOUND"
    };
    let status_class = if report.findings.is_empty() {
        "clean"
    } else if report.summary.errors > 0 {
        "error"
    } else {
        "warning"
    };

    let mut rows = String::new();
    if report.findings.is_empty() {
        rows.push_str(
            r#"<tr><td colspan="4" class="empty">No test-weakening findings detected.</td></tr>"#,
        );
    } else {
        for f in &report.findings {
            let sev_class = match f.severity {
                Severity::Error => "error",
                Severity::Warning => "warning",
            };
            let sev_label = f.severity.as_str().to_ascii_uppercase();
            rows.push_str(&format!(
                r#"<tr>
  <td><span class="badge {sev_class}">{sev_label}</span></td>
  <td class="mono">{rule}</td>
  <td class="mono">{file}:{line}</td>
  <td>
    <div class="msg">{msg}</div>
    <pre class="ev">{ev}</pre>
  </td>
</tr>
"#,
                rule = escape_html(&f.rule_id),
                file = escape_html(&f.file),
                line = f.line,
                msg = escape_html(&f.message),
                ev = escape_html(&f.evidence),
            ));
        }
    }

    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline';">
<title>testwash report — {status_label}</title>
<style>
  :root {{
    --bg-top: #141414;
    --bg-mid: #1f1f1f;
    --bg-bot: #0b0b0b;
    --panel: linear-gradient(180deg, #2a2a2a 0%, #1d1d1d 100%);
    --panel-flat: #191919;
    --line: #5a5a5a;
    --line-soft: #3a3a3a;
    --white: #f8f8f8;
    --grey: #cfcfcf;
    --dim: #9a9a9a;
    --err-bg: #f8f8f8;
    --err-fg: #0b0b0b;
    --warn-bg: #8a8a8a;
    --warn-fg: #0b0b0b;
    --ok-bg: #3b3b3b;
    --ok-fg: #f8f8f8;
  }}
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0;
    min-height: 100vh;
    font-family: "Cascadia Mono", "Lucida Console", "Consolas", "SFMono-Regular", "Courier New", monospace;
    font-size: 13px;
    line-height: 1.5;
    color: var(--white);
    background: linear-gradient(180deg, var(--bg-top) 0%, var(--bg-mid) 50%, var(--bg-bot) 100%);
  }}
  main {{
    max-width: 1040px;
    margin: 28px auto;
    padding: 0 20px 28px;
  }}
  header {{
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
    padding: 18px 22px;
    background: linear-gradient(90deg, #323232 0%, #202020 55%, #161616 100%);
    border: 2px solid var(--white);
    box-shadow: 4px 4px 0 #000000;
    margin-bottom: 20px;
  }}
  h1 {{
    margin: 0;
    font-size: 20px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--white);
  }}
  .sub {{
    color: var(--grey);
    font-size: 12px;
    margin-top: 4px;
    letter-spacing: 0.03em;
  }}
  .cards {{
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 14px;
    margin-bottom: 20px;
  }}
  .card {{
    background: var(--panel);
    border: 2px solid var(--line);
    box-shadow: 3px 3px 0 #000000;
    padding: 14px 16px;
  }}
  .card .k {{
    color: var(--grey);
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
  }}
  .card .v {{
    font-size: 26px;
    font-weight: 700;
    color: var(--white);
    margin-top: 4px;
    letter-spacing: 0.04em;
  }}
  .badge {{
    display: inline-block;
    padding: 4px 10px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    border: 2px solid var(--white);
    box-shadow: 2px 2px 0 #000000;
  }}
  .badge.error {{ background: var(--err-bg); color: var(--err-fg); }}
  .badge.warning {{ background: var(--warn-bg); color: var(--warn-fg); border-color: var(--grey); }}
  .badge.clean {{ background: var(--ok-bg); color: var(--ok-fg); }}
  table {{
    width: 100%;
    border-collapse: separate;
    border-spacing: 0;
    background: var(--panel-flat);
    border: 2px solid var(--white);
    box-shadow: 4px 4px 0 #000000;
  }}
  thead tr {{
    background: linear-gradient(90deg, #3a3a3a 0%, #262626 100%);
  }}
  th, td {{
    text-align: left;
    padding: 12px 14px;
    border-bottom: 1px solid var(--line-soft);
    vertical-align: top;
  }}
  th {{
    font-size: 11px;
    color: var(--white);
    text-transform: uppercase;
    letter-spacing: 0.08em;
    border-bottom: 2px solid var(--line);
  }}
  tbody tr:nth-child(even) {{ background: #202020; }}
  tbody tr:last-child td {{ border-bottom: none; }}
  .mono {{ font-size: 12px; color: var(--white); white-space: nowrap; }}
  .msg {{ font-weight: 700; color: var(--white); margin-bottom: 6px; }}
  .ev {{
    margin: 0;
    padding: 8px 10px;
    background: linear-gradient(180deg, #101010 0%, #181818 100%);
    border: 1px solid var(--line);
    color: var(--grey);
    font-size: 12px;
    overflow-x: auto;
    white-space: pre-wrap;
  }}
  .empty {{ text-align: center; color: var(--grey); padding: 28px; }}
  footer {{
    margin-top: 18px;
    color: var(--dim);
    font-size: 11px;
    letter-spacing: 0.04em;
    text-align: center;
  }}
</style>
</head>
<body>
<main>
  <header>
    <div>
      <h1>[ testwash :: report ]</h1>
      <div class="sub">OFFLINE STATIC GATE // ZERO LLM // v{version}{counts_sub}</div>
    </div>
    <span class="badge {status_class}">{status_label}</span>
  </header>
  <section class="cards">
    <div class="card"><div class="k">Files Scanned</div><div class="v">{files}</div></div>
    <div class="card"><div class="k">Total Findings</div><div class="v">{total}</div></div>
    <div class="card"><div class="k">Errors</div><div class="v">{errors}</div></div>
    <div class="card"><div class="k">Warnings</div><div class="v">{warnings}</div></div>
  </section>
  <table>
    <thead>
      <tr><th>Level</th><th>Rule</th><th>Location</th><th>Details</th></tr>
    </thead>
    <tbody>
      {rows}
    </tbody>
  </table>
  <footer>GENERATED LOCALLY BY <a href="https://github.com/Echolonius/testwash" style="color:#f8f8f8">TESTWASH</a> // NO SCRIPTS // NO NETWORK // CSP: DEFAULT-SRC 'NONE'</footer>
</main>
</body>
</html>
"#,
        version = escape_html(&report.version),
        counts_sub = escape_html(
            &format_counts_note(report.summary.suppressed, report.summary.baselined, false)
                .to_ascii_uppercase()
        ),
        files = report.summary.files_scanned,
        total = report.summary.total,
        errors = report.summary.errors,
        warnings = report.summary.warnings,
    )
}

fn render_sarif(report: &Report) -> Value {
    let rules: Vec<Value> = RULES
        .iter()
        .map(|r| {
            json!({
                "id": r.id,
                "name": r.name,
                "shortDescription": { "text": r.short_description },
                "defaultConfiguration": { "level": r.default_severity.sarif_level() }
            })
        })
        .collect();

    let results: Vec<Value> = report
        .findings
        .iter()
        .map(|f| {
            let line = f.line.max(1);
            let uri = f.file.replace('\\', "/");
            let uri = uri.strip_prefix("./").unwrap_or(&uri);
            json!({
                "ruleId": f.rule_id,
                "level": f.severity.sarif_level(),
                "message": { "text": f.message },
                "locations": [
                    {
                        "physicalLocation": {
                            "artifactLocation": {
                                "uri": uri,
                                "uriBaseId": "%SRCROOT%"
                            },
                            "region": { "startLine": line }
                        }
                    }
                ]
            })
        })
        .collect();

    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [
            {
                "tool": {
                    "driver": {
                        "name": "testwash",
                        "version": report.version,
                        "informationUri": "https://github.com/Echolonius/testwash",
                        "rules": rules
                    }
                },
                "results": results
            }
        ]
    })
}
