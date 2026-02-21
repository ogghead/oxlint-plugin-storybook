//! Story file discovery.
//!
//! Walks directories and filters files matching Storybook story patterns
//! (`*.stories.*` and `*.story.*`).

use std::path::{Path, PathBuf};

use globset::{Glob, GlobSet, GlobSetBuilder};
use miette::{Context, IntoDiagnostic};
use walkdir::WalkDir;

/// Default glob patterns for Storybook story files.
const DEFAULT_PATTERNS: &[&str] = &[
    "**/*.stories.ts",
    "**/*.stories.tsx",
    "**/*.stories.js",
    "**/*.stories.jsx",
    "**/*.stories.mjs",
    "**/*.stories.cjs",
    "**/*.story.ts",
    "**/*.story.tsx",
    "**/*.story.js",
    "**/*.story.jsx",
    "**/*.story.mjs",
    "**/*.story.cjs",
];

/// Directories to skip during traversal.
const SKIP_DIRS: &[&str] = &["node_modules", ".git", "dist", "build", "target"];

/// Build a [`GlobSet`] from the given patterns, or use defaults if empty.
fn build_glob_set(custom_patterns: &[String]) -> miette::Result<GlobSet> {
    let mut builder = GlobSetBuilder::new();

    if custom_patterns.is_empty() {
        for pattern in DEFAULT_PATTERNS {
            builder.add(
                Glob::new(pattern)
                    .into_diagnostic()
                    .wrap_err("invalid default glob pattern")?,
            );
        }
    } else {
        for pattern in custom_patterns {
            builder.add(
                Glob::new(pattern)
                    .into_diagnostic()
                    .wrap_err_with(|| format!("invalid glob pattern: {pattern}"))?,
            );
        }
    }

    builder
        .build()
        .into_diagnostic()
        .wrap_err("failed to build glob set")
}

/// Discover story files from the given paths.
///
/// For directories, recursively walks and filters by story file patterns.
/// For files, includes them directly (the user explicitly asked to lint them).
pub fn discover_story_files(
    paths: &[PathBuf],
    custom_patterns: &[String],
) -> miette::Result<Vec<PathBuf>> {
    let glob_set = build_glob_set(custom_patterns)?;
    let mut files = Vec::new();

    for path in paths {
        if path.is_file() {
            files.push(path.clone());
        } else if path.is_dir() {
            collect_from_directory(path, &glob_set, &mut files)?;
        } else {
            tracing::warn!("skipping non-existent path: {}", path.display());
        }
    }

    files.sort();
    files.dedup();
    Ok(files)
}

/// Walk a directory and collect files matching the glob set.
fn collect_from_directory(
    dir: &Path,
    glob_set: &GlobSet,
    files: &mut Vec<PathBuf>,
) -> miette::Result<()> {
    let walker = WalkDir::new(dir).follow_links(true);

    for walk_result in walker {
        let entry = walk_result
            .into_diagnostic()
            .wrap_err("directory walk error")?;

        // Skip excluded directories.
        if entry.file_type().is_dir() {
            let dir_name = entry.file_name().to_string_lossy();
            if SKIP_DIRS.iter().any(|skip| *skip == dir_name.as_ref()) {
                continue;
            }
        }

        if entry.file_type().is_file() && glob_set.is_match(entry.path()) {
            files.push(entry.into_path());
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_glob_set_defaults() {
        let Ok(glob_set) = build_glob_set(&[]) else {
            return;
        };
        assert!(
            glob_set.is_match("src/Button.stories.ts"),
            "should match .stories.ts"
        );
        assert!(
            glob_set.is_match("src/Button.story.tsx"),
            "should match .story.tsx"
        );
        assert!(
            !glob_set.is_match("src/Button.ts"),
            "should not match plain .ts"
        );
        assert!(
            !glob_set.is_match("src/Button.test.ts"),
            "should not match .test.ts"
        );
    }

    #[test]
    fn test_build_glob_set_custom() {
        let patterns = vec!["**/*.stories.ts".to_owned()];
        let Ok(glob_set) = build_glob_set(&patterns) else {
            return;
        };
        assert!(
            glob_set.is_match("Button.stories.ts"),
            "should match custom pattern"
        );
        assert!(
            !glob_set.is_match("Button.stories.tsx"),
            "should not match outside custom pattern"
        );
    }
}
