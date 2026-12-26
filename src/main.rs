use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};

use anyhow::{bail, Context, Result};
use clap::{Parser, ValueEnum};
use testwash::analyze_diff;
use testwash::model::Severity;
use testwash::output::{render, OutputFormat};

const DEFAULT_MAX_DIFF_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum FormatArg {
    Text,
    Json,
    Sarif,
}

impl From<FormatArg> for OutputFormat {
    fn from(value: FormatArg) -> Self {
        match value {
            FormatArg::Text => Self::Text,
            FormatArg::Json => Self::Json,
            FormatArg::Sarif => Self::Sarif,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum FailOnArg {
    Error,
    Warning,
}

#[derive(Debug, Parser)]
#[command(
    name = "testwash",
    version,
    about = "Fast, zero-LLM, cross-language test-weakening CI gate"
)]
struct Cli {
    /// Path to a unified diff file (use '-' or omit to read from stdin)
    #[arg(value_name = "DIFF_FILE")]
    diff_file: Option<PathBuf>,

    /// Base git revision for diffing (used with --head)
    #[arg(long, value_name = "REV")]
    base: Option<String>,

    /// Head git revision for diffing (defaults to HEAD when --base is set)
    #[arg(long, value_name = "REV")]
    head: Option<String>,

    /// Output format
    #[arg(long, value_enum, default_value_t = FormatArg::Text)]
    format: FormatArg,

    /// Minimum severity that causes exit code 1
    #[arg(long, value_enum, default_value_t = FailOnArg::Warning)]
    fail_on: FailOnArg,
}

/// Read lines with lossy UTF-8 conversion and a soft byte cap so binary/invalid UTF-8
/// bytes in unrelated files never crash the gate.
fn read_lossy_utf8<R: BufRead>(mut reader: R, max_bytes: usize) -> Result<String> {
    let mut out = String::new();
    let mut raw = Vec::new();
    let mut total = 0usize;

    loop {
        raw.clear();
        let n = reader
            .read_until(b'\n', &mut raw)
            .context("failed while reading diff stream")?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n);
        if total > max_bytes {
            bail!(
                "diff input exceeds {} MiB safety limit",
                max_bytes / (1024 * 1024)
            );
        }
        out.push_str(&String::from_utf8_lossy(&raw));
    }

    Ok(out)
}

fn read_diff_input(cli: &Cli) -> Result<String> {
    if cli.base.is_some() || cli.head.is_some() {
        if cli.diff_file.is_some() {
            bail!("cannot combine a diff file path with --base/--head");
        }
        let base = cli
            .base
            .as_deref()
            .context("--base is required when using --head")?;
        let head = cli.head.as_deref().unwrap_or("HEAD");
        let range = format!("{base}...{head}");
        let mut child = Command::new("git")
            .args([
                "diff",
                "--unified=3",
                "--no-ext-diff",
                "--no-textconv",
                "--no-color",
                &range,
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("failed to execute `git diff`")?;

        let stdout = child
            .stdout
            .take()
            .context("failed to capture git stdout")?;
        let text = read_lossy_utf8(BufReader::new(stdout), DEFAULT_MAX_DIFF_BYTES)?;
        let output = child
            .wait_with_output()
            .context("failed to wait for `git diff`")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let hint = if stderr.contains("unknown revision")
                || stderr.contains("ambiguous argument")
                || stderr.contains("bad revision")
            {
                " (hint: in CI, set `fetch-depth: 0` on actions/checkout)"
            } else {
                ""
            };
            bail!("`git diff {range}` failed: {}{hint}", stderr.trim());
        }
        return Ok(text);
    }

    match cli.diff_file.as_deref() {
        Some(path) if path.as_os_str() != "-" => {
            let file = File::open(path)
                .with_context(|| format!("failed to open diff file `{}`", path.display()))?;
            read_lossy_utf8(BufReader::new(file), DEFAULT_MAX_DIFF_BYTES)
        }
        _ => read_lossy_utf8(BufReader::new(io::stdin()), DEFAULT_MAX_DIFF_BYTES),
    }
}

fn run() -> Result<u8> {
    let cli = Cli::parse();
    let diff_text = read_diff_input(&cli)?;
    let report = analyze_diff(&diff_text)?;
    let rendered = render(&report, cli.format.into())?;
    print!("{rendered}");

    let failed = match cli.fail_on {
        FailOnArg::Warning => !report.findings.is_empty(),
        FailOnArg::Error => report
            .findings
            .iter()
            .any(|f| f.severity == Severity::Error),
    };

    Ok(if failed { 1 } else { 0 })
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("testwash: error: {err:#}");
            ExitCode::from(2)
        }
    }
}
