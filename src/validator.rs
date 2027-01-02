//! Preflight validator for mermaid source.
//!
//! Runs as a single-pass scan over the input lines before the
//! kind-specific parser takes over. Detects the highest-frequency
//! malformed-input shapes and reports them as typed [`ParseError`]
//! variants.
//!
//! Coverage is deliberately narrow (see f160b acceptance criteria
//! in `docs/error_tracking.md`): five starter detection paths on
//! the common authoring mistakes. The full per-diagram-type
//! validation surface is follow-up work.
//!
//! The validator is additive: a successful `validate` does not
//! guarantee a successful parse, it only rules out the five
//! specific failure modes below. Existing successful inputs parse
//! byte-identically after validation.

use crate::config::{Config, merge_init_config};
use crate::error::ParseError;
use crate::ir::DiagramKind;
use crate::layout::compute_layout_with_metrics;
use crate::parser::parse_mermaid;
use crate::render::render_svg;
use serde::Serialize;
use std::collections::BTreeSet;

/// Run the preflight validation pass over `input` and return
/// `Ok(())` when none of the detected failure modes apply.
///
/// The five detection paths implemented here are:
///
/// 1. `%%{init: ... }%%` with unparseable JSON → [`ParseError::InvalidDirective`]
/// 2. Flowchart `subgraph` without a matching `end` → [`ParseError::UnclosedSubgraph`]
/// 3. Flowchart `end` with no open `subgraph` → [`ParseError::UnexpectedToken`]
/// 4. Any line beginning with an arrow operator → [`ParseError::UnexpectedToken`]
/// 5. `click NodeId "url"` with unbalanced quotes → [`ParseError::UnexpectedToken`]
///
/// Returns the first error encountered; does not attempt to
/// collect multiple.
///
/// # Errors
///
/// Returns [`ParseError`] on the first detected failure mode.
pub fn validate(input: &str) -> Result<(), ParseError> {
    let lines: Vec<&str> = input.lines().collect();

    // 1. %%{init: ...}%% directive JSON well-formedness.
    check_init_directive(&lines)?;

    // 2-3. Subgraph / end balance.
    check_subgraph_balance(&lines)?;

    // 4. Lines beginning with an arrow.
    check_leading_arrow(&lines)?;

    // 5. click directives with unbalanced quotes.
    check_click_quotes(&lines)?;

    // 6. Sequence-diagram arrows that reference a participant
    //    name never declared (only when the diagram declares at
    //    least one participant explicitly — otherwise mermaid's
    //    auto-creation semantics apply and no error is raised).
    check_sequence_participants(&lines)?;

    Ok(())
}

/// Path 1: validate `%%{init: {...}}%%` directive JSON.
///
/// The original parser silently drops directives that fail the
/// regex match; this check explicitly rejects a directive whose
/// opening `%%{` fence is present but whose JSON payload does
/// not parse, so authors get a diagnostic rather than a
/// mysteriously-ignored directive.
fn check_init_directive(lines: &[&str]) -> Result<(), ParseError> {
    for (idx, raw) in lines.iter().enumerate() {
        let line_no = u32_from_index(idx);
        let trimmed = raw.trim_start();
        // Character-column of the first non-whitespace, 1-based.
        let col = col_of_first_nonws(raw);

        let Some(rest) = trimmed.strip_prefix("%%{") else {
            continue;
        };
        // Must end with }%%; anything else is ill-formed.
        let Some(inside) = rest.trim_end().strip_suffix("}%%") else {
            return Err(ParseError::InvalidDirective {
                line: line_no,
                col,
                directive: "unknown".to_string(),
                reason: "missing closing '}%%' fence".to_string(),
            });
        };
        // Split directive name (e.g. "init") from its JSON body.
        let Some(colon) = inside.find(':') else {
            return Err(ParseError::InvalidDirective {
                line: line_no,
                col,
                directive: "unknown".to_string(),
                reason: "missing ':' between directive name and body".to_string(),
            });
        };
        let name = inside[..colon].trim();
        let body = inside[colon + 1..].trim();
        if name != "init" {
            // Unknown directive names are tolerated (parser may
            // ignore them silently). Only `init` is validated.
            continue;
        }
        if body.is_empty() {
            return Err(ParseError::InvalidDirective {
                line: line_no,
                col,
                directive: name.to_string(),
                reason: "empty body".to_string(),
            });
        }
        // Body should parse as JSON (mmdr's regex uses json5,
        // so we prefer json5 here too for consistency).
        if let Err(e) = json5::from_str::<serde_json::Value>(body) {
            return Err(ParseError::InvalidDirective {
                line: line_no,
                col,
                directive: name.to_string(),
                reason: format!("JSON parse error: {e}"),
            });
        }
    }
    Ok(())
}

/// Paths 2-3: block / `end` balance, per diagram kind.
///
/// The `end` keyword closes a different opener depending on the
/// diagram type:
///
/// * flowchart / graph: `subgraph ... end`
/// * sequenceDiagram: `alt` / `opt` / `loop` / `par` / `rect` /
///   `critical` / `break` / `box` frames
/// * block-beta: `block:id[...]` nested groups
///
/// Only those three families are checked; every other diagram
/// kind is skipped so their own `end`-like tokens are never
/// misreported (issue #102). Tracks a stack of opening-line
/// numbers. An `end` with an empty stack yields
/// [`ParseError::UnexpectedToken`]; a non-empty stack at EOF
/// yields [`ParseError::UnclosedSubgraph`] with the line of the
/// outermost unclosed opening.
fn check_subgraph_balance(lines: &[&str]) -> Result<(), ParseError> {
    let kind = detect_balance_kind(lines);
    let expected = match kind {
        BalanceKind::Flowchart => "matching subgraph",
        BalanceKind::Sequence => "matching alt/opt/loop/par/rect/critical/break/box",
        BalanceKind::Block => "matching block group",
        BalanceKind::Other => return Ok(()),
    };
    let mut open_stack: Vec<u32> = Vec::new();
    if kind == BalanceKind::Flowchart {
        // Flowchart statements go through the parser's own preprocessing
        // (comment stripping, multi-line quoted label merging, `;` statement
        // splitting). Scanning raw lines would read quoted label text
        // (`a["line1\nend\nline3"]`) or an `end;` statement separator as
        // block structure and reject balanced diagrams as unclosed.
        for (line_no, statement) in flowchart_statements(lines) {
            let trimmed = statement.trim();
            if is_subgraph_open(trimmed) {
                open_stack.push(line_no);
            } else if is_subgraph_close(trimmed) && open_stack.pop().is_none() {
                return Err(ParseError::UnexpectedToken {
                    line: line_no,
                    col: statement_col(lines, line_no, trimmed),
                    found: "end".to_string(),
                    expected: expected.to_string(),
                });
            }
        }
    } else {
        for (idx, raw) in lines.iter().enumerate() {
            let line_no = u32_from_index(idx);
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.starts_with("%%") {
                continue;
            }
            let opens = match kind {
                BalanceKind::Sequence => is_sequence_frame_open(trimmed),
                BalanceKind::Block => is_block_group_open(trimmed),
                BalanceKind::Flowchart | BalanceKind::Other => false,
            };
            if opens {
                open_stack.push(line_no);
            } else if is_subgraph_close(trimmed) && open_stack.pop().is_none() {
                let col = col_of_first_nonws(raw);
                return Err(ParseError::UnexpectedToken {
                    line: line_no,
                    col,
                    found: "end".to_string(),
                    expected: expected.to_string(),
                });
            }
        }
    }
    if let Some(opened_at) = open_stack.first() {
        return Err(ParseError::UnclosedSubgraph {
            opened_at: *opened_at,
        });
    }
    Ok(())
}

/// Flowchart statements (preprocessed, multi-line labels merged, `;`-split)
/// each tagged with the 1-based raw-input line it started on. Falls back to
/// raw lines when the shared preprocessing rejects the input, so a malformed
/// `%%{init}%%` directive never hides a block-balance error (the directive
/// itself is reported by [`check_init_directive`]).
fn flowchart_statements(lines: &[&str]) -> Vec<(u32, String)> {
    let source = lines.join("\n");
    match crate::parser::flowchart_lines(&source) {
        Ok((merged, _)) => merged
            .into_iter()
            .flat_map(|(line_no, line)| {
                crate::parser::split_statements(&line)
                    .into_iter()
                    .map(move |statement| (line_no, statement))
            })
            .collect(),
        Err(_) => lines
            .iter()
            .enumerate()
            .map(|(idx, raw)| (u32_from_index(idx), (*raw).to_string()))
            .collect(),
    }
}

/// 1-based character column of `statement` within its raw input line, or `1`
/// when the statement cannot be located (merged multi-line label, fallback).
fn statement_col(lines: &[&str], line_no: u32, statement: &str) -> u32 {
    statement_col_at(lines, line_no, statement, 0)
}

