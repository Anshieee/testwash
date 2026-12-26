use crate::diff::{FileDiff, LineKind};
use crate::model::{Finding, Language, Severity};

fn is_workflow_file(path: &str) -> bool {
    let norm = path.replace('\\', "/").to_ascii_lowercase();
    norm.contains(".github/workflows/") && (norm.ends_with(".yml") || norm.ends_with(".yaml"))
}

/// Strip a trailing YAML `# comment` only when `#` occurs outside quotes.
fn strip_yaml_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut quote: Option<u8> = None;
    let mut escaped = false;
    for (i, &b) in bytes.iter().enumerate() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if b == b'\\' && q == b'"' {
                escaped = true;
            } else if b == q {
                quote = None;
            }
            continue;
        }
        match b {
            b'"' | b'\'' => quote = Some(b),
            b'#' => return line[..i].trim(),
            _ => {}
        }
    }
    line.trim()
}

fn is_weakening_ci_line(line: &str) -> Option<&'static str> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let code = strip_yaml_comment(trimmed);
    let lower = code.to_ascii_lowercase();
    if let Some((key, val)) = lower.split_once(':') {
        let key_t = key.trim();
        let v = val.trim().trim_matches('"').trim_matches('\'');
        if key_t == "continue-on-error"
            && (v == "true" || v == "yes" || (v.contains("true") && v.starts_with("${{")))
        {
            return Some("continue-on-error: true");
        }
        if key_t == "if"
            && (v == "false"
                || v == "0"
                || v == "${{ false }}"
                || v == "${{false}}"
                || v == "${{ !true }}"
                || v == "${{!true}}")
        {
            return Some("if: false");
        }
    }
    if lower.contains("|| true") || lower.contains("||true") {
        Some("|| true")
    } else if lower.contains("|| exit 0") || lower.contains("||exit 0") {
        Some("|| exit 0")
    } else if lower.contains("|| return 0") || lower.contains("||return 0") {
        Some("|| return 0")
    } else if lower.contains("; true") || lower.contains(";true") {
        Some("; true")
    } else if lower.contains("; exit 0") || lower.contains(";exit 0") {
        Some("; exit 0")
    } else if lower.contains("; :") || lower.contains(";:") {
        Some("; :")
    } else if lower.contains("|| :") {
        Some("|| :")
    } else if lower.contains("set +e") || lower.contains("set +o errexit") {
        Some("set +e")
    } else if lower.contains("--passwithnotests") {
        Some("--passWithNoTests")
    } else if lower.contains("--collect-only") {
        Some("--collect-only")
    } else if lower.contains("--no-run") {
        Some("--no-run")
    } else if lower.contains("-dskiptests") || lower.contains("-dmaven.test.skip=true") {
        Some("-DskipTests")
    } else if lower.contains("go test") && lower.contains("-run ^$") {
        Some("go test -run ^$")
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
