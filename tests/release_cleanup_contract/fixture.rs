use super::git::{bash_executable, isolated_command, run_git};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;
pub(super) struct CleanupFixture {
    root: tempfile::TempDir,
    pub(super) checkout: PathBuf,
}

impl CleanupFixture {
    pub(super) fn new(default_branch: &str) -> Self {
        let temp = tempfile::tempdir().expect("fixture directory");
        let root = temp.path();
        let origin = root.join("origin.git");
        let source = root.join("source");
        let checkout = root.join("checkout");
        let empty_hooks = root.join("empty-hooks");
        fs::create_dir_all(&source).expect("source repository should be created");
        fs::create_dir_all(&empty_hooks).expect("empty hooks directory should be created");

        run_git(
            root,
            &["init", "--bare", origin.to_str().expect("origin path")],
        );
        run_git(&source, &["init"]);
        configure(&source, &empty_hooks);
        fs::write(source.join("seed.txt"), "seed\n").expect("seed file should be written");
        run_git(&source, &["add", "seed.txt"]);
        run_git(&source, &["commit", "-m", "seed repository"]);
        run_git(&source, &["branch", "-M", default_branch]);
        run_git(
            &source,
            &[
                "remote",
                "add",
                "origin",
                origin.to_str().expect("origin path"),
            ],
        );
        run_git(&source, &["push", "-u", "origin", default_branch]);
        run_git(&source, &["branch", "release/cleanup-test"]);
        run_git(&source, &["push", "origin", "release/cleanup-test"]);
        let remote_head = format!("refs/heads/{default_branch}");
        run_git(&origin, &["symbolic-ref", "HEAD", remote_head.as_str()]);
        let hooks_option = format!("core.hooksPath={}", empty_hooks.display());
        run_git(
            root,
            &[
                "-c",
                &hooks_option,
                "clone",
                "--branch",
                default_branch,
                origin.to_str().expect("origin path"),
                checkout.to_str().expect("checkout path"),
            ],
        );
        configure(&checkout, &empty_hooks);
        run_git(
            &checkout,
            &["update-ref", "--no-deref", "-d", "refs/remotes/origin/HEAD"],
        );

        let origin_head = isolated_command("git")
            .current_dir(&checkout)
            .args(["symbolic-ref", "refs/remotes/origin/HEAD"])
            .output()
            .expect("git should inspect origin/HEAD");
        assert!(
            !origin_head.status.success(),
            "fixture must not have origin/HEAD"
        );

        Self {
            root: temp,
            checkout,
        }
    }

    pub(super) fn run_cleanup(&self) -> Output {
        let mut command = isolated_command(bash_executable());
        command
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .arg("scripts/release/release-cleanup.sh")
            .env("KATANA_CLEANUP_REPO_ROOT", &self.checkout)
            .env("CLEANUP_SKIP_RELEASE_GUARD", "1")
            .env("MSYS2_ARG_CONV_EXCL", "*")
            .env("MSYS_NO_PATHCONV", "1")
            .env_remove("CLEANUP_SKIP_REMOTE")
            .env_remove("CLEANUP_DRY_RUN");
        command.output().expect("release cleanup script should run")
    }

    pub(super) fn set_origin_head(&self, branch: &str) {
        let target = format!("refs/remotes/origin/{branch}");
        run_git(
            &self.checkout,
            &["symbolic-ref", "refs/remotes/origin/HEAD", target.as_str()],
        );
    }

    pub(super) fn set_remote_head(&self, branch: &str) {
        let target = format!("refs/heads/{branch}");
        run_git(
            &self.root.path().join("origin.git"),
            &["symbolic-ref", "HEAD", target.as_str()],
        );
    }

    pub(super) fn add_remote_branch(&self, branch: &str) {
        let source = self.root.path().join("source");
        run_git(&source, &["branch", branch]);
        run_git(&source, &["push", "origin", branch]);
    }
}

fn configure(repository: &Path, empty_hooks: &Path) {
    run_git(
        repository,
        &["config", "user.name", "Cleanup Contract Test"],
    );
    run_git(
        repository,
        &["config", "user.email", "cleanup-contract@example.invalid"],
    );
    run_git(repository, &["config", "commit.gpgsign", "false"]);
    run_git(
        repository,
        &[
            "config",
            "core.hooksPath",
            empty_hooks.to_str().expect("empty hooks path"),
        ],
    );
}
