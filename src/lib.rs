pub mod analyzer;
pub mod diff;
pub mod model;
pub mod output;
pub mod rules;

use anyhow::Result;

use crate::model::{Report, Summary};

/// Analyze a unified diff string and return a structured [`Report`].
pub fn analyze_diff(input: &str) -> Result<Report> {
    let files = diff::parse_unified_diff(input);
    let files_scanned = files.len();
    let mut findings = analyzer::analyze_files(&files)?;

    findings.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then_with(|| a.line.cmp(&b.line))
            .then_with(|| a.rule_id.cmp(&b.rule_id))
    });

    let summary = Summary::from_findings(&findings, files_scanned);
    Ok(Report {
        version: env!("CARGO_PKG_VERSION").to_string(),
        summary,
        findings,
    })
}