/// 1-based character column of `statement` + `offset` bytes within the raw
/// input line it came from (`1` when it cannot be located).
fn statement_col_at(lines: &[&str], line_no: u32, statement: &str, offset: usize) -> u32 {
    lines
        .get(line_no.saturating_sub(1) as usize)
        .and_then(|raw| {
            raw.find(statement)
                .map(|byte| col_of_char_offset(raw, byte + offset))
        })
        .flatten()
        .unwrap_or(1)
}

/// Diagram families that use the `end` keyword, for the
/// balance check in [`check_subgraph_balance`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BalanceKind {
    Flowchart,
    Sequence,
    Block,
    /// Any diagram kind whose grammar does not pair openers with
    /// a bare `end` keyword; the balance check is skipped.
    Other,
}

/// Classify the diagram from its header line (the first
/// non-empty, non-comment line after any `--- ... ---`
/// frontmatter block) for `end`-balance purposes.
fn detect_balance_kind(lines: &[&str]) -> BalanceKind {
    let mut in_frontmatter = false;
    let mut seen_any = false;
    for raw in lines {
        let t = raw.trim();
        if t.is_empty() || t.starts_with("%%") {
            continue;
        }
        if t == "---" {
            if !seen_any {
                in_frontmatter = true;
                seen_any = true;
                continue;
            }
            if in_frontmatter {
                in_frontmatter = false;
                continue;
            }
        }
        seen_any = true;
        if in_frontmatter {
            continue;
        }
        let lower = t.to_ascii_lowercase();
        if lower.starts_with("flowchart") || lower.starts_with("graph") {
            return BalanceKind::Flowchart;
        }
        if lower.starts_with("sequencediagram") {
            return BalanceKind::Sequence;
        }
        if lower.starts_with("block-beta") || lower == "block" || lower.starts_with("block ") {
            return BalanceKind::Block;
        }
        return BalanceKind::Other;
    }
    BalanceKind::Other
}

/// True if the trimmed sequence-diagram line opens a frame
/// closed by `end` (`alt`, `opt`, `loop`, `par`, `rect`,
/// `critical`, `break`, `box`), case-insensitive.
fn is_sequence_frame_open(trimmed: &str) -> bool {
    const OPENERS: &[&str] = &[
        "alt", "opt", "loop", "par", "par_over", "rect", "critical", "break", "box",
    ];
    let lower = trimmed.to_ascii_lowercase();
    OPENERS.iter().any(|kw| {
        lower == *kw
            || lower.starts_with(&format!("{kw} "))
            || lower.starts_with(&format!("{kw}\t"))
    })
}

/// True if the trimmed block-beta line opens a nested group
/// (`block:id`, `block:id["Label"]`, `block:id:2`), which is
/// closed by `end`.
fn is_block_group_open(trimmed: &str) -> bool {
    let lower = trimmed.to_ascii_lowercase();
    lower.starts_with("block:")
}

/// Path 4: lines that begin with an arrow operator.
///
/// `--> X`, `---> X`, `==> X`, etc., with no source node before
/// the arrow, are illegal in every mmdr-supported diagram kind.
/// This catches accidental pastes or omitted source identifiers.
fn check_leading_arrow(lines: &[&str]) -> Result<(), ParseError> {
    for (line_no, statement) in preflight_lines(lines) {
        let trimmed = statement.trim();
        if trimmed.is_empty() || trimmed.starts_with("%%") {
            continue;
        }
        if starts_with_arrow(trimmed) {
            let col = statement_col_at(lines, line_no, trimmed, 0);
            let found_token: String = trimmed.chars().take_while(|c| !c.is_whitespace()).collect();
            return Err(ParseError::UnexpectedToken {
                line: line_no,
                col,
                found: found_token,
                expected: "node identifier".to_string(),
            });
        }
    }
    Ok(())
}

/// Path 5: `click NodeId "url" ["tooltip"]` with unbalanced
/// double quotes.
fn check_click_quotes(lines: &[&str]) -> Result<(), ParseError> {
    for (line_no, statement) in preflight_lines(lines) {
        let trimmed = statement.trim();
        if !trimmed.starts_with("click ") && !trimmed.starts_with("click\t") {
            continue;
        }
        let quote_count = trimmed.chars().filter(|c| *c == '"').count();
        if quote_count % 2 == 1 {
            // Column of the first unmatched quote is a
            // reasonable anchor.
            let quote_byte = trimmed.find('"').unwrap_or(0);
            let col = statement_col_at(lines, line_no, trimmed, quote_byte);
            return Err(ParseError::UnexpectedToken {
                line: line_no,
                col,
                found: "\"".to_string(),
                expected: "matching double quote".to_string(),
            });
        }
    }
    Ok(())
}

/// The units the line-oriented preflight checks scan, with their 1-based line
/// numbers.
///
/// Flowcharts are scanned as statements — the same preprocessing the parser
/// uses — so label text (a quoted multi-line label whose second line reads
/// `--> x` or `click A "url`) is never mistaken for diagram syntax. Other
/// diagram kinds keep the raw-line scan.
fn preflight_lines(lines: &[&str]) -> Vec<(u32, String)> {
    if detect_balance_kind(lines) == BalanceKind::Flowchart {
        return flowchart_statements(lines);
    }
    lines
        .iter()
        .enumerate()
        .map(|(idx, raw)| (u32_from_index(idx), (*raw).to_string()))
        .collect()
}

