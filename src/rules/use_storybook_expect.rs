//! Rule: `use-storybook-expect`
//!
//! `expect()` must be imported from `@storybook/test` or `@storybook/jest`,
//! not used as a global.

use oxc::ast::ast::{CallExpression, Expression, ImportDeclarationSpecifier, Statement};
use oxc::ast_visit::Visit;
use oxc::ast_visit::walk::walk_call_expression;

use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};

/// `expect` must come from `@storybook/test` or `@storybook/jest`.
#[derive(Debug)]
pub struct UseStorybookExpect;

/// Storybook packages that provide `expect`.
const STORYBOOK_EXPECT_SOURCES: &[&str] = &["@storybook/test", "@storybook/jest"];

impl Rule for UseStorybookExpect {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "use-storybook-expect",
            description: "`expect` must come from `@storybook/test` or `@storybook/jest`",
            category: Category::AddonInteractions,
            default_severity: Severity::Error,
        }
    }

    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic> {
        // Check if `expect` is imported from a storybook package.
        if has_storybook_expect_import(ctx) {
            return Vec::new();
        }

        // Walk the entire AST for `expect()` calls.
        let mut visitor = ExpectCallVisitor {
            diagnostics: Vec::new(),
        };
        visitor.visit_program(ctx.program);

        visitor.diagnostics
    }
}

/// Check if any import brings `expect` from a storybook package.
fn has_storybook_expect_import(ctx: &LintContext<'_>) -> bool {
    for stmt in &ctx.program.body {
        let Statement::ImportDeclaration(decl) = stmt else {
            continue;
        };

        let source = decl.source.value.as_str();
        if !STORYBOOK_EXPECT_SOURCES.contains(&source) {
            continue;
        }

        let Some(specifiers) = &decl.specifiers else {
            continue;
        };

        for spec in specifiers {
            if let ImportDeclarationSpecifier::ImportSpecifier(import_spec) = spec {
                let name = import_spec.local.name.as_str();
                if name == "expect" {
                    return true;
                }
            }
        }
    }

    false
}

/// Visitor that collects `expect()` calls.
struct ExpectCallVisitor {
    /// Diagnostics for global `expect()` calls.
    diagnostics: Vec<LintDiagnostic>,
}

impl<'a> Visit<'a> for ExpectCallVisitor {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if let Expression::Identifier(id) = &call.callee
            && id.name.as_str() == "expect"
        {
            self.diagnostics.push(LintDiagnostic {
                rule_name: "use-storybook-expect",
                message: "Use `expect` from `@storybook/test` instead of the global".to_owned(),
                span: call.span,
                severity: Severity::Error,
                help: Some("Add: `import { expect } from '@storybook/test';`".to_owned()),
            });
        }

        walk_call_expression(self, call);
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
        UseStorybookExpect.run(&ctx)
    }

    #[test]
    fn test_reports_global_expect() {
        let diags = lint(
            "export default { component: C }; export const T = { play: async () => { expect(1).toBe(1); } };",
        );
        assert_eq!(diags.len(), 1, "should report global expect()");
        assert_eq!(
            diags[0].rule_name, "use-storybook-expect",
            "rule name mismatch"
        );
    }

    #[test]
    fn test_passes_storybook_expect() {
        let diags = lint(
            "import { expect } from '@storybook/test'; export default { component: C }; export const T = { play: async () => { expect(1).toBe(1); } };",
        );
        assert!(diags.is_empty(), "should pass with storybook expect import");
    }

    #[test]
    fn test_passes_storybook_jest_expect() {
        let diags = lint(
            "import { expect } from '@storybook/jest'; export default { component: C }; export const T = { play: async () => { expect(1).toBe(1); } };",
        );
        assert!(diags.is_empty(), "should pass with storybook/jest expect");
    }

    #[test]
    fn test_passes_no_expect_calls() {
        let diags = lint("export default { component: C }; export const T = {};");
        assert!(diags.is_empty(), "should pass when no expect() calls");
    }
}
