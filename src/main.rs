//! Binary entry point for oxlint-plugin-storybook.

fn main() -> miette::Result<()> {
    let exit_code = oxlint_plugin_storybook::run()?;
    if exit_code != 0 {
        #[allow(clippy::exit)]
        std::process::exit(exit_code);
    }
    Ok(())
}