/// Path 6: sequence-diagram arrows that reference an undeclared
/// participant.
///
/// Mermaid normally auto-creates participants on first use. This
/// check only activates when the author has explicitly declared
/// at least one `participant` (or `actor`) in the diagram: in
/// that case it is very likely a typo when a subsequent arrow
/// references a name outside the declared set, and surfacing the
/// typo as [`ParseError::UnknownParticipant`] is far more useful
/// than silently auto-creating a second actor with the wrong
/// name.
fn check_sequence_participants(lines: &[&str]) -> Result<(), ParseError> {
    if !looks_like_sequence_diagram(lines) {
        return Ok(());
    }
    let declared = collect_declared_participants(lines);
    if declared.is_empty() {
        // No explicit declarations: auto-creation applies, no
        // error surface.
        return Ok(());
    }
    for (idx, raw) in lines.iter().enumerate() {
        let line_no = u32_from_index(idx);
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("%%") {
            continue;
        }
        if let Some((left, right)) = split_sequence_arrow(trimmed) {
            for name in [left.trim(), right.trim()] {
                // Skip empty (defensive) and metadata tokens.
                if name.is_empty() {
                    continue;
                }
                if !declared.iter().any(|d| d == name) {
                    let candidates = nearest_candidates(name, &declared);
                    return Err(ParseError::UnknownParticipant {
                        name: name.to_string(),
                        line: line_no,
                        candidates,
                    });
                }
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------

/// Convert a 0-based line index (as produced by `enumerate()` on
/// `input.lines()`) to the 1-based line number this module uses.
fn u32_from_index(idx: usize) -> u32 {
    u32::try_from(idx + 1).unwrap_or(u32::MAX)
}

/// 1-based character column of the first non-whitespace
/// character in `raw`, or `1` when the line is all whitespace
/// or empty.
fn col_of_first_nonws(raw: &str) -> u32 {
    let col = raw
        .char_indices()
        .find(|(_, c)| !c.is_whitespace())
        .map_or(0, |(i, _)| raw[..i].chars().count());
    u32::try_from(col + 1).unwrap_or(u32::MAX)
}

/// 1-based character column of the byte-offset `byte_offset`
/// within `raw`. Returns `None` when the offset does not fall on
/// a character boundary.
fn col_of_char_offset(raw: &str, byte_offset: usize) -> Option<u32> {
    if !raw.is_char_boundary(byte_offset) {
        return None;
    }
    let col = raw[..byte_offset].chars().count();
    Some(u32::try_from(col + 1).unwrap_or(u32::MAX))
}

/// True if the trimmed line opens a subgraph block
/// (case-insensitive `subgraph` keyword at line start).
fn is_subgraph_open(trimmed: &str) -> bool {
    let lower = trimmed.to_ascii_lowercase();
    lower == "subgraph" || lower.starts_with("subgraph ") || lower.starts_with("subgraph\t")
}

/// True if the trimmed line is exactly the `end` keyword
/// (closing a subgraph / alt / opt / loop block).
fn is_subgraph_close(trimmed: &str) -> bool {
    let lower = trimmed.to_ascii_lowercase();
    // The `end` keyword can be followed by a comment (`end %% close`).
    lower == "end"
        || lower.starts_with("end ")
        || lower.starts_with("end\t")
        || lower.starts_with("end%%")
}

/// True if `trimmed` begins with any arrow operator mmdr
/// recognises. Matches the pattern used by the library's own
/// `FLOW_EDGE_PATTERN` at a line start.
fn starts_with_arrow(trimmed: &str) -> bool {
    let bytes = trimmed.as_bytes();
    let Some(&first) = bytes.first() else {
        return false;
    };
    if !matches!(first, b'-' | b'=' | b'~' | b'.' | b'<') {
        return false;
    }
    // Consume the leading arrow-character run (arrow tokens are ASCII) and
    // require an arrow-like head. `<<...>>` stereotypes are not arrows.
    let run_len = bytes
        .iter()
        .copied()
        .take_while(|&b| matches!(b, b'-' | b'=' | b'~' | b'.' | b'<' | b'>' | b'o' | b'x'))
        .count();
    if run_len < 2 {
        return false;
    }
    let token = &trimmed[..run_len];
    if token.starts_with("<<") {
        return false;
    }
    token.contains('>') || token.contains('<')
}

/// True when the input's first non-empty, non-comment line
/// begins with `sequenceDiagram` (case-insensitive).
fn looks_like_sequence_diagram(lines: &[&str]) -> bool {
    for raw in lines {
        let t = raw.trim();
        if t.is_empty() || t.starts_with("%%") {
            continue;
        }
        return t.to_ascii_lowercase().starts_with("sequencediagram");
    }
    false
}

/// Extract the set of names declared via `participant NAME`,
/// `participant NAME as ALIAS`, or `actor NAME ...`.
///
/// Both the raw name and the alias (if present) are added, so an
/// arrow can refer to either form.
fn collect_declared_participants(lines: &[&str]) -> Vec<String> {
    let mut declared: Vec<String> = Vec::new();
    for raw in lines {
        let t = raw.trim();
        let t = t.strip_prefix("create ").unwrap_or(t);
        let (keyword, rest) = if let Some(r) = t.strip_prefix("participant ") {
            ("participant", r)
        } else if let Some(r) = t.strip_prefix("actor ") {
            ("actor", r)
        } else {
            continue;
        };
        let _ = keyword;
        // Supported shapes: "NAME", "NAME as ALIAS".
        let rest = rest.trim();
        if let Some((name, alias_part)) = rest.split_once(" as ") {
            let name = name.trim().to_string();
            let alias = alias_part.trim().to_string();
            if !name.is_empty() {
                declared.push(name);
            }
            if !alias.is_empty() {
                declared.push(alias);
            }
        } else if !rest.is_empty() {
            declared.push(rest.to_string());
        }
    }
    declared
}

/// If `trimmed` is a sequence-diagram arrow line, return the
/// source and target names. Otherwise `None`.
///
/// Matches the common arrow shapes: `->`, `-->`, `->>`, `-x`,
/// `--x`, `-)`, `--)`. Message text after a `:` is stripped.
fn split_sequence_arrow(trimmed: &str) -> Option<(&str, &str)> {
    // Strip any trailing `: message` payload.
    let before_colon = trimmed.split_once(':').map_or(trimmed, |(a, _)| a);
    // Longer patterns first so `-->` wins over `->`.
    const PATTERNS: &[&str] = &["-->>", "--x", "--)", "-->", "->>", "->", "-x", "-)"];
    for pat in PATTERNS {
        if let Some((lhs, rhs)) = before_colon.split_once(pat) {
            return Some((lhs, rhs));
        }
    }
    None
}

/// Return up to three declared names whose lowercase form shares
/// a prefix with `target` or differs only by case, as
/// "did-you-mean" suggestions. Deterministic order (source
/// order).
fn nearest_candidates(target: &str, declared: &[String]) -> Vec<String> {
    let target_lower = target.to_ascii_lowercase();
    declared
        .iter()
        .filter(|d| {
            let dl = d.to_ascii_lowercase();
            dl == target_lower || dl.starts_with(&target_lower) || target_lower.starts_with(&dl)
        })
        .take(3)
        .cloned()
        .collect()
}

// ---------------------------------------------------------------------
// Structured diagnostics / `--check` validation mode
// ---------------------------------------------------------------------

/// Severity of a validation diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// A validation error: the diagram is not usable.
    Error,
    /// A warning about a construct that is silently ignored or degraded.
    Warning,
}

impl Severity {
    /// Lowercase name used by the text and JSON output.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}

/// A single structured validation diagnostic.
///
/// `line` and `column` are 1-based character positions when available from
/// the parser or source scan (see `docs/error_tracking.md`). They are omitted
/// from serialized JSON when unavailable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column: Option<u32>,
}

impl Diagnostic {
    fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            code: code.into(),
            message: message.into(),
            line: None,
            column: None,
        }
    }

    fn warning(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            code: code.into(),
            message: message.into(),
            line: None,
            column: None,
        }
    }

    fn with_location(mut self, line: Option<u32>, column: Option<u32>) -> Self {
        self.line = line;
        self.column = column;
        self
    }
}

/// Options for [`check_mermaid`] / [`check_mermaid_with_config`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CheckOptions {
    /// Promote warnings to errors.
    pub strict: bool,
}

impl CheckOptions {
    /// Options with strict warnings enabled.
    pub fn strict() -> Self {
        Self { strict: true }
    }
}

/// Result of validating a Mermaid diagram without rendering output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ValidationReport {
    /// `true` when no error diagnostics remain (after strict promotion).
    pub valid: bool,
    /// All diagnostics in a stable, source-ordered sequence.
    pub diagnostics: Vec<Diagnostic>,
}

impl ValidationReport {
    /// Whether validation succeeded (no errors).
    pub fn is_valid(&self) -> bool {
        self.valid
    }

    /// Iterate over error diagnostics.
    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.severity == Severity::Error)
    }

    /// Iterate over warning diagnostics.
    pub fn warnings(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.severity == Severity::Warning)
    }

    /// Number of error diagnostics.
    pub fn error_count(&self) -> usize {
        self.errors().count()
    }

    /// Number of warning diagnostics.
    pub fn warning_count(&self) -> usize {
        self.warnings().count()
    }
}

/// Validate a Mermaid diagram using the default configuration.
///
/// Runs the preflight validator, the full parser, forbidden construct
/// warnings, and the complete layout + SVG render pipeline (without writing
/// any output) so layout/render failures are caught as diagnostics too.
pub fn check_mermaid(input: &str, options: CheckOptions) -> ValidationReport {
    check_mermaid_with_config(input, options, &Config::default())
}

/// Validate a Mermaid diagram with an explicit base configuration.
///
/// Diagram `%%{init: ...}%%` directives are merged on top of `base_config`
/// using the same rules as rendering.
pub fn check_mermaid_with_config(
    input: &str,
    options: CheckOptions,
    base_config: &Config,
) -> ValidationReport {
    let mut diagnostics = Vec::new();

    scan_directive_warnings(input, &mut diagnostics);

    let preflight = collect_preflight_errors(input);
    if !preflight.is_empty() {
        diagnostics.extend(preflight.into_iter().map(parse_error_diagnostic));
        return finalize_report(diagnostics, options.strict);
    }

    let parsed = match parse_mermaid(input) {
        Ok(parsed) => parsed,
        Err(err) => {
            let message = err.to_string();
            let mut diagnostic = Diagnostic::error("parse-error", message.clone());
            if let Some((line, column)) = locate_parse_error(input, &message) {
                diagnostic.line = Some(line);
                diagnostic.column = Some(column);
            }
            diagnostics.push(diagnostic);
            return finalize_report(diagnostics, options.strict);
        }
    };

    warn_undefined_classes(input, &parsed.graph, &mut diagnostics);
    if parsed.graph.kind == DiagramKind::Flowchart {
        warn_unrecognized_flowchart_lines(input, &mut diagnostics);
    }
    if parsed.graph.kind == DiagramKind::Sequence {
        warn_unrecognized_sequence_lines(input, &mut diagnostics);
    }

    let mut config = base_config.clone();
    if let Some(init) = parsed.init_config.clone() {
        config = merge_init_config(config, init);
    }
    validate_layout_and_render(&parsed.graph, &config, &mut diagnostics);

    finalize_report(diagnostics, options.strict)
}

fn collect_preflight_errors(input: &str) -> Vec<ParseError> {
    let lines: Vec<&str> = input.lines().collect();
    let mut errors = Vec::new();
    if let Err(err) = check_init_directive(&lines) {
        errors.push(err);
    }
    if let Err(err) = check_subgraph_balance(&lines) {
        errors.push(err);
    }
    if let Err(err) = check_leading_arrow(&lines) {
        errors.push(err);
    }
    if let Err(err) = check_click_quotes(&lines) {
        errors.push(err);
    }
    if let Err(err) = check_sequence_participants(&lines) {
        errors.push(err);
    }
    errors
}

