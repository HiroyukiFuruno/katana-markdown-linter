from __future__ import annotations

KNOWN_CLASSIFICATIONS = (
    "true-positive",
    "false-positive",
    "false-negative",
    "unsafe-fix-risk",
    "fmt-policy-gap",
)
KNOWN_TRUE_POSITIVE_RULES = {
    "md-broken-link",
    "md018",
    "md037",
    "md038",
    "md039",
}


class Classification:
    def diagnostics(self, report: dict[str, object]) -> list[dict[str, object]]:
        diagnostics: list[dict[str, object]] = []
        for file_report in report["files"]:
            diagnostics.extend(self._diagnostics_for_file(file_report))
        return diagnostics

    def _diagnostics_for_file(self, file_report: dict[object, object]) -> list[dict[str, object]]:
        path = str(file_report["path"])
        diagnostics: list[dict[str, object]] = []
        for diagnostic in file_report["diagnostics"]:
            if isinstance(diagnostic, dict):
                classification = self._classify_diagnostic(diagnostic)
                diagnostics.append({
                    "source_path": path,
                    "rule": diagnostic["rule_id"],
                    "severity": diagnostic["severity"],
                    "message": diagnostic["message"],
                    "classification": classification,
                })
        return diagnostics

    def _classify_diagnostic(self, diagnostic: dict[object, object]) -> str:
        rule = str(diagnostic["rule_id"]).strip().lower()
        message = str(diagnostic["message"]).strip().lower()

        if rule in KNOWN_TRUE_POSITIVE_RULES:
            return "true-positive"
        if rule.startswith("md") and rule[2:].isdigit():
            return "true-positive"
        if "broken" in message and "link" in message:
            return "true-positive"
        if "unsafe" in message or "potentially unsafe" in message:
            return "unsafe-fix-risk"
        if "fmt" in message or "format" in message:
            return "fmt-policy-gap"
        if any(
            marker in message
            for marker in (
                "false positive",
                "false-positive",
                "noise",
            )
        ):
            return "false-positive"
        if any(
            marker in message
            for marker in (
                "missed",
                "not detected",
                "should report",
            )
        ):
            return "false-negative"

        return "unclassified"

    def summary(self, diagnostics: list[dict[str, object]]) -> dict[str, object]:
        by_classification = {classification: 0 for classification in KNOWN_CLASSIFICATIONS}
        by_classification["unclassified"] = 0
        for diagnostic in diagnostics:
            classification = str(diagnostic["classification"])
            if classification in by_classification:
                by_classification[classification] += 1
            else:
                by_classification["unclassified"] += 1
        return {
            "by_classification": by_classification,
            "unclassified_count": by_classification["unclassified"],
        }
