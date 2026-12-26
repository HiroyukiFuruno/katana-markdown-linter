use super::*;

#[test]
fn default_fix_does_not_apply_unsafe_candidates() {
    let dir = test_dir("unsafe-default");
    fs::create_dir_all(&dir).expect("test dir should be created");
    let file = dir.join("bad.md");
    let config = dir.join(".markdownlint.json");
    fs::write(&file, "**Important**\n\nText\n").expect("test file should be written");
    fs::write(&config, "{ \"default\": false, \"MD036\": true }\n")
        .expect("config should be written");

    let exit = CliWorkflow::run(Cli {
        command: Command::Fix,
        config: Some(config),
        inputs: vec![file.display().to_string()],
        ..Cli::default()
    })
    .expect("fix should run");

    assert_eq!(exit, 1);
    assert_eq!(
        fs::read_to_string(&file).expect("file should be readable"),
        "**Important**\n\nText\n"
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn unsafe_fix_requires_yes_in_non_interactive_mode() {
    let dir = test_dir("unsafe-needs-yes");
    fs::create_dir_all(&dir).expect("test dir should be created");
    let file = dir.join("bad.md");
    let config = dir.join(".markdownlint.json");
    fs::write(&file, "**Important**\n\nText\n").expect("test file should be written");
    fs::write(&config, "{ \"default\": false, \"MD036\": true }\n")
        .expect("config should be written");

    let result = CliWorkflow::run(Cli {
        command: Command::Fix,
        config: Some(config),
        inputs: vec![file.display().to_string()],
        unsafe_fixes: true,
        ..Cli::default()
    });

    assert!(result
        .expect_err("unsafe non-interactive run should fail")
        .contains("--yes"));
    assert_eq!(
        fs::read_to_string(&file).expect("file should be readable"),
        "**Important**\n\nText\n"
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn unsafe_yes_applies_unsafe_fix() {
    let dir = test_dir("unsafe-yes");
    fs::create_dir_all(&dir).expect("test dir should be created");
    let file = dir.join("bad.md");
    let config = dir.join(".markdownlint.json");
    fs::write(&file, "**Important**\n\nText\n").expect("test file should be written");
    fs::write(&config, "{ \"default\": false, \"MD036\": true }\n")
        .expect("config should be written");

    let exit = CliWorkflow::run(Cli {
        command: Command::Fix,
        config: Some(config),
        inputs: vec![file.display().to_string()],
        unsafe_fixes: true,
        yes: true,
        ..Cli::default()
    })
    .expect("unsafe fix should run with --yes");

    assert_eq!(exit, 0);
    assert_eq!(
        fs::read_to_string(&file).expect("file should be readable"),
        "# Important\n\nText\n"
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn unsafe_confirmation_accepts_only_explicit_yes() {
    let mut yes = std::io::Cursor::new(b"Y".to_vec());
    let mut output = Vec::new();
    assert!(
        super::super::config_cmd::prompt_unsafe_confirmation(&mut yes, &mut output)
            .expect("prompt should run")
    );

    let mut default_yes = std::io::Cursor::new(b"\n".to_vec());
    let mut output = Vec::new();
    assert!(
        super::super::config_cmd::prompt_unsafe_confirmation(&mut default_yes, &mut output)
            .expect("prompt should run")
    );

    let mut no = std::io::Cursor::new(b"n".to_vec());
    let mut output = Vec::new();
    assert!(
        !super::super::config_cmd::prompt_unsafe_confirmation(&mut no, &mut output)
            .expect("prompt should run")
    );

    let mut eof = std::io::Cursor::new(Vec::<u8>::new());
    let mut output = Vec::new();
    assert!(
        !super::super::config_cmd::prompt_unsafe_confirmation(&mut eof, &mut output)
            .expect("prompt should run")
    );
}

#[test]
fn invalid_configuration_stops_before_requesting_unsafe_approval() {
    let workspace = tempfile::tempdir().unwrap();
    let path = workspace.path().join("bad.md");
    let config = workspace.path().join("rules.json");
    let content = "**Important**\n\nText\n";
    fs::write(&path, content).unwrap();
    for raw in [
        "{",
        r#"{"MD007":{"indent":-1}}"#,
        r#"{"MD051":{"ignored_pattern":"["}}"#,
    ] {
        fs::write(&config, raw).unwrap();
        let status = CliWorkflow::run(Cli {
            command: Command::Fix,
            config: Some(config.clone()),
            inputs: vec![path.display().to_string()],
            unsafe_fixes: true,
            ..Cli::default()
        })
        .expect("configuration error is reported before confirmation");
        assert_ne!(status, 0);
        assert_eq!(fs::read_to_string(&path).unwrap(), content);
    }
}

#[test]
fn unreadable_unsafe_input_prevents_other_edits() {
    let workspace = tempfile::tempdir().unwrap();
    let path = workspace.path().join("document.md");
    let broken = workspace.path().join("broken.md");
    let content = "**Important**\n\nText\n";
    fs::write(&path, content).unwrap();
    fs::write(&broken, [0xff]).unwrap();
    let failure = CliWorkflow::run(Cli {
        command: Command::Fix,
        inputs: vec![path.display().to_string(), broken.display().to_string()],
        unsafe_fixes: true,
        yes: true,
        ..Cli::default()
    })
    .expect_err("invalid UTF-8 prevents preflight");
    assert!(failure.contains("broken.md"));
    assert_eq!(fs::read_to_string(&path).unwrap(), content);
}
