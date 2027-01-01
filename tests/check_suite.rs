//! CLI integration tests for `--check` validation mode and diagnostics.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

fn mmdr() -> Command {
    Command::new(env!("CARGO_BIN_EXE_mmdr"))
}

fn run_check(args: &[&str], stdin: &str) -> Output {
    let mut child = mmdr()
        .arg("--check")
        .args(args)
        .arg("--input")
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn mmdr");
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(stdin.as_bytes())
        .expect("write stdin");
    child.wait_with_output().expect("wait mmdr")
}

fn stdout_str(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout utf-8")
}

fn stderr_str(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr utf-8")
}

fn temp_dir(name: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "mermaid-rs-check-{name}-{}-{nonce}",
        std::process::id()
    ))
}

#[test]
fn cli_check_valid_diagram_json_is_clean_and_exits_zero() {
    let output = run_check(&["--json"], "flowchart LR\n  A --> B\n  B --> C\n");
    assert!(output.status.success(), "stderr: {}", stderr_str(&output));
    let value: serde_json::Value =
        serde_json::from_str(&stdout_str(&output)).expect("valid json output");
    assert_eq!(value["valid"], true);
    assert_eq!(value["diagnostics"], serde_json::json!([]));
    assert!(stderr_str(&output).is_empty());
}

#[test]
fn cli_check_valid_diagram_text_emits_no_diagnostics() {
    let output = run_check(&[], "flowchart TD\n  A[One] --> B[Two]\n");
    assert!(output.status.success(), "stderr: {}", stderr_str(&output));
    assert_eq!(stdout_str(&output), "");
    assert!(stderr_str(&output).is_empty());
}

#[test]
fn cli_check_syntax_error_text_reports_line_and_column() {
    let output = run_check(&[], "flowchart LR\nA --> B\n--> C\n");
    assert!(
        !output.status.success(),
        "invalid diagram must exit non-zero"
    );
    let stdout = stdout_str(&output);
    assert!(
        stdout.contains(
            "3:1: error[unexpected-token]: unexpected token '-->'; expected node identifier"
        ),
        "unexpected stdout: {stdout:?}"
    );
    assert!(stderr_str(&output).is_empty());
}

#[test]
fn cli_check_syntax_error_json_reports_structured_diagnostic() {
    let output = run_check(&["--json"], "flowchart LR\nA --> B\n--> C\n");
    assert!(!output.status.success());
    let value: serde_json::Value =
        serde_json::from_str(&stdout_str(&output)).expect("valid json output");
    assert_eq!(value["valid"], false);
    let diagnostic = &value["diagnostics"][0];
    assert_eq!(diagnostic["severity"], "error");
    assert_eq!(diagnostic["code"], "unexpected-token");
    assert_eq!(diagnostic["line"], 3);
    assert_eq!(diagnostic["column"], 1);
    assert!(
        diagnostic["message"]
            .as_str()
            .expect("message string")
            .contains("unexpected token '-->'")
    );
}

#[test]
fn cli_check_invalid_directive_json_reports_line_and_column() {
    let output = run_check(
        &["--json"],
        "%%{init: {theme dark}}%%\nflowchart LR\nA --> B\n",
    );
    assert!(!output.status.success());
    let value: serde_json::Value =
        serde_json::from_str(&stdout_str(&output)).expect("valid json output");
    let diagnostic = &value["diagnostics"][0];
    assert_eq!(diagnostic["severity"], "error");
    assert_eq!(diagnostic["code"], "invalid-directive");
    assert_eq!(diagnostic["line"], 1);
    assert_eq!(diagnostic["column"], 1);
}

#[test]
fn cli_check_parser_level_syntax_error_reports_line_and_column() {
    let output = run_check(&["--json"], "flowchart LR\nA -->\n");
    assert!(!output.status.success());
    let value: serde_json::Value =
        serde_json::from_str(&stdout_str(&output)).expect("valid json output");
    let diagnostic = &value["diagnostics"][0];
    assert_eq!(diagnostic["severity"], "error");
    assert_eq!(diagnostic["code"], "parse-error");
    assert_eq!(diagnostic["line"], 2);
    assert_eq!(diagnostic["column"], 1);
}

#[test]
fn cli_check_unclosed_subgraph_reports_line_without_column() {
    let output = run_check(&["--json"], "flowchart LR\nsubgraph S\n  A --> B\n");
    assert!(!output.status.success());
    let value: serde_json::Value =
        serde_json::from_str(&stdout_str(&output)).expect("valid json output");
    let diagnostic = &value["diagnostics"][0];
    assert_eq!(diagnostic["code"], "unclosed-subgraph");
    assert_eq!(diagnostic["line"], 2);
    assert!(diagnostic.get("column").is_none());
}

