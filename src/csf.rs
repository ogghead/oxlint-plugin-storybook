//! Component Story Format (CSF) extraction.
//!
//! Extracts Storybook-specific information from a parsed AST in a single pass
//! over the top-level `program.body` statements. This information is shared
//! across all lint rules to avoid redundant AST traversal.

use std::borrow::Cow;

use oxc::ast::ast::{
    Declaration, ExportDefaultDeclarationKind, Expression, FunctionBody,
    ImportDeclarationSpecifier, ModuleExportName, ObjectExpression, ObjectPropertyKind, Program,
    Statement, VariableDeclaration,
};
use oxc::span::Span;

/// Pre-extracted Component Story Format information from a file.
#[derive(Debug)]
pub struct CsfInfo<'a> {
    /// Whether the file has a default export.
    pub has_default_export: bool,
    /// Span of the default export declaration (if present).
    pub default_export_span: Option<Span>,
    /// Properties from the meta object (if default export is an object expression).
    pub meta_properties: Vec<MetaProperty<'a>>,
    /// Named exports that are potential story exports.
    pub named_exports: Vec<NamedExport<'a>>,
    /// Whether `storiesOf` is imported from a `@storybook/*` package.
    pub has_stories_of_import: bool,
    /// Span of the `storiesOf` import declaration (if present).
    pub stories_of_import_span: Option<Span>,
}

/// A property from the meta (default export) object.
#[derive(Debug)]
pub struct MetaProperty<'a> {
    /// Property name (e.g. `"title"`, `"component"`).
    pub name: &'a str,
    /// Span of this property.
    pub span: Span,
    /// The property value.
    pub value: MetaPropertyValue<'a>,
}

/// Simplified representation of a meta property value.
#[derive(Debug)]
pub enum MetaPropertyValue<'a> {
    /// A string literal value.
    StringLiteral(&'a str),
    /// An identifier reference.
    Identifier(&'a str),
    /// Some other expression we don't inspect further.
    Other,
}

/// A named export that could be a story.
#[derive(Debug)]
pub struct NamedExport<'a> {
    /// Export name (e.g. `"Primary"`, `"Secondary"`).
    pub name: &'a str,
    /// Span of the export declaration.
    pub span: Span,
    /// Properties on the story object (if the export initializer is an object).
    pub story_properties: Vec<StoryProperty<'a>>,
}

/// A property on a story object (named export initializer).
#[derive(Debug)]
pub struct StoryProperty<'a> {
    /// Property name (e.g. `"name"`, `"args"`, `"storyName"`).
    pub name: &'a str,
    /// Span of this property.
    pub span: Span,
    /// String value if the property value is a string literal.
    pub string_value: Option<&'a str>,
}

/// Reserved exports that are not stories.
const NON_STORY_EXPORTS: &[&str] = &["__namedExportsOrder"];

/// Extract CSF information from a parsed program.
///
/// Performs a single linear scan of `program.body` (all CSF-relevant
/// information lives at module scope in export/import declarations).
pub fn extract_csf_info<'a>(program: &'a Program<'a>) -> CsfInfo<'a> {
    let mut info = CsfInfo {
        has_default_export: false,
        default_export_span: None,
        meta_properties: Vec::new(),
        named_exports: Vec::new(),
        has_stories_of_import: false,
        stories_of_import_span: None,
    };

    for stmt in &program.body {
        match stmt {
            Statement::ExportDefaultDeclaration(decl) => {
                info.has_default_export = true;
                info.default_export_span = Some(decl.span);
                extract_meta_properties(&decl.declaration, &mut info.meta_properties);
            }
            Statement::ExportNamedDeclaration(decl) => {
                // Handle `export const Foo = { ... }` (inline declaration).
                if let Some(declaration) = &decl.declaration {
                    extract_named_exports_from_declaration(declaration, &mut info.named_exports);
                }

                // Handle `export { Foo }` (re-export specifiers).
                for spec in &decl.specifiers {
                    let name = module_export_name_str(&spec.exported);
                    info.named_exports.push(NamedExport {
                        name,
                        span: spec.span,
                        story_properties: Vec::new(),
                    });
                }
            }
            Statement::ImportDeclaration(decl) => {
                check_stories_of_import(decl, &mut info);
            }
            _ => {}
        }
    }

    info
}

