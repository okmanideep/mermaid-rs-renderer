use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

// These original, minimal fixtures were synthesized with fontTools. Both use
// the internal family "MMDR Test"; only their glyph advances differ.
const NARROW_FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/fonts/MmdrTest-Narrow.ttf"
);
const WIDE_FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/fonts/MmdrTest-Wide.ttf"
);
const DIAGRAM: &str = "flowchart LR\n  A[AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA] --> B[BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB]\n";

fn mmdr() -> Command {
    Command::new(env!("CARGO_BIN_EXE_mmdr"))
}

fn temp_case_dir(name: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after UNIX_EPOCH")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "mermaid-rs-renderer-{name}-{}-{nonce}",
        std::process::id()
    ))
}

fn render(dir: &Path, font_file: Option<&str>, font_family: &str) -> Output {
    std::fs::create_dir_all(dir).expect("create temp dir");
    let config = dir.join("config.json");
    std::fs::write(
        &config,
        serde_json::json!({"themeVariables": {"fontFamily": font_family}}).to_string(),
    )
    .expect("write config");

    let mut command = mmdr();
    command
        .env("HOME", dir.join("home"))
        .env("XDG_CACHE_HOME", dir.join("cache"))
        .args(["--configFile", config.to_str().unwrap(), "--input", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(path) = font_file {
        command.args(["--font-file", path]);
    }
    let mut child = command.spawn().expect("failed to run mmdr");
    child
        .stdin
        .as_mut()
        .expect("open stdin")
        .write_all(DIAGRAM.as_bytes())
        .expect("write diagram");
    child.wait_with_output().expect("wait for mmdr")
}

fn successful_svg(output: &Output) -> String {
    assert!(
        output.status.success(),
        "mmdr failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout.clone()).expect("SVG should be UTF-8")
}

fn svg_width(svg: &str) -> f32 {
    let root = svg.split('>').next().expect("SVG root element");
    let start = root.find("width=\"").expect("SVG width") + 7;
    root[start..]
        .split('"')
        .next()
        .unwrap()
        .parse()
        .expect("numeric SVG width")
}

#[test]
fn missing_and_invalid_font_files_are_fatal() {
    let dir = temp_case_dir("font-file-errors");
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let missing = dir.join("missing.ttf");
    let output = mmdr()
        .args(["--font-file", missing.to_str().unwrap()])
        .output()
        .expect("run mmdr with missing font");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(missing.to_str().unwrap()),
        "error should name the missing path: {stderr}"
    );

    let invalid = dir.join("invalid.ttf");
    std::fs::write(&invalid, b"not a font").expect("write invalid font");
    let output = mmdr()
        .args(["--font-file", invalid.to_str().unwrap()])
        .output()
        .expect("run mmdr with invalid font");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(invalid.to_str().unwrap()) && stderr.contains("no valid font faces"),
        "error should name the invalid path and reason: {stderr}"
    );

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn supplied_font_changes_measurement_and_stack_is_preserved() {
    let dir = temp_case_dir("font-file-measurement");
    let without = successful_svg(&render(&dir, None, "MMDR Test, monospace"));
    let with_stack = successful_svg(&render(&dir, Some(WIDE_FONT), "MMDR Test, monospace"));
    let supplied_only = successful_svg(&render(&dir, Some(WIDE_FONT), "MMDR Test"));

    assert_ne!(
        svg_width(&without),
        svg_width(&with_stack),
        "the supplied advances should affect layout geometry"
    );
    assert!(
        (svg_width(&with_stack) - svg_width(&supplied_only)).abs() < 0.01,
        "the first supplied family should be used instead of monospace fallback"
    );
    assert!(
        with_stack.contains("font-family=\"MMDR Test,monospace\""),
        "SVG should retain the complete normalized font stack"
    );

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn same_family_different_bytes_do_not_share_cached_metrics() {
    let dir = temp_case_dir("font-file-cache-key");
    let narrow = successful_svg(&render(&dir, Some(NARROW_FONT), "MMDR Test"));
    let cache = dir.join("cache/mmdr/font-cache");
    assert!(
        std::fs::read_dir(&cache)
            .expect("font cache should be populated")
            .count()
            >= 2
    );
    let wide = successful_svg(&render(&dir, Some(WIDE_FONT), "MMDR Test"));

    assert!(
        svg_width(&wide) > svg_width(&narrow),
        "wide bytes must not reuse narrow metrics from the same-family cache entry"
    );

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn unresolved_font_family_warns_about_approximate_metrics() {
    let dir = temp_case_dir("font-file-unresolved-warning");
    let family = "MMDR Definitely Missing Family";
    let output = render(&dir, None, family);
    let _svg = successful_svg(&output);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert_eq!(
        stderr.matches("text metrics will be approximate").count(),
        1
    );
    assert!(
        stderr.contains(family),
        "warning should name family: {stderr}"
    );

    let _ = std::fs::remove_dir_all(dir);
}
