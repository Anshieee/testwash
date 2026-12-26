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
}

pub fn render(report: &Report, format: OutputFormat) -> Result<String> {
    match format {
        OutputFormat::Text => Ok(render_text(report)),
        OutputFormat::Json => Ok(serde_json::to_string_pretty(report)?),
        OutputFormat::Sarif => Ok(serde_json::to_string_pretty(&render_sarif(report))?),
        OutputFormat::Html => Ok(render_html(report)),
    }
}

fn render_text(report: &Report) -> String {
    if report.findings.is_empty() {
        return format!(
            "testwash: clean (0 findings across {} file(s))\n",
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
        "\ntestwash: {} finding(s) ({} error(s), {} warning(s)) across {} file(s)\n",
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
    color-scheme: light dark;
    --bg: #0d1117; --card: #161b22; --border: #30363d; --text: #e6edf3; --muted: #8b949e;
    --err: #f85149; --warn: #d29922; --ok: #3fb950;
  }}
  @media (prefers-color-scheme: light) {{
    :root {{ --bg: #f6f8fa; --card: #ffffff; --border: #d0d7de; --text: #1f2328; --muted: #656d76; }}
  }}
  body {{ margin: 0; font-family: ui-sans-serif, system-ui, -apple-system, sans-serif; background: var(--bg); color: var(--text); }}
  main {{ max-width: 980px; margin: 2rem auto; padding: 0 1rem; }}
  header {{ display: flex; justify-content: space-between; align-items: center; gap: 1rem; margin-bottom: 1.25rem; }}
  h1 {{ margin: 0; font-size: 1.4rem; }}
  .sub {{ color: var(--muted); font-size: 0.9rem; margin-top: 0.2rem; }}
  .cards {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 0.75rem; margin-bottom: 1.25rem; }}
  .card {{ background: var(--card); border: 1px solid var(--border); border-radius: 8px; padding: 0.85rem 1rem; }}
  .card .k {{ color: var(--muted); font-size: 0.78rem; text-transform: uppercase; letter-spacing: 0.04em; }}
  .card .v {{ font-size: 1.5rem; font-weight: 700; margin-top: 0.2rem; }}
  .badge {{ display: inline-block; padding: 0.2rem 0.5rem; border-radius: 999px; font-size: 0.75rem; font-weight: 700; color: #fff; }}
  .badge.error {{ background: var(--err); }}
  .badge.warning {{ background: var(--warn); }}
  .badge.clean {{ background: var(--ok); }}
  table {{ width: 100%; border-collapse: collapse; background: var(--card); border: 1px solid var(--border); border-radius: 8px; overflow: hidden; }}
  th, td {{ text-align: left; padding: 0.75rem 0.9rem; border-bottom: 1px solid var(--border); vertical-align: top; }}
  th {{ font-size: 0.78rem; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; }}
  tr:last-child td {{ border-bottom: none; }}
  .mono {{ font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 0.85rem; white-space: nowrap; }}
  .msg {{ font-weight: 600; margin-bottom: 0.35rem; }}
  .ev {{ margin: 0; padding: 0.45rem 0.6rem; border-radius: 6px; background: var(--bg); border: 1px solid var(--border); font-size: 0.8rem; overflow-x: auto; white-space: pre-wrap; }}
  .empty {{ text-align: center; color: var(--muted); padding: 2rem; }}
  footer {{ margin-top: 1rem; color: var(--muted); font-size: 0.8rem; text-align: center; }}
</style>
</head>
<body>
<main>
  <header>
    <div>
      <h1>testwash report</h1>
      <div class="sub">Offline static analysis &middot; zero LLM &middot; v{version}</div>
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
      <tr><th>Severity</th><th>Rule</th><th>Location</th><th>Details</th></tr>
    </thead>
    <tbody>
      {rows}
    </tbody>
  </table>
  <footer>Generated locally by <a href="https://github.com/Echolonius/testwash" style="color:inherit">testwash</a> &middot; no scripts, no network requests.</footer>
</main>
</body>
</html>
"#,
        version = escape_html(&report.version),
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
