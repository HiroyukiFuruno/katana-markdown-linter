from __future__ import annotations

from dataclasses import dataclass
from typing import Any
import argparse
import json
import pathlib
import shutil


COMMON_SUBSET_RULES = [
    "MD001",
    "MD004",
    "MD005",
    "MD009",
    "MD010",
    "MD012",
    "MD013",
    "MD014",
    "MD021",
    "MD022",
    "MD023",
    "MD024",
    "MD025",
    "MD026",
    "MD028",
    "MD029",
    "MD030",
    "MD031",
    "MD033",
    "MD034",
    "MD035",
    "MD036",
    "MD037",
    "MD038",
    "MD039",
    "MD040",
    "MD041",
    "MD046",
    "MD047",
]


@dataclass(frozen=True)
class Tool:
    name: str
    binary: pathlib.Path | None
    required: bool


@dataclass(frozen=True)
class Case:
    tool: Tool
    mode: str
    workflow: str
    corpus_kind: str
    corpus: pathlib.Path
    config: pathlib.Path | None
    source_corpus: pathlib.Path | None = None

    @property
    def name(self) -> str:
        return f"{self.workflow}_{self.corpus_kind}"


def discover_tools(args: argparse.Namespace, selected: list[str]) -> list[Tool]:
    tools: list[Tool] = []
    for name in selected:
        if name == "kml":
            binary = pathlib.Path(args.kml)
            tools.append(
                Tool("kml", binary.resolve() if binary.exists() else None, required=True)
            )
        elif name == "mado":
            tools.append(Tool("mado", discover_optional_binary(args.mado, "mado"), False))
        elif name == "rumdl":
            tools.append(Tool("rumdl", discover_optional_binary(args.rumdl, "rumdl"), False))
        else:
            raise SystemExit(f"unknown tool: {name}")
    return tools


def discover_optional_binary(explicit: str | None, name: str) -> pathlib.Path | None:
    if explicit:
        path = pathlib.Path(explicit)
        return path.resolve() if path.exists() else None
    discovered = shutil.which(name)
    return pathlib.Path(discovered) if discovered else None


def validate_corpus(path: pathlib.Path, name: str) -> None:
    if not path.is_dir():
        raise SystemExit(f"{name} corpus does not exist: {path}")
    if not list(path.rglob("*.md")):
        raise SystemExit(f"{name} corpus has no Markdown files: {path}")


def write_common_configs(config_dir: pathlib.Path) -> dict[str, pathlib.Path]:
    kml_config = config_dir / ".markdownlint.common.json"
    mado_config = config_dir / "mado.common.toml"
    rumdl_config = config_dir / "rumdl.common.toml"

    kml_payload: dict[str, Any] = {"default": False}
    kml_payload.update({rule: True for rule in COMMON_SUBSET_RULES})
    kml_config.write_text(json.dumps(kml_payload, indent=2) + "\n", encoding="utf-8")

    quoted_rules = ", ".join(json.dumps(rule) for rule in COMMON_SUBSET_RULES)
    mado_config.write_text(
        "[lint]\n"
        "respect-ignore = true\n"
        "respect-gitignore = true\n"
        f"rules = [ {quoted_rules} ]\n",
        encoding="utf-8",
    )
    rumdl_config.write_text(
        "[global]\n"
        f"enable = [ {quoted_rules} ]\n"
        "respect-gitignore = true\n",
        encoding="utf-8",
    )
    return {"kml": kml_config, "mado": mado_config, "rumdl": rumdl_config}


def build_cases(
    tools: list[Tool],
    modes: list[str],
    workflows: list[str],
    clean_corpus: pathlib.Path,
    dirty_corpus: pathlib.Path,
    source_clean_corpus: pathlib.Path,
    source_dirty_corpus: pathlib.Path,
    configs: dict[str, pathlib.Path],
) -> list[Case]:
    cases: list[Case] = []
    for tool in tools:
        for mode in modes:
            config = configs[tool.name] if mode == "common" else None
            if "check" in workflows:
                cases.append(
                    Case(
                        tool,
                        mode,
                        "check",
                        "clean",
                        clean_corpus,
                        config,
                        source_clean_corpus,
                    )
                )
                cases.append(
                    Case(
                        tool,
                        mode,
                        "check",
                        "dirty",
                        dirty_corpus,
                        config,
                        source_dirty_corpus,
                    )
                )
            if "fix" in workflows:
                cases.append(
                    Case(
                        tool,
                        mode,
                        "fix",
                        "dirty",
                        dirty_corpus,
                        config,
                        source_dirty_corpus,
                    )
                )
    return cases
