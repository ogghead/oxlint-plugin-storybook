// Relax strict restriction lints in test code — panics, unwraps, and indexing are
// idiomatic in tests and don't carry production risk.
#![allow(clippy::indexing_slicing, clippy::unwrap_used, clippy::panic)]

//! Integration tests for oxlint-plugin-storybook.
//!
//! These tests exercise the full pipeline: parse → extract CSF → run rules → check diagnostics.
//! Fixture files in `tests/fixtures/` represent real-world story files.

use std::path::Path;

use oxc::allocator::Allocator;
use oxlint_plugin_storybook::csf::extract_csf_info;
use oxlint_plugin_storybook::parser::parse_file;
use oxlint_plugin_storybook::rule::{LintContext, LintDiagnostic};
use oxlint_plugin_storybook::rules::all_rules;

/// Lint a fixture file using all rules and return the diagnostics.
fn lint_fixture(fixture_path: &str) -> Vec<LintDiagnostic> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture_path);
    let source_text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));

    let allocator = Allocator::default();
    let parse_result = parse_file(&allocator, &source_text, &path)
        .unwrap_or_else(|e| panic!("failed to parse {}: {e}", path.display()));

    let csf_info = extract_csf_info(&parse_result.program);
    let ctx = LintContext {
        program: &parse_result.program,
        source_text: &source_text,
        file_path: &path,
        csf_info: &csf_info,
    };

    let rules = all_rules();
    let mut diagnostics = Vec::new();
    for rule in &rules {
        diagnostics.extend(rule.run(&ctx));
    }
    diagnostics
}

// ── Valid fixtures (zero diagnostics) ────────────────────────────────

#[test]
fn valid_basic_story() {
    let diags = lint_fixture("valid/basic.stories.tsx");
    assert!(
        diags.is_empty(),
        "valid basic story should produce no diagnostics, got: {diags:?}"
    );
}

#[test]
fn valid_custom_name() {
    let diags = lint_fixture("valid/with_custom_name.stories.ts");
    assert!(
        diags.is_empty(),
        "story with non-redundant custom name should produce no diagnostics, got: {diags:?}"
    );
}

#[test]
fn valid_satisfies_meta() {
    let diags = lint_fixture("valid/satisfies_meta.stories.tsx");
    assert!(
        diags.is_empty(),
        "story using `satisfies Meta` should produce no diagnostics, got: {diags:?}"
    );
}

// ── Invalid fixtures (specific rule violations) ─────────────────────

#[test]
fn invalid_missing_default_export() {
    let diags = lint_fixture("invalid/missing_default_export.stories.ts");
    assert!(
        diags.iter().any(|d| d.rule_name == "default-exports"),
        "should report missing default export, got: {diags:?}"
    );
}

#[test]
fn invalid_no_story_exports() {
    let diags = lint_fixture("invalid/no_story_exports.stories.ts");
    assert!(
        diags.iter().any(|d| d.rule_name == "story-exports"),
        "should report missing story exports, got: {diags:?}"
    );
}

#[test]
fn invalid_stories_of() {
    let diags = lint_fixture("invalid/stories_of.stories.ts");
    assert!(
        diags.iter().any(|d| d.rule_name == "no-stories-of"),
        "should report deprecated storiesOf usage, got: {diags:?}"
    );
}

#[test]
fn invalid_hierarchy_separator() {
    let diags = lint_fixture("invalid/hierarchy_separator.stories.ts");
    assert!(
        diags.iter().any(|d| d.rule_name == "hierarchy-separator"),
        "should report deprecated hierarchy separator, got: {diags:?}"
    );
}

#[test]
fn invalid_redundant_name() {
    let diags = lint_fixture("invalid/redundant_name.stories.ts");
    assert!(
        diags
            .iter()
            .any(|d| d.rule_name == "no-redundant-story-name"),
        "should report redundant story name, got: {diags:?}"
    );
}

// ── New rule violations ──────────────────────────────────────────────

#[test]
fn invalid_missing_component() {
    let diags = lint_fixture("invalid/missing_component.stories.ts");
    assert!(
        diags.iter().any(|d| d.rule_name == "csf-component"),
        "should report missing component property, got: {diags:?}"
    );
}

