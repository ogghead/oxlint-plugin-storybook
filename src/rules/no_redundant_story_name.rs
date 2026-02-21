//! Rule: `no-redundant-story-name`
//!
//! Story exports should not have a `name` (or legacy `storyName`) property
//! that duplicates what Storybook would auto-generate from the export name.

use crate::csf::{is_story_export, story_name_from_export};
use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};

/// No redundant `name` property on story exports.
#[derive(Debug)]
pub struct NoRedundantStoryName;

/// Property names that Storybook uses for the display name.
const NAME_PROPERTIES: &[&str] = &["name", "storyName"];

impl Rule for NoRedundantStoryName {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "no-redundant-story-name",
            description: "Disallow redundant `name` properties that match the auto-generated story name",
            category: Category::Recommended,
            default_severity: Severity::Warning,
        }
    }

    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic> {
        let mut diagnostics = Vec::new();

        for export in &ctx.csf_info.named_exports {
            if !is_story_export(export.name) {
                continue;
            }

            let auto_name = story_name_from_export(export.name);

            for prop in &export.story_properties {
                if !NAME_PROPERTIES.contains(&prop.name) {
                    continue;
                }

                if let Some(value) = prop.string_value
                    && value == auto_name
                {
                    diagnostics.push(LintDiagnostic {
                        rule_name: "no-redundant-story-name",
                        message: format!(
                            "Redundant `{}` property — Storybook auto-generates \"{auto_name}\" from the export name `{}`",
                            prop.name,
                            export.name,
                        ),
                        span: prop.span,
                        severity: Severity::Warning,
                        help: Some(format!(
                            "Remove the `{}` property; Storybook auto-generates it from the export name",
                            prop.name,
                        )),
                    });
                }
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
        NoRedundantStoryName.run(&ctx)
    }

    #[test]
    fn test_reports_redundant_name() {
        let diags = lint(
            "export default { component: Button }; export const PrimaryButton = { name: 'Primary Button' };",
        );
        assert_eq!(diags.len(), 1, "should report redundant name");
        assert_eq!(
            diags[0].rule_name, "no-redundant-story-name",
            "rule name mismatch"
        );
    }

    #[test]
    fn test_passes_with_different_name() {
        let diags = lint(
            "export default { component: Button }; export const PrimaryButton = { name: 'Custom Name' };",
        );
        assert!(diags.is_empty(), "different name should not trigger");
    }

    #[test]
    fn test_passes_without_name_property() {
        let diags = lint(
            "export default { component: Button }; export const PrimaryButton = { args: {} };",
        );
        assert!(diags.is_empty(), "no name property should not trigger");
    }

    #[test]
    fn test_reports_redundant_story_name() {
        let diags = lint(
            "export default { component: Button }; export const PrimaryButton = { storyName: 'Primary Button' };",
        );
        assert_eq!(diags.len(), 1, "should report redundant storyName");
    }

    #[test]
    fn test_ignores_reserved_exports() {
        let diags = lint(
            "export default {}; export const __namedExportsOrder = { name: 'Named Exports Order' };",
        );
        assert!(diags.is_empty(), "reserved exports should be ignored");
    }
}
