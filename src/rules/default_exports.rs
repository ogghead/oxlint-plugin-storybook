//! Rule: `default-exports`
//!
//! Story files must have a default export containing the story meta object.

use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};
use oxc::span::Span;

/// Story files must have a default export.
#[derive(Debug)]
pub struct DefaultExports;

impl Rule for DefaultExports {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "default-exports",
            description: "Story files must have a default export (meta object)",
            category: Category::Csf,
            default_severity: Severity::Error,
        }
    }

    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic> {
        // If using storiesOf API, skip this rule (different export pattern).
        if ctx.csf_info.has_stories_of_import {
            return Vec::new();
        }

        if ctx.csf_info.has_default_export {
            return Vec::new();
        }

        vec![LintDiagnostic {
            rule_name: "default-exports",
            message: "Story file is missing a default export".to_owned(),
            span: Span::new(0, 0),
            severity: Severity::Error,
            help: Some(
                "Add a default export with the story meta: `export default { component: MyComponent }`"
                    .to_owned(),
            ),
        }]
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
        DefaultExports.run(&ctx)
    }

    #[test]
    fn test_reports_missing_default_export() {
        let diags = lint("export const Primary = {};");
        assert_eq!(diags.len(), 1, "should report exactly one error");
        assert_eq!(diags[0].rule_name, "default-exports", "rule name mismatch");
    }

    #[test]
    fn test_passes_with_default_export() {
        let diags = lint("export default {}; export const Primary = {};");
        assert!(diags.is_empty(), "should report no errors");
    }

    #[test]
    fn test_skips_when_stories_of_used() {
        let diags =
            lint("import { storiesOf } from '@storybook/react'; storiesOf('Button', module);");
        assert!(diags.is_empty(), "should skip when storiesOf is imported");
    }
}
