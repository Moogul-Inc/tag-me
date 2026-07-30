use std::process::{Command, Output};

use crate::error::Error;
use crate::version::Version;

pub struct Git;

impl Git {
    pub fn new() -> Self {
        Self
    }

    pub fn require_repository(&self) -> Result<(), Error> {
        let output = self.output(&["rev-parse", "--is-inside-work-tree"])?;
        if output.status.success() && stdout(&output).trim() == "true" {
            return Ok(());
        }
        Err(Error::new("current directory is not inside a Git worktree"))
    }

    pub fn require_clean_worktree(&self) -> Result<(), Error> {
        let output = self.checked_output(&["status", "--porcelain=v1"])?;
        if stdout(&output).is_empty() {
            return Ok(());
        }
        Err(Error::new(
            "working tree is not clean; commit or stash every change before tagging",
        ))
    }

    pub fn require_full_commit(&self, requested: &str) -> Result<String, Error> {
        let revision = format!("{requested}^{{commit}}");
        let output = self.output(&[
            "rev-parse",
            "--verify",
            "--end-of-options",
            revision.as_str(),
        ])?;
        if !output.status.success() {
            return Err(Error::new(format!(
                "{requested:?} does not identify a commit in this repository"
            )));
        }

        let resolved = stdout(&output).trim().to_owned();
        if requested.eq_ignore_ascii_case(&resolved) {
            return Ok(resolved);
        }
        Err(Error::new(format!(
            "use the full {}-character Git commit SHA: {resolved}",
            resolved.len()
        )))
    }

    pub fn latest_version(&self) -> Result<Version, Error> {
        let output = self.checked_output(&["tag", "--list", "v*"])?;
        Ok(stdout(&output)
            .lines()
            .filter_map(Version::from_tag)
            .max()
            .unwrap_or(Version::ZERO))
    }

    pub fn require_available_tag(&self, tag: &str) -> Result<(), Error> {
        let reference = format!("refs/tags/{tag}");
        let output = self.output(&["show-ref", "--verify", "--quiet", &reference])?;
        match output.status.code() {
            Some(1) => Ok(()),
            Some(0) => Err(Error::new(format!("tag {tag} already exists"))),
            _ => Err(git_error(
                &["show-ref", "--verify", "--quiet", &reference],
                &output,
            )),
        }
    }

    pub fn create_annotated_tag(&self, tag: &str, commit: &str) -> Result<(), Error> {
        let message = format!("Release {tag}");
        self.checked_output(&["tag", "-a", tag, commit, "-m", &message])?;
        Ok(())
    }

    fn checked_output(&self, arguments: &[&str]) -> Result<Output, Error> {
        let output = self.output(arguments)?;
        if output.status.success() {
            return Ok(output);
        }
        Err(git_error(arguments, &output))
    }

    fn output(&self, arguments: &[&str]) -> Result<Output, Error> {
        Command::new("git")
            .args(arguments)
            .output()
            .map_err(|error| Error::new(format!("could not run Git: {error}")))
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn git_error(arguments: &[&str], output: &Output) -> Error {
    let details = String::from_utf8_lossy(&output.stderr);
    Error::new(format!(
        "`git {}` failed: {}",
        arguments.join(" "),
        details.trim()
    ))
}