fn parse_error_diagnostic(err: ParseError) -> Diagnostic {
    match err {
        ParseError::UnknownParticipant {
            name,
            line,
            candidates,
        } => {
            let mut message = format!("unknown participant '{name}'");
            if !candidates.is_empty() {
                let suggestions = candidates
                    .iter()
                    .map(|candidate| format!("'{candidate}'"))
                    .collect::<Vec<_>>()
                    .join(", ");
                message.push_str(&format!("; did you mean {suggestions}?"));
            }
            Diagnostic::error("unknown-participant", message).with_location(Some(line), None)
        }
        ParseError::UnclosedSubgraph { opened_at } => Diagnostic::error(
            "unclosed-subgraph",
            format!("unclosed block (subgraph/frame) opened at line {opened_at}"),
        )
        .with_location(Some(opened_at), None),
        ParseError::UnexpectedToken {
            line,
            col,
            found,
            expected,
        } => Diagnostic::error(
            "unexpected-token",
            format!("unexpected token '{found}'; expected {expected}"),
        )
        .with_location(Some(line), Some(col)),
        ParseError::InvalidDirective {
            line,
            col,
            directive,
            reason,
        } => Diagnostic::error(
            "invalid-directive",
            format!("invalid directive '{directive}': {reason}"),
        )
        .with_location(Some(line), Some(col)),
    }
}

fn finalize_report(mut diagnostics: Vec<Diagnostic>, strict: bool) -> ValidationReport {
    if strict {
        for diagnostic in &mut diagnostics {
            if diagnostic.severity == Severity::Warning {
                diagnostic.severity = Severity::Error;
            }
        }
    }
    diagnostics.sort_by_key(|diagnostic| {
        (
            diagnostic.line.unwrap_or(u32::MAX),
            diagnostic.column.unwrap_or(0),
            if diagnostic.severity == Severity::Error {
                0u8
            } else {
                1u8
            },
        )
    });
    let valid = diagnostics
        .iter()
        .all(|diagnostic| diagnostic.severity != Severity::Error);
    ValidationReport { valid, diagnostics }
}

fn locate_parse_error(input: &str, message: &str) -> Option<(u32, u32)> {
    if let Some((_, snippet)) = message.split_once("invalid flowchart edge syntax:") {
        let snippet = snippet.trim();
        if let Some(location) = find_snippet_location(input, snippet) {
            return Some(location);
        }
    }
    if message.contains("init directive") {
        for (idx, raw) in input.lines().enumerate() {
            let trimmed = raw.trim();
            if trimmed.starts_with("%%{") && trimmed.to_ascii_lowercase().contains("init") {
                return Some((u32_from_index(idx), col_of_first_nonws(raw)));
            }
        }
    }
    if message.contains("unknown or missing Mermaid diagram header") {
        for (idx, raw) in input.lines().enumerate() {
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.starts_with("%%") || trimmed == "---" {
                continue;
            }
            return Some((u32_from_index(idx), col_of_first_nonws(raw)));
        }
        return Some((1, 1));
    }
    None
}

fn find_snippet_location(input: &str, snippet: &str) -> Option<(u32, u32)> {
    if snippet.is_empty() {
        return None;
    }
    for (idx, raw) in input.lines().enumerate() {
        if raw.trim() == snippet {
            return Some((u32_from_index(idx), col_of_first_nonws(raw)));
        }
        if let Some(offset) = raw.find(snippet) {
            let column = col_of_char_offset(raw, offset).unwrap_or_else(|| col_of_first_nonws(raw));
            return Some((u32_from_index(idx), column));
        }
    }
    None
}

fn validate_layout_and_render(
    graph: &crate::ir::Graph,
    config: &Config,
    diagnostics: &mut Vec<Diagnostic>,
) {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    let layout = match catch_unwind(AssertUnwindSafe(|| {
        compute_layout_with_metrics(graph, &config.theme, &config.layout).0
    })) {
        Ok(layout) => layout,
        Err(payload) => {
            diagnostics.push(Diagnostic::error(
                "layout-error",
                format!("layout failed: {}", panic_payload_message(payload)),
            ));
            return;
        }
    };

    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| {
        let _ = render_svg(&layout, &config.theme, &config.layout);
    })) {
        diagnostics.push(Diagnostic::error(
            "render-error",
            format!("render failed: {}", panic_payload_message(payload)),
        ));
    }
}

fn panic_payload_message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "unexpected panic".to_string()
    }
}

// ---------------------------------------------------------------------
// Source-level warning scanners
// ---------------------------------------------------------------------

const SUPPORTED_INIT_KEYS: &[&str] = &[
    "theme",
    "themeVariables",
    "preferredAspectRatio",
    "pie",
    "flowchart",
    "timeline",
    "gitGraph",
    "c4",
    "mindmap",
];

const FLOWCHART_INIT_KEYS: &[&str] = &[
    "nodeSpacing",
    "rankSpacing",
    "engine",
    "curve",
    "bundleFanouts",
    "orderPasses",
    "portPadRatio",
    "portPadMin",
    "portPadMax",
    "portSideBias",
];

const TIMELINE_INIT_KEYS: &[&str] = &["defaultDirection"];

const MINDMAP_INIT_KEYS: &[&str] = &["layoutAlgorithm"];

const PIE_INIT_KEYS: &[&str] = &[
    "renderMode",
    "useMaxWidth",
    "textPosition",
    "height",
    "margin",
    "legendRectSize",
    "legendSpacing",
    "legendHorizontalMultiplier",
    "minPercent",
    "errorMessage",
    "errorVersion",
    "errorViewboxWidth",
    "errorViewboxHeight",
    "errorRenderWidth",
    "errorRenderHeight",
    "errorTextX",
    "errorTextY",
    "errorTextSize",
    "errorVersionX",
    "errorVersionY",
    "errorVersionSize",
    "iconScale",
    "iconTx",
    "iconTy",
];

const THEME_VARIABLE_KEYS: &[&str] = &[
    "activationBkgColor",
    "activationBorderColor",
    "actorBkg",
    "actorBorder",
    "actorLine",
    "background",
    "clusterBkg",
    "clusterBorder",
    "commitLabelBackground",
    "commitLabelColor",
    "edgeLabelBackground",
    "fontFamily",
    "fontSize",
    "git0",
    "git1",
    "git2",
    "git3",
    "git4",
    "git5",
    "git6",
    "git7",
    "gitBranchLabel0",
    "gitBranchLabel1",
    "gitBranchLabel2",
    "gitBranchLabel3",
    "gitBranchLabel4",
    "gitBranchLabel5",
    "gitBranchLabel6",
    "gitBranchLabel7",
    "gitInv0",
    "gitInv1",
    "gitInv2",
    "gitInv3",
    "gitInv4",
    "gitInv5",
    "gitInv6",
    "gitInv7",
    "lineColor",
    "noteBkg",
    "noteBorderColor",
    "primaryBorderColor",
    "primaryColor",
    "primaryTextColor",
    "secondaryColor",
    "tagLabelBackground",
    "tagLabelBorder",
    "tagLabelColor",
    "tertiaryColor",
    "textColor",
];

const THEME_VARIABLE_ARRAY_KEYS: &[&str] = &[
    "borderColorArray",
    "bkgColorArray",
    "cScale",
    "cScaleInv",
    "cScaleLabel",
    "seriesColorArray",
    "plotColorArray",
    "pieStrokeColors",
];

fn is_supported_init_key(key: &str) -> bool {
    SUPPORTED_INIT_KEYS.contains(&key)
}

fn is_supported_theme_variable(key: &str) -> bool {
    if THEME_VARIABLE_KEYS.contains(&key) || THEME_VARIABLE_ARRAY_KEYS.contains(&key) {
        return true;
    }
    if let Some(rest) = key.strip_prefix("pie")
        && let Ok(slot) = rest.parse::<usize>()
        && (1..=12).contains(&slot)
    {
        return true;
    }
    for prefix in ["cScaleInv", "cScaleLabel", "cScale"] {
        if let Some(rest) = key.strip_prefix(prefix)
            && let Ok(slot) = rest.parse::<usize>()
            && slot < 12
        {
            return true;
        }
    }
    false
}

