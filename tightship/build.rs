//! Embeds the product name and version in `tightship.exe`, which SignPath checks before it signs.

use std::env;

fn main() -> std::io::Result<()> {
    if env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows") {
        winresource::WindowsResource::new().compile()?;
    }
    Ok(())
}
