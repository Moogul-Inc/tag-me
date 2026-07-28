use std::env;
use std::fmt::{self, Display};
use std::process::{Command, ExitCode, Output};
use std::str::FromStr;

const HELP: &str = "\
Tag the exact Git commit proven live.

Usage:
  tag-me <FULL_COMMIT_SHA> <INCREMENT>

Arguments:
  <FULL_COMMIT_SHA>  The complete SHA of the commit running in production
  <INCREMENT>        Version segment to increment: major, minor, or patch

Options:
  -h, --help         Print help
  -V, --version      Print version
";

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tag-me: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: Vec<String>) -> Result<(), Error> {
    let request = match Request::parse(arguments)? {
        ParsedRequest::Help => {
            print!("{HELP}");
            return Ok(());
        }
        ParsedRequest::Version => {
            println!("tag-me {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        ParsedRequest::Tag(request) => request,
    };

    let git = Git::new();
    git.require_repository()?;
    git.require_clean_worktree()?;
    let commit = git.require_full_commit(&request.commit)?;
    let current = git.latest_version()?;
    let next = current.increment(request.increment)?;
    let tag = format!("v{next}");
    git.require_available_tag(&tag)?;
    git.create_annotated_tag(&tag, &commit)?;

    println!("Created annotated tag {tag} at {commit}.");
    println!("When you are ready to publish it:");
    println!("  git push origin {tag}");
    Ok(())
}

struct Request {
    commit: String,
    increment: Increment,
}

enum ParsedRequest {
    Help,
    Version,
    Tag(Request),
}

impl Request {
    fn parse(arguments: Vec<String>) -> Result<ParsedRequest, Error> {
        match arguments.as_slice() {
            [flag] if flag == "-h" || flag == "--help" => Ok(ParsedRequest::Help),
            [flag] if flag == "-V" || flag == "--version" => Ok(ParsedRequest::Version),
            [commit, increment] => Ok(ParsedRequest::Tag(Self {
                commit: commit.clone(),
                increment: increment.parse()?,
            })),
            _ => Err(Error::usage(
                "expected a full commit SHA and one increment: major, minor, or patch",
            )),
        }
    }
}

#[derive(Clone, Copy)]
enum Increment {
    Major,
    Minor,
    Patch,
}

impl FromStr for Increment {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "major" => Ok(Self::Major),
            "minor" => Ok(Self::Minor),
            "patch" => Ok(Self::Patch),
            _ => Err(Error::usage(format!(
                "invalid increment {value:?}; expected major, minor, or patch"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Version {
    major: u64,
    minor: u64,
    patch: u64,
}

impl Version {
    const ZERO: Self = Self {
        major: 0,
        minor: 0,
        patch: 0,
    };

    fn from_tag(tag: &str) -> Option<Self> {
        let version = tag.strip_prefix('v')?;
        let mut segments = version.split('.');
        let parsed = Self {
            major: parse_segment(segments.next()?)?,
            minor: parse_segment(segments.next()?)?,
            patch: parse_segment(segments.next()?)?,
        };
        segments.next().is_none().then_some(parsed)
    }

    fn increment(self, increment: Increment) -> Result<Self, Error> {
        let overflow = || Error::new("semantic version segment overflowed");
        match increment {
            Increment::Major => Ok(Self {
                major: self.major.checked_add(1).ok_or_else(overflow)?,
                minor: 0,
                patch: 0,
            }),
            Increment::Minor => Ok(Self {
                major: self.major,
                minor: self.minor.checked_add(1).ok_or_else(overflow)?,
                patch: 0,
            }),
            Increment::Patch => Ok(Self {
                major: self.major,
                minor: self.minor,
                patch: self.patch.checked_add(1).ok_or_else(overflow)?,
            }),
        }
    }
}

impl Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

fn parse_segment(segment: &str) -> Option<u64> {
    if segment.is_empty() || (segment.len() > 1 && segment.starts_with('0')) {
        return None;
    }
    segment.parse().ok()
}

struct Git;

impl Git {
    fn new() -> Self {
        Self
    }

    fn require_repository(&self) -> Result<(), Error> {
        let output = self.output(&["rev-parse", "--is-inside-work-tree"])?;
        if output.status.success() && stdout(&output).trim() == "true" {
            return Ok(());
        }
        Err(Error::new("current directory is not inside a Git worktree"))
    }

    fn require_clean_worktree(&self) -> Result<(), Error> {
        let output = self.checked_output(&["status", "--porcelain=v1"])?;
        if stdout(&output).is_empty() {
            return Ok(());
        }
        Err(Error::new(
            "working tree is not clean; commit or stash every change before tagging",
        ))
    }

    fn require_full_commit(&self, requested: &str) -> Result<String, Error> {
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

    fn latest_version(&self) -> Result<Version, Error> {
        let output = self.checked_output(&["tag", "--list", "v*"])?;
        Ok(stdout(&output)
            .lines()
            .filter_map(Version::from_tag)
            .max()
            .unwrap_or(Version::ZERO))
    }

    fn require_available_tag(&self, tag: &str) -> Result<(), Error> {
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

    fn create_annotated_tag(&self, tag: &str, commit: &str) -> Result<(), Error> {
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

#[derive(Debug)]
struct Error {
    message: String,
    show_usage: bool,
}

impl Error {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            show_usage: false,
        }
    }

    fn usage(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            show_usage: true,
        }
    }
}

impl Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.message)?;
        if self.show_usage {
            write!(formatter, "\n\n{HELP}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Increment, Version};

    #[test]
    fn parses_only_complete_stable_semver_tags() {
        assert_eq!(
            Version::from_tag("v12.3.40"),
            Some(Version {
                major: 12,
                minor: 3,
                patch: 40
            })
        );
        assert_eq!(Version::from_tag("1.2.3"), None);
        assert_eq!(Version::from_tag("v1.2"), None);
        assert_eq!(Version::from_tag("v1.2.3-rc.1"), None);
        assert_eq!(Version::from_tag("v01.2.3"), None);
    }

    #[test]
    fn increments_each_semantic_version_segment() {
        let version = Version {
            major: 1,
            minor: 2,
            patch: 3,
        };

        assert_eq!(
            version.increment(Increment::Major).unwrap(),
            Version {
                major: 2,
                minor: 0,
                patch: 0
            }
        );
        assert_eq!(
            version.increment(Increment::Minor).unwrap(),
            Version {
                major: 1,
                minor: 3,
                patch: 0
            }
        );
        assert_eq!(
            version.increment(Increment::Patch).unwrap(),
            Version {
                major: 1,
                minor: 2,
                patch: 4
            }
        );
    }
}