fn scan_directive_warnings(input: &str, diagnostics: &mut Vec<Diagnostic>) {
    let mut init_directives: Vec<(u32, u32)> = Vec::new();

    for (line_no, raw) in non_frontmatter_lines(input) {
        let trimmed = raw.trim_start();
        if !trimmed.starts_with("%%{") {
            continue;
        }
        let column = col_of_first_nonws(raw);
        let Some(after_open) = trimmed.strip_prefix("%%{") else {
            continue;
        };
        let Some(inner) = after_open.trim_end().strip_suffix("}%%") else {
            let name = extract_directive_name(after_open);
            if !name.eq_ignore_ascii_case("init") {
                diagnostics.push(
                    Diagnostic::warning(
                        "unsupported-directive",
                        format!(
                            "unsupported directive '{}' is ignored",
                            display_directive_name(&name)
                        ),
                    )
                    .with_location(Some(line_no), Some(column)),
                );
            }
            continue;
        };
        let (name, body) = match inner.split_once(':') {
            Some((name, body)) => (name.trim(), Some(body.trim())),
            None => (inner.trim(), None),
        };
        if !name.eq_ignore_ascii_case("init") {
            diagnostics.push(
                Diagnostic::warning(
                    "unsupported-directive",
                    format!(
                        "unsupported directive '{}' is ignored",
                        display_directive_name(name)
                    ),
                )
                .with_location(Some(line_no), Some(column)),
            );
            continue;
        }
        if name != "init" {
            // Case-mismatched `init` is rejected by the parser; avoid duplicate warnings.
            continue;
        }
        init_directives.push((line_no, column));
        let Some(body) = body else {
            continue;
        };
        if body.is_empty() {
            continue;
        }
        let Ok(value) = json5::from_str::<serde_json::Value>(body) else {
            continue;
        };
        let Some(object) = value.as_object() else {
            continue;
        };
        for (key, value) in object {
            if !is_supported_init_key(key) {
                let location = directive_key_location(raw, key, column);
                diagnostics.push(
                    Diagnostic::warning(
                        "ignored-init-option",
                        format!("init option '{key}' is not supported and is ignored"),
                    )
                    .with_location(Some(line_no), Some(location)),
                );
                continue;
            }
            let Some(nested) = value.as_object() else {
                continue;
            };
            for nested_key in nested.keys() {
                let supported = match key.as_str() {
                    "flowchart" => FLOWCHART_INIT_KEYS.contains(&nested_key.as_str()),
                    "timeline" => TIMELINE_INIT_KEYS.contains(&nested_key.as_str()),
                    "mindmap" => MINDMAP_INIT_KEYS.contains(&nested_key.as_str()),
                    "pie" => PIE_INIT_KEYS.contains(&nested_key.as_str()),
                    "themeVariables" => is_supported_theme_variable(nested_key),
                    // gitGraph and c4 have large option surfaces; don't guess.
                    _ => true,
                };
                if !supported {
                    let location = directive_key_location(raw, nested_key, column);
                    diagnostics.push(
                        Diagnostic::warning(
                            "ignored-init-option",
                            format!(
                                "init option '{key}.{nested_key}' is not supported and is ignored"
                            ),
                        )
                        .with_location(Some(line_no), Some(location)),
                    );
                }
            }
        }
    }

    if init_directives.len() > 1 {
        for (line_no, column) in &init_directives[..init_directives.len() - 1] {
            diagnostics.push(
                Diagnostic::warning(
                    "overridden-directive",
                    "init directive is ignored because a later init directive overrides it",
                )
                .with_location(Some(*line_no), Some(*column)),
            );
        }
    }
}

fn extract_directive_name(text: &str) -> String {
    text.split(|ch: char| ch == ':' || ch.is_whitespace() || ch == '}')
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

fn display_directive_name(name: &str) -> &str {
    if name.is_empty() { "unknown" } else { name }
}

fn directive_key_location(raw: &str, key: &str, fallback: u32) -> u32 {
    let double = format!("\"{key}\"");
    if let Some(idx) = raw.find(&double)
        && let Some(column) = col_of_char_offset(raw, idx + 1)
    {
        return column;
    }
    let single = format!("'{key}'");
    if let Some(idx) = raw.find(&single)
        && let Some(column) = col_of_char_offset(raw, idx + 1)
    {
        return column;
    }
    if let Some(idx) = raw.find(key)
        && let Some(column) = col_of_char_offset(raw, idx)
    {
        return column;
    }
    fallback
}

fn warn_undefined_classes(
    input: &str,
    graph: &crate::ir::Graph,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut referenced: BTreeSet<String> = BTreeSet::new();
    for classes in graph.node_classes.values() {
        for class_name in classes {
            if !class_name.is_empty() {
                referenced.insert(class_name.clone());
            }
        }
    }
    for classes in graph.subgraph_classes.values() {
        for class_name in classes {
            if !class_name.is_empty() {
                referenced.insert(class_name.clone());
            }
        }
    }
    for node in &graph.mindmap.nodes {
        if let Some(classes) = &node.class {
            for class_name in classes.split_whitespace() {
                let class_name = class_name.trim_matches(',');
                if !class_name.is_empty() {
                    referenced.insert(class_name.to_string());
                }
            }
        }
    }

    let missing: BTreeSet<String> = referenced
        .into_iter()
        .filter(|class_name| !graph.class_defs.contains_key(class_name))
        .collect();
    if missing.is_empty() {
        return;
    }

    for (line_no, raw) in non_frontmatter_lines(input) {
        let trimmed = raw.trim_start();
        if trimmed.starts_with("%%") {
            continue;
        }

        let masked = mask_quoted_and_bracketed(raw);
        for (idx, _) in masked.match_indices(":::") {
            let start = idx + 3;
            if start >= raw.len() || !raw.is_char_boundary(start) {
                continue;
            }
            let token: String = raw[start..]
                .chars()
                .take_while(|ch| is_inline_class_char(*ch))
                .collect();
            if token.is_empty() || !missing.contains(&token) {
                continue;
            }
            let column = col_of_char_offset(raw, start).unwrap_or_else(|| col_of_first_nonws(raw));
            diagnostics.push(
                Diagnostic::warning(
                    "undefined-class",
                    format!("class '{token}' is referenced but no classDef defines it"),
                )
                .with_location(Some(line_no), Some(column)),
            );
        }

        if graph.kind != DiagramKind::Class && trimmed.starts_with("class ") {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 3 {
                let class_token = *parts.last().expect("parts.len() >= 3 checked above");
                if let Some(token_offset) = raw.rfind(class_token) {
                    for class_name in class_token.split(',') {
                        let class_name = class_name.trim();
                        if class_name.is_empty() || !missing.contains(class_name) {
                            continue;
                        }
                        let within = class_token.find(class_name).unwrap_or(0);
                        let column = col_of_char_offset(raw, token_offset + within)
                            .unwrap_or_else(|| col_of_first_nonws(raw));
                        diagnostics.push(
                            Diagnostic::warning(
                                "undefined-class",
                                format!(
                                    "class '{class_name}' is referenced but no classDef defines it"
                                ),
                            )
                            .with_location(Some(line_no), Some(column)),
                        );
                    }
                }
            }
        }
    }
}

fn is_inline_class_char(ch: char) -> bool {
    !ch.is_whitespace()
        && !matches!(
            ch,
            ':' | ';' | '|' | '&' | '<' | '>' | '[' | ']' | '(' | ')' | '{' | '}' | '"' | '\''
        )
}

fn warn_unrecognized_flowchart_lines(input: &str, diagnostics: &mut Vec<Diagnostic>) {
    let mut open_quote = false;
    let mut in_acc_descr_block = false;
    for (line_no, raw) in non_frontmatter_lines(input) {
        let trimmed = raw.trim();
        if trimmed.starts_with("%%") {
            continue;
        }
        if in_acc_descr_block {
            if trimmed.contains('}') {
                in_acc_descr_block = false;
            }
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("accdescr") && !trimmed.contains(':') {
            if trimmed.contains('{') && !trimmed.contains('}') {
                in_acc_descr_block = true;
            }
            continue;
        }
        let quote_count = count_unescaped_double_quotes(trimmed);
        if open_quote || quote_count % 2 == 1 {
            if quote_count % 2 == 1 {
                open_quote = !open_quote;
            }
            continue;
        }
        let stripped = crate::parser::strip_trailing_comment(trimmed);
        if stripped.is_empty() {
            continue;
        }
        let base_offset = raw.find(trimmed).unwrap_or(0);
        let mut cursor = 0usize;
        for statement in crate::parser::split_statements(&stripped) {
            let statement = statement.trim();
            if statement.is_empty() {
                continue;
            }
            let relative = stripped[cursor..]
                .find(statement)
                .map(|pos| cursor + pos)
                .unwrap_or(cursor);
            cursor = relative + statement.len();
            if crate::parser::flowchart_leftover_text(statement).is_none() {
                continue;
            }
            let byte_offset = base_offset + relative;
            let column =
                col_of_char_offset(raw, byte_offset).unwrap_or_else(|| col_of_first_nonws(raw));
            diagnostics.push(
                Diagnostic::warning(
                    "unrecognized-statement",
                    format!(
                        "unrecognized flowchart statement '{}' is ignored",
                        truncate_for_message(statement)
                    ),
                )
                .with_location(Some(line_no), Some(column)),
            );
        }
    }
}

fn count_unescaped_double_quotes(line: &str) -> usize {
    let mut count = 0usize;
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            count += 1;
        }
    }
    count
}

fn warn_unrecognized_sequence_lines(input: &str, diagnostics: &mut Vec<Diagnostic>) {
    for (line_no, raw) in non_frontmatter_lines(input) {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("%%") {
            continue;
        }
        if sequence_line_is_recognized(trimmed) {
            continue;
        }
        let column = col_of_first_nonws(raw);
        diagnostics.push(
            Diagnostic::warning(
                "unrecognized-statement",
                format!(
                    "unrecognized sequence statement '{}' is ignored",
                    truncate_for_message(trimmed)
                ),
            )
            .with_location(Some(line_no), Some(column)),
        );
    }
}

