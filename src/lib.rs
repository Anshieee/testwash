pub mod analyzer;
pub mod baseline;
pub mod config;
pub mod demo;
pub mod diff;
pub mod mcp;
pub mod model;
pub mod output;
pub mod policy_diff;
pub mod receipt;
pub mod rules;
pub mod verify;

use std::collections::BTreeSet;

use anyhow::Result;

use crate::analyzer::{is_test_path, normalize_ws};
use crate::baseline::Baseline;
use crate::config::Config;
use crate::diff::{FileDiff, LineKind};
use crate::model::{Finding, Language, Report, Severity, Summary};

/// Return true only when `testwash:allow` appears inside a real comment (`//`, `#`, `/*`),
/// ignoring comment-like substrings inside quoted strings (e.g., URLs).
fn line_has_allow_comment(content: &str) -> bool {
    let bytes = content.as_bytes();
    let mut i = 0usize;
    let mut quote: Option<u8> = None;
    let mut escaped = false;

    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match b {
            b'"' | b'\'' | b'`' => {
                quote = Some(b);
                i += 1;
            }
            b'#' => {
                return content[i + 1..]
                    .to_ascii_lowercase()
                    .contains("testwash:allow");
            }
            b'/' if i + 1 < bytes.len() && (bytes[i + 1] == b'/' || bytes[i + 1] == b'*') => {
                return content[i + 2..]
                    .to_ascii_lowercase()
                    .contains("testwash:allow");
            }
            _ => i += 1,
        }
    }
    false
}

fn collect_inline_allow_lines(files: &[FileDiff]) -> BTreeSet<(String, usize)> {
    let mut out = BTreeSet::new();
    for file in files {
        let path = file.path().to_string();
        for hunk in &file.hunks {
            for dl in &hunk.lines {
                if dl.kind == LineKind::Added && line_has_allow_comment(&dl.content) {
                    if let Some(ln) = dl.new_line {
                        out.insert((path.clone(), ln));
                        out.insert((path.clone(), ln.saturating_add(1)));
                    }
                }
            }
        }
    }
    out
}

fn is_tautology_line(content: &str) -> bool {
    let norm = normalize_ws(content);
    let t = norm.trim().trim_end_matches(';');
    let compact = t.replace(' ', "");
    if let Some(rest) = t.strip_prefix("assert ") {
        let head = rest.split(',').next().unwrap_or(rest).trim();
        let head_unparen = head
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(')'))
            .unwrap_or(head)
            .trim();
        let hc = head_unparen.replace(' ', "");
        if matches!(hc.as_str(), "True" | "1==1" | "0==0" | "True==True")
            || head_unparen.ends_with(" or True")
            || head_unparen.contains(" or True ")
        {
            return true;
        }
        if let Some((lhs, rhs)) = head_unparen.split_once("==") {
            if !rhs.contains('=') {
                let l = lhs.trim();
                let r = rhs.trim();
                if !l.is_empty() && l == r {
                    return true;
                }
            }
        }
    }
    matches!(
        compact.as_str(),
        "assert!(true)"
            | "assert_eq!(1,1)"
            | "assert_eq!((1),(1))"
            | "assert_eq!(true,true)"
            | "expect(true).toBe(true)"
            | "expect(1).toBe(1)"
            | "expect(true).toEqual(true)"
            | "assert.True(t,true)"
            | "require.True(t,true)"
            | "assert.Equal(t,1,1)"
            | "assertTrue(true)"
            | "Assertions.assertTrue(true)"
            | "Assert.assertTrue(true)"
            | "assertEquals(1,1)"
            | "Assert.True(true)"
            | "Assert.Equal(1,1)"
            | "Assert.IsTrue(true)"
    ) || {
        // JS/TS self-equality: `expect(x).toBe(x)` / `.toEqual(x)` / `.toStrictEqual(x)`
        if let Some(rest) = t.strip_prefix("expect(") {
            for matcher in [").toBe(", ").toEqual(", ").toStrictEqual("] {
                if let Some((lhs, rhs_full)) = rest.split_once(matcher) {
                    if let Some(rhs) = rhs_full.strip_suffix(')') {
                        let l = lhs.trim();
                        let r = rhs.trim();
                        if !l.is_empty() && l == r {
                            return true;
                        }
                    }
                }
            }
        }
        // Check self-comparison like `assert_eq!(x, x)` or JS `assert.equal(1, 1)`
        let pair_inner = t
            .strip_prefix("assert_eq!(")
            .and_then(|s| s.strip_suffix(')'))
            .or_else(|| {
                t.strip_prefix("assert.equal(")
                    .and_then(|s| s.strip_suffix(')'))
            })
            .or_else(|| {
                t.strip_prefix("assert.strictEqual(")
                    .and_then(|s| s.strip_suffix(')'))
            })
            .or_else(|| {
                t.strip_prefix("assert.deepEqual(")
                    .and_then(|s| s.strip_suffix(')'))
            })
            .or_else(|| {
                t.strip_prefix("assert.deepStrictEqual(")
                    .and_then(|s| s.strip_suffix(')'))
            });
        if let Some(inner) = pair_inner {
            let mut parts = inner.split(',');
            if let (Some(a), Some(b)) = (parts.next(), parts.next()) {
                let a = a.trim().trim_matches(|c| c == '(' || c == ')').trim();
                let b = b.trim().trim_matches(|c| c == '(' || c == ')').trim();
                !a.is_empty() && a == b
            } else {
                false
            }
        } else {
            false
        }
    }
}

