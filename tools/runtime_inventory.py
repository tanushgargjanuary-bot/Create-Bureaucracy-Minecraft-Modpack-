#!/usr/bin/env python3
"""Collect reproducible Forge runtime and installed-mod evidence.

This tool fingerprints an existing Minecraft instance. It does not launch Minecraft,
validate gameplay behavior, or convert static source checks into runtime acceptance.
Python 3.11+ is required for the standard-library TOML parser.
"""
from __future__ import annotations

import argparse
import hashlib
import io
import json
import os
import re
import stat
import sys
import tempfile
import tomllib
import zipfile
import zlib
from collections import defaultdict
from datetime import datetime, timezone
from pathlib import Path, PurePosixPath
from typing import Any

TARGET_MINECRAFT = "1.20.1"
TARGET_FORGE = "47.3.0"
MAX_MODS_TOML_BYTES = 1024 * 1024
MAX_LOG_BYTES = 32 * 1024 * 1024
MAX_ARCHIVE_BYTES = 64 * 1024 * 1024
MAX_ARCHIVE_ENTRY_BYTES = 64 * 1024 * 1024
MAX_JARJAR_METADATA_BYTES = 256 * 1024
MAX_ARCHIVE_ENTRIES = 10000
MAX_EMBEDDED_ARCHIVES = 128
MAX_JARJAR_DEPTH = 4
MAX_TOTAL_DECOMPRESSED_BYTES = 256 * 1024 * 1024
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


def _read_bounded_entry(archive: zipfile.ZipFile, entry: zipfile.ZipInfo, budget: dict[str, int], limit: int, label: str) -> bytes:
    if entry.file_size < 0 or entry.file_size > limit:
        raise InventoryError(f"{label} exceeds its {limit}-byte limit")
    if budget["decompressed_bytes"] + entry.file_size > MAX_TOTAL_DECOMPRESSED_BYTES:
        raise InventoryError(f"archive expansion exceeds {MAX_TOTAL_DECOMPRESSED_BYTES} total bytes")
    chunks: list[bytes] = []
    actual = 0
    with archive.open(entry, "r") as stream:
        while True:
            chunk = stream.read(min(65536, limit + 1 - actual))
            if not chunk:
                break
            actual += len(chunk)
            if actual > limit or budget["decompressed_bytes"] + actual > MAX_TOTAL_DECOMPRESSED_BYTES:
                raise InventoryError(f"{label} exceeds configured decompression limits")
            chunks.append(chunk)
    if actual != entry.file_size:
        raise InventoryError(f"{label} size differs from ZIP directory declaration")
    budget["decompressed_bytes"] += actual
    return b"".join(chunks)


def _safe_jarjar_path(value: Any) -> str:
    if not isinstance(value, str) or not value or "\x00" in value or "\\" in value or value.startswith("/") or ":" in value:
        raise InventoryError(f"unsafe Jar-in-Jar path: {value!r}")
    path = PurePosixPath(value)
    if path.is_absolute() or any(part in {"", ".", ".."} for part in value.split("/")):
        raise InventoryError(f"Jar-in-Jar path contains traversal components: {value!r}")
    return path.as_posix()


