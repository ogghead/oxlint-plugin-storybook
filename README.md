# oxlint-plugin-storybook

<a href="https://github.com/ogghead/oxlint-plugin-storybook/actions/workflows/ci.yml"><img src="https://github.com/ogghead/oxlint-plugin-storybook/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
<a href="https://github.com/ogghead/oxlint-plugin-storybook"><img src="https://img.shields.io/badge/rust-1.91%2B-orange.svg?logo=rust" alt="MSRV 1.91+" /></a>
<a href="https://github.com/ogghead/oxlint-plugin-storybook/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT" /></a>

A fast Rust linter for [Storybook](https://storybook.js.org/) story files. Checks CSF (Component Story Format) compliance and enforces best practices — a Rust alternative to [eslint-plugin-storybook](https://github.com/storybookjs/eslint-plugin-storybook).

Built on the [oxc](https://oxc.rs/) parser for fast, accurate TypeScript/JSX parsing.

## Installation

```sh
cargo install --path .
```

Or build from source:

```sh
cargo build --release
```

## Usage

```sh
# Lint all story files in the current directory (recursive)
oxlint-plugin-storybook .

# Lint specific directories
oxlint-plugin-storybook src/components src/pages

# Lint a single file
oxlint-plugin-storybook src/components/Button.stories.tsx

# JSON output
oxlint-plugin-storybook --format json .

# Compact output (one line per diagnostic)
oxlint-plugin-storybook --format compact .

# Disable specific rules
oxlint-plugin-storybook --disable hierarchy-separator .

# Enable only specific rules
oxlint-plugin-storybook --enable default-exports --enable story-exports .

# Custom file patterns
oxlint-plugin-storybook --pattern "**/*.stories.tsx" .
```

## Rules

| Rule | Severity | Description |
|------|----------|-------------|
| `default-exports` | Error | Story files must have a default export (meta object) |
| `story-exports` | Error | Story files must have at least one named story export |
| `no-stories-of` | Error | Disallow deprecated `storiesOf()` API |
| `hierarchy-separator` | Warning | Disallow deprecated `\|` separator in meta title (use `/` instead) |
| `no-redundant-story-name` | Warning | Disallow `name` property that duplicates the auto-generated story name |

## File Discovery

By default, the linter discovers files matching these patterns:

- `**/*.stories.{ts,tsx,js,jsx,mjs,cjs}`
- `**/*.story.{ts,tsx,js,jsx,mjs,cjs}`

Directories `node_modules`, `.git`, `dist`, `build`, and `target` are skipped automatically.

## Prerequisites

- [Rust stable](https://rustup.rs/) 1.91+ (see `rust-toolchain.toml` for pinned version)

## Development

| Command | Purpose |
|---------|---------|
| `cargo check` | Fast type-check |
| `cargo build` | Compile debug binary |
| `cargo test --doc && cargo nextest run` | Run all tests |
| `cargo clippy -- -D warnings` | Lint (warnings = errors) |
| `cargo fmt` | Format code |
| `cargo deny check` | Audit dependencies |
| `cargo llvm-cov nextest` | Run tests with coverage |

Before committing:

```sh
cargo fmt && cargo clippy -- -D warnings && cargo test --doc && cargo nextest run
```
