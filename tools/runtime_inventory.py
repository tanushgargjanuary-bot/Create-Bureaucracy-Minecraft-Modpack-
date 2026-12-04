#!/usr/bin/env python3
"""Collect reproducible Forge runtime and installed-mod evidence.

This tool fingerprints an existing Minecraft instance. It does not launch Minecraft,
validate gameplay behavior, or convert static source checks into runtime acceptance.
Python 3.11+ is required for the standard-library TOML parser.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import sys
import tempfile
import tomllib
import zipfile
import zlib
from collections import defaultdict
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

TARGET_MINECRAFT = "1.20.1"
TARGET_FORGE = "47.3.0"
MAX_MODS_TOML_BYTES = 1024 * 1024
MAX_LOG_BYTES = 32 * 1024 * 1024
MOD_ID_RE = re.compile(r"^[a-z][a-z0-9_]{1,63}$")
UNRESOLVED_VERSION_RE = re.compile(r"\$\{[^}]+\}")
FORGE_RUNTIME_RE = re.compile(
    r"Forge mod loading,\s*version\s+([^,\s]+),\s*for MC\s+([^,\s]+)",
    re.IGNORECASE,
)


class InventoryError(Exception):
    """Raised when a JAR cannot be classified as a Forge mod."""


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def parse_manifest(raw: bytes) -> dict[str, str]:
    """Read main JAR manifest attributes, including RFC-style continuations."""
    text = raw.decode("utf-8", errors="replace")
    unfolded: list[str] = []
    for line in text.replace("\r\n", "\n").replace("\r", "\n").split("\n"):
        if not line:
            break  # Stop at the first blank line; later sections are per-entry metadata.
        if line.startswith(" "):
            if not unfolded:
                raise InventoryError("manifest continuation has no preceding attribute")
            unfolded[-1] += line[1:]
        else:
            unfolded.append(line)

    values: dict[str, str] = {}
    for line in unfolded:
        key, separator, value = line.partition(":")
        if not separator or not key.strip():
            raise InventoryError("JAR manifest contains a malformed main attribute")
        normalized_key = key.strip().casefold()
        if normalized_key in values:
            raise InventoryError(f"JAR manifest contains duplicate {key.strip()} attributes")
        values[normalized_key] = value.strip()
    return values


def inspect_jar(path: Path) -> dict[str, Any]:
    """Read a JAR's Forge metadata and hash its exact bytes."""
    jar_hash = sha256_file(path)
    try:
        with zipfile.ZipFile(path, "r") as archive:
            entries = archive.infolist()
            metadata_entries = [
                item for item in entries
                if item.filename.casefold() == "meta-inf/mods.toml"
            ]
            if len(metadata_entries) != 1:
                raise InventoryError(
                    "expected exactly one META-INF/mods.toml; "
                    f"found {len(metadata_entries)}"
                )

            metadata_entry = metadata_entries[0]
            if metadata_entry.file_size > MAX_MODS_TOML_BYTES:
                raise InventoryError(
                    f"META-INF/mods.toml exceeds {MAX_MODS_TOML_BYTES} bytes"
                )
            raw_metadata = archive.read(metadata_entry)
            document = tomllib.loads(raw_metadata.decode("utf-8-sig"))

            manifest_entries = [
                item for item in entries
                if item.filename.casefold() == "meta-inf/manifest.mf"
            ]
            if len(manifest_entries) > 1:
                raise InventoryError("JAR contains duplicate manifest entries")
            manifest: dict[str, str] = {}
            if manifest_entries:
                if manifest_entries[0].file_size > 256 * 1024:
                    raise InventoryError("JAR manifest exceeds 256 KiB")
                manifest = parse_manifest(archive.read(manifest_entries[0]))

    except OSError as error:
        raise InventoryError(
            f"cannot read Forge JAR metadata ({type(error).__name__})"
        ) from error
    except (
        zipfile.BadZipFile,
        zipfile.LargeZipFile,
        UnicodeError,
        tomllib.TOMLDecodeError,
        RuntimeError,
        zlib.error,
    ) as error:
        raise InventoryError(f"cannot read Forge JAR metadata: {error}") from error

    mod_loader = document.get("modLoader")
    loader_version_range = document.get("loaderVersion")
    if not isinstance(mod_loader, str) or not mod_loader.strip():
        raise InventoryError("mods.toml is missing its modLoader")
    if UNRESOLVED_VERSION_RE.search(mod_loader):
        raise InventoryError("mods.toml has an unresolved modLoader placeholder")
    if not isinstance(loader_version_range, str) or not loader_version_range.strip():
        raise InventoryError("mods.toml is missing its loaderVersion")
    if UNRESOLVED_VERSION_RE.search(loader_version_range):
        raise InventoryError("mods.toml has an unresolved loaderVersion placeholder")

    declared_mods = document.get("mods")
    if not isinstance(declared_mods, list) or not declared_mods:
        raise InventoryError("mods.toml has no non-empty [[mods]] entries")

    mod_records: list[dict[str, Any]] = []
    for declared in declared_mods:
        if not isinstance(declared, dict):
            raise InventoryError("a [[mods]] entry is not a TOML table")

        mod_id = declared.get("modId")
        version = declared.get("version")
        if not isinstance(mod_id, str) or not MOD_ID_RE.fullmatch(mod_id):
            raise InventoryError(f"invalid or missing modId: {mod_id!r}")
        if not isinstance(version, str) or not version.strip():
            raise InventoryError(f"{mod_id}: missing string version")

        dependencies_root = document.get("dependencies", {})
        if not isinstance(dependencies_root, dict):
            raise InventoryError("dependencies must be a TOML table")
        raw_dependencies = dependencies_root.get(mod_id, [])
        if not isinstance(raw_dependencies, list):
            raise InventoryError(f"{mod_id}: dependencies must be an array of tables")

        dependencies: list[dict[str, Any]] = []
        for dependency in raw_dependencies:
            if not isinstance(dependency, dict):
                raise InventoryError(f"{mod_id}: malformed dependency entry")
            dependency_id = dependency.get("modId")
            version_range = dependency.get("versionRange")
            if not isinstance(dependency_id, str) or not MOD_ID_RE.fullmatch(dependency_id):
                raise InventoryError(
                    f"{mod_id}: dependency has invalid or missing modId {dependency_id!r}"
                )
            if version_range is None:
                version_range = ""
            if not isinstance(version_range, str):
                raise InventoryError(
                    f"{mod_id}: dependency {dependency_id} has a non-string versionRange"
                )
            if UNRESOLVED_VERSION_RE.search(version_range):
                raise InventoryError(
                    f"{mod_id}: dependency {dependency_id} has an unresolved versionRange placeholder"
                )
            mandatory = dependency.get("mandatory")
            ordering = dependency.get("ordering", "NONE")
            dependency_side = dependency.get("side", "BOTH")
            if not isinstance(mandatory, bool):
                raise InventoryError(
                    f"{mod_id}: dependency {dependency_id} must declare boolean mandatory"
                )
            if not isinstance(ordering, str) or ordering not in {"BEFORE", "AFTER", "NONE"}:
                raise InventoryError(
                    f"{mod_id}: dependency {dependency_id} has invalid ordering {ordering!r}"
                )
            if not isinstance(dependency_side, str) or dependency_side not in {"CLIENT", "SERVER", "BOTH"}:
                raise InventoryError(
                    f"{mod_id}: dependency {dependency_id} has invalid side {dependency_side!r}"
                )
            dependencies.append(
                {
                    "mod_id": dependency_id,
                    "version_range": version_range,
                    "mandatory": mandatory,
                    "ordering": ordering,
                    "side": dependency_side,
                }
            )

        raw_version = version.strip()
        manifest_version = manifest.get("implementation-version")
        if raw_version == "${file.jarVersion}":
            resolved = manifest_version or ""
            version_resolved = bool(resolved) and UNRESOLVED_VERSION_RE.search(resolved) is None
            resolved_version = resolved if version_resolved else raw_version
            version_source = (
                "META-INF/MANIFEST.MF:Implementation-Version"
                if version_resolved
                else "unresolved_mods.toml_placeholder"
            )
        else:
            version_resolved = UNRESOLVED_VERSION_RE.search(raw_version) is None
            resolved_version = raw_version
            version_source = "mods.toml" if version_resolved else "unresolved_mods.toml_placeholder"

        mod_records.append(
            {
                "mod_id": mod_id,
                "version": resolved_version,
                "mods_toml_version": raw_version,
                "version_resolved": version_resolved,
                "version_source": version_source,
                "display_name": declared.get("displayName"),
                "description": declared.get("description"),
                "mod_loader": mod_loader,
                "loader_version_range": loader_version_range,
                "manifest_implementation_version": manifest.get("implementation-version"),
                "manifest_specification_version": manifest.get("specification-version"),
                "dependencies": sorted(
                    dependencies, key=lambda item: (item["mod_id"], item["version_range"] or "")
                ),
                "jar": path.name,
                "jar_sha256": jar_hash,
            }
        )

    return {
        "jar": path.name,
        "jar_sha256": jar_hash,
        "mods": mod_records,
    }


