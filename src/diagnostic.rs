//! Diagnostic formatting and output.
//!
//! Converts [`LintDiagnostic`]s into user-facing output in multiple formats.

use std::path::Path;

use miette::{LabeledSpan, MietteDiagnostic, NamedSource};
use serde::Serialize;

use crate::cli::OutputFormat;
use crate::rule::{LintDiagnostic, Severity};

/// JSON-serializable diagnostic.
#[derive(Debug, Serialize)]
struct JsonDiagnostic<'a> {
    /// Rule name.
    rule: &'a str,
    /// Severity level.
    severity: &'a str,
    /// Diagnostic message.
    message: &'a str,
    /// File path.
    file: &'a str,
    /// 1-based line number.
    line: usize,
    /// 1-based column number.
    column: usize,
    /// Optional help text.
    #[serde(skip_serializing_if = "Option::is_none")]
    help: Option<&'a str>,
}

/// Format and write diagnostics to stderr.
pub fn format_diagnostics(
    diagnostics: &[LintDiagnostic],
    file_path: &Path,
    source_text: &str,
    format: OutputFormat,
) {
    for diag in diagnostics {
        match format {
            OutputFormat::Pretty => format_pretty(diag, file_path, source_text),
            OutputFormat::Json => format_json(diag, file_path, source_text),
            OutputFormat::Compact => format_compact(diag, file_path, source_text),
        }
    }
}

/// Compute (line, column) from a byte offset in source text.
///
/// Both line and column are 1-based.
fn line_col(source: &str, byte_offset: u32) -> (usize, usize) {
    #[allow(clippy::as_conversions)]
    let offset = (byte_offset as usize).min(source.len());
    let mut line: usize = 1;
    let mut col: usize = 1;

    for (i, ch) in source.char_indices() {
        if i >= offset {
            break;
        }
        if ch == '\n' {
            line = line.saturating_add(1);
            col = 1;
        } else {
            col = col.saturating_add(1);
        }
    }

    (line, col)
}

/// Format a diagnostic as rich miette output.
fn format_pretty(diag: &LintDiagnostic, file_path: &Path, source_text: &str) {
    let severity = match diag.severity {
        Severity::Warning => miette::Severity::Warning,
        Severity::Error => miette::Severity::Error,
    };

    #[allow(clippy::as_conversions)]
    let label = LabeledSpan::at(diag.span.start as usize..diag.span.end as usize, "here");

    let mut miette_diag = MietteDiagnostic::new(&diag.message)
        .with_code(format!("storybook/{}", diag.rule_name))
        .with_severity(severity)
        .with_labels(vec![label]);

    if let Some(help) = &diag.help {
        miette_diag = miette_diag.with_help(help);
    }

    let source = NamedSource::new(file_path.display().to_string(), source_text.to_owned());

    let report = miette::Report::new(miette_diag).with_source_code(source);
    tracing::error!("{report:?}");
}

/// Format a diagnostic as a JSON line.
fn format_json(diag: &LintDiagnostic, file_path: &Path, source_text: &str) {
    let (line, column) = line_col(source_text, diag.span.start);
    let file_str = file_path.display().to_string();

    let json_diag = JsonDiagnostic {
        rule: diag.rule_name,
        severity: match diag.severity {
            Severity::Warning => "warning",
            Severity::Error => "error",
        },
        message: &diag.message,
        file: &file_str,
        line,
        column,
        help: diag.help.as_deref(),
    };

    // serde_json::to_string won't fail for these simple types.
    if let Ok(json) = serde_json::to_string(&json_diag) {
        tracing::error!("{json}");
    }
}

/// Format a diagnostic as a compact one-liner.
fn format_compact(diag: &LintDiagnostic, file_path: &Path, source_text: &str) {
    let (line, column) = line_col(source_text, diag.span.start);
    tracing::error!(
        "{}:{}:{}: {}[storybook/{}] {}",
        file_path.display(),
        line,
        column,
        diag.severity,
        diag.rule_name,
        diag.message,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_col_first_char() {
        let (line, col) = line_col("hello\nworld", 0);
        assert_eq!((line, col), (1, 1), "first char should be line 1, col 1");
    }

    #[test]
    fn test_line_col_second_line() {
        let (line, col) = line_col("hello\nworld", 6);
        assert_eq!((line, col), (2, 1), "first char of second line");
    }

    #[test]
    fn test_line_col_mid_line() {
        let (line, col) = line_col("hello\nworld", 8);
        assert_eq!((line, col), (2, 3), "third char of second line");
    }
}