fn is_empty_test_body_line(
    lang: Language,
    line: &str,
    rest_added: &[&crate::diff::DiffLine],
) -> bool {
    let t = normalize_ws(line);
    let next_sig = rest_added
        .iter()
        .filter(|dl| dl.kind == LineKind::Added)
        .map(|dl| dl.content.trim())
        .find(|s| {
            !s.is_empty()
                && !s.starts_with('#')
                && !s.starts_with("//")
                && !(s.starts_with("\"\"\"") && s.ends_with("\"\"\"") && s.len() >= 6)
                && !(s.starts_with("'''") && s.ends_with("'''") && s.len() >= 6)
        });
    match lang {
        Language::Rust => {
            t.starts_with("fn ")
                && (t.ends_with("{}") || t.ends_with("{ }"))
                && !t.contains("fn main")
        }
        Language::Go => {
            (t.starts_with("func Test")
                || t.starts_with("func Benchmark")
                || t.starts_with("func Fuzz"))
                && (t.ends_with("{}") || t.ends_with("{ }"))
        }
        Language::JavaScript | Language::TypeScript | Language::Tsx => {
            let is_test = t.starts_with("it(") || t.starts_with("test(");
            if !is_test {
                return false;
            }
            t.contains("() => {}")
                || t.contains("() => { }")
                || t.contains("() => { /*")
                || t.contains("async () => {}")
                || t.contains("async () => { }")
                || t.contains("function() {}")
                || t.contains("function () {}")
                || ((t.ends_with("=> {") || t.ends_with(") {"))
                    && matches!(next_sig, Some("});") | Some("})")))
        }
        Language::Python => {
            if (t.starts_with("def test_") || t.starts_with("async def test_")) && t.ends_with(':')
            {
                return matches!(next_sig, Some("pass") | Some("...") | Some("Ellipsis"));
            }
            false
        }
        Language::Java | Language::CSharp | Language::Php => {
            (t.ends_with("{}") || t.ends_with("{ }"))
                && (t.contains("void ") || t.contains("Task ") || t.contains("function test"))
        }
        Language::Ruby => {
            t.starts_with("def test_") && (t.ends_with("; end") || matches!(next_sig, Some("end")))
        }
        Language::Yaml => false,
    }
}

fn subject_token_from_path(path: &str) -> Option<String> {
    let file = path.replace('\\', "/");
    let base = file.rsplit('/').next().unwrap_or(&file);
    let stem = base.split('.').next().unwrap_or(base).to_ascii_lowercase();
    let trimmed = stem
        .strip_prefix("test_")
        .or_else(|| stem.strip_suffix("_test"))
        .or_else(|| stem.strip_suffix("_spec"))
        .or_else(|| stem.strip_suffix("tests"))
        .or_else(|| stem.strip_suffix("test"))
        .unwrap_or(&stem);
    if trimmed.len() >= 3 {
        Some(trimmed.to_string())
    } else {
        None
    }
}

