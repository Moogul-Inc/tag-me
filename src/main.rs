mod cli;
mod config;
mod error;
mod git;
mod release;
mod version;

use std::env;
use std::process::ExitCode;

use cli::{HELP, ParsedRequest, ReleaseRequest, TagRequest};
use config::ReleaseConfig;
use error::Error;
use git::Git;
use release::{ReleaseIntent, SystemReleaseCommand};

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tag-me: {error}");
            if error.show_usage() {
                eprintln!("\n{HELP}");
            }
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: Vec<String>) -> Result<(), Error> {
    match cli::parse(arguments)? {
        ParsedRequest::Help => print!("{HELP}"),
        ParsedRequest::Version => println!("tag-me {}", env!("CARGO_PKG_VERSION")),
        ParsedRequest::Tag(request) => tag(request)?,
        ParsedRequest::Release(request) => release(request)?,
    }
    Ok(())
}

fn tag(request: TagRequest) -> Result<(), Error> {
    let git = Git::new();
    let intent = prepare_intent(&git, &request.commit, request.increment_type)?;
    git.create_annotated_tag(&intent.tag, &intent.commit)?;
    print_tag_result(&intent);
    Ok(())
}

fn release(request: ReleaseRequest) -> Result<(), Error> {
    let git = Git::new();
    let intent = prepare_intent(&git, &request.commit, request.increment_type)?;
    let config = ReleaseConfig::load()?;

    print_release_intent(&intent, &config, request.dry_run);
    if request.dry_run {
        print_push_command(&intent.tag);
        return Ok(());
    }

    SystemReleaseCommand::run(&config.command, &intent)?;

    git.require_clean_worktree()?;
    let resolved_commit = git.require_full_commit(&request.commit)?;
    if resolved_commit != intent.commit {
        return Err(Error::new(format!(
            "commit {} no longer resolves to {}",
            request.commit, intent.commit
        )));
    }
    git.require_available_tag(&intent.tag)?;
    git.create_annotated_tag(&intent.tag, &intent.commit)?;
    print_tag_result(&intent);
    Ok(())
}

fn prepare_intent(
    git: &Git,
    requested_commit: &str,
    increment_type: version::IncrementType,
) -> Result<ReleaseIntent, Error> {
    git.require_repository()?;
    git.require_clean_worktree()?;
    let commit = git.require_full_commit(requested_commit)?;
    let current = git.latest_version()?;
    let version = current.increment(increment_type)?;
    let tag = format!("v{version}");
    git.require_available_tag(&tag)?;
    Ok(ReleaseIntent {
        commit,
        version,
        tag,
        increment_type,
    })
}

fn print_release_intent(intent: &ReleaseIntent, config: &ReleaseConfig, dry_run: bool) {
    let heading = if dry_run {
        "Dry run: release intent"
    } else {
        "Release intent"
    };
    println!("{heading}:");
    println!("  commit: {}", intent.commit);
    println!("  version: {}", intent.version);
    println!("  tag: {}", intent.tag);
    println!("  increment type: {}", intent.increment_type);
    println!("  config: {}", config.path.display());
    println!("  command: {}", config.command_display());
    println!("  TAG_ME_COMMIT_SHA={}", intent.commit);
    println!("  TAG_ME_VERSION={}", intent.version);
    println!("  TAG_ME_TAG={}", intent.tag);
    println!("  TAG_ME_INCREMENT_TYPE={}", intent.increment_type);
}

fn print_tag_result(intent: &ReleaseIntent) {
    println!("Created annotated tag {} at {}.", intent.tag, intent.commit);
    println!("When you are ready to publish it:");
    print_push_command(&intent.tag);
}

fn print_push_command(tag: &str) {
    println!("  git push origin {tag}");
}
