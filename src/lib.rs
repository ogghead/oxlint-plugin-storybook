//! Library root for oxlint-plugin-storybook.
//!
//! A fast Rust linter for Storybook story files, checking CSF compliance
//! and enforcing best practices.

// Relax strict restriction lints in test code — panics, unwraps, and indexing are
// idiomatic in tests and don't carry production risk.
#![cfg_attr(
    test,
    allow(clippy::indexing_slicing, clippy::unwrap_used, clippy::panic,)
)]

pub mod cli;
pub mod csf;
pub mod diagnostic;
pub mod error;
pub mod file_discovery;
pub mod parser;
pub mod rule;
pub mod rules;

use clap::Parser as _;
use miette::Context;
use oxc::allocator::Allocator;

use cli::Cli;
use csf::extract_csf_info;
use diagnostic::format_diagnostics;
use parser::parse_file;
use rule::{LintContext, LintDiagnostic, Rule, Severity};
use rules::all_rules;

/// Exit code when lint errors are found.
pub const EXIT_LINT_ERROR: i32 = 1;
/// Exit code when the tool itself encounters an error.
pub const EXIT_TOOL_ERROR: i32 = 2;

/// Initialize the application and run the linter.
///
/// Sets up the miette error handler and tracing subscriber,
/// parses CLI arguments, discovers story files, and lints them.
///
/// Returns the process exit code (0 = success, 1 = lint errors, 2 = tool error).
pub fn run() -> miette::Result<i32> {
    miette::set_hook(Box::new(|_| {
        Box::new(miette::MietteHandlerOpts::new().build())
    }))?;

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();

    match run_lint(&cli) {
        Ok(error_count) => {
            if error_count > 0 {
                tracing::info!(
                    "Found {error_count} error{}",
                    if error_count == 1 { "" } else { "s" }
                );
                Ok(EXIT_LINT_ERROR)
            } else {
                Ok(0)
            }
        }
        Err(e) => {
            tracing::error!("Tool error: {e:?}");
            Ok(EXIT_TOOL_ERROR)
        }
    }
}

/// Run linting on discovered files. Returns the total number of error-level diagnostics.
fn run_lint(cli: &Cli) -> miette::Result<usize> {
    let enabled_rules = build_rule_set(&cli.enable, &cli.disable);

    let files = file_discovery::discover_story_files(&cli.paths, &cli.pattern)
        .wrap_err("failed to discover story files")?;

    if files.is_empty() {
        tracing::info!("No story files found");
        return Ok(0);
    }

    tracing::debug!("Found {} story file(s)", files.len());

    let mut total_errors: usize = 0;
    let mut total_warnings: usize = 0;

    for file_path in &files {
        let source_text = std::fs::read_to_string(file_path)
            .map_err(|e| miette::miette!("failed to read {}: {e}", file_path.display()))?;

        let diagnostics = lint_file(&source_text, file_path, &enabled_rules)?;

        if !diagnostics.is_empty() {
            format_diagnostics(&diagnostics, file_path, &source_text, cli.format);

            for diag in &diagnostics {
                match diag.severity {
                    Severity::Error => total_errors = total_errors.saturating_add(1),
                    Severity::Warning => total_warnings = total_warnings.saturating_add(1),
                }
            }
        }
    }

    if total_errors > 0 || total_warnings > 0 {
        tracing::info!(
            "Lint results: {total_errors} error(s), {total_warnings} warning(s) in {} file(s)",
            files.len(),
        );
    }

    Ok(total_errors)
}

/// Lint a single file and return all diagnostics.
fn lint_file(
    source_text: &str,
    file_path: &std::path::Path,
    rules: &[Box<dyn Rule>],
) -> miette::Result<Vec<LintDiagnostic>> {
    let allocator = Allocator::default();

    let parse_result = parse_file(&allocator, source_text, file_path)?;

    // Log parse errors but continue linting.
    for error in &parse_result.errors {
        tracing::warn!("Parse error in {}: {error}", file_path.display(),);
    }

    let csf_info = extract_csf_info(&parse_result.program);

    let ctx = LintContext {
        program: &parse_result.program,
        source_text,
        file_path,
        csf_info: &csf_info,
    };

    let mut diagnostics = Vec::new();
    for rule in rules {
        diagnostics.extend(rule.run(&ctx));
    }

    Ok(diagnostics)
}

/// Build the set of rules to run, filtered by `--enable` and `--disable`.
fn build_rule_set(enable: &[String], disable: &[String]) -> Vec<Box<dyn Rule>> {
    let mut rules = all_rules();

    if !enable.is_empty() {
        rules.retain(|r| enable.iter().any(|name| name == r.meta().name));
    }

    if !disable.is_empty() {
        rules.retain(|r| !disable.iter().any(|name| name == r.meta().name));
    }

    rules
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_lint_file_with_valid_story() {
        let source = "export default { component: 'Button' }; export const Primary = {};";
        let rules = all_rules();
        let diags =
            lint_file(source, Path::new("test.stories.ts"), &rules).unwrap_or_else(|_| Vec::new());
        assert!(
            diags.is_empty(),
            "valid story should produce no diagnostics"
        );
    }

    #[test]
    fn test_lint_file_missing_default_export() {
        let source = "export const Primary = {};";
        let rules = all_rules();
        let diags =
            lint_file(source, Path::new("test.stories.ts"), &rules).unwrap_or_else(|_| Vec::new());
        assert!(
            diags.iter().any(|d| d.rule_name == "default-exports"),
            "should report missing default export"
        );
    }

    #[test]
    fn test_build_rule_set_enable_filter() {
        let rules = build_rule_set(&["default-exports".to_owned()], &[]);
        assert_eq!(rules.len(), 1, "should only have one rule enabled");
        assert_eq!(
            rules[0].meta().name,
            "default-exports",
            "wrong rule enabled"
        );
    }

    #[test]
    fn test_build_rule_set_disable_filter() {
        let all_count = all_rules().len();
        let rules = build_rule_set(&[], &["default-exports".to_owned()]);
        assert_eq!(
            rules.len(),
            all_count.saturating_sub(1),
            "should have one fewer rule"
        );
        assert!(
            rules.iter().all(|r| r.meta().name != "default-exports"),
            "disabled rule should be absent"
        );
    }
}
