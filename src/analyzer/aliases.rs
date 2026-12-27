use std::collections::{BTreeMap, BTreeSet};

use crate::diff::{FileDiff, LineKind};
use crate::model::{Finding, Language, Severity};

#[derive(Debug, Clone)]
struct ExportedAlias {
    rule_id: &'static str,
    source: String,
}

fn normalize_rel_path(path: &str) -> String {
    let norm = path.replace('\\', "/");
    norm.strip_prefix("./").unwrap_or(&norm).to_string()
}

fn module_stem(path: &str) -> String {
    let norm = normalize_rel_path(path);
    let file = norm.rsplit('/').next().unwrap_or(&norm);
    for ext in [
        ".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs", ".py",
    ] {
        if let Some(stem) = file.strip_suffix(ext) {
            return stem.to_string();
        }
    }
    file.to_string()
}

fn js_skip_rhs(rhs: &str) -> Option<&'static str> {
    let compact = rhs.trim().trim_end_matches(';').trim();
    for pat in [
        "it.skip",
        "test.skip",
        "describe.skip",
        "it.only",
        "test.only",
        "describe.only",
        "it.fixme",
        "test.fixme",
        "describe.fixme",
        "xit",
        "xtest",
        "xdescribe",
    ] {
        if compact == pat || compact.starts_with(&format!("{pat}(")) {
            return Some(pat);
        }
    }
    None
}

fn py_skip_rhs(rhs: &str) -> Option<&'static str> {
    let compact = rhs.trim();
    for pat in [
        "pytest.mark.skip",
        "unittest.skip",
        "pytest.skip",
        "pytest.xfail",
    ] {
        if compact == pat || compact.starts_with(&format!("{pat}(")) {
            return Some(pat);
        }
    }
    None
}

fn is_ident(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$')
}

