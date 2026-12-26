#[path = "release_cleanup_contract/fixture.rs"]
mod fixture;
#[path = "release_cleanup_contract/git.rs"]
mod git;
use fixture::CleanupFixture;
use git::isolated_command;
#[test]
fn cleanup_uses_remote_default_when_local_origin_head_is_missing() {
    for default_branch in ["master", "main"] {
        let fixture = CleanupFixture::new(default_branch);
        let output = fixture.run_cleanup();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(
            output.status.success(),
            "cleanup should succeed without origin/HEAD and use origin/{default_branch}, stderr: {stderr}"
        );
        assert!(
            stdout.contains(&format!("release cleanup completed on {default_branch}")),
            "cleanup should report selected branch {default_branch}, stdout: {stdout}"
        );

        let remote_branch = isolated_command("git")
            .current_dir(&fixture.checkout)
            .args([
                "ls-remote",
                "--exit-code",
                "--heads",
                "origin",
                "release/cleanup-test",
            ])
            .output()
            .expect("git should check the temporary remote branch");
        assert!(
            remote_branch.status.success(),
            "remote branch should be preserved by default, stderr: {}",
            String::from_utf8_lossy(&remote_branch.stderr)
        );
    }
}

#[test]
fn cleanup_preserves_nested_branch_name_from_remote_head() {
    let fixture = CleanupFixture::new("master");
    let default_branch = "release/cleanup-test";
    fixture.set_remote_head(default_branch);

    let output = fixture.run_cleanup();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "cleanup should use the full valid origin/HEAD branch name, stderr: {stderr}"
    );
    assert!(
        stdout.contains(&format!("release cleanup completed on {default_branch}")),
        "cleanup should report selected branch {default_branch}, stdout: {stdout}"
    );
}

#[test]
fn cleanup_fails_closed_when_remote_head_is_invalid_and_multiple_branches_exist() {
    let fixture = CleanupFixture::new("master");
    fixture.add_remote_branch("main");
    fixture.set_remote_head("unpublished-default");

    let output = fixture.run_cleanup();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        !output.status.success(),
        "cleanup should refuse to choose between origin/master and origin/main"
    );
    assert!(
        stderr.contains("origin does not advertise a branch for its remote HEAD"),
        "cleanup should explain the invalid remote default branch, stderr: {stderr}"
    );
    assert!(
        !stdout.contains("release cleanup completed"),
        "cleanup must stop before branch cleanup, stdout: {stdout}"
    );
}

#[test]
fn cleanup_prefers_remote_head_over_stale_local_origin_head() {
    let fixture = CleanupFixture::new("master");
    let default_branch = "main";
    fixture.add_remote_branch(default_branch);
    fixture.set_remote_head(default_branch);
    fixture.set_origin_head("master");

    let output = fixture.run_cleanup();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "cleanup should use actual remote HEAD over stale local origin/HEAD, stderr: {stderr}"
    );
    assert!(
        stdout.contains(&format!("release cleanup completed on {default_branch}")),
        "cleanup should report selected branch {default_branch}, stdout: {stdout}"
    );
}
