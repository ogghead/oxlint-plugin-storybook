//! Rule trait and supporting types.
//!
//! Defines the interface that all lint rules implement, plus the context
//! and diagnostic types used during linting.

use std::path::Path;

use oxc::ast::ast::Program;
use oxc::span::Span;

use crate::csf::CsfInfo;

/// Severity of a lint diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// A warning that does not cause a non-zero exit code.
    Warning,
    /// An error that causes exit code 1.
    Error,
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Warning => write!(f, "warning"),
            Self::Error => write!(f, "error"),
        }
    }
}

/// Category for grouping rules into configuration presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// Core CSF structure rules.
    Csf,
    /// Stricter CSF rules (no `storiesOf`, no manual titles).
    CsfStrict,
    /// Recommended best practices.
    Recommended,
    /// Testing and addon-interactions rules.
    AddonInteractions,
}

/// Metadata about a lint rule.
#[derive(Debug, Clone)]
pub struct RuleMeta {
    /// Unique rule name, e.g. `"default-exports"`.
    pub name: &'static str,
    /// Human-readable description.
    pub description: &'static str,
    /// Rule category.
    pub category: Category,
    /// Default severity.
    pub default_severity: Severity,
}

/// A single lint diagnostic produced by a rule.
#[derive(Debug, Clone)]
pub struct LintDiagnostic {
    /// Which rule produced this diagnostic.
    pub rule_name: &'static str,
    /// Diagnostic message.
    pub message: String,
    /// Byte offset span in source text.
    pub span: Span,
    /// Severity.
    pub severity: Severity,
    /// Optional help text for the user.
    pub help: Option<String>,
}

/// Context provided to each rule during linting.
pub struct LintContext<'a> {
    /// The parsed program AST.
    pub program: &'a Program<'a>,
    /// Source text of the file.
    pub source_text: &'a str,
    /// File path (for diagnostics and pattern-based logic).
    pub file_path: &'a Path,
    /// Pre-extracted CSF information.
    pub csf_info: &'a CsfInfo<'a>,
}

/// Trait that all lint rules implement.
pub trait Rule: std::fmt::Debug + Send + Sync {
    /// Return metadata about this rule.
    fn meta(&self) -> RuleMeta;

    /// Run the rule against a parsed file.
    ///
    /// Returns a list of diagnostics (empty if the file passes).
    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic>;
}
