use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

use crate::analyzer::normalize_ws;
use crate::model::Finding;

pub const BASELINE_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BaselineEntry {
    pub rule_id: String,
    pub file: String,
    pub evidence: String,
}

impl BaselineEntry {
    /// Build a line-number-independent key from a finding.
    pub fn from_finding(f: &Finding) -> Self {
        let file = f.file.replace('\\', "/");
        let file = file.strip_prefix("./").unwrap_or(&file).to_string();
        Self {
            rule_id: f.rule_id.clone(),
            file,
            evidence: normalize_ws(&f.evidence),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Baseline {
    pub version: u32,
    pub entries: Vec<BaselineEntry>,
}

impl Baseline {
    /// Build a deterministically sorted baseline from the given findings.
    pub fn from_findings(findings: &[Finding]) -> Self {
        let mut entries: Vec<BaselineEntry> =
            findings.iter().map(BaselineEntry::from_finding).collect();
        entries.sort();
        Self {
            version: BASELINE_FORMAT_VERSION,
            entries,
        }
    }

    /// Load and validate a baseline JSON file from disk.
    pub fn from_file(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("failed to read baseline file `{}`", path.display()))?;
        let baseline: Self = serde_json::from_str(&content)
            .with_context(|| format!("failed to parse baseline file `{}`", path.display()))?;
        if baseline.version != BASELINE_FORMAT_VERSION {
            bail!(
                "unsupported baseline version {} in `{}` (expected {})",
                baseline.version,
                path.display(),
                BASELINE_FORMAT_VERSION
            );
        }
        Ok(baseline)
    }

    /// Serialize to deterministic, pretty-printed JSON.
    pub fn to_json_pretty(&self) -> Result<String> {
        let mut sorted = self.clone();
        sorted.entries.sort();
        let mut out = serde_json::to_string_pretty(&sorted)?;
        out.push('\n');
        Ok(out)
    }

    /// Partition findings into `(active_findings, baselined_count)` using multiset matching
    /// so duplicate identical findings beyond the baselined count are still reported.
    pub fn filter_findings(&self, findings: Vec<Finding>) -> (Vec<Finding>, usize) {
        let mut remaining: BTreeMap<BaselineEntry, usize> = BTreeMap::new();
        for entry in &self.entries {
            *remaining.entry(entry.clone()).or_insert(0) += 1;
        }

        let mut active = Vec::with_capacity(findings.len());
        let mut baselined = 0usize;
        for f in findings {
            let key = BaselineEntry::from_finding(&f);
            if let Some(count) = remaining.get_mut(&key) {
                if *count > 0 {
                    *count -= 1;
                    baselined += 1;
                    continue;
                }
            }
            active.push(f);
        }
        (active, baselined)
    }
}
