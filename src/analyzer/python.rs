use anyhow::{Context, Result};
use tree_sitter::{Node, Parser};

use crate::analyzer::{
    build_hunk_side, cancel_unchanged, file_contains_any, is_test_path, normalize_ws,
    touches_changed, FileAnalysis,
};
use crate::diff::{FileDiff, LineKind};
use crate::model::{Finding, Language, Severity};

#[derive(Debug, Clone)]
struct PyItem {
    line: usize,
    evidence: String,
    key: String,
}

#[derive(Debug, Clone)]
struct PyAssert {
    is_strong: bool,
    line: usize,
    evidence: String,
    norm: String,
}

fn new_parser() -> Result<Parser> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
        .context("failed to load Python tree-sitter grammar")?;
    Ok(parser)
}

fn is_conditional_skip_decorator(text: &str) -> bool {
    let norm = text.trim().trim_start_matches('@');
    let callee = norm.split('(').next().unwrap_or(norm).trim();
    matches!(
        callee,
        "pytest.mark.skipif"
            | "pytest.mark.xfail"
            | "unittest.skipIf"
            | "unittest.skipUnless"
            | "mark.skipif"
            | "skipIf"
            | "skipUnless"
    ) || callee.ends_with(".skipif")
        || callee.ends_with(".skipIf")
        || callee.ends_with(".skipUnless")
        || callee.ends_with(".xfail")
}

fn is_skip_decorator(text: &str) -> bool {
    let norm = text.trim().trim_start_matches('@');
    let callee = norm.split('(').next().unwrap_or(norm).trim();
    matches!(
        callee,
        "pytest.mark.skip"
            | "pytest.mark.skipif"
            | "pytest.mark.xfail"
            | "unittest.skip"
            | "unittest.skipIf"
            | "unittest.skipUnless"
            | "mark.skip"
            | "mark.skipif"
            | "skip"
            | "skipIf"
            | "skipUnless"
    ) || callee.ends_with(".skip")
        || callee.ends_with(".skipif")
        || callee.ends_with(".skipIf")
        || callee.ends_with(".skipUnless")
        || callee.ends_with(".xfail")
}

fn is_skip_call(callee: &str) -> bool {
    matches!(
        callee,
        "pytest.skip" | "unittest.skip" | "self.skipTest" | "skipTest"
    )
}

fn is_suppression_comment(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("type: ignore") || lower.contains("type:ignore") {
        Some("# type: ignore")
    } else if lower.contains("noqa") {
        Some("# noqa")
    } else {
        None
    }
}

fn py_comparison_key(norm: &str) -> Option<(String, &'static str)> {
    let body = norm.strip_prefix("assert ")?;
    for op in ["==", "!="] {
        if let Some((lhs, _)) = body.split_once(op) {
            return Some((lhs.trim().to_string(), op));
        }
    }
    None
}

