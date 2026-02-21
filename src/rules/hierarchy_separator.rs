//! Rule: `hierarchy-separator`
//!
//! The `title` property in the meta object must not contain deprecated `|`
//! separators. Use `/` instead.

use crate::csf::MetaPropertyValue;
use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};

/// No deprecated `|` separators in story hierarchy titles.
#[derive(Debug)]
pub struct HierarchySeparator;

impl Rule for HierarchySeparator {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "hierarchy-separator",
            description: "Disallow deprecated `|` separator in story titles",
            category: Category::Recommended,
            default_severity: Severity::Warning,
        }
    }

    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic> {
        let mut diagnostics = Vec::new();

        for prop in &ctx.csf_info.meta_properties {
            if prop.name != "title" {
                continue;
            }

            if let MetaPropertyValue::StringLiteral(value) = &prop.value
                && value.contains('|')
            {
                diagnostics.push(LintDiagnostic {
                    rule_name: "hierarchy-separator",
                    message: "Use `/` instead of `|` as a hierarchy separator in story titles"
                        .to_owned(),
                    span: prop.span,
                    severity: Severity::Warning,
                    help: Some("Replace `|` with `/` in your story title hierarchy".to_owned()),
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
        HierarchySeparator.run(&ctx)
    }

    #[test]
    fn test_reports_pipe_separator() {
        let diags =
            lint("export default { title: 'Components|Button' }; export const Primary = {};");
        assert_eq!(diags.len(), 1, "should report pipe separator");
        assert_eq!(
            diags[0].rule_name, "hierarchy-separator",
            "rule name mismatch"
        );
    }

    #[test]
    fn test_passes_with_slash_separator() {
        let diags =
            lint("export default { title: 'Components/Button' }; export const Primary = {};");
        assert!(diags.is_empty(), "should pass with slash separator");
    }

    #[test]
    fn test_passes_without_title() {
        let diags = lint("export default { component: Button }; export const Primary = {};");
        assert!(diags.is_empty(), "should pass when no title is set");
    }

    #[test]
    fn test_ignores_non_string_title() {
        let diags = lint("export default { title: someVariable }; export const Primary = {};");
        assert!(diags.is_empty(), "should ignore non-string-literal title");
    }
}
