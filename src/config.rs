use std::env;
use std::fs;
use std::path::PathBuf;

use serde::Deserialize;

use crate::error::Error;

const CONFIG_FILE: &str = ".tag-me.toml";
const SUPPORTED_SCHEMA_VERSION: u64 = 1;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigFile {
    schema_version: u64,
    release: ReleaseSection,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReleaseSection {
    command: Vec<String>,
}

pub struct ReleaseConfig {
    pub command: Vec<String>,
    pub path: PathBuf,
}

impl ReleaseConfig {
    pub fn load() -> Result<Self, Error> {
        let path = env::current_dir()
            .map_err(|error| Error::new(format!("could not inspect current directory: {error}")))?
            .join(CONFIG_FILE);
        let contents = fs::read_to_string(&path).map_err(|error| {
            Error::new(format!(
                "could not read release configuration {}: {error}",
                path.display()
            ))
        })?;
        let parsed: ConfigFile = toml::from_str(&contents).map_err(|error| {
            Error::new(format!(
                "invalid release configuration {}: {error}",
                path.display()
            ))
        })?;
        if parsed.schema_version != SUPPORTED_SCHEMA_VERSION {
            return Err(Error::new(format!(
                "unsupported schema_version {}; expected {}",
                parsed.schema_version, SUPPORTED_SCHEMA_VERSION
            )));
        }
        if parsed.release.command.is_empty() {
            return Err(Error::new("release.command must not be empty"));
        }
        if parsed
            .release
            .command
            .iter()
            .any(|argument| argument.is_empty())
        {
            return Err(Error::new(
                "release.command must not contain empty program or argument values",
            ));
        }
        Ok(Self {
            command: parsed.release.command,
            path,
        })
    }

    pub fn command_display(&self) -> String {
        self.command
            .iter()
            .map(|argument| format!("{argument:?}"))
            .collect::<Vec<_>>()
            .join(" ")
    }
}