fn sequence_line_is_recognized(line: &str) -> bool {
    let lower = line.trim().to_ascii_lowercase();
    if lower.starts_with("sequencediagram") {
        return true;
    }
    if crate::parser::parse_sequence_participant(line).is_some()
        || crate::parser::parse_sequence_box_line(line).is_some()
        || crate::parser::parse_sequence_note(line).is_some()
        || crate::parser::parse_sequence_message(line).is_some()
    {
        return true;
    }
    const KEYWORDS: &[&str] = &[
        "alt",
        "opt",
        "loop",
        "par",
        "par_over",
        "rect",
        "critical",
        "break",
        "else",
        "and",
        "option",
        "end",
        "link",
        "create",
        "destroy",
        "activate",
        "deactivate",
        "autonumber",
    ];
    KEYWORDS
        .iter()
        .any(|keyword| starts_with_keyword(&lower, keyword))
}

fn starts_with_keyword(lower: &str, keyword: &str) -> bool {
    if lower == keyword {
        return true;
    }
    match lower.strip_prefix(keyword) {
        Some(rest) => rest.chars().next().is_some_and(|ch| ch.is_whitespace()),
        None => false,
    }
}

fn truncate_for_message(text: &str) -> String {
    const MAX_CHARS: usize = 80;
    if text.chars().count() <= MAX_CHARS {
        return text.to_string();
    }
    let mut out: String = text.chars().take(MAX_CHARS).collect();
    out.push('…');
    out
}

/// Return `(line_no, raw_line)` for non-empty lines outside `---` frontmatter.
fn non_frontmatter_lines(input: &str) -> Vec<(u32, &str)> {
    let mut out = Vec::new();
    let mut in_frontmatter = false;
    for (idx, raw) in input.lines().enumerate() {
        let trimmed = raw.trim();
        if trimmed == "---" {
            in_frontmatter = !in_frontmatter;
            continue;
        }
        if in_frontmatter || trimmed.is_empty() {
            continue;
        }
        out.push((u32_from_index(idx), raw));
    }
    out
}

