//! Rule: `use-storybook-testing-library`
//!
//! Do not import from `@testing-library/*`; use `@storybook/test` (or the
//! legacy `@storybook/testing-library`) instead.

use oxc::ast::ast::Statement;

use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};

/// Do not import from `@testing-library/*`.
#[derive(Debug)]
pub struct UseStorybookTestingLibrary;

impl Rule for UseStorybookTestingLibrary {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "use-storybook-testing-library",
            description: "Do not import from `@testing-library/*`; use `@storybook/test` instead",
            category: Category::AddonInteractions,
            default_severity: Severity::Error,
        }
    }

    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic> {
        let mut diagnostics = Vec::new();

        for stmt in &ctx.program.body {
            let Statement::ImportDeclaration(decl) = stmt else {
                continue;
            };

            let source = decl.source.value.as_str();
            if source.starts_with("@testing-library/") {
                diagnostics.push(LintDiagnostic {
                    rule_name: "use-storybook-testing-library",
                    message: format!(
                        "Import from `{source}` should use `@storybook/test` instead",
                    ),
                    span: decl.span,
                    severity: Severity::Error,
                    help: Some(
                        "Replace `@testing-library/*` imports with `@storybook/test`".to_owned(),
                    ),
                });
            }
        }

        diagnostics
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csf::extract_csf_info;
    use crate::rule::LintContext;
    use oxc::allocator::Allocator;
    use oxc::parser::Parser;
    use oxc::span::SourceType;
    use std::path::Path;

    /// Helper: parse source and run the rule.
    fn lint(source: &str) -> Vec<LintDiagnostic> {
        let allocator = Allocator::default();
        let source_type = SourceType::tsx();
        let ret = Parser::new(&allocator, source, source_type).parse();
        let csf_info = extract_csf_info(&ret.program);
        let ctx = LintContext {
            program: &ret.program,
            source_text: source,
            file_path: Path::new("test.stories.tsx"),
            csf_info: &csf_info,
        };
        UseStorybookTestingLibrary.run(&ctx)
    }

    #[test]
    fn test_reports_testing_library_react() {
        let diags = lint("import { render } from '@testing-library/react';");
        assert_eq!(diags.len(), 1, "should report @testing-library import");
        assert_eq!(
            diags[0].rule_name, "use-storybook-testing-library",
            "rule name mismatch"
        );
    }

    #[test]
    fn test_reports_testing_library_user_event() {
        let diags = lint("import userEvent from '@testing-library/user-event';");
        assert_eq!(diags.len(), 1, "should report @testing-library/user-event");
    }

    #[test]
    fn test_passes_storybook_test() {
        let diags = lint("import { expect } from '@storybook/test';");
        assert!(diags.is_empty(), "should pass @storybook/test import");
    }

    #[test]
    fn test_passes_storybook_testing_library() {
        let diags = lint("import { within } from '@storybook/testing-library';");
        assert!(
            diags.is_empty(),
            "should pass @storybook/testing-library import"
        );
    }

    #[test]
    fn test_passes_unrelated_import() {
        let diags = lint("import React from 'react';");
        assert!(diags.is_empty(), "should pass unrelated import");
    }
}
