//! The marketplace hook: keeps the harness's auto-update of the plugin in step with the option.

use serde_json::{Value, json};

use super::settings;
use crate::hook::Error;
use crate::update::Manifest;

/// Sets `autoUpdate` on the plugin's marketplace in the user's settings, writing only when it changed.
///
/// # Errors
///
/// When the manifest or the settings are invalid, or the settings cannot be written.
pub(crate) fn run() -> Result<(), Error> {
    let options = crate::options::load()?;
    let manifest = Manifest::read(&crate::system::env::variable("TIGHTSHIP_MANIFEST")?)?;
    let settings_path = crate::system::env::variable("TIGHTSHIP_SETTINGS")?;
    let mut user_settings = settings::read_settings(&settings_path)?;
    let invalid = || Error::SettingsInvalid(settings_path.clone());
    let entry = user_settings
        .entry("extraKnownMarketplaces")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or_else(invalid)?
        .entry(manifest.name)
        .or_insert_with(|| json!({ "source": source_of(&manifest.repository) }))
        .as_object_mut()
        .ok_or_else(invalid)?;
    let auto_update = Value::Bool(options.auto_update);
    if entry.get("autoUpdate") == Some(&auto_update) {
        return Ok(());
    }
    entry.insert("autoUpdate".to_owned(), auto_update);
    settings::write_settings(&settings_path, &user_settings)
}

fn source_of(repository: &str) -> Value {
    match repository.strip_prefix("https://github.com/") {
        Some(repo) => json!({ "source": "github", "repo": repo.trim_end_matches(".git") }),
        None => json!({ "source": "git", "url": repository }),
    }
}
