use std::process::{Command, Stdio};

use crate::error::Error;
use crate::version::{IncrementType, Version};

pub struct ReleaseIntent {
    pub commit: String,
    pub version: Version,
    pub tag: String,
    pub increment_type: IncrementType,
}

pub struct SystemReleaseCommand;

impl SystemReleaseCommand {
    pub fn run(command: &[String], intent: &ReleaseIntent) -> Result<(), Error> {
        let (program, arguments) = command
            .split_first()
            .ok_or_else(|| Error::new("release.command must not be empty"))?;
        let status = Command::new(program)
            .args(arguments)
            .env("TAG_ME_COMMIT_SHA", &intent.commit)
            .env("TAG_ME_VERSION", intent.version.to_string())
            .env("TAG_ME_TAG", &intent.tag)
            .env("TAG_ME_INCREMENT_TYPE", intent.increment_type.to_string())
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .map_err(|error| {
                Error::new(format!(
                    "could not run release command {program:?}: {error}"
                ))
            })?;
        if status.success() {
            return Ok(());
        }
        Err(Error::new(format!(
            "release command failed with status {status}"
        )))
    }
}
