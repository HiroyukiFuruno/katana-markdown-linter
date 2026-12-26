use super::{
    DiagnosticRange, DiagnosticSeverity, DocumentContext, MarkdownDiagnostic, MarkdownRule,
    OfficialRuleMeta,
};
use crate::{Error, RuleConfig};
use serde::de::DeserializeOwned;
use std::path::Path;

pub(crate) type Evaluation = Result<Vec<MarkdownDiagnostic>, Error>;

pub(crate) struct Settings<'a> {
    rule: &'static str,
    config: Option<&'a RuleConfig>,
}

impl Settings<'_> {
    pub(crate) fn raw(&self, key: &str) -> Option<&str> {
        self.config?.properties.get(key).map(String::as_str)
    }

    pub(crate) fn read<T: DeserializeOwned>(&self, key: &str, default: T) -> Result<T, Error> {
        match self.raw(key) {
            None => Ok(default),
            Some(raw) => serde_json::from_str(raw).map_err(|err| self.invalid(key, err)),
        }
    }

    pub(crate) fn invalid(&self, key: &str, cause: impl std::fmt::Display) -> Error {
        Error::new(format!("{}.{key}: {cause}", self.rule))
    }
}

pub(crate) trait ConfiguredRule: Send + Sync {
    const ID: &'static str;

    fn metadata() -> Option<OfficialRuleMeta> {
        super::catalog::get_official_meta(Self::ID)
    }

    fn check(&self, ctx: &DocumentContext<'_>, settings: Settings<'_>) -> Evaluation;
}

impl<T: ConfiguredRule> MarkdownRule for T {
    fn id(&self) -> &'static str {
        T::ID
    }

    fn official_meta(&self) -> Option<OfficialRuleMeta> {
        T::metadata()
    }

    fn evaluate(&self, file_path: &Path, content: &str) -> Vec<MarkdownDiagnostic> {
        self.evaluate_configured(file_path, content, None)
    }

    fn evaluate_configured(
        &self,
        file_path: &Path,
        content: &str,
        config: Option<&RuleConfig>,
    ) -> Vec<MarkdownDiagnostic> {
        self.evaluate_context(&DocumentContext::new(file_path, content), config)
    }

    fn evaluate_context(
        &self,
        ctx: &DocumentContext<'_>,
        config: Option<&RuleConfig>,
    ) -> Vec<MarkdownDiagnostic> {
        report(ctx.file_path(), self.try_evaluate_context(ctx, config))
    }

    fn try_evaluate_context(
        &self,
        ctx: &DocumentContext<'_>,
        config: Option<&RuleConfig>,
    ) -> Evaluation {
        self.check(
            ctx,
            Settings {
                rule: T::ID,
                config,
            },
        )
    }
}

/* WHY: 診断一覧を返す公開 API でも設定エラーを必ず呼び出し側に届ける。 */
pub(super) fn report(path: &Path, result: Evaluation) -> Vec<MarkdownDiagnostic> {
    match result {
        Ok(diagnostics) => diagnostics,
        Err(err) => vec![MarkdownDiagnostic {
            rule_id: "config".into(),
            severity: DiagnosticSeverity::Error,
            message: err.to_string(),
            file: path.to_owned(),
            range: DiagnosticRange {
                start_line: 1,
                start_column: 1,
                end_line: 1,
                end_column: 1,
            },
            official_meta: None,
            fix_info: None,
        }],
    }
}

#[cfg(test)]
mod tests;