fn is_strong_python_assert(node: Node<'_>, src: &[u8]) -> bool {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "comparison_operator" {
            return true;
        }
        if child.kind() == "call" {
            if let Some(func) = child.child_by_field_name("function") {
                if let Ok(name) = func.utf8_text(src) {
                    if matches!(name.trim(), "isinstance" | "issubclass" | "hasattr") {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn extract_side_items(
    parser: &mut Parser,
    snippet: &str,
    line_map: &[(usize, bool)],
    tests: &mut Vec<PyItem>,
    skips: &mut Vec<PyItem>,
    suppressions: &mut Vec<PyItem>,
    asserts: &mut Vec<PyAssert>,
) {
    if snippet.trim().is_empty() {
        return;
    }

    // If a snippet ends with a `def ...:` or decorator with no body, append a dummy pass.
    let mut padded = snippet.to_string();
    let last_non_empty = snippet.lines().rev().find(|l| !l.trim().is_empty());
    if let Some(last) = last_non_empty {
        if last.trim().starts_with('@') {
            padded.push_str("def __tw_dummy__():\n    pass\n");
        } else if last.trim().ends_with(':') {
            padded.push_str("    pass\n");
        }
    }

    let Some(tree) = parser.parse(&padded, None) else {
        return;
    };

    let src = padded.as_bytes();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        let start_row = node.start_position().row;
        let end_row = node.end_position().row;
        match node.kind() {
            "string" | "string_content" => continue,
            "comment" => {
                if let Some(line_no) = touches_changed(start_row, end_row, line_map, 0) {
                    if let Ok(text) = node.utf8_text(src) {
                        if let Some(label) = is_suppression_comment(text) {
                            suppressions.push(PyItem {
                                line: line_no,
                                evidence: text.trim().to_string(),
                                key: format!("{label}:{}", normalize_ws(text)),
                            });
                        }
                    }
                }
                continue;
            }
            "decorator" => {
                if let Some(line_no) = touches_changed(start_row, end_row, line_map, 0) {
                    if let Ok(text) = node.utf8_text(src) {
                        if is_skip_decorator(text) {
                            let norm = normalize_ws(text);
                            skips.push(PyItem {
                                line: line_no,
                                evidence: norm.clone(),
                                key: norm,
                            });
                        }
                    }
                }
                continue;
            }
            "call" => {
                if let Some(func) = node.child_by_field_name("function") {
                    if let Ok(callee) = func.utf8_text(src) {
                        let callee = callee.trim();
                        if is_skip_call(callee) {
                            if let Some(line_no) = touches_changed(start_row, end_row, line_map, 0)
                            {
                                if let Ok(text) = node.utf8_text(src) {
                                    let norm = normalize_ws(text);
                                    skips.push(PyItem {
                                        line: line_no,
                                        evidence: norm.clone(),
                                        key: norm,
                                    });
                                }
                            }
                            continue;
                        }
                    }
                }
            }
            "function_definition" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    if let Ok(name) = name_node.utf8_text(src) {
                        if name.starts_with("test_") && name != "__tw_dummy__" {
                            if let Some(line_no) = touches_changed(
                                name_node.start_position().row,
                                name_node.end_position().row,
                                line_map,
                                0,
                            ) {
                                let header = snippet
                                    .lines()
                                    .nth(name_node.start_position().row)
                                    .unwrap_or(name)
                                    .trim();
                                tests.push(PyItem {
                                    line: line_no,
                                    evidence: header.to_string(),
                                    key: name.to_string(),
                                });
                            }
                        }
                    }
                }
            }
            "assert_statement" => {
                if let Some(line_no) = touches_changed(start_row, end_row, line_map, 0) {
                    if let Ok(text) = node.utf8_text(src) {
                        let norm = normalize_ws(text);
                        asserts.push(PyAssert {
                            is_strong: is_strong_python_assert(node, src),
                            line: line_no,
                            evidence: norm.clone(),
                            norm,
                        });
                    }
                }
                continue;
            }
            _ => {}
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            stack.push(child);
        }
    }
}

pub fn analyze(file: &FileDiff) -> Result<FileAnalysis> {
    let mut parser = new_parser()?;
    let path = file.path().to_string();
    let in_test_file = is_test_path(&path);
    let in_test_scope = in_test_file
        || file_contains_any(file, |line| {
            line.contains("def test_")
                || line.contains("import pytest")
                || line.contains("import unittest")
        });

    let mut findings = Vec::new();
    let mut rem_tests = Vec::new();
    let mut add_tests = Vec::new();
    let mut rem_skips = Vec::new();
    let mut add_skips = Vec::new();
    let mut rem_supps = Vec::new();
    let mut add_supps = Vec::new();
    let mut all_rem_asserts = Vec::new();
    let mut all_add_asserts = Vec::new();

    for hunk in &file.hunks {
        let (old_src, old_map) = build_hunk_side(&hunk.lines, LineKind::Removed, true);
        let (new_src, new_map) = build_hunk_side(&hunk.lines, LineKind::Added, true);

        extract_side_items(
            &mut parser,
            &old_src,
            &old_map,
            &mut rem_tests,
            &mut rem_skips,
            &mut rem_supps,
            &mut all_rem_asserts,
        );
        extract_side_items(
            &mut parser,
            &new_src,
            &new_map,
            &mut add_tests,
            &mut add_skips,
            &mut add_supps,
            &mut all_add_asserts,
        );
    }

    let (rem_left, add_left) =
        cancel_unchanged(all_rem_asserts, all_add_asserts, |a| a.norm.clone());
    let mut strong_added_keys: Vec<(String, &'static str)> = add_left
        .iter()
        .filter(|a| a.is_strong)
        .filter_map(|a| py_comparison_key(&a.norm))
        .collect();
    let out_added_asserts: Vec<String> = add_left
        .iter()
        .filter(|a| a.is_strong)
        .map(|a| a.norm.clone())
        .collect();
    let mut weak_added: Vec<PyAssert> = add_left.into_iter().filter(|a| !a.is_strong).collect();
    let mut out_removed_asserts = Vec::new();

    for rem in rem_left {
        if !rem.is_strong {
            continue;
        }
        // Updating an expected value (`assert add(2, 2) == 5` -> `assert add(2, 2) == 4`)
        // keeps the same subject and equality operator, so it is not a weakening.
        if let Some(key) = py_comparison_key(&rem.norm) {
            if let Some(pos) = strong_added_keys.iter().position(|k| k == &key) {
                strong_added_keys.swap_remove(pos);
                continue;
            }
        }
        if let Some(weak) = weak_added.pop() {
            findings.push(Finding {
                rule_id: "python/assertion-weakened".to_string(),
                severity: Severity::Error,
                language: Language::Python,
                file: path.clone(),
                line: weak.line,
                message: format!(
                    "Assertion weakened from `{}` to `{}`",
                    rem.evidence, weak.evidence
                ),
                evidence: format!("- {}  + {}", rem.evidence, weak.evidence),
            });
        } else if in_test_file {
            out_removed_asserts.push((
                rem.norm.clone(),
                Finding {
                    rule_id: "python/assertion-weakened".to_string(),
                    severity: Severity::Error,
                    language: Language::Python,
                    file: path.clone(),
                    line: rem.line,
                    message: format!("Assertion removed: `{}`", rem.evidence),
                    evidence: rem.evidence,
                },
            ));
        }
    }

    let (del_tests, add_tests_left) = cancel_unchanged(rem_tests, add_tests, |i| i.key.clone());
    let out_removed_tests = del_tests
        .into_iter()
        .map(|item| {
            let key = item.key.clone();
            let finding = Finding {
                rule_id: "python/deleted-test".to_string(),
                severity: Severity::Error,
                language: Language::Python,
                file: path.clone(),
                line: item.line,
                message: format!("Deleted Python test function `{}`", item.key),
                evidence: item.evidence,
            };
            (key, finding)
        })
        .collect();
    let out_added_tests = add_tests_left.into_iter().map(|i| i.key).collect();

    let (_, new_skips) = cancel_unchanged(rem_skips, add_skips, |i| i.key.clone());
    for item in new_skips {
        let is_conditional = is_conditional_skip_decorator(&item.evidence);
        let (rule_id, severity, message) = if is_conditional {
            (
                "python/added-conditional-skip",
                Severity::Warning,
                format!("Added conditional skip `{}`", item.evidence),
            )
        } else {
            (
                "python/added-skip",
                Severity::Error,
                format!("Added skip `{}`", item.evidence),
            )
        };
        findings.push(Finding {
            rule_id: rule_id.to_string(),
            severity,
            language: Language::Python,
            file: path.clone(),
            line: item.line,
            message,
            evidence: item.evidence,
        });
    }

    if in_test_scope {
        let (_, new_supps) = cancel_unchanged(rem_supps, add_supps, |i| i.key.clone());
        for item in new_supps {
            findings.push(Finding {
                rule_id: "python/added-suppression".to_string(),
                severity: Severity::Warning,
                language: Language::Python,
                file: path.clone(),
                line: item.line,
                message: format!("Added suppression comment `{}`", item.evidence),
                evidence: item.evidence,
            });
        }
    }

    Ok(FileAnalysis {
        findings,
        removed_tests: out_removed_tests,
        added_tests: out_added_tests,
        removed_asserts: out_removed_asserts,
        added_asserts: out_added_asserts,
    })
}
