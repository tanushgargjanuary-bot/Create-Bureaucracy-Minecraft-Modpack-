from __future__ import annotations

import copy
import json
import re
import unittest
from pathlib import Path
from typing import Any

from runtime_inventory import TARGET_FORGE, TARGET_MINECRAFT

REPO_ROOT = Path(__file__).resolve().parent.parent
LOCKFILE_PATH = REPO_ROOT / "config" / "bureaucracy" / "mod_lockfile.json"
MODLIST_PATH = REPO_ROOT / "MODLIST.md"

REQUIRED_TOP_LEVEL_KEYS = {
    "schema_version",
    "pack_name",
    "pack_version",
    "minecraft_version",
    "forge_version",
    "java_version",
    "lockfile_status",
    "banned_mods",
    "mods",
}
ALLOWED_STATUSES = {"project_level_unhashed", "hashed_verified"}
ALLOWED_CATEGORIES = {"core", "library", "ui", "performance", "optional"}
ALLOWED_SIDES = {"client", "server", "both"}
REQUIRED_CORE_AND_LIBRARY_IDS = {
    "create",
    "kubejs",
    "kubejs_create",
    "workers",
    "ftbquests",
    "ftbchunks",
    "architectury",
    "rhino",
    "ftblibrary",
    "ftbteams",
}
MOD_ID_RE = re.compile(r"^[a-z][a-z0-9_]*$")
SHA1_RE = re.compile(r"^[0-9a-f]{40}$")
SHA512_RE = re.compile(r"^[0-9a-f]{128}$")


def _validate_positive_int(value: Any, label: str) -> None:
    if isinstance(value, bool) or not isinstance(value, int) or value <= 0:
        raise ValueError(f"{label} must be a positive integer, got {value!r}")


def _validate_platform_entry(
    entry: Any,
    platform: str,
    mod_id: str,
) -> None:
    if entry is None:
        return
    if not isinstance(entry, dict):
        raise ValueError(f"{mod_id}.{platform} must be an object or null")
    slug = entry.get("slug")
    if not isinstance(slug, str) or not slug.strip():
        raise ValueError(f"{mod_id}.{platform}.slug must be a non-empty string")
    if platform == "modrinth":
        for field in ("project_id", "version_id"):
            value = entry.get(field)
            if value is not None and (not isinstance(value, str) or not value.strip()):
                raise ValueError(
                    f"{mod_id}.modrinth.{field} must be a non-empty string or null"
                )
    elif platform == "curseforge":
        for field in ("project_id", "file_id"):
            value = entry.get(field)
            if value is not None:
                _validate_positive_int(value, f"{mod_id}.curseforge.{field}")


