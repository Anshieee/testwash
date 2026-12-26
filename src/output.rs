use anyhow::Result;
use serde_json::{json, Value};

use crate::model::{Report, Severity};
use crate::rules::RULES;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Json,
    Sarif,
}

pub fn render(report: &Report, format: OutputFormat) -> Result<String> {
    match format {
        OutputFormat::Text => Ok(render_text(report)),
        OutputFormat::Json => Ok(serde_json::to_string_pretty(report)?),
        OutputFormat::Sarif => Ok(serde_json::to_string_pretty(&render_sarif(report))?),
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