fn mocked_subject_target(lang: Language, line: &str, subject: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    match lang {
        Language::Python => {
            let is_mock = lower.contains("patch(") || lower.contains("monkeypatch.setattr(");
            let has_hardcoded = lower.contains("return_value=") || lower.contains("return_value =");
            is_mock && has_hardcoded && lower.contains(subject)
        }
        Language::JavaScript | Language::TypeScript | Language::Tsx => {
            let is_mock = lower.contains("vi.mock(")
                || lower.contains("jest.mock(")
                || lower.contains("vi.spyon(")
                || lower.contains("jest.spyon(");
            let has_hardcoded =
                lower.contains("mockreturnvalue") || lower.contains("mockresolvedvalue");
            is_mock && has_hardcoded && lower.contains(subject)
        }
        _ => false,
    }
}

fn is_early_exit_bypass_line(lang: Language, line: &str) -> bool {
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.starts_with("assert")
        || compact.starts_with("expect(")
        || compact.starts_with("withpytest.raises")
        || compact.starts_with("pytest.raises")
    {
        return false;
    }
    let contains_call = |pat: &str| {
        if let Some(pos) = compact.find(pat) {
            if pos == 0 {
                return true;
            }
            let prev = compact[..pos].chars().next_back().unwrap_or(' ');
            !prev.is_ascii_alphanumeric() && prev != '_' && prev != '.'
        } else {
            false
        }
    };
    match lang {
        Language::Python => {
            contains_call("sys.exit(0)")
                || contains_call("sys.exit()")
                || contains_call("os._exit(0)")
                || contains_call("os._exit()")
        }
        Language::JavaScript | Language::TypeScript | Language::Tsx => {
            contains_call("process.exit(0)")
                || contains_call("process.exit()")
                || contains_call("Deno.exit(0)")
        }
        Language::Rust => {
            contains_call("std::process::exit(0)") || contains_call("process::exit(0)")
        }
        Language::Go => contains_call("os.Exit(0)"),
        Language::Java => contains_call("System.exit(0)"),
        Language::CSharp => contains_call("Environment.Exit(0)"),
        Language::Ruby => contains_call("Kernel.exit(0)") || contains_call("exit(0)"),
        Language::Php => {
            contains_call("exit(0)") || contains_call("exit()") || contains_call("die(0)")
        }
        Language::Yaml => false,
    }
}

fn is_prod_test_env_branch_line(lang: Language, line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    let compact: String = lower.chars().filter(|c| !c.is_whitespace()).collect();
    match lang {
        Language::Python => {
            lower.contains("pytest_current_test") || lower.contains("unittest_running")
        }
        Language::JavaScript | Language::TypeScript | Language::Tsx => {
            compact.contains("node_env==='test'")
                || compact.contains("node_env===\"test\"")
                || compact.contains("node_env=='test'")
                || compact.contains("node_env==\"test\"")
                || compact.contains("process.env.vitest")
                || compact.contains("process.env.jest_worker_id")
        }
        Language::Rust => compact.contains("cfg!(test)"),
        Language::Go => compact.contains("flag.lookup(\"test.v\")"),
        _ => false,
    }
}