def validate_lockfile(data: Any) -> list[dict[str, Any]]:
    """Validate structural, hash-honesty, and banned-mod invariants for mod_lockfile.json."""
    if not isinstance(data, dict):
        raise ValueError("lockfile root must be a JSON object")

    missing = REQUIRED_TOP_LEVEL_KEYS - set(data.keys())
    if missing:
        raise ValueError(f"lockfile missing required keys: {sorted(missing)}")

    if data["schema_version"] != 1 or isinstance(data["schema_version"], bool):
        raise ValueError(f"unsupported schema_version: {data['schema_version']!r}")
    if data["pack_name"] != "Create: Bureaucracy":
        raise ValueError(f"unexpected pack_name: {data['pack_name']!r}")
    if not isinstance(data["pack_version"], str) or not data["pack_version"].strip():
        raise ValueError("pack_version must be a non-empty string")
    if data["minecraft_version"] != TARGET_MINECRAFT:
        raise ValueError(
            f"minecraft_version {data['minecraft_version']!r} != {TARGET_MINECRAFT!r}"
        )
    if data["forge_version"] != TARGET_FORGE:
        raise ValueError(f"forge_version {data['forge_version']!r} != {TARGET_FORGE!r}")
    if data["java_version"] != 17 or isinstance(data["java_version"], bool):
        raise ValueError(f"unexpected java_version: {data['java_version']!r}")

    status = data["lockfile_status"]
    if status not in ALLOWED_STATUSES:
        raise ValueError(f"unsupported lockfile_status: {status!r}")

    banned_raw = data["banned_mods"]
    if not isinstance(banned_raw, list) or not all(
        isinstance(item, str) and item.strip() for item in banned_raw
    ):
        raise ValueError("banned_mods must be a list of non-empty strings")
    banned = {item.strip().casefold() for item in banned_raw}
    if "minecolonies" not in banned:
        raise ValueError("banned_mods must include 'minecolonies'")

    mods = data["mods"]
    if not isinstance(mods, list) or not mods:
        raise ValueError("mods must be a non-empty array")

    seen_ids: set[str] = set()
    for index, mod in enumerate(mods):
        if not isinstance(mod, dict):
            raise ValueError(f"mods[{index}] must be an object")
        mod_id = mod.get("id")
        if not isinstance(mod_id, str) or not MOD_ID_RE.fullmatch(mod_id):
            raise ValueError(f"mods[{index}] has invalid id: {mod_id!r}")
        if mod_id in seen_ids:
            raise ValueError(f"duplicate mod id: {mod_id}")
        seen_ids.add(mod_id)

        name = mod.get("name")
        if not isinstance(name, str) or not name.strip():
            raise ValueError(f"{mod_id}: name must be a non-empty string")
        target_version = mod.get("target_version")
        if not isinstance(target_version, str) or not target_version.strip():
            raise ValueError(f"{mod_id}: target_version must be a non-empty string")
        if mod.get("category") not in ALLOWED_CATEGORIES:
            raise ValueError(f"{mod_id}: invalid category {mod.get('category')!r}")
        if mod.get("side") not in ALLOWED_SIDES:
            raise ValueError(f"{mod_id}: invalid side {mod.get('side')!r}")
        if not isinstance(mod.get("required"), bool):
            raise ValueError(f"{mod_id}: required must be a boolean")

        modrinth = mod.get("modrinth")
        curseforge = mod.get("curseforge")
        if modrinth is None and curseforge is None:
            raise ValueError(f"{mod_id}: must declare modrinth or curseforge metadata")
        _validate_platform_entry(modrinth, "modrinth", mod_id)
        _validate_platform_entry(curseforge, "curseforge", mod_id)

        # Check banned mod names/ids/slugs case-insensitively.
        identifiers = [mod_id.casefold(), name.casefold()]
        if isinstance(modrinth, dict):
            identifiers.append(modrinth["slug"].casefold())
        if isinstance(curseforge, dict):
            identifiers.append(curseforge["slug"].casefold())
        for banned_token in banned:
            if any(banned_token in candidate for candidate in identifiers):
                raise ValueError(
                    f"{mod_id}: matches banned mod policy token {banned_token!r}"
                )

        sha1 = mod.get("sha1")
        sha512 = mod.get("sha512")
        if status == "project_level_unhashed":
            if sha1 is not None or sha512 is not None:
                raise ValueError(
                    f"{mod_id}: project_level_unhashed lockfile must not contain hashes"
                )
        else:
            if not isinstance(sha1, str) or not SHA1_RE.fullmatch(sha1):
                raise ValueError(f"{mod_id}: invalid sha1 digest {sha1!r}")
            if not isinstance(sha512, str) or not SHA512_RE.fullmatch(sha512):
                raise ValueError(f"{mod_id}: invalid sha512 digest {sha512!r}")

    missing_required = REQUIRED_CORE_AND_LIBRARY_IDS - seen_ids
    if missing_required:
        raise ValueError(
            f"lockfile missing required core/library mods: {sorted(missing_required)}"
        )
    by_id = {mod["id"]: mod for mod in mods}
    for req_id in REQUIRED_CORE_AND_LIBRARY_IDS:
        if not by_id[req_id]["required"]:
            raise ValueError(f"{req_id}: core/library mod must be marked required=true")
    if "toms_storage" in by_id and by_id["toms_storage"]["required"]:
        raise ValueError("toms_storage must remain optional (required=false)")

    return mods


