//! Rule: `meta-inline-properties`
//!
//! Certain meta properties (`title`, `args`) should have inline literal values
//! rather than variable references.

use crate::csf::MetaPropertyValue;
use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};

/// Meta properties `title` and `args` should be inline, not variable references.
#[derive(Debug)]
pub struct MetaInlineProperties;

/// Properties that should have inline values.
const INLINE_REQUIRED: &[&str] = &["title", "args"];

impl Rule for MetaInlineProperties {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "meta-inline-properties",
            description: "Meta properties `title` and `args` should be inline values, not variable references",
            category: Category::Recommended,
            default_severity: Severity::Warning,
        }
    }

    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic> {
        if !ctx.csf_info.has_default_export {
            return Vec::new();
        }

        let mut diagnostics = Vec::new();

        for prop in &ctx.csf_info.meta_properties {
            if !INLINE_REQUIRED.contains(&prop.name) {
                continue;
            }

            if let MetaPropertyValue::Identifier(_) = &prop.value {
                diagnostics.push(LintDiagnostic {
                    rule_name: "meta-inline-properties",
                    message: format!(
                        "Meta property `{}` should be an inline value, not a variable reference",
                        prop.name,
                    ),
                    span: prop.span,
                    severity: Severity::Warning,
                    help: Some(format!(
                        "Inline the value of `{}` directly in the meta object",
                        prop.name,
                    )),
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
        MetaInlineProperties.run(&ctx)
    }

    #[test]
    fn test_reports_identifier_title() {
        let diags =
            lint("export default { title: myTitle, component: Button }; export const P = {};");
        assert_eq!(diags.len(), 1, "should report identifier title");
        assert_eq!(
            diags[0].rule_name, "meta-inline-properties",
            "rule name mismatch"
        );
    }

    #[test]
    fn test_reports_identifier_args() {
        let diags =
            lint("export default { args: sharedArgs, component: Button }; export const P = {};");
        assert_eq!(diags.len(), 1, "should report identifier args");
    }

    #[test]
    fn test_passes_string_title() {
        let diags =
            lint("export default { title: 'Button', component: Button }; export const P = {};");
        assert!(diags.is_empty(), "should pass string literal title");
    }

    #[test]
    fn test_passes_object_args() {
        let diags = lint(
            "export default { args: { label: 'hi' }, component: Button }; export const P = {};",
        );
        assert!(diags.is_empty(), "should pass inline object args");
    }

    #[test]
    fn test_ignores_component_identifier() {
        let diags = lint("export default { component: Button }; export const P = {};");
        assert!(
            diags.is_empty(),
            "should not report component as it is not in the checked list"
        );
    }
}
