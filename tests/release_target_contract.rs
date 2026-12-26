#[path = "release_target_contract/command.rs"]
mod command;
use command::{write_github_releases_fixture, ReleaseTargetCommand};

#[test]
fn patch_release_after_latest_patch_is_accepted() {
    let output = ReleaseTargetCommand::new("v0.17.7", "v0.17.6").run();

    assert!(
        output.status.success(),
        "expected consecutive patch release to pass, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn accidental_prerelease_is_ignored_when_resolving_latest_stable_release() {
    let fixture = write_github_releases_fixture(
        "accidental-prerelease",
        r#"[
            {"tag_name": "v0.18.7", "draft": false, "prerelease": true},
            {"tag_name": "v0.17.6", "draft": false, "prerelease": false}
        ]"#,
    );
    let output = ReleaseTargetCommand::with_github_releases_json("v0.17.7", fixture).run();

    assert!(
        output.status.success(),
        "expected accidental prerelease to be ignored, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn latest_stable_released_after_accidental_release_is_accepted() {
    let fixture = write_github_releases_fixture(
        "stable-plus-accidental",
        r#"[
            {"tag_name": "v0.18.1", "draft": false, "prerelease": false},
            {"tag_name": "v0.18.7", "draft": false, "prerelease": true}
        ]"#,
    );
    let output = ReleaseTargetCommand::with_github_releases_json("v0.18.2", fixture).run();

    assert!(
        output.status.success(),
        "expected latest stable release v0.18.1 and accidental pre-release v0.18.7 to pass, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn suffix_release_targets_are_rejected() {
    let output = ReleaseTargetCommand::new("v0.18.2-123456789", "v0.18.1").run();
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        !output.status.success(),
        "expected suffix target release to fail"
    );
    assert!(
        stderr.contains("expected a stable version like v1.2.3"),
        "expected stable version failure, stderr: {stderr}"
    );
}

#[test]
fn suffix_release_tags_are_ignored_when_resolving_latest_stable_release() {
    let fixture = write_github_releases_fixture(
        "suffix-tag",
        r#"[
            {"tag_name": "v0.18.1-123456789", "draft": false, "prerelease": false},
            {"tag_name": "v0.18.0", "draft": false, "prerelease": false}
        ]"#,
    );
    let output = ReleaseTargetCommand::with_github_releases_json("v0.18.1", fixture).run();

    assert!(
        output.status.success(),
        "expected suffix tag to be ignored, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn new_minor_release_must_start_at_zero() {
    let output = ReleaseTargetCommand::new("v0.18.7", "v0.17.6").run();
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        !output.status.success(),
        "expected skipped minor release to fail"
    );
    assert!(
        stderr.contains("a new minor line must start at v0.18.0"),
        "expected actionable minor-line failure, stderr: {stderr}"
    );
}

#[test]
fn new_minor_zero_is_accepted() {
    let output = ReleaseTargetCommand::new("v0.18.0", "v0.17.6").run();

    assert!(
        output.status.success(),
        "expected first minor release to pass, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn patch_skip_requires_override() {
    let output = ReleaseTargetCommand::new("v0.18.7", "v0.18.0").run();
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        !output.status.success(),
        "expected skipped patch release to fail"
    );
    assert!(
        stderr.contains("patch releases must be consecutive"),
        "expected patch sequence failure, stderr: {stderr}"
    );

    let override_output = ReleaseTargetCommand::new("v0.18.7", "v0.18.0")
        .with_override()
        .run();

    assert!(
        override_output.status.success(),
        "expected explicit override to pass, stderr: {}",
        String::from_utf8_lossy(&override_output.stderr)
    );
}

#[test]
fn missing_or_malformed_release_data_cannot_approve_a_release() {
    for raw in ["[]", "invalid", r#"[{"tag_name":"v1.0.0"}]"#] {
        let fixture = write_github_releases_fixture("invalid-data", raw);
        let output = ReleaseTargetCommand::with_github_releases_json("v1.0.1", fixture).run();
        assert!(!output.status.success());
    }
}
