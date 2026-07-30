use crate::error::Error;
use crate::version::IncrementType;

pub const HELP: &str = "\
Tag the exact Git commit proven live.

Usage:
  tag-me <FULL_COMMIT_SHA> <INCREMENT_TYPE>
  tag-me release <FULL_COMMIT_SHA> <INCREMENT_TYPE> [--dry-run]

Arguments:
  <FULL_COMMIT_SHA>  The complete SHA of the commit released or running live
  <INCREMENT_TYPE>   Version segment to increment: major, minor, or patch

Commands:
  release            Run the repository's configured release proof before tagging

Options:
  --dry-run          Preview release intent without releasing or tagging
  -h, --help         Print help
  -V, --version      Print version
";

pub struct TagRequest {
    pub commit: String,
    pub increment_type: IncrementType,
}

pub struct ReleaseRequest {
    pub commit: String,
    pub increment_type: IncrementType,
    pub dry_run: bool,
}

pub enum ParsedRequest {
    Help,
    Version,
    Tag(TagRequest),
    Release(ReleaseRequest),
}

pub fn parse(arguments: Vec<String>) -> Result<ParsedRequest, Error> {
    match arguments.as_slice() {
        [flag] if flag == "-h" || flag == "--help" => Ok(ParsedRequest::Help),
        [flag] if flag == "-V" || flag == "--version" => Ok(ParsedRequest::Version),
        [command, commit, increment_type] if command == "release" => {
            release_request(commit, increment_type, false)
        }
        [command, commit, increment_type, flag] if command == "release" && flag == "--dry-run" => {
            release_request(commit, increment_type, true)
        }
        [commit, increment_type] => Ok(ParsedRequest::Tag(TagRequest {
            commit: commit.clone(),
            increment_type: increment_type.parse()?,
        })),
        _ => Err(Error::usage(
            "expected a full commit SHA and one increment type, optionally preceded by `release`",
        )),
    }
}

fn release_request(
    commit: &str,
    increment_type: &str,
    dry_run: bool,
) -> Result<ParsedRequest, Error> {
    Ok(ParsedRequest::Release(ReleaseRequest {
        commit: commit.to_owned(),
        increment_type: increment_type.parse()?,
        dry_run,
    }))
}
