use super::*;
impl WorkflowPortabilityGuard {
    pub(super) fn require_homebrew_tap_update(&self, violations: &mut Vec<String>) {
        for required in [
            "HOMEBREW_KATANA_GIT_TOKEN: ${{ secrets.HOMEBREW_KATANA_GIT_TOKEN }}",
            "scripts/release/update_homebrew_tap.py",
            "target/homebrew/kml@${{ steps.version.outputs.version_bare }}.rb",
        ] {
            require_contains(
                violations,
                ".github/workflows/release.yml",
                &self.release,
                required,
            );
        }
        for required in [
            "versioned_formula = \"@\" in self.formula_name",
            "keg_only :versioned_formula",
        ] {
            require_contains(
                violations,
                "scripts/release/homebrew_formula.py",
                &self.homebrew_formula,
                required,
            );
        }
        for required in [
            "HOMEBREW_KATANA_GIT_TOKEN",
            "yukiyukiyukihiro/homebrew-katana",
            "path=f\"{self.formula_dir}/kml.rb\"",
            "versioned_name = f\"kml@{self.version_bare}.rb\"",
        ] {
            require_contains(
                violations,
                "scripts/release/update_homebrew_tap.py",
                &self.homebrew_tap_updater,
                required,
            );
        }
        for required in [
            "HOMEBREW_TAP_REPO",
            "raw.githubusercontent.com",
            "Formula/kml@${VERSION_BARE}.rb",
            "Homebrew tap formula mismatch",
        ] {
            require_contains(
                violations,
                "scripts/release/verify-release-published.sh",
                &self.release_verifier,
                required,
            );
        }
    }

    pub(super) fn require_dependency_update_bot(&self, violations: &mut Vec<String>) {
        for required in [
            r#"package-ecosystem: "github-actions""#,
            r#"package-ecosystem: "cargo""#,
            "interval: \"weekly\"",
            "github-actions:",
            "rust-dependencies:",
        ] {
            require_contains(
                violations,
                ".github/dependabot.yml",
                &self.dependabot,
                required,
            );
        }
    }

    pub(super) fn require_pinned_artifact_actions(&self, violations: &mut Vec<String>) {
        for forbidden in ["actions/upload-artifact@v4", "actions/download-artifact@v4"] {
            require_absent(
                violations,
                ".github/workflows/release.yml",
                &self.release,
                forbidden,
            );
        }
        for required in [
            "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2",
            "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2",
        ] {
            require_contains(
                violations,
                ".github/workflows/release.yml",
                &self.release,
                required,
            );
        }
    }
}