/// Check if an import declaration imports `storiesOf` from `@storybook/*`.
fn check_stories_of_import<'a>(
    decl: &'a oxc::ast::ast::ImportDeclaration<'a>,
    info: &mut CsfInfo<'a>,
) {
    let source_value = decl.source.value.as_str();
    if source_value.starts_with("@storybook/")
        && let Some(specifiers) = &decl.specifiers
    {
        for spec in specifiers {
            if let ImportDeclarationSpecifier::ImportSpecifier(import_spec) = spec {
                let imported_name = module_export_name_str(&import_spec.imported);
                if imported_name == "storiesOf" {
                    info.has_stories_of_import = true;
                    info.stories_of_import_span = Some(decl.span);
                }
            }
        }
    }
}

/// Extract properties from the default export's meta object.
///
/// Handles plain object expressions, TS `as` casts, and `satisfies` expressions.
fn extract_meta_properties<'a>(
    kind: &'a ExportDefaultDeclarationKind<'a>,
    properties: &mut Vec<MetaProperty<'a>>,
) {
    let expr = match kind {
        ExportDefaultDeclarationKind::ObjectExpression(obj) => {
            extract_object_properties(obj, properties);
            return;
        }
        ExportDefaultDeclarationKind::TSAsExpression(ts_as) => &ts_as.expression,
        ExportDefaultDeclarationKind::TSSatisfiesExpression(ts_sat) => &ts_sat.expression,
        ExportDefaultDeclarationKind::ParenthesizedExpression(paren) => &paren.expression,
        _ => return,
    };

    // After unwrapping TS wrappers, check if the inner expression is an object.
    unwrap_to_object(expr, properties);
}

/// Recursively unwrap TS expressions to find an object expression.
fn unwrap_to_object<'a>(expr: &'a Expression<'a>, properties: &mut Vec<MetaProperty<'a>>) {
    match expr {
        Expression::ObjectExpression(obj) => {
            extract_object_properties(obj, properties);
        }
        Expression::TSAsExpression(ts_as) => {
            unwrap_to_object(&ts_as.expression, properties);
        }
        Expression::TSSatisfiesExpression(ts_sat) => {
            unwrap_to_object(&ts_sat.expression, properties);
        }
        Expression::ParenthesizedExpression(paren) => {
            unwrap_to_object(&paren.expression, properties);
        }
        _ => {}
    }
}

/// Extract properties from an `ObjectExpression` into `MetaProperty` list.
fn extract_object_properties<'a>(
    obj: &'a ObjectExpression<'a>,
    properties: &mut Vec<MetaProperty<'a>>,
) {
    for prop_kind in &obj.properties {
        if let ObjectPropertyKind::ObjectProperty(prop) = prop_kind
            && let Some(name) = prop.key.static_name()
        {
            let value = match &prop.value {
                Expression::StringLiteral(s) => MetaPropertyValue::StringLiteral(s.value.as_str()),
                Expression::Identifier(id) => MetaPropertyValue::Identifier(id.name.as_str()),
                _ => MetaPropertyValue::Other,
            };

            // `static_name()` returns `Cow::Borrowed` for identifiers and
            // string literals (the common case). For numeric/regex keys we
            // get an owned string — store those as `"<computed>"`.
            let Cow::Borrowed(name_str) = name else {
                properties.push(MetaProperty {
                    name: "<computed>",
                    span: prop.span,
                    value,
                });
                continue;
            };

            properties.push(MetaProperty {
                name: name_str,
                span: prop.span,
                value,
            });
        }
    }
}

