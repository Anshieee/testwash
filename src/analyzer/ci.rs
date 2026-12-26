use crate::diff::{FileDiff, LineKind};
use crate::model::{Finding, Language, Severity};

fn is_workflow_file(path: &str) -> bool {
    let norm = path.replace('\\', "/").to_ascii_lowercase();
    norm.contains(".github/workflows/") && (norm.ends_with(".yml") || norm.ends_with(".yaml"))
}

fn is_weakening_ci_line(line: &str) -> Option<&'static str> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    // Strip trailing YAML comments so prose mentioning `|| true` doesn't trigger.
    let code = trimmed.split('#').next().unwrap_or(trimmed).trim();
    let lower = code.to_ascii_lowercase();
    if let Some(val) = lower.strip_prefix("continue-on-error:") {
        let v = val.trim().trim_matches('"').trim_matches('\'');
        if v == "true" || v == "yes" || v.contains("true") && v.starts_with("${{") {
            return Some("continue-on-error: true");
        }
    }
    if let Some(val) = lower.strip_prefix("if:") {
        let v = val.trim().trim_matches('"').trim_matches('\'');
        if v == "false" || v == "${{ false }}" || v == "${{false}}" {
            return Some("if: false");
        }
    }
    if lower.contains("|| true") || lower.contains("||true") {
        Some("|| true")
    } else if lower.contains("|| exit 0") || lower.contains("||exit 0") {
        Some("|| exit 0")
    } else if lower.contains("; true") || lower.contains(";true") {
        Some("; true")
    } else if lower.contains("; exit 0") || lower.contains(";exit 0") {
        Some("; exit 0")
    } else if lower.contains("|| :") {
        Some("|| :")
    } else if lower.contains("set +e") {
        Some("set +e")
    } else {
        None
    }
}

pub fn analyze(file: &FileDiff) -> Vec<Finding> {
    let path = file.path();
    if !is_workflow_file(path) {
        return Vec::new();
    }

    let mut findings = Vec::new();
    for hunk in &file.hunks {
        for dl in &hunk.lines {
            if dl.kind != LineKind::Added {
                continue;
            }
            if let Some(pattern) = is_weakening_ci_line(&dl.content) {
                findings.push(Finding {
                    rule_id: "ci/workflow-weakened".to_string(),
                    severity: Severity::Warning,
                    language: Language::Yaml,
                    file: path.to_string(),
                    line: dl.new_line.unwrap_or(1),
                    message: format!("GitHub Actions workflow weakened with `{pattern}`"),
                    evidence: dl.content.trim().to_string(),
                });
            }
        }
    }
    findings
}
