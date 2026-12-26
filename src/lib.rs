pub mod analyzer;
pub mod config;
pub mod demo;
pub mod diff;
pub mod model;
pub mod output;
pub mod rules;

use anyhow::Result;

use crate::config::Config;
use crate::model::{Report, Summary};

/// Analyze a unified diff string using default settings and return a structured [`Report`].
pub fn analyze_diff(input: &str) -> Result<Report> {
    analyze_diff_with_config(input, &Config::default())
}

/// Analyze a unified diff string with a custom [`Config`] and return a structured [`Report`].
pub fn analyze_diff_with_config(input: &str, config: &Config) -> Result<Report> {
    let files: Vec<_> = diff::parse_unified_diff(input)
        .into_iter()
        .filter(|f| {
            config.should_scan_path(f.path())
                && f.renamed_from
                    .as_deref()
                    .is_none_or(|old| config.should_scan_path(old))
        })
        .collect();
    let files_scanned = files.len();

    let raw_findings = analyzer::analyze_files(&files)?;
    let mut findings: Vec<_> = raw_findings
        .into_iter()
        .filter_map(|mut f| {
            if !config.should_scan_path(&f.file) {
                return None;
            }
            let mode = config.effective_rule_mode(&f.rule_id, f.severity);
            let severity = mode.to_severity()?;
            f.severity = severity;
            Some(f)
        })
        .collect();

    findings.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then_with(|| a.line.cmp(&b.line))
            .then_with(|| a.rule_id.cmp(&b.rule_id))
            .then_with(|| a.severity.cmp(&b.severity))
            .then_with(|| a.message.cmp(&b.message))
            .then_with(|| a.evidence.cmp(&b.evidence))
    });

    let summary = Summary::from_findings(&findings, files_scanned);
    Ok(Report {
        version: env!("CARGO_PKG_VERSION").to_string(),
        summary,
        findings,
    })
}
