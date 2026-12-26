use super::*;

#[test]
fn cli_stdin_keeps_reference_meaning_and_converges() {
    let dir = std::env::temp_dir().join(format!(
        "kml-batch-contract-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).expect("temporary directory should be created");
    let config = dir.join(".markdownlint.json");
    fs::write(
        &config,
        r#"{"default":false,"MD049":{"enabled":true,"style":"underscore"}}"#,
    )
    .expect("config should be written");
    let mut current = REFERENCE_SOURCE.to_owned();
    for _ in 0..3 {
        let mut child = Command::new(env!("CARGO_BIN_EXE_kml"))
            .args(["fix", "--stdin", "--config", config.to_str().unwrap()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("kml should start");
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(current.as_bytes())
            .expect("stdin should be written");
        let output = child.wait_with_output().expect("kml should finish");
        assert_eq!(
            output.status.code(),
            Some(1),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        current = String::from_utf8(output.stdout).expect("fixed output should be UTF-8");
    }
    assert_eq!(current, REFERENCE_EXPECTED);
    assert_eq!(meaning(&current), meaning(REFERENCE_SOURCE));
    fs::remove_dir_all(dir).expect("temporary directory should be removed");
}

#[test]
fn cli_file_keeps_reference_meaning_and_stays_byte_stable_for_three_runs() {
    let dir = std::env::temp_dir().join(format!(
        "kml-batch-file-contract-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).expect("temporary directory should be created");
    let config = dir.join(".markdownlint.json");
    let file = dir.join("case.md");
    fs::write(
        &config,
        r#"{"default":false,"MD049":{"enabled":true,"style":"underscore"}}"#,
    )
    .expect("config should be written");
    fs::write(&file, REFERENCE_SOURCE).expect("fixture should be written");

    for _ in 0..3 {
        let output = Command::new(env!("CARGO_BIN_EXE_kml"))
            .args([
                "fix",
                "--output",
                "json",
                "--config",
                config.to_str().unwrap(),
                file.to_str().unwrap(),
            ])
            .output()
            .expect("kml should start");
        assert_eq!(
            output.status.code(),
            Some(1),
            "stdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read_to_string(&file).expect("fixed file should be readable"),
            REFERENCE_EXPECTED
        );
    }
    assert_eq!(
        meaning(&fs::read_to_string(&file).unwrap()),
        meaning(REFERENCE_SOURCE)
    );
    fs::remove_dir_all(dir).expect("temporary directory should be removed");
}