/// Mask characters inside quotes and bracket pairs so delimiter searches do not
/// match labels. Byte offsets are preserved.
fn mask_quoted_and_bracketed(line: &str) -> String {
    let mut bytes: Vec<u8> = Vec::with_capacity(line.len());
    let mut square = 0i32;
    let mut paren = 0i32;
    let mut curly = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;

    for ch in line.chars() {
        let len = ch.len_utf8();
        if let Some(active) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == active {
                quote = None;
            }
            bytes.extend(std::iter::repeat_n(b' ', len));
            continue;
        }
        let inside = square > 0 || paren > 0 || curly > 0;
        match ch {
            '"' | '\'' => {
                quote = Some(ch);
                bytes.extend(std::iter::repeat_n(b' ', len));
            }
            '[' => {
                square += 1;
                bytes.extend(std::iter::repeat_n(b' ', len));
            }
            ']' => {
                if square > 0 {
                    square -= 1;
                }
                bytes.extend(std::iter::repeat_n(b' ', len));
            }
            '(' if !inside => {
                paren += 1;
                bytes.extend(std::iter::repeat_n(b' ', len));
            }
            ')' if paren > 0 => {
                paren -= 1;
                bytes.extend(std::iter::repeat_n(b' ', len));
            }
            '{' if square == 0 && paren == 0 => {
                curly += 1;
                bytes.extend(std::iter::repeat_n(b' ', len));
            }
            '}' if curly > 0 => {
                curly -= 1;
                bytes.extend(std::iter::repeat_n(b' ', len));
            }
            _ if inside || square > 0 || paren > 0 || curly > 0 => {
                bytes.extend(std::iter::repeat_n(b' ', len));
            }
            _ => {
                let mut buf = [0u8; 4];
                bytes.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
            }
        }
    }
    String::from_utf8(bytes).expect("mask keeps valid UTF-8")
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- Path 1: init directive ---------------------------------------

    #[test]
    fn init_directive_valid_json_passes() {
        let input = r#"%%{init: {"theme": "dark"}}%%
flowchart LR
A-->B"#;
        assert!(validate(input).is_ok());
    }

    #[test]
    fn init_directive_invalid_json_is_reported() {
        let input = r#"%%{init: {theme dark}}%%
flowchart LR"#;
        let err = validate(input).unwrap_err();
        assert!(
            matches!(err, ParseError::InvalidDirective { directive, .. } if directive == "init")
        );
    }

    #[test]
    fn init_directive_missing_colon_is_reported() {
        let input = r#"%%{init}%%
flowchart LR"#;
        let err = validate(input).unwrap_err();
        assert!(matches!(err, ParseError::InvalidDirective { .. }));
    }

    #[test]
    fn init_directive_unknown_name_is_tolerated() {
        // Only `init` is validated; unknown directive names pass
        // through (original parser semantics).
        let input = r#"%%{customdirective: {"x": 1}}%%
flowchart LR"#;
        assert!(validate(input).is_ok());
    }

    // --- Paths 2-3: subgraph balance ---------------------------------

    #[test]
    fn subgraph_unclosed_is_reported() {
        let input = "flowchart LR\nsubgraph S\n  A --> B\n";
        let err = validate(input).unwrap_err();
        assert!(
            matches!(err, ParseError::UnclosedSubgraph { opened_at: 2 }),
            "got {err:?}"
        );
    }

    #[test]
    fn subgraph_balanced_passes() {
        let input = "flowchart LR\nsubgraph S\n  A --> B\nend\n";
        assert!(validate(input).is_ok());
    }

    #[test]
    fn nested_subgraphs_balanced_pass() {
        let input = "flowchart LR\nsubgraph O\n  subgraph I\n    A --> B\n  end\nend\n";
        assert!(validate(input).is_ok());
    }

    #[test]
    fn nested_subgraphs_inner_unclosed_is_reported() {
        let input = "flowchart LR\nsubgraph O\n  subgraph I\n    A --> B\nend\n";
        let err = validate(input).unwrap_err();
        assert!(matches!(err, ParseError::UnclosedSubgraph { .. }));
    }

    #[test]
    fn stray_end_without_open_is_reported() {
        let input = "flowchart LR\nA --> B\nend\n";
        let err = validate(input).unwrap_err();
        assert!(matches!(
            err,
            ParseError::UnexpectedToken { found, expected, .. }
                if found == "end" && expected == "matching subgraph"
        ));
    }

    // --- Paths 2-3: quote / statement aware balance ---------------------

    #[test]
    fn multiline_quoted_label_with_end_line_stays_balanced() {
        // `end` inside a quoted multi-line label is label text, not a closer.
        let input =
            "flowchart TD\n  subgraph S[\"x\"]\n    a[\"line1\nend\nline3\"]:::added\n  end\n";
        assert!(validate(input).is_ok(), "got {:?}", validate(input).err());
    }

    #[test]
    fn multiline_quoted_label_with_subgraph_line_does_not_open_block() {
        // `subgraph fake` inside a quoted multi-line label is label text, not
        // an opener: it used to leave a phantom open block and report
        // `UnclosedSubgraph` at that line.
        let input = "flowchart TD\n  a[\"line1\nsubgraph fake\nline3\"]\n  subgraph S[\"x\"]\n    b\n  end\n";
        assert!(validate(input).is_ok(), "got {:?}", validate(input).err());
    }

    #[test]
    fn semicolon_statement_separator_balances_end() {
        // `;` separates statements in flowchart syntax, so `end;` closes the
        // subgraph the parser opened.
        let input = "flowchart TD\n  subgraph S[\"x\"]\n    a\n  end;\n  b\n";
        assert!(validate(input).is_ok(), "got {:?}", validate(input).err());
    }

    #[test]
    fn one_line_subgraph_statement_balances() {
        let input = "flowchart TD\n  subgraph S[\"x\"]; a[\"y\"]; end\n  b\n";
        assert!(validate(input).is_ok(), "got {:?}", validate(input).err());
    }

    #[test]
    fn quoted_labels_with_brackets_and_classes_validate() {
        // Bracketed label text and `:::` classes (the shape of the Totem
        // report flowchart) are not block structure.
        let input = "flowchart TD\n  subgraph decl[\"bunfig.toml — single declaration\"]\n    bunfig[\"[test] timeout = 20000\"]:::modified\n  end\n  classDef modified fill:#fff3c4\n";
        assert!(validate(input).is_ok(), "got {:?}", validate(input).err());
    }

    #[test]
    fn unclosed_subgraph_after_quoted_labels_is_still_reported() {
        let input = "flowchart TD\n  subgraph S[\"x\"]\n    a[\"run --timeout=1\"]:::added\n";
        let err = validate(input).unwrap_err();
        assert!(
            matches!(err, ParseError::UnclosedSubgraph { opened_at: 2 }),
            "got {err:?}"
        );
    }

    #[test]
    fn stray_end_after_quoted_labels_reports_column() {
        let input = "flowchart TD\n  a[\"run --timeout=1\"]\n  end\n";
        let err = validate(input).unwrap_err();
        assert!(
            matches!(
                err,
                ParseError::UnexpectedToken {
                    line: 3,
                    col: 3,
                    ..
                }
            ),
            "got {err:?}"
        );
    }

    // --- Paths 2-3: issue #102, end balance per diagram kind ----------

    #[test]
    fn sequence_par_alt_loop_opt_frames_pass() {
        let input = "sequenceDiagram\nparticipant A\nparticipant B\npar one\nA->>B: hello\nand two\nB->>A: hi\nend\nalt yes\nA->>B: ok\nelse no\nB->>A: nope\nend\nloop retry\nA->>B: ping\nend\nopt extra\nB->>A: pong\nend\n";
        assert!(validate(input).is_ok(), "got {:?}", validate(input).err());
    }

    #[test]
    fn sequence_stray_end_is_reported() {
        let input = "sequenceDiagram\nAlice->>Bob: hi\nend\n";
        let err = validate(input).unwrap_err();
        assert!(matches!(
            err,
            ParseError::UnexpectedToken { found, .. } if found == "end"
        ));
    }

    #[test]
    fn sequence_unclosed_frame_is_reported() {
        let input = "sequenceDiagram\nalt yes\nAlice->>Bob: hi\n";
        let err = validate(input).unwrap_err();
        assert!(matches!(err, ParseError::UnclosedSubgraph { opened_at: 2 }));
    }

    #[test]
    fn block_beta_named_group_end_passes() {
        let input = "block-beta\ncolumns 3\na b c\nblock:group1[\"Group One\"]\nd\ne\nend\nf\ngroup1 --> f\n";
        assert!(validate(input).is_ok(), "got {:?}", validate(input).err());
    }

    #[test]
    fn block_beta_stray_end_is_reported() {
        let input = "block-beta\na b\nend\n";
        let err = validate(input).unwrap_err();
        assert!(matches!(
            err,
            ParseError::UnexpectedToken { found, .. } if found == "end"
        ));
    }

    #[test]
    fn other_diagram_kinds_skip_end_balance() {
        // `end` is a legal identifier-ish token in other grammars;
        // the balance check must not fire outside the three
        // families that use it as a closer.
        let input = "gantt\ntitle Plan\nsection Build\nend :done, t1, 2024-01-01, 1d\n";
        assert!(validate(input).is_ok(), "got {:?}", validate(input).err());
    }

    #[test]
    fn frontmatter_before_sequence_header_is_skipped() {
        let input = "---\ntitle: Demo\n---\nsequenceDiagram\npar one\nA->>B: hi\nend\n";
        assert!(validate(input).is_ok(), "got {:?}", validate(input).err());
    }

    // --- Path 4: leading arrow ----------------------------------------

    #[test]
    fn leading_arrow_is_reported() {
        let input = "flowchart LR\n--> B\n";
        let err = validate(input).unwrap_err();
        assert!(matches!(
            err,
            ParseError::UnexpectedToken { expected, .. }
                if expected == "node identifier"
        ));
    }

    #[test]
    fn leading_thick_arrow_is_reported() {
        let input = "flowchart LR\n==> B\n";
        let err = validate(input).unwrap_err();
        assert!(matches!(err, ParseError::UnexpectedToken { .. }));
    }

    #[test]
    fn regular_edge_passes() {
        let input = "flowchart LR\nA --> B\n";
        assert!(validate(input).is_ok());
    }

    // --- Path 5: click directive quoting ------------------------------

    #[test]
    fn click_unbalanced_quote_is_reported() {
        let input = "flowchart LR\nA --> B\nclick A \"https://example.com\n";
        let err = validate(input).unwrap_err();
        assert!(matches!(
            err,
            ParseError::UnexpectedToken { expected, .. }
                if expected == "matching double quote"
        ));
    }

    #[test]
    fn click_balanced_passes() {
        let input = "flowchart LR\nA --> B\nclick A \"https://example.com\"\n";
        assert!(validate(input).is_ok());
    }

    #[test]
    fn arrow_and_click_inside_quoted_multiline_label_pass() {
        // A quoted multi-line label whose continuation lines look like an
        // arrow or a click directive is label text, not diagram syntax.
        let input =
            "flowchart TD\n  a[\"line1\n--> still a label\nclick me \"quote\nline4\"]\n  a --> b\n";
        assert!(validate(input).is_ok(), "got {:?}", validate(input).err());
    }

    #[test]
    fn leading_arrow_after_quoted_labels_reports_column() {
        let input = "flowchart LR\nA --> B\n  --> C\n";
        let err = validate(input).unwrap_err();
        assert!(
            matches!(
                err,
                ParseError::UnexpectedToken {
                    line: 3,
                    col: 3,
                    ..
                }
            ),
            "got {err:?}"
        );
    }

    // --- Path 6: sequence unknown participant -------------------------

    #[test]
    fn sequence_without_declarations_passes() {
        // Auto-creation applies -- no error.
        let input = "sequenceDiagram\nAlice->>Bob: hi\n";
        assert!(validate(input).is_ok());
    }

    #[test]
    fn sequence_declared_participants_match_passes() {
        let input = "sequenceDiagram\nparticipant Alice\nparticipant Bob\nAlice->>Bob: hi\n";
        assert!(validate(input).is_ok());
    }

    #[test]
    fn sequence_unknown_participant_on_right_is_reported() {
        let input = "sequenceDiagram\nparticipant Alice\nparticipant Bob\nAlice->>Carol: hi\n";
        let err = validate(input).unwrap_err();
        assert!(
            matches!(err, ParseError::UnknownParticipant { ref name, line: 4, .. }
                if name == "Carol"),
            "got {err:?}"
        );
    }

    #[test]
    fn sequence_unknown_participant_on_left_is_reported() {
        let input = "sequenceDiagram\nparticipant Alice\nparticipant Bob\nCarol->>Bob: hi\n";
        let err = validate(input).unwrap_err();
        assert!(matches!(err, ParseError::UnknownParticipant { .. }));
    }

    #[test]
    fn sequence_participant_as_alias_is_honored() {
        // Either the raw name OR the alias satisfies the reference.
        let input = "sequenceDiagram\nparticipant A as Alice\nA->>A: hi\n";
        assert!(validate(input).is_ok());
    }

    // --- Edge cases ---------------------------------------------------

    #[test]
    fn empty_input_passes() {
        assert!(validate("").is_ok());
    }

    #[test]
    fn comment_only_input_passes() {
        assert!(validate("%% just a comment\n%% and another\n").is_ok());
    }

    // --- Structured check mode ---------------------------------------

    fn check(input: &str) -> ValidationReport {
        check_mermaid(input, CheckOptions::default())
    }

    fn check_strict(input: &str) -> ValidationReport {
        check_mermaid(input, CheckOptions::strict())
    }

    #[test]
    fn check_valid_flowchart_is_clean() {
        let report = check("flowchart LR\n  A[Start] --> B{Decision}\n  B -->|Yes| C[Done]\n");
        assert!(report.is_valid());
        assert!(report.diagnostics.is_empty());
    }

    #[test]
    fn check_valid_sequence_is_clean() {
        let report = check(
            "sequenceDiagram\n  participant Alice\n  participant Bob\n  Alice->>Bob: Hi\n  alt ok\n    Bob-->>Alice: Yo\n  else fail\n    Bob-->>Alice: No\n  end\n",
        );
        assert!(report.is_valid());
        assert!(report.diagnostics.is_empty());
    }

    #[test]
    fn check_supported_init_options_are_clean() {
        let input = r##"%%{init: {"theme": "dark", "themeVariables": {"primaryColor": "#123456", "cScale3": "#abcdef", "pie1": "#000000"}, "flowchart": {"nodeSpacing": 50, "engine": "dagre"}, "timeline": {"defaultDirection": "TD"}, "mindmap": {"layoutAlgorithm": "tidy-tree"}, "pie": {"height": 400}}}%%
flowchart LR
  A --> B
"##;
        let report = check(input);
        assert!(
            report.diagnostics.is_empty(),
            "got {:?}",
            report.diagnostics
        );
    }

    #[test]
    fn check_unexpected_token_has_line_and_column() {
        let report = check("flowchart LR\nA --> B\n--> C\n");
        assert!(!report.is_valid());
        assert_eq!(report.error_count(), 1);
        let diagnostic = &report.diagnostics[0];
        assert_eq!(diagnostic.severity, Severity::Error);
        assert_eq!(diagnostic.code, "unexpected-token");
        assert_eq!(diagnostic.line, Some(3));
        assert_eq!(diagnostic.column, Some(1));
        assert!(diagnostic.message.contains("unexpected token '-->'"));
    }

    #[test]
    fn check_parser_level_syntax_error_has_line_and_column() {
        let report = check("flowchart LR\nA -->\n");
        assert!(!report.is_valid());
        let diagnostic = &report.diagnostics[0];
        assert_eq!(diagnostic.code, "parse-error");
        assert_eq!(diagnostic.line, Some(2));
        assert_eq!(diagnostic.column, Some(1));
        assert!(diagnostic.message.contains("invalid flowchart edge syntax"));
    }

    #[test]
    fn check_invalid_directive_has_line_and_column() {
        let report = check("%%{init: {theme dark}}%%\nflowchart LR\nA --> B\n");
        assert!(!report.is_valid());
        let diagnostic = &report.diagnostics[0];
        assert_eq!(diagnostic.code, "invalid-directive");
        assert_eq!(diagnostic.line, Some(1));
        assert_eq!(diagnostic.column, Some(1));
        assert_eq!(
            diagnostic.message.split(':').next(),
            Some("invalid directive 'init'")
        );
    }

    #[test]
    fn check_unclosed_subgraph_reports_line() {
        let report = check("flowchart LR\nsubgraph S\n  A --> B\n");
        assert!(!report.is_valid());
        let diagnostic = &report.diagnostics[0];
        assert_eq!(diagnostic.code, "unclosed-subgraph");
        assert_eq!(diagnostic.line, Some(2));
        assert_eq!(diagnostic.column, None);
    }

    #[test]
    fn check_unknown_participant_reports_line() {
        let input = "sequenceDiagram\nparticipant Alice\nparticipant Bob\nAlice->>Carol: hi\n";
        let report = check(input);
        assert!(!report.is_valid());
        let diagnostic = &report.diagnostics[0];
        assert_eq!(diagnostic.code, "unknown-participant");
        assert_eq!(diagnostic.line, Some(4));
        assert!(diagnostic.message.contains("Carol"));
    }

    #[test]
    fn check_warns_about_unsupported_directive() {
        let input = "%%{ custom: {\"x\": 1} }%%\nflowchart LR\n  A --> B\n";
        let report = check(input);
        assert!(report.is_valid(), "warnings must not fail non-strict check");
        assert_eq!(report.warning_count(), 1);
        let diagnostic = &report.diagnostics[0];
        assert_eq!(diagnostic.severity, Severity::Warning);
        assert_eq!(diagnostic.code, "unsupported-directive");
        assert_eq!(diagnostic.line, Some(1));
        assert_eq!(diagnostic.column, Some(1));
        assert!(diagnostic.message.contains("'custom'"));
    }

    #[test]
    fn check_warns_about_ignored_init_options() {
        let input = "%%{init: {\"bogus\": true, \"flowchart\": {\"nodeSpacing\": 10, \"wrongKnob\": 2}, \"themeVariables\": {\"primaryColor\": \"#fff\", \"nope\": \"#000\"}}}%%\nflowchart LR\n  A --> B\n";
        let report = check(input);
        assert!(report.is_valid());
        let codes: Vec<&str> = report.diagnostics.iter().map(|d| d.code.as_str()).collect();
        assert_eq!(
            codes,
            vec![
                "ignored-init-option",
                "ignored-init-option",
                "ignored-init-option"
            ]
        );
        let messages: Vec<&str> = report
            .diagnostics
            .iter()
            .map(|d| d.message.as_str())
            .collect();
        assert!(messages.iter().any(|m| m.contains("'bogus'")));
        assert!(messages.iter().any(|m| m.contains("'flowchart.wrongKnob'")));
        assert!(messages.iter().any(|m| m.contains("'themeVariables.nope'")));
        assert!(report.diagnostics.iter().all(|d| d.line == Some(1)));
    }

    #[test]
    fn check_warns_when_earlier_init_directive_is_overridden() {
        let input = "%%{init: {\"theme\": \"dark\"}}%%\n%%{init: {\"theme\": \"forest\"}}%%\nflowchart LR\n  A --> B\n";
        let report = check(input);
        assert!(report.is_valid());
        assert_eq!(report.diagnostics.len(), 1);
        assert_eq!(report.diagnostics[0].code, "overridden-directive");
        assert_eq!(report.diagnostics[0].line, Some(1));
    }

    #[test]
    fn check_warns_about_undefined_inline_class() {
        let input = "flowchart LR\n  classDef known fill:#f00\n  A:::missing --> B:::known\n";
        let report = check(input);
        assert!(report.is_valid());
        assert_eq!(report.diagnostics.len(), 1, "got {:?}", report.diagnostics);
        let diagnostic = &report.diagnostics[0];
        assert_eq!(diagnostic.severity, Severity::Warning);
        assert_eq!(diagnostic.code, "undefined-class");
        assert_eq!(diagnostic.line, Some(3));
        assert_eq!(diagnostic.column, Some(7));
        assert!(diagnostic.message.contains("'missing'"));
    }

    #[test]
    fn check_warns_about_undefined_class_statement_reference() {
        let input =
            "flowchart LR\n  classDef known fill:#f00\n  A --> B\n  class A known,missing\n";
        let report = check(input);
        assert!(report.is_valid());
        let undefined: Vec<&Diagnostic> = report
            .diagnostics
            .iter()
            .filter(|d| d.code == "undefined-class")
            .collect();
        assert_eq!(undefined.len(), 1, "got {:?}", report.diagnostics);
        assert_eq!(undefined[0].line, Some(4));
        assert_eq!(undefined[0].column, Some(17));
        assert!(undefined[0].message.contains("'missing'"));
    }

    #[test]
    fn check_defined_class_reference_does_not_warn() {
        let input =
            "flowchart LR\n  classDef known fill:#f00\n  A:::known --> B\n  class B known\n";
        let report = check(input);
        assert!(report.is_valid());
        assert!(
            report.diagnostics.is_empty(),
            "got {:?}",
            report.diagnostics
        );
    }

    #[test]
    fn check_warns_about_unrecognized_sequence_statement() {
        let input =
            "sequenceDiagram\n  participant A\n  participant B\n  A->>B: hi\n  frobnicate A\n";
        let report = check(input);
        assert!(report.is_valid());
        assert_eq!(report.diagnostics.len(), 1);
        let diagnostic = &report.diagnostics[0];
        assert_eq!(diagnostic.code, "unrecognized-statement");
        assert_eq!(diagnostic.line, Some(5));
        assert_eq!(diagnostic.column, Some(3));
        assert!(diagnostic.message.contains("frobnicate A"));
    }

    #[test]
    fn check_strict_promotes_warnings_to_errors() {
        let input = "flowchart LR\n  A:::missing --> B\n";
        let relaxed = check(input);
        assert!(relaxed.is_valid());
        assert_eq!(relaxed.warning_count(), 1);
        assert_eq!(relaxed.error_count(), 0);

        let strict = check_strict(input);
        assert!(!strict.is_valid());
        assert_eq!(strict.warning_count(), 0);
        assert_eq!(strict.error_count(), 1);
        assert_eq!(strict.diagnostics[0].severity, Severity::Error);
        assert_eq!(strict.diagnostics[0].code, "undefined-class");
    }

    #[test]
    fn check_report_json_shape() {
        let report = check("flowchart LR\nA --> B\n--> C\n");
        let value = serde_json::to_value(&report).expect("serialize report");
        assert_eq!(value["valid"], false);
        let diagnostic = &value["diagnostics"][0];
        assert_eq!(diagnostic["severity"], "error");
        assert_eq!(diagnostic["code"], "unexpected-token");
        assert_eq!(diagnostic["line"], 3);
        assert_eq!(diagnostic["column"], 1);
    }

    #[test]
    fn check_warns_about_unrecognized_flowchart_statement() {
        let input = "flowchart LR\n  A --> B\n  frobnicate A\n";
        let report = check(input);
        assert!(report.is_valid());
        assert_eq!(report.diagnostics.len(), 1, "got {:?}", report.diagnostics);
        let diagnostic = &report.diagnostics[0];
        assert_eq!(diagnostic.code, "unrecognized-statement");
        assert_eq!(diagnostic.line, Some(3));
        assert_eq!(diagnostic.column, Some(3));
        assert!(diagnostic.message.contains("frobnicate A"));
    }

    #[test]
    fn check_does_not_treat_class_stereotype_as_leading_arrow() {
        let input = "classDiagram\n  class Shape {\n    <<interface>>\n    +area() double\n  }\n  class Circle\n  Shape <|-- Circle\n";
        let report = check(input);
        assert!(
            report.diagnostics.is_empty(),
            "got {:?}",
            report.diagnostics
        );
    }

    #[test]
    fn check_accepts_create_participant_and_par_over_frames() {
        let input = "sequenceDiagram\n  participant Client\n  create participant Worker\n  Client->>Worker: start\n  par_over pipelined\n    Worker->>Worker: work\n  end\n";
        let report = check(input);
        assert!(
            report.diagnostics.is_empty(),
            "got {:?}",
            report.diagnostics
        );
    }
}
