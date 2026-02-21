//! JavaScript/TypeScript parser wrapper.
//!
//! Thin wrapper around `oxc_parser` for parsing story files into an AST.

use std::path::Path;

use miette::miette;
use oxc::allocator::Allocator;
use oxc::diagnostics::OxcDiagnostic;
use oxc::parser::{ParseOptions, Parser};
use oxc::span::SourceType;

/// Result of parsing a source file.
pub struct ParseResult<'a> {
    /// The parsed program AST.
    pub program: oxc::ast::ast::Program<'a>,
    /// Any parse errors encountered.
    pub errors: Vec<OxcDiagnostic>,
}

/// Parse a JavaScript/TypeScript source file.
///
/// The `allocator` must outlive the returned `ParseResult` since the AST
/// references arena-allocated memory.
pub fn parse_file<'a>(
    allocator: &'a Allocator,
    source_text: &'a str,
    file_path: &Path,
) -> miette::Result<ParseResult<'a>> {
    let source_type = SourceType::from_path(file_path)
        .map_err(|_err| miette!("unsupported file type: {}", file_path.display()))?;

    let ret = Parser::new(allocator, source_text, source_type)
        .with_options(ParseOptions::default())
        .parse();

    Ok(ParseResult {
        program: ret.program,
        errors: ret.errors,
    })
}
