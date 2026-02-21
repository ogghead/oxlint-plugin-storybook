//! Rule: `meta-satisfies-type`
//!
//! The meta object should use TypeScript's `satisfies` syntax instead of `as`
//! for type assertions, providing better type safety.

use oxc::ast::ast::{ExportDefaultDeclarationKind, Expression, Statement};
use oxc::span::Span;

use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};

/// Use `satisfies` instead of `as` for the meta type assertion.
#[derive(Debug)]
pub struct MetaSatisfiesType;

impl Rule for MetaSatisfiesType {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "meta-satisfies-type",
            description: "Use `satisfies` instead of `as` for meta type assertion",
            category: Category::Recommended,
            default_severity: Severity::Warning,
        }
    }

    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic> {
        for stmt in &ctx.program.body {
            let Statement::ExportDefaultDeclaration(decl) = stmt else {
                continue;
            };

            if let Some(span) = find_as_in_declaration(&decl.declaration) {
                return vec![LintDiagnostic {
                    rule_name: "meta-satisfies-type",
                    message: "Use `satisfies` instead of `as` for the meta type assertion"
                        .to_owned(),
                    span,
                    severity: Severity::Warning,
                    help: Some(
                        "Replace `as Meta` with `satisfies Meta` for better type safety".to_owned(),
                    ),
                }];
            }
        }

        Vec::new()
    }
}

/// Check if the default export declaration uses a `TSAsExpression`.
fn find_as_in_declaration(kind: &ExportDefaultDeclarationKind<'_>) -> Option<Span> {
    match kind {
        ExportDefaultDeclarationKind::TSAsExpression(ts_as) => Some(ts_as.span),
        ExportDefaultDeclarationKind::ParenthesizedExpression(paren) => {
            find_as_in_expression(&paren.expression)
        }
        _ => None,
    }
}

/// Recursively check if an expression wraps a `TSAsExpression`.
fn find_as_in_expression(expr: &Expression<'_>) -> Option<Span> {
    match expr {
        Expression::TSAsExpression(ts_as) => Some(ts_as.span),
        Expression::ParenthesizedExpression(paren) => find_as_in_expression(&paren.expression),
        _ => None,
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
        MetaSatisfiesType.run(&ctx)
    }

    #[test]
    fn test_reports_as_expression() {
        let diags = lint("export default { component: Button } as Meta;");
        assert_eq!(diags.len(), 1, "should report `as` expression");
        assert_eq!(
            diags[0].rule_name, "meta-satisfies-type",
            "rule name mismatch"
        );
    }

    #[test]
    fn test_passes_satisfies() {
        let diags = lint("export default { component: Button } satisfies Meta;");
        assert!(diags.is_empty(), "should pass with `satisfies`");
    }

    #[test]
    fn test_passes_plain_object() {
        let diags = lint("export default { component: Button };");
        assert!(diags.is_empty(), "should pass without type assertion");
    }

    #[test]
    fn test_reports_nested_as() {
        let diags = lint("export default ({ component: Button } as Meta);");
        assert_eq!(diags.len(), 1, "should report nested `as` expression");
    }

    #[test]
    fn test_skips_no_default_export() {
        let diags = lint("export const Primary = {};");
        assert!(diags.is_empty(), "should skip when no default export");
    }
}
