use zed_extension_api::{self as zed, settings::LspSettings, Command, LanguageServerId, Worktree};

use semver::Version;

fn version_line(raw: &str) -> zed::Result<(u64, u64)> {
    let value = match raw.split_whitespace().collect::<Vec<_>>().as_slice() {
        [version] | ["kml" | "katana-markdown-linter", version] => *version,
        _ => return Err("unexpected kml --version output".into()),
    };
    let version = Version::parse(value).map_err(|err| format!("invalid kml version: {err}"))?;
    Ok((version.major, version.minor))
}

struct KatanaMarkdownLinterExtension;

impl zed::Extension for KatanaMarkdownLinterExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<Command> {
        let lsp_settings = LspSettings::for_worktree("kml", worktree)?;
        let mut executable_path = lsp_settings
            .binary
            .and_then(|binary| binary.path)
            .unwrap_or_else(|| "kml".to_string());

        if executable_path == "kml" {
            executable_path = worktree
                .which("kml")
                .ok_or_else(|| "kml executable not found in PATH".to_string())?;
        }

        check_version(&executable_path)?;

        Ok(Command {
            command: executable_path,
            args: vec!["lsp".to_string()],
            env: vec![],
        })
    }
}

fn check_version(executable_path: &str) -> zed::Result<()> {
    let mut command = zed::process::Command {
        command: executable_path.to_owned(),
        args: vec!["--version".to_string()],
        env: vec![],
    };

    let output = command.output()?;
    if output.status != Some(0) {
        return Err(format!(
            "kml --version failed ({:?}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let raw = std::str::from_utf8(&output.stdout).map_err(|err| err.to_string())?;
    let expected = env!("CARGO_PKG_VERSION");
    if version_line(raw)? != version_line(expected)? {
        eprintln!(
            "kml {} may be incompatible with extension {expected}",
            raw.trim()
        );
    }
    Ok(())
}

zed::register_extension!(KatanaMarkdownLinterExtension);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_line_requires_a_complete_version() {
        let version = env!("CARGO_PKG_VERSION");
        for prefix in ["", "kml ", "katana-markdown-linter "] {
            assert_eq!(
                version_line(&format!("{prefix}{version}\n")),
                version_line(version)
            );
        }
        assert_eq!(version_line("kml 1.2.3").unwrap(), (1, 2));
        for invalid in ["", "kml", "kml 1.2", "error 1.2.3"] {
            assert!(version_line(invalid).is_err());
        }
    }
}
