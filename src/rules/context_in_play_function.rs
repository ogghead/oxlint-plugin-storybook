//! Rule: `context-in-play-function`
//!
//! When invoking another story's `play` function, the context argument must be
//! passed through.

use oxc::ast::ast::{CallExpression, Expression, FunctionBody};
use oxc::ast_visit::Visit;
use oxc::ast_visit::walk::{walk_call_expression, walk_function_body};

use crate::csf::find_play_function_bodies;
use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};

/// When calling another story's play function, pass the context argument.
#[derive(Debug)]
pub struct ContextInPlayFunction;

impl Rule for ContextInPlayFunction {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "context-in-play-function",
            description: "When calling another story's play function, pass the context argument",
            category: Category::AddonInteractions,
            default_severity: Severity::Error,
        }
    }

    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic> {
        let play_bodies = find_play_function_bodies(ctx.program);
        let mut diagnostics = Vec::new();

        for body in play_bodies {
            let mut visitor = ContextInPlayVisitor {
                diagnostics: &mut diagnostics,
            };
            visitor.visit_function_body(body);
        }

        diagnostics
    }
}

/// Visitor that checks for `SomeStory.play()` calls without context.
struct ContextInPlayVisitor<'b> {
    /// Collected diagnostics.
    diagnostics: &'b mut Vec<LintDiagnostic>,
}

impl<'a> Visit<'a> for ContextInPlayVisitor<'_> {
    fn visit_function_body(&mut self, it: &FunctionBody<'a>) {
        walk_function_body(self, it);
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if let Expression::StaticMemberExpression(member) = &call.callee
            && member.property.name.as_str() == "play"
            && let Expression::Identifier(_) = &member.object
            && call.arguments.is_empty()
        {
            self.diagnostics.push(LintDiagnostic {
                rule_name: "context-in-play-function",
                message: "Story play function call must pass the context argument".to_owned(),
                span: call.span,
                severity: Severity::Error,
                help: Some(
                    "Pass the context: `OtherStory.play(context)` or `OtherStory.play({ ...context })`"
                        .to_owned(),
                ),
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
        ContextInPlayFunction.run(&ctx)
    }

    #[test]
    fn test_reports_missing_context() {
        let diags = lint(
            "export default { component: C }; export const T = { play: async () => { Primary.play(); } };",
        );
        assert_eq!(diags.len(), 1, "should report missing context argument");
        assert_eq!(
            diags[0].rule_name, "context-in-play-function",
            "rule name mismatch"
        );
    }

    #[test]
    fn test_passes_with_context() {
        let diags = lint(
            "export default { component: C }; export const T = { play: async (context) => { Primary.play(context); } };",
        );
        assert!(
            diags.is_empty(),
            "should pass when context is passed to play()"
        );
    }

    #[test]
    fn test_passes_non_play_member_call() {
        let diags = lint(
            "export default { component: C }; export const T = { play: async () => { obj.render(); } };",
        );
        assert!(diags.is_empty(), "should pass for non-play member calls");
    }

    #[test]
    fn test_passes_no_play_function() {
        let diags = lint("export default { component: C }; export const T = {};");
        assert!(diags.is_empty(), "should pass when no play function");
    }
}
