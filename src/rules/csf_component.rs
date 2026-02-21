//! Rule: `csf-component`
//!
//! The meta (default export) object must include a `component` property.

use crate::rule::{Category, LintContext, LintDiagnostic, Rule, RuleMeta, Severity};
use oxc::span::Span;

/// Meta must have a `component` property.
#[derive(Debug)]
pub struct CsfComponent;

impl Rule for CsfComponent {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            name: "csf-component",
            description: "Meta (default export) must have a `component` property",
            category: Category::Csf,
            default_severity: Severity::Error,
        }
    }

    fn run(&self, ctx: &LintContext<'_>) -> Vec<LintDiagnostic> {
        // Skip if using the legacy storiesOf API.
        if ctx.csf_info.has_stories_of_import {
            return Vec::new();
        }

        // Skip if there is no default export (default-exports rule handles that).
        if !ctx.csf_info.has_default_export {
            return Vec::new();
        }

        // If meta_properties is empty, the default export might be an identifier
        // reference (`export default meta;`) — we can't inspect its properties,
        // so skip rather than produce a false positive.
        if ctx.csf_info.meta_properties.is_empty() {
            return Vec::new();
        }

        // Check for a `component` property in the meta object.
        let has_component = ctx
            .csf_info
            .meta_properties
            .iter()
            .any(|p| p.name == "component");

        if has_component {
            return Vec::new();
        }

        vec![LintDiagnostic {
            rule_name: "csf-component",
            message: "Meta object is missing a `component` property".to_owned(),
            span: ctx.csf_info.default_export_span.unwrap_or(Span::new(0, 0)),
            severity: Severity::Error,
            help: Some(
                "Add a `component` property: `export default { component: MyComponent }`"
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
        CsfComponent.run(&ctx)
    }

    #[test]
    fn test_reports_missing_component() {
        let diags = lint("export default { title: 'Foo' }; export const Primary = {};");
        assert_eq!(diags.len(), 1, "should report missing component");
        assert_eq!(diags[0].rule_name, "csf-component", "rule name mismatch");
    }

    #[test]
    fn test_passes_with_component() {
        let diags = lint("export default { component: Button }; export const Primary = {};");
        assert!(diags.is_empty(), "should pass with component property");
    }

    #[test]
    fn test_skips_stories_of() {
        let diags =
            lint("import { storiesOf } from '@storybook/react'; storiesOf('Button', module);");
        assert!(diags.is_empty(), "should skip when storiesOf is used");
    }

    #[test]
    fn test_skips_no_default_export() {
        let diags = lint("export const Primary = {};");
        assert!(diags.is_empty(), "should skip when no default export");
    }

    #[test]
    fn test_skips_identifier_default_export() {
        let diags = lint("const meta = { title: 'Foo' }; export default meta;");
        assert!(
            diags.is_empty(),
            "should skip when default export is an identifier reference"
        );
    }
}