def parse_forge_runtime(log_text: str) -> dict[str, str | None]:
    """Extract the exact Forge and Minecraft versions printed by Forge at startup."""
    matches = list(FORGE_RUNTIME_RE.finditer(log_text))
    if not matches:
        return {
            "loader": None,
            "forge_version": None,
            "minecraft_version": None,
        }
    match = matches[-1]
    return {
        "loader": "Forge",
        "forge_version": match.group(1),
        "minecraft_version": match.group(2),
    }


def read_runtime_log(log_path: Path) -> tuple[dict[str, str | None], str | None]:
    if not log_path.is_file():
        return parse_forge_runtime(""), "Forge runtime log is missing"
    try:
        with log_path.open("rb") as stream:
            raw = stream.read(MAX_LOG_BYTES)
        runtime = parse_forge_runtime(raw.decode("utf-8", errors="replace"))
        if runtime["forge_version"] is None:
            return runtime, "latest.log contains no recognizable Forge version fingerprint"
        return runtime, None
    except OSError as error:
        return (
            parse_forge_runtime(""),
            f"cannot read Forge runtime log ({type(error).__name__})",
        )


def collect_report(
    mods_dir: Path,
    latest_log: Path,
    side: str = "client",
) -> dict[str, Any]:
    """Create a privacy-conscious evidence report without changing the instance."""
    if side not in {"client", "server"}:
        raise ValueError("side must be 'client' or 'server'")

    blockers: list[str] = []
    jar_records: list[dict[str, Any]] = []
    unclassified: list[dict[str, str]] = []

    if not mods_dir.is_dir():
        blockers.append("mods directory is missing or is not a directory")
        jar_paths: list[Path] = []
    else:
        try:
            children = sorted(mods_dir.iterdir(), key=lambda item: item.name.casefold())
        except OSError as error:
            children = []
            blockers.append(
                f"cannot enumerate mods directory ({type(error).__name__})"
            )
        jar_paths = [item for item in children if item.suffix.casefold() == ".jar"]

    if mods_dir.is_dir() and not jar_paths:
        blockers.append("mods directory contains no .jar files")

    for jar_path in jar_paths:
        if jar_path.is_symlink():
            unclassified.append(
                {"jar": jar_path.name, "reason": "symbolic-link JAR refused"}
            )
            blockers.append(f"{jar_path.name}: symbolic-link JAR refused")
            continue
        if not jar_path.is_file():
            unclassified.append({"jar": jar_path.name, "reason": "not a regular file"})
            blockers.append(f"{jar_path.name}: not a regular file")
            continue
        try:
            jar_records.append(inspect_jar(jar_path))
        except InventoryError as error:
            reason = str(error)
            unclassified.append({"jar": jar_path.name, "reason": reason})
            blockers.append(f"{jar_path.name}: {reason}")
        except OSError as error:
            reason = f"operating-system read error ({type(error).__name__})"
            unclassified.append({"jar": jar_path.name, "reason": reason})
            blockers.append(f"{jar_path.name}: {reason}")

    all_mods = [
        mod
        for jar in jar_records
        for mod in jar["mods"]
    ]
    all_mods.sort(key=lambda item: (item["mod_id"], item["jar"].casefold()))

    mod_files: dict[str, list[str]] = defaultdict(list)
    for mod in all_mods:
        mod_files[mod["mod_id"]].append(mod["jar"])
        if not mod["version_resolved"]:
            blockers.append(
                f"{mod['mod_id']} in {mod['jar']}: version remains an unresolved "
                f"mods.toml placeholder ({mod['version']})"
            )

    duplicates = [
        {"mod_id": mod_id, "jars": sorted(set(files), key=str.casefold)}
        for mod_id, files in sorted(mod_files.items())
        if len(files) > 1
    ]
    for duplicate in duplicates:
        blockers.append(
            f"duplicate modId {duplicate['mod_id']} appears in "
            + ", ".join(duplicate["jars"])
        )

    if unclassified:
        blockers.append(
            "one or more JARs could not be classified from Forge mods.toml metadata"
        )

    runtime, log_error = read_runtime_log(latest_log)
    if log_error:
        blockers.append(log_error)
    if runtime["minecraft_version"] and runtime["minecraft_version"] != TARGET_MINECRAFT:
        blockers.append(
            f"runtime Minecraft is {runtime['minecraft_version']}; "
            f"project target is {TARGET_MINECRAFT}"
        )
    if runtime["forge_version"] and runtime["forge_version"] != TARGET_FORGE:
        blockers.append(
            f"runtime Forge is {runtime['forge_version']}; "
            f"project target is {TARGET_FORGE}"
        )

    installed_ids = {mod["mod_id"] for mod in all_mods}
    if runtime["minecraft_version"]:
        installed_ids.add("minecraft")
    if runtime["forge_version"]:
        installed_ids.add("forge")

    missing_mandatory_dependencies: list[dict[str, Any]] = []
    missing_optional_dependencies: list[dict[str, Any]] = []
    dependency_inventory: list[dict[str, Any]] = []
    applicable_sides = {"BOTH", "CLIENT"} if side == "client" else {"BOTH", "SERVER"}

    for mod in all_mods:
        for dependency in mod["dependencies"]:
            applies_to_side = dependency["side"] in applicable_sides
            present = dependency["mod_id"] in installed_ids
            dependency_record = {
                "source_mod_id": mod["mod_id"],
                "source_jar": mod["jar"],
                "dependency_mod_id": dependency["mod_id"],
                "mandatory": dependency["mandatory"],
                "version_range": dependency["version_range"],
                "ordering": dependency["ordering"],
                "side": dependency["side"],
                "applies_to_requested_side": applies_to_side,
                "present": present,
                "version_range_assessment": "not_evaluated",
            }
            dependency_inventory.append(dependency_record)
            if not applies_to_side or present:
                continue
            if dependency["mandatory"]:
                missing_mandatory_dependencies.append(dependency_record)
                blockers.append(
                    f"{mod['mod_id']} in {mod['jar']} requires missing "
                    f"{dependency['mod_id']} on the {side} side"
                )
            else:
                missing_optional_dependencies.append(dependency_record)

    blockers = sorted(set(blockers))
    return {
        "schema_version": 1,
        "captured_at_utc": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "target": {
            "minecraft_version": TARGET_MINECRAFT,
            "forge_version": TARGET_FORGE,
            "loader": "Forge",
            "side": side,
        },
        "runtime": runtime,
        "inventory": {
            "mods_directory_present": mods_dir.is_dir(),
            "jar_count": len(jar_paths),
            "classified_jar_count": len(jar_records),
            "classified_mod_count": len(all_mods),
            "mods": all_mods,
            "unclassified_jars": sorted(unclassified, key=lambda item: item["jar"].casefold()),
            "duplicate_mod_ids": duplicates,
            "dependencies": sorted(
                dependency_inventory,
                key=lambda item: (
                    item["source_mod_id"],
                    item["source_jar"].casefold(),
                    item["dependency_mod_id"],
                ),
            ),
            "missing_mandatory_dependencies": sorted(
                missing_mandatory_dependencies,
                key=lambda item: (item["source_mod_id"], item["dependency_mod_id"]),
            ),
            "missing_optional_dependencies": sorted(
                missing_optional_dependencies,
                key=lambda item: (item["source_mod_id"], item["dependency_mod_id"]),
            ),
            "dependency_assessment": {
                "scope": "direct_top_level_mods_toml_only",
                "jarjar_inspection": "not_implemented",
                "version_range_semantics": "not_evaluated",
            },
        },
        "acceptance": {
            "runtime_fingerprint": "collected" if not log_error else "pending",
            "gameplay": "not_assessed",
            "release_import": "not_assessed",
        },
        "status": "complete" if not blockers else "blocked",
        "blockers": blockers,
        "evidence_scope": (
            "Direct/top-level installed JAR provenance and Forge startup fingerprint only. "
            "Jar-in-Jar archives and transitive dependencies are not inspected; declared version ranges are not evaluated. "
            "This report does not establish recipe correctness, quest behavior, "
            "multiplayer behavior, schematic commissioning, performance, or release readiness."
        ),
    }