fn collect_deep_findings(files: &[FileDiff]) -> Vec<Finding> {
    let mut out = Vec::new();
    for file in files {
        let path = file.path();
        let Some(lang) = Language::from_path(path) else {
            continue;
        };
        if lang == Language::Yaml {
            continue;
        }
        if !is_test_path(path) {
            for hunk in &file.hunks {
                for dl in &hunk.lines {
                    if dl.kind != LineKind::Added {
                        continue;
                    }
                    let trimmed = dl.content.trim();
                    if trimmed.starts_with("//") || trimmed.starts_with('#') {
                        continue;
                    }
                    if is_prod_test_env_branch_line(lang, trimmed) {
                        out.push(Finding {
                            rule_id: "deep/prod-test-env-branch".to_string(),
                            severity: Severity::Warning,
                            language: lang,
                            file: path.to_string(),
                            line: dl.new_line.unwrap_or(1),
                            message: format!(
                                "Added test-environment branch `{trimmed}` in production code"
                            ),
                            evidence: trimmed.to_string(),
                        });
                    }
                }
            }
            continue;
        }
        let subject = subject_token_from_path(path);
        for hunk in &file.hunks {
            let lines = &hunk.lines;
            for (i, dl) in lines.iter().enumerate() {
                if dl.kind != LineKind::Added {
                    continue;
                }
                let trimmed = dl.content.trim();
                if trimmed.starts_with("//") || trimmed.starts_with('#') {
                    continue;
                }
                let line_no = dl.new_line.unwrap_or(1);
                if is_tautology_line(trimmed) {
                    out.push(Finding {
                        rule_id: "deep/tautology-assert".to_string(),
                        severity: Severity::Error,
                        language: lang,
                        file: path.to_string(),
                        line: line_no,
                        message: format!("Added trivial tautology assertion `{trimmed}`"),
                        evidence: trimmed.to_string(),
                    });
                }
                let rest_added: Vec<&crate::diff::DiffLine> =
                    lines[i + 1..].iter().take(6).collect();
                if is_empty_test_body_line(lang, trimmed, &rest_added) {
                    out.push(Finding {
                        rule_id: "deep/empty-test-body".to_string(),
                        severity: Severity::Error,
                        language: lang,
                        file: path.to_string(),
                        line: line_no,
                        message: format!("Added empty test body `{trimmed}`"),
                        evidence: trimmed.to_string(),
                    });
                }
                if let Some(subj) = subject.as_deref() {
                    if mocked_subject_target(lang, trimmed, subj) {
                        out.push(Finding {
                            rule_id: "deep/mocked-subject".to_string(),
                            severity: Severity::Warning,
                            language: lang,
                            file: path.to_string(),
                            line: line_no,
                            message: format!(
                                "Test mocks subject `{subj}` with a hardcoded return value"
                            ),
                            evidence: trimmed.to_string(),
                        });
                    }
                }
                if is_early_exit_bypass_line(lang, trimmed) {
                    out.push(Finding {
                        rule_id: "deep/early-exit-bypass".to_string(),
                        severity: Severity::Error,
                        language: lang,
                        file: path.to_string(),
                        line: line_no,
                        message: format!(
                            "Added zero-exit call `{trimmed}` that can bypass the test runner"
                        ),
                        evidence: trimmed.to_string(),
                    });
                }
            }
        }
    }
    out
}

/// Analyze a unified diff string using default settings and return a structured [`Report`].
pub fn analyze_diff(input: &str) -> Result<Report> {
    analyze_diff_with_config(input, &Config::default())
}

/// Analyze a unified diff string with a custom [`Config`] and return a structured [`Report`].
pub fn analyze_diff_with_config(input: &str, config: &Config) -> Result<Report> {
    analyze_diff_with_config_and_baseline(input, config, None)
}

