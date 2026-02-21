//! Rule: `prefer-pascal-case`
//!
//! Story export names should use `PascalCase`.

use crate::csf::is_story_export;
use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};

/// Story exports should use `PascalCase` naming.
#[derive(Debug)]
pub struct PreferPascalCase;

impl Rule for PreferPascalCase {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "prefer-pascal-case",
            description: "Story exports should use PascalCase naming",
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

            if !is_pascal_case(export.name) {
                diagnostics.push(LintDiagnostic {
                    rule_name: "prefer-pascal-case",
                    message: format!("Story export `{}` should use PascalCase", export.name),
                    span: export.span,
                    severity: Severity::Warning,
                    help: Some("Rename the export to PascalCase, e.g. `MyStory`".to_owned()),
                });
            }
        }

        diagnostics
    }
}

/// Check whether a name is `PascalCase`.
///
/// Leading underscores are stripped before checking. After that the name must
/// start with an uppercase letter and contain no underscores.
fn is_pascal_case(name: &str) -> bool {
    let trimmed = name.trim_start_matches('_');
    if trimmed.is_empty() {
        return true;
    }
    // Must start with an uppercase letter.
    let Some(first) = trimmed.chars().next() else {
        return true;
    };
    if !first.is_uppercase() {
        return false;
    }
    // Must not contain underscores after the leading prefix.
    !trimmed.contains('_')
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
        PreferPascalCase.run(&ctx)
    }

    #[test]
    fn test_reports_camel_case() {
        let diags = lint("export default {}; export const primaryButton = {};");
        assert_eq!(diags.len(), 1, "should report camelCase export");
        assert_eq!(
            diags[0].rule_name, "prefer-pascal-case",
            "rule name mismatch"
        );
    }

    #[test]
    fn test_reports_snake_case() {
        let diags = lint("export default {}; export const primary_button = {};");
        assert_eq!(diags.len(), 1, "should report snake_case export");
    }

    #[test]
    fn test_passes_pascal_case() {
        let diags = lint("export default {}; export const PrimaryButton = {};");
        assert!(diags.is_empty(), "should pass PascalCase export");
    }

    #[test]
    fn test_passes_single_word() {
        let diags = lint("export default {}; export const Primary = {};");
        assert!(diags.is_empty(), "should pass single-word PascalCase");
    }

    #[test]
    fn test_ignores_reserved_exports() {
        let diags = lint("export default {}; export const __namedExportsOrder = [];");
        assert!(diags.is_empty(), "should ignore reserved exports");
    }

    #[test]
    fn test_allows_leading_underscore() {
        let diags = lint("export default {}; export const _Primary = {};");
        assert!(diags.is_empty(), "should allow leading underscore");
    }
}