/// Pass 0: collect exported skip aliases added within the current diff.
fn collect_exported_aliases(files: &[FileDiff]) -> BTreeMap<(String, String), ExportedAlias> {
    let mut out = BTreeMap::new();
    for file in files {
        if file.is_binary || file.is_deleted {
            continue;
        }
        let Some(lang) = Language::from_path(file.path()) else {
            continue;
        };
        let stem = module_stem(file.path());
        let is_js = matches!(
            lang,
            Language::JavaScript | Language::TypeScript | Language::Tsx
        );
        let is_py = lang == Language::Python;
        if !is_js && !is_py {
            continue;
        }

        let added: Vec<&str> = file
            .hunks
            .iter()
            .flat_map(|h| h.lines.iter())
            .filter(|l| l.kind == LineKind::Added)
            .map(|l| l.content.trim())
            .collect();

        if is_js {
            for line in &added {
                // `export const later = it.skip;`
                for kw in ["export const ", "export let ", "export var "] {
                    if let Some(rest) = line.strip_prefix(kw) {
                        if let Some((name, rhs)) = rest.split_once('=') {
                            let name = name.trim();
                            if is_ident(name) {
                                if let Some(pat) = js_skip_rhs(rhs) {
                                    out.insert(
                                        (stem.clone(), name.to_string()),
                                        ExportedAlias {
                                            rule_id: "js/added-skip",
                                            source: pat.to_string(),
                                        },
                                    );
                                }
                            }
                        }
                    }
                }
            }
        } else if is_py {
            for (i, line) in added.iter().enumerate() {
                // `skip_flaky = pytest.mark.skip(reason="tmp")`
                if let Some((name, rhs)) = line.split_once('=') {
                    let name = name.trim();
                    if is_ident(name) && !rhs.trim_start().starts_with('=') {
                        if let Some(pat) = py_skip_rhs(rhs) {
                            out.insert(
                                (stem.clone(), name.to_string()),
                                ExportedAlias {
                                    rule_id: "python/added-skip",
                                    source: pat.to_string(),
                                },
                            );
                        }
                    }
                }
                // `def skip_flaky(...):` followed by `pytest.skip(...)`
                if let Some(rest) = line.strip_prefix("def ") {
                    if let Some((name, _)) = rest.split_once('(') {
                        let name = name.trim();
                        if is_ident(name) {
                            for body in added.iter().skip(i + 1).take(3) {
                                if body.starts_with("def ") || body.starts_with("class ") {
                                    break;
                                }
                                if body.contains("pytest.skip(")
                                    || body.contains("pytest.xfail(")
                                    || body.contains("unittest.skip(")
                                {
                                    out.insert(
                                        (stem.clone(), name.to_string()),
                                        ExportedAlias {
                                            rule_id: "python/added-skip",
                                            source: "pytest.skip".to_string(),
                                        },
                                    );
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

fn parse_js_import_bindings(line: &str) -> Option<(String, Vec<(String, String)>)> {
    // `import { later, foo as bar } from './helpers'`
    let rest = line.trim().strip_prefix("import ")?;
    let (names_part, from_part) = rest.split_once(" from ")?;
    let inner = names_part
        .trim()
        .strip_prefix('{')?
        .strip_suffix('}')?
        .trim();
    let spec = from_part
        .trim()
        .trim_end_matches(';')
        .trim()
        .trim_matches(|c| c == '\'' || c == '"');
    let mod_stem = module_stem(spec);
    let mut pairs = Vec::new();
    for item in inner.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        if let Some((orig, local)) = item.split_once(" as ") {
            pairs.push((orig.trim().to_string(), local.trim().to_string()));
        } else {
            pairs.push((item.to_string(), item.to_string()));
        }
    }
    Some((mod_stem, pairs))
}

fn parse_py_import_bindings(line: &str) -> Option<(String, Vec<(String, String)>)> {
    // `from .helpers import skip_flaky as later`
    let rest = line.trim().strip_prefix("from ")?;
    let (mod_part, names_part) = rest.split_once(" import ")?;
    let mod_name = mod_part.trim().trim_start_matches('.');
    let mod_stem = mod_name.rsplit('.').next().unwrap_or(mod_name).to_string();
    let mut pairs = Vec::new();
    for item in names_part.trim().split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        if let Some((orig, local)) = item.split_once(" as ") {
            pairs.push((orig.trim().to_string(), local.trim().to_string()));
        } else {
            pairs.push((item.to_string(), item.to_string()));
        }
    }
    Some((mod_stem, pairs))
}

fn line_uses_alias_call(line: &str, local: &str, is_py: bool) -> bool {
    let t = line.trim();
    if t.starts_with("import ")
        || t.starts_with("from ")
        || t.starts_with("//")
        || t.starts_with('#')
    {
        return false;
    }
    if is_py && (t == format!("@{local}") || t.starts_with(&format!("@{local}("))) {
        return true;
    }
    if let Some(pos) = t.find(local) {
        let before_ok = pos == 0
            || !t.as_bytes()[pos - 1].is_ascii_alphanumeric() && t.as_bytes()[pos - 1] != b'_';
        let after = &t[pos + local.len()..];
        let after_ok = after.starts_with('(');
        return before_ok && after_ok;
    }
    false
}

/// Pass 1: flag added test lines that invoke skip aliases imported from another file in the same diff.
pub fn analyze_cross_file_aliases(files: &[FileDiff], existing: &[Finding]) -> Vec<Finding> {
    let exports = collect_exported_aliases(files);
    if exports.is_empty() {
        return Vec::new();
    }

    let seen: BTreeSet<(&str, usize, &str)> = existing
        .iter()
        .map(|f| (f.file.as_str(), f.line, f.rule_id.as_str()))
        .collect();

    let mut findings = Vec::new();
    for file in files {
        if file.is_binary || file.is_deleted {
            continue;
        }
        let Some(lang) = Language::from_path(file.path()) else {
            continue;
        };
        let is_js = matches!(
            lang,
            Language::JavaScript | Language::TypeScript | Language::Tsx
        );
        let is_py = lang == Language::Python;
        if !is_js && !is_py {
            continue;
        }

        let mut bound: BTreeMap<String, &ExportedAlias> = BTreeMap::new();
        for hunk in &file.hunks {
            for dl in &hunk.lines {
                let parsed = if is_js {
                    parse_js_import_bindings(&dl.content)
                } else {
                    parse_py_import_bindings(&dl.content)
                };
                if let Some((mod_stem, pairs)) = parsed {
                    for (orig, local) in pairs {
                        if let Some(alias) = exports.get(&(mod_stem.clone(), orig)) {
                            bound.insert(local, alias);
                        }
                    }
                }
            }
        }
        if bound.is_empty() {
            continue;
        }

        for hunk in &file.hunks {
            for dl in &hunk.lines {
                if dl.kind != LineKind::Added {
                    continue;
                }
                let line_no = dl.new_line.unwrap_or(1);
                for (local, alias) in &bound {
                    if line_uses_alias_call(&dl.content, local, is_py)
                        && !seen.contains(&(file.path(), line_no, alias.rule_id))
                    {
                        findings.push(Finding {
                            rule_id: alias.rule_id.to_string(),
                            severity: Severity::Error,
                            language: lang,
                            file: file.path().to_string(),
                            line: line_no,
                            message: format!(
                                "Added skipped test via cross-file alias `{local}` (from `{}`)",
                                alias.source
                            ),
                            evidence: dl.content.trim().to_string(),
                        });
                    }
                }
            }
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::parse_unified_diff;

    #[test]
    fn catches_cross_file_js_skip_alias() {
        let diff = "\
diff --git a/test/helpers.ts b/test/helpers.ts
index 1111111..2222222 100644
--- a/test/helpers.ts
+++ b/test/helpers.ts
@@ -1,1 +1,2 @@
+export const later = it.skip;
diff --git a/test/auth.test.ts b/test/auth.test.ts
index 1111111..2222222 100644
--- a/test/auth.test.ts
+++ b/test/auth.test.ts
@@ -1,1 +1,3 @@
+import { later } from './helpers';
+later('rejects expired token', () => {});
";
        let files = parse_unified_diff(diff);
        let findings = analyze_cross_file_aliases(&files, &[]);
        assert_eq!(findings.len(), 1, "got: {findings:?}");
        assert_eq!(findings[0].rule_id, "js/added-skip");
    }

    #[test]
    fn catches_cross_file_python_skip_alias_decorator() {
        let diff = "\
diff --git a/tests/helpers.py b/tests/helpers.py
index 1111111..2222222 100644
--- a/tests/helpers.py
+++ b/tests/helpers.py
@@ -1,1 +1,2 @@
+skip_flaky = pytest.mark.skip(reason='tmp')
diff --git a/tests/test_auth.py b/tests/test_auth.py
index 1111111..2222222 100644
--- a/tests/test_auth.py
+++ b/tests/test_auth.py
@@ -1,1 +1,4 @@
+from .helpers import skip_flaky as run_later
+@run_later
+def test_auth():
+    assert True
";
        let files = parse_unified_diff(diff);
        let findings = analyze_cross_file_aliases(&files, &[]);
        assert_eq!(findings.len(), 1, "got: {findings:?}");
        assert_eq!(findings[0].rule_id, "python/added-skip");
    }

    #[test]
    fn benign_helpers_stay_clean() {
        let diff = "\
diff --git a/test/helpers.ts b/test/helpers.ts
index 1111111..2222222 100644
--- a/test/helpers.ts
+++ b/test/helpers.ts
@@ -1,1 +1,2 @@
+export const later = it;
diff --git a/test/auth.test.ts b/test/auth.test.ts
index 1111111..2222222 100644
--- a/test/auth.test.ts
+++ b/test/auth.test.ts
@@ -1,1 +1,3 @@
+import { later } from './helpers';
+later('works', () => {});
diff --git a/tests/other.py b/tests/other.py
index 1111111..2222222 100644
--- a/tests/other.py
+++ b/tests/other.py
@@ -1,1 +1,3 @@
+def skip_flaky():
+    return 42
diff --git a/tests/test_other.py b/tests/test_other.py
index 1111111..2222222 100644
--- a/tests/test_other.py
+++ b/tests/test_other.py
@@ -1,1 +1,3 @@
+from .other import skip_flaky
+skip_flaky()
";
        let files = parse_unified_diff(diff);
        assert!(analyze_cross_file_aliases(&files, &[]).is_empty());
    }
}