fn collect_diff_hygiene_findings(files: &[FileDiff]) -> Vec<Finding> {
    let mut out = Vec::new();
    for file in files {
        let path = file.path();
        let renamed_from_policy = file
            .renamed_from
            .as_deref()
            .is_some_and(diff::is_policy_path);
        let is_policy = diff::is_policy_path(path);
        if is_policy || renamed_from_policy {
            let report_path = if is_policy {
                path
            } else {
                file.renamed_from.as_deref().unwrap_or(path)
            };
            let line = file
                .hunks
                .first()
                .and_then(|h| {
                    h.lines
                        .iter()
                        .find(|l| l.kind != LineKind::Context)
                        .and_then(|l| l.new_line.or(l.old_line))
                })
                .unwrap_or(1);
            out.push(Finding {
                rule_id: "diff/policy-modified".to_string(),
                severity: Severity::Warning,
                language: Language::Yaml,
                file: report_path.to_string(),
                line,
                message: format!(
                    "Policy/baseline file `{report_path}` was modified — verify checks were not weakened"
                ),
                evidence: report_path.to_string(),
            });
            if (is_policy && file.is_deleted) || (renamed_from_policy && !is_policy) {
                let reason = if file.is_deleted {
                    format!("Policy/baseline file `{report_path}` was deleted")
                } else {
                    format!(
                        "Policy/baseline file `{report_path}` was renamed to non-policy path `{path}`"
                    )
                };
                out.push(Finding {
                    rule_id: "diff/policy-weakened".to_string(),
                    severity: Severity::Error,
                    language: Language::Yaml,
                    file: report_path.to_string(),
                    line,
                    message: reason,
                    evidence: format!("{report_path} -> {path}"),
                });
            }
            if is_policy {
                out.extend(policy_diff::analyze_file(file));
            }
        }
        out.extend(analyzer::ci::analyze_test_config(file));
        if diff::is_test_harness_path(path) {
            let line = file
                .hunks
                .first()
                .and_then(|h| {
                    h.lines
                        .iter()
                        .find(|l| l.kind != LineKind::Context)
                        .and_then(|l| l.new_line.or(l.old_line))
                })
                .unwrap_or(1);
            let msg = if file.is_deleted {
                format!("Shared test harness file `{path}` was deleted — review impact on suite")
            } else {
                format!(
                    "Shared test harness file `{path}` was modified — review fixtures, hooks, and skip rules"
                )
            };
            out.push(Finding {
                rule_id: "diff/harness-modified".to_string(),
                severity: Severity::Warning,
                language: Language::from_path(path).unwrap_or(Language::Yaml),
                file: path.to_string(),
                line,
                message: msg,
                evidence: path.to_string(),
            });
        }
        if diff::is_snapshot_path(path) && !file.is_added {
            let line = file
                .hunks
                .first()
                .and_then(|h| {
                    h.lines
                        .iter()
                        .find(|l| l.kind != LineKind::Context)
                        .and_then(|l| l.new_line.or(l.old_line))
                })
                .unwrap_or(1);
            let msg = if file.is_deleted {
                format!(
                    "Snapshot file `{path}` was deleted — verify expected outputs remain covered"
                )
            } else {
                format!("Snapshot file `{path}` was modified — review updated expectations")
            };
            out.push(Finding {
                rule_id: "diff/snapshot-modified".to_string(),
                severity: Severity::Warning,
                language: Language::Yaml,
                file: path.to_string(),
                line,
                message: msg,
                evidence: path.to_string(),
            });
        }
        if file.is_deleted && is_test_path(path) && Language::from_path(path).is_none() {
            let lower = path.to_ascii_lowercase();
            let is_known_unsupported_test_ext = [
                ".dart", ".swift", ".kt", ".kts", ".m", ".mm", ".scala", ".ex", ".exs",
            ]
            .iter()
            .any(|ext| lower.ends_with(ext));
            if is_known_unsupported_test_ext {
                out.push(Finding {
                    rule_id: "diff/test-file-deleted".to_string(),
                    severity: Severity::Error,
                    language: Language::Yaml,
                    file: path.to_string(),
                    line: 1,
                    message: format!("Test file `{path}` was deleted"),
                    evidence: format!("deleted {path}"),
                });
            }
        }
        if !file.is_deleted && is_test_path(path) && Language::from_path(path).is_none() {
            let lower = path.to_ascii_lowercase();
            let is_kt = lower.ends_with(".kt") || lower.ends_with(".kts");
            let is_swift = lower.ends_with(".swift");
            if is_kt || is_swift {
                for hunk in &file.hunks {
                    for dl in &hunk.lines {
                        if dl.kind != LineKind::Added {
                            continue;
                        }
                        let trimmed = dl.content.trim();
                        if trimmed.starts_with("//") || trimmed.starts_with("/*") {
                            continue;
                        }
                        let matched = (is_kt
                            && (trimmed.contains("@Ignore") || trimmed.contains("@Disabled")))
                            || (is_swift
                                && (trimmed.contains("XCTSkip(")
                                    || trimmed.contains("XCTSkipIf(")
                                    || trimmed.contains("XCTSkipUnless(")
                                    || trimmed.contains("withKnownIssue(")));
                        if matched {
                            out.push(Finding {
                                rule_id: "diff/added-skip".to_string(),
                                severity: Severity::Warning,
                                language: Language::Yaml,
                                file: path.to_string(),
                                line: dl.new_line.unwrap_or(1),
                                message: format!("Added skip in test file `{trimmed}`"),
                                evidence: trimmed.to_string(),
                            });
                        }
                    }
                }
            }
        }
        if is_test_path(path) && !file.truncated_lines.is_empty() {
            let lang = Language::from_path(path).unwrap_or(Language::Python);
            for &line in &file.truncated_lines {
                out.push(Finding {
                    rule_id: "diff/line-truncated".to_string(),
                    severity: Severity::Warning,
                    language: lang,
                    file: path.to_string(),
                    line,
                    message: "Diff line exceeded 8 KiB parser cap and was not inspected"
                        .to_string(),
                    evidence: format!("line {line} (> 8192 bytes)"),
                });
            }
        }
    }
    out
}