#[test]
fn invalid_title_in_meta() {
    let diags = lint_fixture("invalid/title_in_meta.stories.ts");
    assert!(
        diags
            .iter()
            .any(|d| d.rule_name == "no-title-property-in-meta"),
        "should report title property in meta, got: {diags:?}"
    );
}

#[test]
fn invalid_non_pascal_case() {
    let diags = lint_fixture("invalid/non_pascal_case.stories.ts");
    assert!(
        diags.iter().any(|d| d.rule_name == "prefer-pascal-case"),
        "should report non-PascalCase export, got: {diags:?}"
    );
}

#[test]
fn invalid_meta_identifier_props() {
    let diags = lint_fixture("invalid/meta_identifier_props.stories.ts");
    assert!(
        diags
            .iter()
            .any(|d| d.rule_name == "meta-inline-properties"),
        "should report identifier meta property, got: {diags:?}"
    );
}

#[test]
fn invalid_meta_as_type() {
    let diags = lint_fixture("invalid/meta_as_type.stories.ts");
    assert!(
        diags.iter().any(|d| d.rule_name == "meta-satisfies-type"),
        "should report `as` type assertion, got: {diags:?}"
    );
}

#[test]
fn invalid_testing_library_import() {
    let diags = lint_fixture("invalid/testing_library_import.stories.ts");
    assert!(
        diags
            .iter()
            .any(|d| d.rule_name == "use-storybook-testing-library"),
        "should report @testing-library import, got: {diags:?}"
    );
}

#[test]
fn invalid_global_expect() {
    let diags = lint_fixture("invalid/global_expect.stories.ts");
    assert!(
        diags.iter().any(|d| d.rule_name == "use-storybook-expect"),
        "should report global expect() usage, got: {diags:?}"
    );
}

#[test]
fn invalid_unawaited_interactions() {
    let diags = lint_fixture("invalid/unawaited_interactions.stories.ts");
    assert!(
        diags.iter().any(|d| d.rule_name == "await-interactions"),
        "should report unawaited interaction call, got: {diags:?}"
    );
}

#[test]
fn invalid_missing_play_context() {
    let diags = lint_fixture("invalid/missing_play_context.stories.ts");
    assert!(
        diags
            .iter()
            .any(|d| d.rule_name == "context-in-play-function"),
        "should report missing context in play function call, got: {diags:?}"
    );
}

// ── Valid fixture with play function ────────────────────────────────

#[test]
fn valid_play_function() {
    let diags = lint_fixture("valid/with_play_function.stories.ts");
    assert!(
        diags.is_empty(),
        "valid play function story should produce no diagnostics, got: {diags:?}"
    );
}

// ── Rule filtering ──────────────────────────────────────────────────

#[test]
fn lint_with_single_rule() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/invalid/missing_default_export.stories.ts");
    let source_text = std::fs::read_to_string(&path).unwrap();

    let allocator = Allocator::default();
    let parse_result = parse_file(&allocator, &source_text, &path).unwrap();
    let csf_info = extract_csf_info(&parse_result.program);
    let ctx = LintContext {
        program: &parse_result.program,
        source_text: &source_text,
        file_path: &path,
        csf_info: &csf_info,
    };

    // Only run the story-exports rule (not default-exports)
    let rules = all_rules();
    let story_exports_rule: Vec<_> = rules
        .into_iter()
        .filter(|r| r.meta().name == "story-exports")
        .collect();

    let mut diagnostics = Vec::new();
    for rule in &story_exports_rule {
        diagnostics.extend(rule.run(&ctx));
    }

    // story-exports skips files without a default export, so no diagnostic expected
    assert!(
        diagnostics.is_empty(),
        "story-exports should not fire when there is no default export, got: {diagnostics:?}"
    );
}

// ── stories_of suppresses CSF rules ─────────────────────────────────

#[test]
fn stories_of_suppresses_default_exports_rule() {
    let diags = lint_fixture("invalid/stories_of.stories.ts");

    // The file has no default export, but default-exports should NOT fire
    // because the file uses storiesOf (legacy API).
    assert!(
        !diags.iter().any(|d| d.rule_name == "default-exports"),
        "default-exports should be suppressed when storiesOf is used, got: {diags:?}"
    );

    // But no-stories-of should still fire.
    assert!(
        diags.iter().any(|d| d.rule_name == "no-stories-of"),
        "no-stories-of should still report, got: {diags:?}"
    );
}
