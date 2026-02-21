//! Rule: `await-interactions`
//!
//! Interaction calls in play functions must be awaited. This includes calls to
//! `userEvent.*`, `waitFor`, `expect`, `findBy*`/`findAll*`, and similar testing
//! utilities.

use oxc::ast::ast::{CallExpression, Expression, FunctionBody};
use oxc::ast_visit::Visit;
use oxc::ast_visit::walk::{walk_await_expression, walk_call_expression, walk_function_body};

use crate::csf::find_play_function_bodies;
use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};

/// Interaction calls in play functions must be awaited.
#[derive(Debug)]
pub struct AwaitInteractions;

impl Rule for AwaitInteractions {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "await-interactions",
            description: "Interaction calls in play functions must be awaited",
            category: Category::AddonInteractions,
            default_severity: Severity::Error,
        }
    }

    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic> {
        let play_bodies = find_play_function_bodies(ctx.program);
        let mut diagnostics = Vec::new();

        for body in play_bodies {
            let mut visitor = AwaitInteractionsVisitor {
                diagnostics: &mut diagnostics,
                inside_await: false,
            };
            visitor.visit_function_body(body);
        }

        diagnostics
    }
}

/// Visitor that checks for unawaited interaction calls inside play functions.
struct AwaitInteractionsVisitor<'b> {
    /// Collected diagnostics.
    diagnostics: &'b mut Vec<LintDiagnostic>,
    /// Whether we are currently inside an `await` expression.
    inside_await: bool,
}

impl<'a> Visit<'a> for AwaitInteractionsVisitor<'_> {
    fn visit_function_body(&mut self, it: &FunctionBody<'a>) {
        walk_function_body(self, it);
    }

    fn visit_await_expression(&mut self, it: &oxc::ast::ast::AwaitExpression<'a>) {
        let was_inside = self.inside_await;
        self.inside_await = true;
        walk_await_expression(self, it);
        self.inside_await = was_inside;
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if !self.inside_await && is_interaction_call(call) {
            self.diagnostics.push(LintDiagnostic {
                rule_name: "await-interactions",
                message: "Interaction call must be awaited in play function".to_owned(),
                span: call.span,
                severity: Severity::Error,
                help: Some("Add `await` before this interaction call".to_owned()),
            });
        }

        walk_call_expression(self, call);
    }
}

/// Check if a call expression is an interaction that should be awaited.
fn is_interaction_call(call: &CallExpression<'_>) -> bool {
    match &call.callee {
        // `userEvent.click(...)`, `screen.findByText(...)`, etc.
        Expression::StaticMemberExpression(member) => {
            if let Expression::Identifier(obj) = &member.object {
                let obj_name = obj.name.as_str();

                // userEvent.* — all user-event methods are async.
                if obj_name == "userEvent" {
                    return true;
                }

                // screen.findBy* / screen.findAll* — async queries.
                if obj_name == "screen" {
                    let prop = member.property.name.as_str();
                    if prop.starts_with("findBy") || prop.starts_with("findAll") {
                        return true;
                    }
                }
            }
            false
        }
        // `waitFor(...)`, `expect(...)`, `findByText(...)`, etc.
        Expression::Identifier(id) => {
            let name = id.name.as_str();
            matches!(name, "waitFor" | "waitForElementToBeRemoved" | "expect")
                || name.starts_with("findBy")
                || name.starts_with("findAll")
        }
        _ => false,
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
        AwaitInteractions.run(&ctx)
    }

    #[test]
    fn test_reports_unawaited_user_event() {
        let diags = lint(
            "export default { component: C }; export const T = { play: async () => { userEvent.click(document.body); } };",
        );
        assert_eq!(diags.len(), 1, "should report unawaited userEvent");
        assert_eq!(
            diags[0].rule_name, "await-interactions",
            "rule name mismatch"
        );
    }

    #[test]
    fn test_passes_awaited_user_event() {
        let diags = lint(
            "export default { component: C }; export const T = { play: async () => { await userEvent.click(document.body); } };",
        );
        assert!(diags.is_empty(), "should pass awaited userEvent");
    }

    #[test]
    fn test_reports_unawaited_expect() {
        let diags = lint(
            "export default { component: C }; export const T = { play: async () => { expect(1).toBe(1); } };",
        );
        assert_eq!(diags.len(), 1, "should report unawaited expect()");
    }

    #[test]
    fn test_reports_unawaited_wait_for() {
        let diags = lint(
            "export default { component: C }; export const T = { play: async () => { waitFor(() => {}); } };",
        );
        assert_eq!(diags.len(), 1, "should report unawaited waitFor()");
    }

    #[test]
    fn test_passes_awaited_wait_for() {
        let diags = lint(
            "export default { component: C }; export const T = { play: async () => { await waitFor(() => {}); } };",
        );
        assert!(diags.is_empty(), "should pass awaited waitFor()");
    }

    #[test]
    fn test_passes_no_play_function() {
        let diags = lint("export default { component: C }; export const T = {};");
        assert!(diags.is_empty(), "should pass when no play function");
    }

    #[test]
    fn test_reports_unawaited_find_by() {
        let diags = lint(
            "export default { component: C }; export const T = { play: async () => { screen.findByText('hello'); } };",
        );
        assert_eq!(diags.len(), 1, "should report unawaited findByText()");
    }
}