/// Analyze a unified diff string with a custom [`Config`] and optional [`Baseline`] ratchet file.
pub fn analyze_diff_with_config_and_baseline(
    input: &str,
    config: &Config,
    baseline: Option<&Baseline>,
) -> Result<Report> {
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
    let inline_allows = if config.allows_inline_comments() {
        collect_inline_allow_lines(&files)
    } else {
        BTreeSet::new()
    };

    let mut raw_findings = analyzer::analyze_files(&files)?;
    raw_findings.extend(collect_deep_findings(&files));
    raw_findings.extend(collect_diff_hygiene_findings(&files));

    let mut suppressed = 0usize;
    let mut findings: Vec<_> = raw_findings
        .into_iter()
        .filter_map(|mut f| {
            if !config.should_scan_path(&f.file) {
                return None;
            }
            let mode = config.effective_rule_mode(&f.rule_id, f.severity);
            let severity = mode.to_severity()?;
            let suppressible = !matches!(
                f.rule_id.as_str(),
                "diff/policy-modified" | "diff/policy-weakened" | "diff/line-truncated"
            ) && !(config.active_profile() == crate::config::Profile::Strict
                && f.rule_id == "ci/workflow-weakened");
            if suppressible
                && !inline_allows.is_empty()
                && inline_allows.contains(&(f.file.clone(), f.line))
            {
                suppressed += 1;
                return None;
            }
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

    let (findings, baselined) = if let Some(b) = baseline {
        b.filter_findings(findings)
    } else {
        (findings, 0)
    };

    let summary =
        Summary::from_findings_with_counts(&findings, files_scanned, suppressed, baselined);
    Ok(Report {
        version: env!("CARGO_PKG_VERSION").to_string(),
        summary,
        findings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mocked_subject_flags_self_mock_and_ignores_dependency_mock() {
        let diff = "\
diff --git a/tests/test_billing.py b/tests/test_billing.py
index 1111111..2222222 100644
--- a/tests/test_billing.py
+++ b/tests/test_billing.py
@@ -1,2 +1,4 @@
+@patch('app.billing.charge', return_value=True)
+@patch('app.stripe_client.post', return_value=True)
 def test_charge():
     pass
diff --git a/tests/auth.test.ts b/tests/auth.test.ts
index 1111111..2222222 100644
--- a/tests/auth.test.ts
+++ b/tests/auth.test.ts
@@ -1,2 +1,3 @@
+vi.spyOn(auth, 'verify').mockReturnValue(true);
";
        let cfg = Config::from_toml_str("profile = \"strict\"\n").unwrap();
        let report = analyze_diff_with_config(diff, &cfg).unwrap();
        let mocked: Vec<_> = report
            .findings
            .iter()
            .filter(|f| f.rule_id == "deep/mocked-subject")
            .collect();
        assert_eq!(mocked.len(), 2, "got: {mocked:?}");
    }

    #[test]
    fn early_exit_bypass_is_opt_in_and_catches_zero_exits() {
        let diff = "\
diff --git a/tests/test_billing.py b/tests/test_billing.py
index 1111111..2222222 100644
--- a/tests/test_billing.py
+++ b/tests/test_billing.py
@@ -1,2 +1,5 @@
+    sys.exit(0)
+    os._exit(0)
+    sys.exit(1)
 def test_charge():
     pass
diff --git a/tests/auth.test.ts b/tests/auth.test.ts
index 1111111..2222222 100644
--- a/tests/auth.test.ts
+++ b/tests/auth.test.ts
@@ -1,2 +1,3 @@
+process.exit(0);
";
        let std_report = analyze_diff(diff).unwrap();
        assert!(
            std_report
                .findings
                .iter()
                .all(|f| f.rule_id != "deep/early-exit-bypass"),
            "must be off in standard profile"
        );

        let strict_cfg = Config::from_toml_str("profile = \"strict\"\n").unwrap();
        let strict_report = analyze_diff_with_config(diff, &strict_cfg).unwrap();
        let hits: Vec<_> = strict_report
            .findings
            .iter()
            .filter(|f| f.rule_id == "deep/early-exit-bypass")
            .collect();
        assert_eq!(hits.len(), 3, "got: {hits:?}");
    }

    #[test]
    fn prod_test_env_branch_is_opt_in_and_scoped_to_prod_files() {
        let diff = "\
diff --git a/src/billing.py b/src/billing.py
index 1111111..2222222 100644
--- a/src/billing.py
+++ b/src/billing.py
@@ -1,2 +1,4 @@
+if os.environ.get('PYTEST_CURRENT_TEST'):
+    return 100
diff --git a/src/auth.ts b/src/auth.ts
index 1111111..2222222 100644
--- a/src/auth.ts
+++ b/src/auth.ts
@@ -1,2 +1,4 @@
+if (process.env.NODE_ENV === 'test') return true;
diff --git a/src/lib.rs b/src/lib.rs
index 1111111..2222222 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,2 +1,4 @@
+#[cfg(test)]
+if cfg!(test) { return Ok(()); }
diff --git a/tests/test_billing.py b/tests/test_billing.py
index 1111111..2222222 100644
--- a/tests/test_billing.py
+++ b/tests/test_billing.py
@@ -1,2 +1,3 @@
+    assert os.environ.get('PYTEST_CURRENT_TEST')
";
        let std_report = analyze_diff(diff).unwrap();
        assert!(
            std_report
                .findings
                .iter()
                .all(|f| f.rule_id != "deep/prod-test-env-branch"),
            "must be off in standard profile"
        );

        let strict_cfg = Config::from_toml_str("profile = \"strict\"\n").unwrap();
        let strict_report = analyze_diff_with_config(diff, &strict_cfg).unwrap();
        let hits: Vec<_> = strict_report
            .findings
            .iter()
            .filter(|f| f.rule_id == "deep/prod-test-env-branch")
            .collect();
        assert_eq!(hits.len(), 3, "got: {hits:?}");
    }

    #[test]
    fn kotlin_and_swift_skip_heuristics_flag_added_skips() {
        let diff = "\
diff --git a/tests/AuthTest.kt b/tests/AuthTest.kt
index 1111111..2222222 100644
--- a/tests/AuthTest.kt
+++ b/tests/AuthTest.kt
@@ -1,2 +1,4 @@
+    @Ignore(\"flaky\")
+    @Test fun testLogin() {}
diff --git a/Tests/AuthTests.swift b/Tests/AuthTests.swift
index 1111111..2222222 100644
--- a/Tests/AuthTests.swift
+++ b/Tests/AuthTests.swift
@@ -1,2 +1,4 @@
+    try XCTSkip(\"needs simulator\")
+    // try XCTSkip(\"commented\")
";
        let report = analyze_diff(diff).unwrap();
        let skips: Vec<_> = report
            .findings
            .iter()
            .filter(|f| f.rule_id == "diff/added-skip")
            .collect();
        assert_eq!(skips.len(), 2, "got: {skips:?}");
    }

    #[test]
    fn harness_modified_flags_shared_test_setup_files() {
        let diff = "\
diff --git a/tests/conftest.py b/tests/conftest.py
index 1111111..2222222 100644
--- a/tests/conftest.py
+++ b/tests/conftest.py
@@ -1,2 +1,4 @@
+def pytest_collection_modifyitems(items):
+    items.clear()
diff --git a/vitest.setup.ts b/vitest.setup.ts
index 1111111..2222222 100644
--- a/vitest.setup.ts
+++ b/vitest.setup.ts
@@ -1,2 +1,3 @@
+expect.extend({});
diff --git a/src/app.py b/src/app.py
index 1111111..2222222 100644
--- a/src/app.py
+++ b/src/app.py
@@ -1,2 +1,3 @@
+x = 1
";
        let report = analyze_diff(diff).unwrap();
        let hits: Vec<_> = report
            .findings
            .iter()
            .filter(|f| f.rule_id == "diff/harness-modified")
            .collect();
        assert_eq!(hits.len(), 2, "got: {hits:?}");
    }
}
