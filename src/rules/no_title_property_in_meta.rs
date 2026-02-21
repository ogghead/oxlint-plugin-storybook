//! Rule: `no-title-property-in-meta`
//!
//! The meta object should not define a `title` property — CSF3 auto-generates
//! titles from the file path.

use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};

/// Meta should not have a `title` property.
#[derive(Debug)]
pub struct NoTitlePropertyInMeta;

impl Rule for NoTitlePropertyInMeta {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "no-title-property-in-meta",
            description: "Disallow the `title` property in meta when using CSF3 auto-titles",
            category: Category::CsfStrict,
            default_severity: Severity::Warning,
        }
    }

    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic> {
        if !ctx.csf_info.has_default_export {
            return Vec::new();
        }

        let mut diagnostics = Vec::new();

        for prop in &ctx.csf_info.meta_properties {
            if prop.name == "title" {
                diagnostics.push(LintDiagnostic {
                    rule_name: "no-title-property-in-meta",
                    message: "Meta should not have a `title` property — use auto-title instead"
                        .to_owned(),
                    span: prop.span,
                    severity: Severity::Warning,
                    help: Some(
                        "Remove the `title` property; CSF3 auto-generates titles from the file path"
                            .to_owned(),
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
        NoTitlePropertyInMeta.run(&ctx)
    }

    #[test]
    fn test_reports_title_property() {
        let diags =
            lint("export default { title: 'Button', component: Button }; export const P = {};");
        assert_eq!(diags.len(), 1, "should report title property");
        assert_eq!(
            diags[0].rule_name, "no-title-property-in-meta",
            "rule name mismatch"
        );
    }

    #[test]
    fn test_passes_without_title() {
        let diags = lint("export default { component: Button }; export const P = {};");
        assert!(diags.is_empty(), "should pass without title property");
    }

    #[test]
    fn test_skips_no_default_export() {
        let diags = lint("export const P = {};");
        assert!(diags.is_empty(), "should skip when no default export");
    }
}
