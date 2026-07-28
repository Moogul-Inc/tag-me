use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_REPOSITORY_ID: AtomicU64 = AtomicU64::new(0);

#[test]
fn patch_tags_the_exact_full_commit_with_the_next_version() {
    let repository = TestRepository::new();
    let first_commit = repository.commit("first");
    repository.annotated_tag("v1.2.3", &first_commit);
    let production_commit = repository.commit("production");

    let output = repository.tag_me(&production_commit, "patch");

    assert_success(&output);
    assert_eq!(
        repository.git(&["rev-list", "-n", "1", "v1.2.4"]),
        production_commit
    );
    assert_eq!(
        repository.git(&["for-each-ref", "refs/tags/v1.2.4", "--format=%(objecttype)"]),
        "tag"
    );
    assert_eq!(
        repository.git(&[
            "for-each-ref",
            "refs/tags/v1.2.4",
            "--format=%(contents:subject)"
        ]),
        "Release v1.2.4"
    );
    assert!(stdout(&output).contains("git push origin v1.2.4"));
}

#[test]
fn major_starts_at_v1_when_the_repository_has_no_release_tags() {
    let repository = TestRepository::new();
    let production_commit = repository.commit("production");

    let output = repository.tag_me(&production_commit, "major");

    assert_success(&output);
    assert_eq!(
        repository.git(&["rev-list", "-n", "1", "v1.0.0"]),
        production_commit
    );
}

#[test]
fn refuses_a_short_commit_hash() {
    let repository = TestRepository::new();
    let production_commit = repository.commit("production");

    let output = repository.tag_me(&production_commit[..7], "patch");

    assert_failure_containing(&output, "full 40-character Git commit SHA");
}

#[test]
fn refuses_a_dirty_worktree() {
    let repository = TestRepository::new();
    let production_commit = repository.commit("production");
    fs::write(repository.path.join("uncommitted.txt"), "not released").unwrap();

    let output = repository.tag_me(&production_commit, "patch");

    assert_failure_containing(&output, "working tree is not clean");
    assert!(!repository.tag_exists("v0.0.1"));
}

#[test]
fn ignores_prerelease_tags_when_finding_the_latest_stable_version() {
    let repository = TestRepository::new();
    let production_commit = repository.commit("production");
    repository.annotated_tag("v9.0.0-rc.1", &production_commit);

    let output = repository.tag_me(&production_commit, "patch");

    assert_success(&output);
    assert!(repository.tag_exists("v0.0.1"));
}

struct TestRepository {
    path: PathBuf,
}

impl TestRepository {
    fn new() -> Self {
        let id = NEXT_REPOSITORY_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("tag-me-test-{}-{id}", std::process::id()));
        fs::create_dir_all(&path).unwrap();

        let repository = Self { path };
        repository.git_command(&["init", "-q"]);
        repository.git_command(&["config", "user.name", "Tag Me Tests"]);
        repository.git_command(&["config", "user.email", "tag-me@example.com"]);
        repository
    }

    fn commit(&self, message: &str) -> String {
        fs::write(self.path.join("release.txt"), message).unwrap();
        self.git_command(&["add", "release.txt"]);
        self.git_command(&["commit", "-q", "-m", message]);
        self.git(&["rev-parse", "HEAD"])
    }

    fn annotated_tag(&self, tag: &str, commit: &str) {
        self.git_command(&["tag", "-a", tag, commit, "-m", &format!("Release {tag}")]);
    }

    fn tag_me(&self, commit: &str, increment: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_tag-me"))
            .current_dir(&self.path)
            .args([commit, increment])
            .output()
            .unwrap()
    }

    fn tag_exists(&self, tag: &str) -> bool {
        Command::new("git")
            .current_dir(&self.path)
            .args([
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("refs/tags/{tag}"),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success()
    }

    fn git(&self, arguments: &[&str]) -> String {
        let output = Command::new("git")
            .current_dir(&self.path)
            .args(arguments)
            .output()
            .unwrap();
        assert_success(&output);
        stdout(&output).trim().to_owned()
    }

    fn git_command(&self, arguments: &[&str]) {
        let output = Command::new("git")
            .current_dir(&self.path)
            .args(arguments)
            .output()
            .unwrap();
        assert_success(&output);
    }
}

impl Drop for TestRepository {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "command failed\nstdout:\n{}\nstderr:\n{}",
        stdout(output),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn assert_failure_containing(output: &Output, expected: &str) {
    assert!(!output.status.success(), "command unexpectedly succeeded");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(expected),
        "stderr did not contain {expected:?}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
