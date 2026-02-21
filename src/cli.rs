//! Command-line interface definition.

use clap::{Parser, ValueEnum};
use std::path::PathBuf;

/// Lint Storybook story files for CSF compliance.
#[derive(Parser, Debug)]
#[command(name = "oxlint-plugin-storybook", version, about)]
pub struct Cli {
    /// Files or directories to lint. Defaults to current directory.
    #[arg(default_value = ".")]
    pub paths: Vec<PathBuf>,

    /// Output format for diagnostics.
    #[arg(long, default_value = "pretty")]
    pub format: OutputFormat,

    /// Disable specific rules (comma-separated).
    #[arg(long, value_delimiter = ',')]
    pub disable: Vec<String>,

    /// Enable only specific rules (comma-separated). When set, only these rules run.
    #[arg(long, value_delimiter = ',')]
    pub enable: Vec<String>,

    /// Story file patterns (glob). Can be specified multiple times.
    /// Default: *.stories.{ts,tsx,js,jsx,mjs,cjs} and *.story.{ts,tsx,js,jsx,mjs,cjs}
    #[arg(long)]
    pub pattern: Vec<String>,
}

/// Supported output formats for diagnostics.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    /// Rich terminal output with source snippets and help text.
    Pretty,
    /// One JSON object per diagnostic per line.
    Json,
    /// One line per diagnostic: `file:line:col severity[rule] message`.
    Compact,
}