#[test]
fn cli_check_warnings_exit_zero_but_strict_exits_non_zero() {
    let input =
        "%%{init: {\"bogus\": true}}%%\n%%{custom: {}}%%\nflowchart LR\n  A:::missing --> B\n";

    let relaxed = run_check(&["--json"], input);
    assert!(
        relaxed.status.success(),
        "warnings should not fail non-strict check"
    );
    let value: serde_json::Value =
        serde_json::from_str(&stdout_str(&relaxed)).expect("valid json output");
    assert_eq!(value["valid"], true);
    let diagnostics = value["diagnostics"].as_array().expect("diagnostics array");
    assert_eq!(diagnostics.len(), 3, "diagnostics: {diagnostics:?}");
    assert!(diagnostics.iter().all(|d| d["severity"] == "warning"));
    let codes: Vec<&str> = diagnostics
        .iter()
        .map(|d| d["code"].as_str().expect("code"))
        .collect();
    assert!(codes.contains(&"unsupported-directive"));
    assert!(codes.contains(&"ignored-init-option"));
    assert!(codes.contains(&"undefined-class"));

    let strict = run_check(&["--json", "--strict"], input);
    assert!(!strict.status.success(), "strict must fail on warnings");
    let strict_value: serde_json::Value =
        serde_json::from_str(&stdout_str(&strict)).expect("valid json output");
    assert_eq!(strict_value["valid"], false);
    assert!(
        strict_value["diagnostics"]
            .as_array()
            .expect("diagnostics array")
            .iter()
            .all(|d| d["severity"] == "error")
    );
}

#[test]
fn cli_check_text_warning_format_includes_location() {
    let output = run_check(
        &[],
        "flowchart LR\n  classDef known fill:#f00\n  A:::missing --> B:::known\n",
    );
    assert!(output.status.success());
    let stdout = stdout_str(&output);
    assert!(
        stdout.contains(
            "3:7: warning[undefined-class]: class 'missing' is referenced but no classDef defines it"
        ),
        "unexpected stdout: {stdout:?}"
    );
}

#[test]
fn cli_check_sequence_warning_and_strict_error() {
    let input = "sequenceDiagram\n  participant A\n  participant B\n  A->>B: hi\n  frobnicate A\n";
    let relaxed = run_check(&["--json"], input);
    assert!(relaxed.status.success());
    let value: serde_json::Value =
        serde_json::from_str(&stdout_str(&relaxed)).expect("valid json output");
    assert_eq!(value["valid"], true);
    let diagnostic = &value["diagnostics"][0];
    assert_eq!(diagnostic["severity"], "warning");
    assert_eq!(diagnostic["code"], "unrecognized-statement");
    assert_eq!(diagnostic["line"], 5);
    assert_eq!(diagnostic["column"], 3);

    let strict = run_check(&["--strict"], input);
    assert!(!strict.status.success());
    assert!(stdout_str(&strict).contains("5:3: error[unrecognized-statement]"));
}

#[test]
fn cli_check_reads_mermaid_file_path() {
    let dir = temp_dir("file");
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join("diagram.mmd");
    std::fs::write(&path, "flowchart LR\n  A --> B\n").expect("write diagram");

    let output = mmdr()
        .args(["--check", "--json", "--input", path.to_str().expect("path")])
        .output()
        .expect("run mmdr");
    let _ = std::fs::remove_dir_all(&dir);

    assert!(output.status.success(), "stderr: {}", stderr_str(&output));
    let value: serde_json::Value =
        serde_json::from_str(&stdout_str(&output)).expect("valid json output");
    assert_eq!(value["valid"], true);
    assert_eq!(value["diagnostics"], serde_json::json!([]));
}

/// Check mode must treat input as raw Mermaid source: a Markdown file with a
/// fenced Mermaid block is not extracted and must not validate as a diagram.
#[test]
fn cli_check_does_not_extract_markdown_mermaid_fences() {
    let dir = temp_dir("markdown");
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join("diagram.md");
    std::fs::write(
        &path,
        "# Title\n\n```mermaid\nflowchart LR\n  A --> B\n```\n",
    )
    .expect("write markdown");

    let output = mmdr()
        .args(["--check", "--json", "--input", path.to_str().expect("path")])
        .output()
        .expect("run mmdr");
    let _ = std::fs::remove_dir_all(&dir);

    assert!(
        !output.status.success(),
        "markdown fences must not be extracted in check mode"
    );
    let value: serde_json::Value =
        serde_json::from_str(&stdout_str(&output)).expect("valid json output");
    assert_eq!(value["valid"], false);
    let diagnostic = &value["diagnostics"][0];
    assert_eq!(diagnostic["severity"], "error");
    assert_eq!(diagnostic["code"], "parse-error");
    assert_eq!(diagnostic["line"], 1);
    assert_eq!(diagnostic["column"], 1);
}

/// `--check` validates only and must not write an SVG/PNG output file even when
/// `--output` is supplied.
#[test]
fn cli_check_does_not_write_output_file() {
    let dir = temp_dir("no-output");
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let out_path = dir.join("diagram.svg");

    let mut child = mmdr()
        .args([
            "--check",
            "--output",
            out_path.to_str().expect("path"),
            "--input",
            "-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mmdr");
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(b"flowchart LR\n  A --> B\n")
        .expect("write stdin");
    let output = child.wait_with_output().expect("wait mmdr");
    let exists = out_path.exists();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(output.status.success(), "stderr: {}", stderr_str(&output));
    assert!(!exists, "check mode must not emit output files");
}