def write_report(report: dict[str, Any], output: Path) -> None:
    """Atomically replace output without following a predictable temporary path."""
    output.parent.mkdir(parents=True, exist_ok=True)
    descriptor, temporary_name = tempfile.mkstemp(
        prefix=f".{output.name}.",
        suffix=".tmp",
        dir=output.parent,
    )
    temporary = Path(temporary_name)
    try:
        with os.fdopen(descriptor, "w", encoding="utf-8", newline="\n") as stream:
            json.dump(report, stream, indent=2, sort_keys=True)
            stream.write("\n")
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temporary, output)
    except BaseException:
        try:
            os.close(descriptor)
        except OSError:
            pass
        try:
            temporary.unlink()
        except OSError:
            pass
        raise


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Fingerprint an existing Forge 1.20.1 instance; never launch or modify it."
    )
    parser.add_argument(
        "--instance-dir",
        type=Path,
        help="Minecraft instance root; reads mods/ and logs/latest.log beneath it",
    )
    parser.add_argument("--mods-dir", type=Path, help="Explicit installed mods directory")
    parser.add_argument("--latest-log", type=Path, help="Explicit Forge logs/latest.log path")
    parser.add_argument(
        "--side",
        choices=("client", "server"),
        default="client",
        help="Physical runtime side used to scope mandatory dependency presence checks",
    )
    parser.add_argument(
        "--output",
        type=Path,
        help="Write JSON evidence to this path (stdout is used when omitted)",
    )
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    if args.instance_dir is not None:
        mods_dir = args.mods_dir or (args.instance_dir / "mods")
        latest_log = args.latest_log or (args.instance_dir / "logs" / "latest.log")
    else:
        mods_dir = args.mods_dir or Path("mods")
        latest_log = args.latest_log or (mods_dir.parent / "logs" / "latest.log")

    report = collect_report(mods_dir, latest_log, side=args.side)
    if args.output:
        write_report(report, args.output)
        print(f"Runtime inventory: {report['status']} ({args.output})")
    else:
        print(json.dumps(report, indent=2, sort_keys=True))

    for blocker in report["blockers"]:
        print(f"BLOCKED: {blocker}", file=sys.stderr)
    return 0 if report["status"] == "complete" else 2


if __name__ == "__main__":
    raise SystemExit(main())
