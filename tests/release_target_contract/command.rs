use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

pub(super) struct ReleaseTargetCommand {
    target_version: &'static str,
    latest_version: Option<&'static str>,
    github_releases_json: Option<PathBuf>,
    override_enabled: bool,
}

impl ReleaseTargetCommand {
    pub(super) fn new(target_version: &'static str, latest_version: &'static str) -> Self {
        Self {
            target_version,
            latest_version: Some(latest_version),
            github_releases_json: None,
            override_enabled: false,
        }
    }

    pub(super) fn with_github_releases_json(target_version: &'static str, path: PathBuf) -> Self {
        Self {
            target_version,
            latest_version: None,
            github_releases_json: Some(path),
            override_enabled: false,
        }
    }

    pub(super) fn with_override(mut self) -> Self {
        self.override_enabled = true;
        self
    }

    pub(super) fn run(&self) -> Output {
        let workspace = tempfile::tempdir().expect("release state directory");
        let mut command = Command::new("python3");
        command
            .current_dir(workspace.path())
            .arg(
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("scripts/release/verify-release-target.py"),
            )
            .arg("--target-version")
            .arg(self.target_version);
        if let Some(latest_version) = self.latest_version {
            command.arg("--latest-version").arg(latest_version);
        }
        if let Some(path) = &self.github_releases_json {
            command.arg("--github-releases-json").arg(path);
        }
        if self.override_enabled {
            command.env("KML_RELEASE_ALLOW_VERSION_LINE_OVERRIDE", "1");
        }
        let output = command
            .output()
            .expect("release target verifier should run");
        if let Some(path) = &self.github_releases_json {
            fs::remove_file(path).expect("remove release input");
        }
        let state: serde_json::Value = serde_json::from_slice(
            &fs::read(workspace.path().join("target/release-verify-state.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(state["version"], self.target_version);
        assert_eq!(
            state["release_decision"] == "allow_release",
            output.status.success()
        );
        output
    }
}

pub(super) fn write_github_releases_fixture(name: &str, content: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "kml-release-target-{name}-{}.json",
        std::process::id()
    ));
    fs::write(&path, content).expect("release fixture should be writable");
    path
}
