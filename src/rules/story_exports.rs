//! Rule: `story-exports`
//!
//! Story files must have at least one named export that qualifies as a story.

use crate::csf::is_story_export;
use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};
use oxc::span::Span;

/// Story files must have at least one named story export.
#[derive(Debug)]
pub struct StoryExports;

impl Rule for StoryExports {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "story-exports",
            description: "Story files must have at least one named story export",
            category: Category::Csf,
            default_severity: Severity::Error,
        }
    }

    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic> {
        // If using storiesOf API, skip (different pattern).
        if ctx.csf_info.has_stories_of_import {
            return Vec::new();
        }

        // If no default export, skip (that's default-exports' job).
        if !ctx.csf_info.has_default_export {
            return Vec::new();
        }

        let has_story = ctx
            .csf_info
            .named_exports
            .iter()
            .any(|e| is_story_export(e.name));

        if has_story {
            return Vec::new();
        }

        vec![LintDiagnostic {
            rule_name: "story-exports",
            message: "Story file has no named story exports".to_owned(),
            span: ctx.csf_info.default_export_span.unwrap_or(Span::new(0, 0)),
            severity: Severity::Error,
            help: Some(
                "Add at least one named story export, e.g. `export const Primary = {}`".to_owned(),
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
        StoryExports.run(&ctx)
    }

    #[test]
    fn test_reports_no_story_exports() {
        let diags = lint("export default { component: Button };");
        assert_eq!(diags.len(), 1, "should report exactly one error");
        assert_eq!(diags[0].rule_name, "story-exports", "rule name mismatch");
    }

    #[test]
    fn test_passes_with_story_export() {
        let diags = lint("export default { component: Button }; export const Primary = {};");
        assert!(diags.is_empty(), "should report no errors");
    }

    #[test]
    fn test_skips_reserved_exports() {
        let diags = lint(
            "export default { component: Button }; export const __namedExportsOrder = ['Primary'];",
        );
        assert_eq!(
            diags.len(),
            1,
            "reserved exports should not count as stories"
        );
    }

    #[test]
    fn test_skips_when_no_default_export() {
        let diags = lint("export const Primary = {};");
        assert!(
            diags.is_empty(),
            "should not report when there's no default export"
        );
    }

    #[test]
    fn test_skips_stories_of() {
        let diags = lint(
            "import { storiesOf } from '@storybook/react'; storiesOf('Button', module).add('primary', () => {});",
        );
        assert!(diags.is_empty(), "should skip when storiesOf is imported");
    }
}