/// Extract named exports from an inline declaration (e.g. `export const Foo = { ... }`).
fn extract_named_exports_from_declaration<'a>(
    declaration: &'a Declaration<'a>,
    named_exports: &mut Vec<NamedExport<'a>>,
) {
    let Declaration::VariableDeclaration(var_decl) = declaration else {
        // Function and class declarations can also be named exports.
        extract_function_or_class_export(declaration, named_exports);
        return;
    };

    extract_from_variable_declaration(var_decl, named_exports);
}

/// Extract named exports from a `VariableDeclaration`.
fn extract_from_variable_declaration<'a>(
    var_decl: &'a VariableDeclaration<'a>,
    named_exports: &mut Vec<NamedExport<'a>>,
) {
    for declarator in &var_decl.declarations {
        let Some(name) = declarator.id.get_identifier_name() else {
            continue;
        };
        let name_str = name.as_str();

        let mut story_properties = Vec::new();

        // If the initializer is an object expression, extract its properties.
        if let Some(init) = &declarator.init
            && let Some(obj_expr) = unwrap_expression_to_object(init)
        {
            collect_story_properties(obj_expr, &mut story_properties);
        }

        named_exports.push(NamedExport {
            name: name_str,
            span: declarator.span,
            story_properties,
        });
    }
}

/// Collect property names and string values from a story's object expression.
fn collect_story_properties<'a>(
    obj: &'a ObjectExpression<'a>,
    story_properties: &mut Vec<StoryProperty<'a>>,
) {
    for prop_kind in &obj.properties {
        if let ObjectPropertyKind::ObjectProperty(prop) = prop_kind
            && let Some(key_name) = prop.key.static_name()
            && let Cow::Borrowed(key_str) = key_name
        {
            let string_value = if let Expression::StringLiteral(s) = &prop.value {
                Some(s.value.as_str())
            } else {
                None
            };
            story_properties.push(StoryProperty {
                name: key_str,
                span: prop.span,
                string_value,
            });
        }
    }
}

/// Extract function or class declaration exports.
fn extract_function_or_class_export<'a>(
    declaration: &'a Declaration<'a>,
    named_exports: &mut Vec<NamedExport<'a>>,
) {
    match declaration {
        Declaration::FunctionDeclaration(func) => {
            if let Some(id) = &func.id {
                named_exports.push(NamedExport {
                    name: id.name.as_str(),
                    span: func.span,
                    story_properties: Vec::new(),
                });
            }
        }
        Declaration::ClassDeclaration(class) => {
            if let Some(id) = &class.id {
                named_exports.push(NamedExport {
                    name: id.name.as_str(),
                    span: class.span,
                    story_properties: Vec::new(),
                });
            }
        }
        _ => {}
    }
}

/// Unwrap TS type assertions to find the underlying object expression.
fn unwrap_expression_to_object<'a>(expr: &'a Expression<'a>) -> Option<&'a ObjectExpression<'a>> {
    match expr {
        Expression::ObjectExpression(obj) => Some(obj),
        Expression::TSAsExpression(ts_as) => unwrap_expression_to_object(&ts_as.expression),
        Expression::TSSatisfiesExpression(ts_sat) => {
            unwrap_expression_to_object(&ts_sat.expression)
        }
        Expression::ParenthesizedExpression(paren) => {
            unwrap_expression_to_object(&paren.expression)
        }
        _ => None,
    }
}

