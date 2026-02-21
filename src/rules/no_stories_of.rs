//! Rule: `no-stories-of`
//!
//! Disallows the deprecated `storiesOf` API imported from `@storybook/*`.

use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};
use oxc::span::Span;

/// No deprecated `storiesOf` API.
#[derive(Debug)]
pub struct NoStoriesOf;

impl Rule for NoStoriesOf {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "no-stories-of",
            description: "Disallow the deprecated storiesOf API",
            category: Category::CsfStrict,
            default_severity: Severity::Error,
        }
    }

    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic> {
        if !ctx.csf_info.has_stories_of_import {
            return Vec::new();
        }

        vec![LintDiagnostic {
            rule_name: "no-stories-of",
            message: "Do not use the deprecated `storiesOf` API".to_owned(),
            span: ctx
                .csf_info
                .stories_of_import_span
                .unwrap_or(Span::new(0, 0)),
            severity: Severity::Error,
            help: Some(
                "Migrate to Component Story Format (CSF): https://storybook.js.org/docs/api/csf"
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
        NoStoriesOf.run(&ctx)
    }

    #[test]
    fn test_reports_stories_of_import() {
        let diags = lint("import { storiesOf } from '@storybook/react';");
        assert_eq!(diags.len(), 1, "should report storiesOf usage");
        assert_eq!(diags[0].rule_name, "no-stories-of", "rule name mismatch");
    }

    #[test]
    fn test_passes_without_stories_of() {
        let diags = lint("export default { component: Button }; export const Primary = {};");
        assert!(diags.is_empty(), "should pass without storiesOf");
    }

    #[test]
    fn test_ignores_non_storybook_import() {
        let diags = lint("import { storiesOf } from 'other-package';");
        assert!(
            diags.is_empty(),
            "should ignore storiesOf from non-storybook packages"
        );
    }
}