def inspect_jar(
    path: Path | io.BytesIO,
    jar_label: str | None = None,
    budget: dict[str, int] | None = None,
    seen_hashes: set[str] | None = None,
    depth: int = 0,
    require_mods: bool = True,
) -> dict[str, Any]:
    """Inspect a JAR and its declared nested archives without extracting to disk."""
    jar_name = jar_label or (path.name if isinstance(path, Path) else "embedded.jar")
    limits = budget if budget is not None else {"archive_count": 0, "decompressed_bytes": 0}
    hashes = seen_hashes if seen_hashes is not None else set()
    if depth > MAX_JARJAR_DEPTH:
        raise InventoryError(f"Jar-in-Jar nesting exceeds depth limit {MAX_JARJAR_DEPTH}")
    if isinstance(path, Path) and path.stat().st_size > MAX_ARCHIVE_BYTES:
        raise InventoryError(f"{jar_name} exceeds {MAX_ARCHIVE_BYTES} archive bytes")
    jar_bytes = path.read_bytes() if isinstance(path, Path) else path.getvalue()
    if len(jar_bytes) > MAX_ARCHIVE_BYTES:
        raise InventoryError(f"{jar_name} exceeds {MAX_ARCHIVE_BYTES} archive bytes")
    if depth > 0:
        limits["archive_count"] += 1
        if limits["archive_count"] > MAX_EMBEDDED_ARCHIVES:
            raise InventoryError(f"embedded archive count exceeds limit {MAX_EMBEDDED_ARCHIVES}")
    jar_hash = hashlib.sha256(jar_bytes).hexdigest()
    if jar_hash in hashes:
        raise InventoryError(f"repeated or cyclic embedded archive hash: {jar_hash}")
    hashes.add(jar_hash)
    try:
        with zipfile.ZipFile(io.BytesIO(jar_bytes), "r") as archive:
            entries = archive.infolist()
            if len(entries) > MAX_ARCHIVE_ENTRIES:
                raise InventoryError(f"{jar_name} has {len(entries)} ZIP entries; limit is {MAX_ARCHIVE_ENTRIES}")
            metadata_entries = [
                item for item in entries
                if item.filename.casefold() == "meta-inf/mods.toml"
            ]
            if (require_mods and len(metadata_entries) != 1) or (not require_mods and len(metadata_entries) > 1):
                raise InventoryError(
                    "expected exactly one META-INF/mods.toml; "
                    f"found {len(metadata_entries)}"
                )

            document = None
            if metadata_entries:
                metadata_entry = metadata_entries[0]
                if metadata_entry.file_size > MAX_MODS_TOML_BYTES:
                    raise InventoryError(
                        f"META-INF/mods.toml exceeds {MAX_MODS_TOML_BYTES} bytes"
                    )
                raw_metadata = _read_bounded_entry(archive, metadata_entry, limits, MAX_MODS_TOML_BYTES, f"{jar_name} META-INF/mods.toml")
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
                manifest = parse_manifest(_read_bounded_entry(archive, manifest_entries[0], limits, 256 * 1024, f"{jar_name} manifest"))

    except (
        zipfile.BadZipFile,
        zipfile.LargeZipFile,
        UnicodeError,
        tomllib.TOMLDecodeError,
        RuntimeError,
        zlib.error,
    ) as error:
        raise InventoryError(f"cannot read Forge JAR metadata: {error}") from error

    mod_records: list[dict[str, Any]] = []
    if metadata_entries:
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
                    "jar": jar_name,
                    "jar_sha256": jar_hash,
                }
            )
    
    embedded: list[dict[str, Any]] = []
    try:
        with zipfile.ZipFile(io.BytesIO(jar_bytes), "r") as archive:
            entries = archive.infolist()
            if len(entries) > MAX_ARCHIVE_ENTRIES:
                raise InventoryError(f"{jar_name} has too many ZIP entries")
            names: dict[str, list[zipfile.ZipInfo]] = defaultdict(list)
            for entry in entries:
                names[entry.filename.casefold()].append(entry)
            metadata_entries = names.get("meta-inf/jarjar/metadata.json", [])
            if len(metadata_entries) > 1:
                raise InventoryError(f"{jar_name} contains duplicate META-INF/jarjar/metadata.json")
            if metadata_entries:
                raw = _read_bounded_entry(archive, metadata_entries[0], limits, MAX_JARJAR_METADATA_BYTES, f"{jar_name} Jar-in-Jar metadata")
                try:
                    metadata = json.loads(raw.decode("utf-8"))
                except (UnicodeError, json.JSONDecodeError) as error:
                    raise InventoryError(f"{jar_name} has malformed Jar-in-Jar metadata: {error}") from error
                if not isinstance(metadata, dict) or not isinstance(metadata.get("jars"), list):
                    raise InventoryError(f"{jar_name} Jar-in-Jar metadata must contain a jars array")
                declared_paths: set[str] = set()
                for index, declaration in enumerate(metadata["jars"]):
                    if not isinstance(declaration, dict):
                        raise InventoryError(f"{jar_name} Jar-in-Jar entry {index} is not an object")
                    identifier, version = declaration.get("identifier"), declaration.get("version")
                    if not isinstance(identifier, dict) or not isinstance(version, dict):
                        raise InventoryError(f"{jar_name} Jar-in-Jar entry {index} lacks identifier/version")
                    coordinates = (identifier.get("group"), identifier.get("artifact"), version.get("range"), version.get("artifactVersion"))
                    if not all(isinstance(value, str) and value for value in coordinates):
                        raise InventoryError(f"{jar_name} Jar-in-Jar entry {index} has invalid coordinates/version")
                    nested_path = _safe_jarjar_path(declaration.get("path"))
                    if nested_path.casefold() in declared_paths:
                        raise InventoryError(f"{jar_name} declares duplicate embedded path {nested_path!r}")
                    declared_paths.add(nested_path.casefold())
                    matches = names.get(nested_path.casefold(), [])
                    if len(matches) != 1:
                        raise InventoryError(f"{jar_name} embedded path {nested_path!r} resolves to {len(matches)} ZIP entries")
                    nested_info = matches[0]
                    if nested_info.filename != nested_path:
                        raise InventoryError(f"{jar_name} embedded path {nested_path!r} does not match ZIP entry case exactly")
                    if nested_info.is_dir() or stat.S_ISLNK(nested_info.external_attr >> 16):
                        raise InventoryError(f"{jar_name} embedded path {nested_path!r} is not a regular ZIP file entry")
                    nested_bytes = _read_bounded_entry(archive, nested_info, limits, MAX_ARCHIVE_ENTRY_BYTES, f"{jar_name}!/{nested_path}")
                    child = inspect_jar(io.BytesIO(nested_bytes), f"{jar_name}!/{nested_path}", limits, hashes, depth + 1, False)
                    child["jarjar"] = {
                        "group": coordinates[0], "artifact": coordinates[1],
                        "version_range": coordinates[2], "artifact_version": coordinates[3],
                        "is_obfuscated": declaration.get("isObfuscated", False),
                    }
                    if not isinstance(child["jarjar"]["is_obfuscated"], bool):
                        raise InventoryError(f"{jar_name} Jar-in-Jar entry {index} has invalid isObfuscated")
                    embedded.append(child)
    except InventoryError:
        raise
    except (OSError, zipfile.BadZipFile, zipfile.LargeZipFile, RuntimeError, zlib.error) as error:
        raise InventoryError(f"cannot inspect {jar_name} archive ({type(error).__name__}): {error}") from error

    return {
        "jar": jar_name, "jar_sha256": jar_hash, "mods": mod_records,
        "embedded_jars": embedded, "archive_depth": depth,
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

    archive_budget = {"archive_count": 0, "decompressed_bytes": 0}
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
            jar_records.append(inspect_jar(jar_path, budget=archive_budget))
        except InventoryError as error:
            reason = str(error)
            unclassified.append({"jar": jar_path.name, "reason": reason})
            blockers.append(f"{jar_path.name}: {reason}")
        except OSError as error:
            reason = f"operating-system read error ({type(error).__name__})"
            unclassified.append({"jar": jar_path.name, "reason": reason})
            blockers.append(f"{jar_path.name}: {reason}")

    top_level_mods = [mod for jar in jar_records for mod in jar["mods"]]
    embedded_jars = []
    pending_archives = list(jar_records)
    while pending_archives:
        current = pending_archives.pop()
        embedded_jars.extend(current["embedded_jars"])
        pending_archives.extend(current["embedded_jars"])
    embedded_mod_candidates = [
        mod for jar in embedded_jars for mod in jar["mods"]
    ]
    top_level_mods.sort(key=lambda item: (item["mod_id"], item["jar"].casefold()))
    embedded_mod_candidates.sort(key=lambda item: (item["mod_id"], item["jar"].casefold()))

    mod_files: dict[str, list[str]] = defaultdict(list)
    for mod in top_level_mods:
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

    installed_ids = {mod["mod_id"] for mod in top_level_mods}
    embedded_candidate_ids = {mod["mod_id"] for mod in embedded_mod_candidates}
    if runtime["minecraft_version"]:
        installed_ids.add("minecraft")
    if runtime["forge_version"]:
        installed_ids.add("forge")

    missing_mandatory_dependencies: list[dict[str, Any]] = []
    missing_optional_dependencies: list[dict[str, Any]] = []
    dependency_inventory: list[dict[str, Any]] = []
    applicable_sides = {"BOTH", "CLIENT"} if side == "client" else {"BOTH", "SERVER"}

    for mod in top_level_mods:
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
                "embedded_candidate_present": dependency["mod_id"] in embedded_candidate_ids,
                "presence_assessment": (
                    "present_top_level" if present else
                    "candidate_only_unresolved" if dependency["mod_id"] in embedded_candidate_ids else
                    "missing"
                ),
                "version_range_assessment": "not_evaluated",
            }
            dependency_inventory.append(dependency_record)
            if not applies_to_side or present or dependency["mod_id"] in embedded_candidate_ids:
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
        "schema_version": 2,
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
            "classified_jar_count": len(jar_records) + len(embedded_jars),
            "embedded_jar_count": len(embedded_jars),
            "embedded_jars": [{
                "jar": item["jar"], "jar_sha256": item["jar_sha256"],
                "archive_depth": item["archive_depth"],
                "mod_ids": sorted(mod["mod_id"] for mod in item["mods"]),
                "jarjar": item["jarjar"],
            } for item in sorted(embedded_jars, key=lambda item: item["jar"].casefold())],
            "archive_limits": {
                "max_archive_bytes": MAX_ARCHIVE_BYTES,
                "max_archive_entry_bytes": MAX_ARCHIVE_ENTRY_BYTES,
                "max_archive_entries": MAX_ARCHIVE_ENTRIES,
                "max_embedded_archives": MAX_EMBEDDED_ARCHIVES,
                "max_jarjar_depth": MAX_JARJAR_DEPTH,
                "max_total_decompressed_bytes": MAX_TOTAL_DECOMPRESSED_BYTES,
                "observed_archive_count": archive_budget["archive_count"],
                "observed_decompressed_bytes": archive_budget["decompressed_bytes"],
            },
            "top_level_mod_count": len(top_level_mods),
            "embedded_candidate_mod_count": len(embedded_mod_candidates),
            "classified_mod_count": len(top_level_mods) + len(embedded_mod_candidates),
            "mods": top_level_mods,
            "embedded_mod_candidates": embedded_mod_candidates,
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
                "scope": "top_level_mods_toml_presence_only",
                "jarjar_inspection": "recursive_bounded",
                "jarjar_selection": "not_evaluated",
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
            "Top-level and bounded declared Jar-in-Jar archive provenance plus Forge startup fingerprint. "
            "Only declared nested archives are inspected. Embedded mod IDs are candidates until Forge's JarSelector resolution is captured; they are not counted as confirmed installed mods. Undeclared archives, Jar-in-Jar selection and declared version-range semantics are not established. "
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