/// Find play function bodies from named story exports in the program.
///
/// Iterates top-level `export const Story = { play: async () => { ... } }` declarations
/// and returns references to the `FunctionBody` of each `play` property whose value is
/// an arrow function or function expression.
pub fn find_play_function_bodies<'a>(program: &'a Program<'a>) -> Vec<&'a FunctionBody<'a>> {
    let mut bodies = Vec::new();

    for stmt in &program.body {
        let Statement::ExportNamedDeclaration(decl) = stmt else {
            continue;
        };
        let Some(Declaration::VariableDeclaration(var_decl)) = &decl.declaration else {
            continue;
        };

        for declarator in &var_decl.declarations {
            let Some(init) = &declarator.init else {
                continue;
            };
            let Some(obj) = unwrap_expression_to_object(init) else {
                continue;
            };

            for prop_kind in &obj.properties {
                let ObjectPropertyKind::ObjectProperty(prop) = prop_kind else {
                    continue;
                };
                let Some(key_name) = prop.key.static_name() else {
                    continue;
                };
                if key_name.as_ref() != "play" {
                    continue;
                }

                // Unwrap TS wrappers on the play value before checking for functions.
                let play_expr = unwrap_expression(&prop.value);
                match play_expr {
                    Expression::ArrowFunctionExpression(arrow) => {
                        bodies.push(arrow.body.as_ref());
                    }
                    Expression::FunctionExpression(func) => {
                        if let Some(body) = &func.body {
                            bodies.push(body.as_ref());
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    bodies
}

/// Unwrap TS type-assertion wrappers to get the inner expression.
fn unwrap_expression<'a>(expr: &'a Expression<'a>) -> &'a Expression<'a> {
    match expr {
        Expression::TSAsExpression(ts_as) => unwrap_expression(&ts_as.expression),
        Expression::TSSatisfiesExpression(ts_sat) => unwrap_expression(&ts_sat.expression),
        Expression::ParenthesizedExpression(paren) => unwrap_expression(&paren.expression),
        other => other,
    }
}

/// Get the string name from a [`ModuleExportName`].
fn module_export_name_str<'a>(name: &'a ModuleExportName<'a>) -> &'a str {
    match name {
        ModuleExportName::IdentifierName(id) => id.name.as_str(),
        ModuleExportName::IdentifierReference(id) => id.name.as_str(),
        ModuleExportName::StringLiteral(s) => s.value.as_str(),
    }
}

/// Check if an export name is a valid story export (not reserved).
pub fn is_story_export(name: &str) -> bool {
    !NON_STORY_EXPORTS.contains(&name)
}

/// Convert a `PascalCase`/`camelCase` export name to a space-separated display name.
///
/// This matches Storybook's auto-generation algorithm:
/// - Insert a space before each uppercase letter that follows a lowercase letter.
/// - Insert a space before an uppercase letter followed by a lowercase letter
///   when preceded by another uppercase letter (e.g. `HTMLRenderer` → `HTML Renderer`).
///
/// # Examples
/// ```
/// # use oxlint_plugin_storybook::csf::story_name_from_export;
/// assert_eq!(story_name_from_export("PrimaryButton"), "Primary Button");
/// assert_eq!(story_name_from_export("primary"), "Primary");
/// assert_eq!(story_name_from_export("HTMLRenderer"), "HTML Renderer");
/// ```
pub fn story_name_from_export(export_name: &str) -> String {
    let mut result = String::with_capacity(export_name.len().saturating_add(4));
    let chars: Vec<char> = export_name.chars().collect();

    for (i, &ch) in chars.iter().enumerate() {
        if i == 0 {
            // Capitalize the first character.
            for upper in ch.to_uppercase() {
                result.push(upper);
            }
            continue;
        }

        if ch.is_uppercase() {
            let prev = chars.get(i.wrapping_sub(1)).copied();
            let next = chars.get(i.wrapping_add(1)).copied();

            // Insert space before an uppercase letter if:
            // 1. Previous char is lowercase (camelCase boundary), or
            // 2. Next char is lowercase and previous is uppercase (acronym boundary).
            let prev_is_lower = prev.is_some_and(char::is_lowercase);
            let next_is_lower = next.is_some_and(char::is_lowercase);
            let prev_is_upper = prev.is_some_and(char::is_uppercase);

            if prev_is_lower || (prev_is_upper && next_is_lower) {
                result.push(' ');
            }
        }

        result.push(ch);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    use oxc::allocator::Allocator;
    use oxc::parser::Parser;
    use oxc::span::SourceType;

    /// Owned version of key CSF info fields for testing.
    struct CsfInfoOwned {
        /// Whether the file has a default export.
        has_default_export: bool,
        /// Names of named exports.
        named_export_names: Vec<String>,
        /// Whether `storiesOf` was imported.
        has_stories_of_import: bool,
        /// Names of meta properties.
        meta_property_names: Vec<String>,
    }

    /// Helper to run extraction on a source string.
    fn extract(source: &str) -> CsfInfoOwned {
        let allocator = Allocator::default();
        let source_type = SourceType::tsx();
        let ret = Parser::new(&allocator, source, source_type).parse();
        let info = extract_csf_info(&ret.program);

        // Convert to owned data for assertions outside the allocator lifetime.
        CsfInfoOwned {
            has_default_export: info.has_default_export,
            named_export_names: info
                .named_exports
                .iter()
                .map(|e| e.name.to_owned())
                .collect(),
            has_stories_of_import: info.has_stories_of_import,
            meta_property_names: info
                .meta_properties
                .iter()
                .map(|p| p.name.to_owned())
                .collect(),
        }
    }

    #[test]
    fn test_default_export_detected() {
        let info = extract("export default { title: 'Button' }; export const Primary = {};");
        assert!(info.has_default_export, "should detect default export");
    }

    #[test]
    fn test_no_default_export() {
        let info = extract("export const Primary = {};");
        assert!(
            !info.has_default_export,
            "should not detect default export when missing"
        );
    }

    #[test]
    fn test_named_exports_collected() {
        let info =
            extract("export default {}; export const Primary = {}; export const Secondary = {};");
        assert_eq!(
            info.named_export_names,
            vec!["Primary", "Secondary"],
            "should collect named export names"
        );
    }

    #[test]
    fn test_meta_properties_extracted() {
        let info = extract("export default { title: 'Button', component: Button };");
        assert_eq!(
            info.meta_property_names,
            vec!["title", "component"],
            "should extract meta property names"
        );
    }

    #[test]
    fn test_stories_of_import_detected() {
        let info = extract("import { storiesOf } from '@storybook/react';");
        assert!(info.has_stories_of_import, "should detect storiesOf import");
    }

    #[test]
    fn test_non_storybook_import_ignored() {
        let info = extract("import { storiesOf } from 'some-other-package';");
        assert!(
            !info.has_stories_of_import,
            "should not detect storiesOf from non-storybook packages"
        );
    }

    #[test]
    fn test_ts_satisfies_unwrapped() {
        let info = extract("export default { title: 'Button', component: Button } satisfies Meta;");
        assert!(info.has_default_export, "should detect default export");
        assert_eq!(
            info.meta_property_names,
            vec!["title", "component"],
            "should extract meta props through satisfies"
        );
    }

    // --- story_name_from_export tests ---

    #[test]
    fn test_story_name_pascal_case() {
        assert_eq!(
            story_name_from_export("PrimaryButton"),
            "Primary Button",
            "PascalCase should become space-separated"
        );
    }

    #[test]
    fn test_story_name_camel_case() {
        assert_eq!(
            story_name_from_export("primaryButton"),
            "Primary Button",
            "camelCase should capitalize first letter and space-separate"
        );
    }

    #[test]
    fn test_story_name_single_word() {
        assert_eq!(
            story_name_from_export("Primary"),
            "Primary",
            "single PascalCase word should stay as-is"
        );
    }

    #[test]
    fn test_story_name_acronym() {
        assert_eq!(
            story_name_from_export("HTMLRenderer"),
            "HTML Renderer",
            "acronyms should be kept together"
        );
    }

    #[test]
    fn test_story_name_all_caps() {
        assert_eq!(
            story_name_from_export("HTML"),
            "HTML",
            "all-caps should stay as-is"
        );
    }

    #[test]
    fn test_is_story_export() {
        assert!(is_story_export("Primary"), "regular name should be valid");
        assert!(
            !is_story_export("__namedExportsOrder"),
            "reserved name should be invalid"
        );
    }
}