class LockfileIntegrityTests(unittest.TestCase):
    def setUp(self) -> None:
        self.lockfile = json.loads(LOCKFILE_PATH.read_text(encoding="utf-8"))
        self.modlist = MODLIST_PATH.read_text(encoding="utf-8")

    def test_repository_lockfile_passes_schema_and_policy_checks(self) -> None:
        mods = validate_lockfile(self.lockfile)
        self.assertGreaterEqual(len(mods), len(REQUIRED_CORE_AND_LIBRARY_IDS))

    def test_modlist_matches_lockfile_versions_and_slugs(self) -> None:
        mods = validate_lockfile(self.lockfile)
        self.assertIn("config/bureaucracy/mod_lockfile.json", self.modlist)
        self.assertIn(self.lockfile["minecraft_version"], self.modlist)
        self.assertIn(self.lockfile["forge_version"], self.modlist)
        self.assertIn(self.lockfile["pack_version"], self.modlist)
        for mod in mods:
            for platform in ("modrinth", "curseforge"):
                meta = mod.get(platform)
                if isinstance(meta, dict):
                    self.assertIn(
                        meta["slug"],
                        self.modlist,
                        f"MODLIST.md missing {platform} slug {meta['slug']!r} for {mod['id']}",
                    )

    def test_rejects_duplicate_mod_ids(self) -> None:
        mutated = copy.deepcopy(self.lockfile)
        mutated["mods"].append(copy.deepcopy(mutated["mods"][0]))
        with self.assertRaisesRegex(ValueError, "duplicate mod id"):
            validate_lockfile(mutated)

    def test_rejects_banned_mod_entry(self) -> None:
        mutated = copy.deepcopy(self.lockfile)
        bad = copy.deepcopy(mutated["mods"][-1])
        bad["id"] = "minecolonies"
        bad["name"] = "MineColonies"
        bad["modrinth"] = {"slug": "minecolonies", "project_id": None, "version_id": None}
        bad["curseforge"] = None
        mutated["mods"].append(bad)
        with self.assertRaisesRegex(ValueError, "banned mod policy"):
            validate_lockfile(mutated)

    def test_rejects_fabricated_hash_in_unhashed_lockfile(self) -> None:
        mutated = copy.deepcopy(self.lockfile)
        mutated["lockfile_status"] = "project_level_unhashed"
        mutated["mods"][0]["sha1"] = "0" * 40
        with self.assertRaisesRegex(ValueError, "must not contain hashes"):
            validate_lockfile(mutated)

    def test_rejects_invalid_hashes_in_hashed_lockfile(self) -> None:
        mutated = copy.deepcopy(self.lockfile)
        mutated["lockfile_status"] = "hashed_verified"
        for mod in mutated["mods"]:
            mod["sha1"] = "a" * 40
            mod["sha512"] = "b" * 128
        validate_lockfile(mutated)

        mutated["mods"][0]["sha1"] = "not-a-sha1"
        with self.assertRaisesRegex(ValueError, "invalid sha1"):
            validate_lockfile(mutated)

        mutated["mods"][0]["sha1"] = "a" * 40
        mutated["mods"][0]["sha512"] = "b" * 127
        with self.assertRaisesRegex(ValueError, "invalid sha512"):
            validate_lockfile(mutated)

    def test_rejects_version_drift_and_boolean_curseforge_id(self) -> None:
        mutated = copy.deepcopy(self.lockfile)
        mutated["forge_version"] = "47.2.0"
        with self.assertRaisesRegex(ValueError, "forge_version"):
            validate_lockfile(mutated)

        mutated = copy.deepcopy(self.lockfile)
        mutated["mods"][0]["curseforge"]["project_id"] = True
        with self.assertRaisesRegex(ValueError, "positive integer"):
            validate_lockfile(mutated)

    def test_rejects_missing_platform_metadata_and_required_toms_storage(self) -> None:
        mutated = copy.deepcopy(self.lockfile)
        mutated["mods"][0]["modrinth"] = None
        mutated["mods"][0]["curseforge"] = None
        with self.assertRaisesRegex(ValueError, "must declare modrinth or curseforge"):
            validate_lockfile(mutated)

        mutated = copy.deepcopy(self.lockfile)
        for mod in mutated["mods"]:
            if mod["id"] == "toms_storage":
                mod["required"] = True
        with self.assertRaisesRegex(ValueError, "toms_storage must remain optional"):
            validate_lockfile(mutated)


if __name__ == "__main__":
    unittest.main()
