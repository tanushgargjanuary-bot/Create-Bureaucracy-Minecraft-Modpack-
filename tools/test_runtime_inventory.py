from __future__ import annotations

import io
import json
import tempfile
import unittest
import zipfile
from contextlib import redirect_stderr, redirect_stdout
from unittest.mock import patch
from pathlib import Path

from runtime_inventory import (
    MAX_ARCHIVE_ENTRY_BYTES,
    InventoryError,
    collect_report,
    inspect_jar,
    main,
    parse_forge_runtime,
    parse_manifest,
    write_report,
)


FORGE_LOG = (
    "[main/INFO] [net.minecraftforge.fml.loading.FMLLoader/CORE]: "
    "Forge mod loading, version 47.3.0, for MC 1.20.1, MCP 20230612.114412\n"
)

CREATE_MODS_TOML = """\
modLoader = "javafml"
loaderVersion = "[47,)"
license = "MIT"

[[mods]]
modId = "create"
version = "6.0.8"
displayName = "Create"

[[dependencies.create]]
modId = "minecraft"
mandatory = true
versionRange = "[1.20.1,1.20.2)"
ordering = "NONE"
side = "BOTH"

[[dependencies.create]]
modId = "forge"
mandatory = true
versionRange = "[47.3.0,)"
ordering = "NONE"
side = "BOTH"
"""


def write_jar(
    path: Path,
    mods_toml: str | None = CREATE_MODS_TOML,
    manifest: str = "Manifest-Version: 1.0\nImplementation-Version: 6.0.8\n\n",
) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        if mods_toml is not None:
            archive.writestr("META-INF/mods.toml", mods_toml)
        if manifest:
            archive.writestr("META-INF/MANIFEST.MF", manifest)
        archive.writestr("assets/test/marker.txt", "fixture")


class RuntimeInventoryTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        self.mods = self.root / "mods"
        self.logs = self.root / "logs"
        self.logs.mkdir()
        self.log = self.logs / "latest.log"
        self.log.write_text(FORGE_LOG, encoding="utf-8")

    def tearDown(self) -> None:
        self.temporary.cleanup()


    def _write_jarjar_outer(self, path: Path, nested_bytes: bytes, nested_path: str = "META-INF/jarjar/library.jar") -> None:
        with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as archive:
            archive.writestr("META-INF/mods.toml", CREATE_MODS_TOML)
            archive.writestr("META-INF/jarjar/metadata.json", json.dumps({"jars": [{
                "identifier": {"group": "org.example", "artifact": "embedded-lib"},
                "version": {"range": "[1.0,2.0)", "artifactVersion": "1.5.0"},
                "path": nested_path,
            }]}))
            archive.writestr(nested_path, nested_bytes)

    def test_nested_jarjar_mod_metadata_is_inventoried(self) -> None:
        self.mods.mkdir()
        nested = io.BytesIO()
        with zipfile.ZipFile(nested, "w") as archive:
            embedded_toml = CREATE_MODS_TOML.replace('modId = "create"', 'modId = "embedded_lib"')
            embedded_toml = embedded_toml.replace('version = "6.0.8"', 'version = "1.5.0"')
            archive.writestr("META-INF/mods.toml", embedded_toml)
        self._write_jarjar_outer(self.mods / "outer.jar", nested.getvalue())
        report = collect_report(self.mods, self.log)
        self.assertEqual(report["status"], "complete")
        self.assertEqual(report["inventory"]["embedded_jar_count"], 1)
        self.assertEqual({item["mod_id"] for item in report["inventory"]["mods"]}, {"create"})
        self.assertEqual(
            {item["mod_id"] for item in report["inventory"]["embedded_mod_candidates"]},
            {"embedded_lib"},
        )
        self.assertEqual(report["inventory"]["embedded_jars"][0]["jarjar"]["artifact"], "embedded-lib")

    def test_nested_library_without_mods_toml_is_valid(self) -> None:
        self.mods.mkdir()
        nested = io.BytesIO()
        with zipfile.ZipFile(nested, "w") as archive:
            archive.writestr("META-INF/services/example.Service", "example.Impl")
        self._write_jarjar_outer(self.mods / "outer.jar", nested.getvalue())
        report = collect_report(self.mods, self.log)
        self.assertEqual(report["status"], "complete")
        self.assertEqual(report["inventory"]["embedded_jars"][0]["mod_ids"], [])

    def test_jarjar_traversal_path_is_rejected(self) -> None:
        self.mods.mkdir()
        self._write_jarjar_outer(self.mods / "outer.jar", b"not a jar", "../outside.jar")
        report = collect_report(self.mods, self.log)
        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("traversal components" in item for item in report["blockers"]))

    def test_duplicate_zip_entries_for_jarjar_path_are_rejected(self) -> None:
        self.mods.mkdir()
        nested = io.BytesIO()
        with zipfile.ZipFile(nested, "w") as archive:
            archive.writestr("META-INF/mods.toml", CREATE_MODS_TOML)
        path = self.mods / "duplicate.jar"
        with zipfile.ZipFile(path, "w") as archive:
            archive.writestr("META-INF/mods.toml", CREATE_MODS_TOML)
            archive.writestr("META-INF/jarjar/metadata.json", json.dumps({"jars": [{
                "identifier": {"group":"g","artifact":"a"},
                "version": {"range":"*","artifactVersion":"1"},
                "path":"META-INF/jarjar/lib.jar"}]}))
            archive.writestr("META-INF/jarjar/lib.jar", nested.getvalue())
            archive.writestr("META-INF/jarjar/lib.jar", nested.getvalue())
        report = collect_report(self.mods, self.log)
        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("resolves to 2 ZIP entries" in item for item in report["blockers"]))

    def test_malformed_jarjar_metadata_is_rejected(self) -> None:
        self.mods.mkdir()
        path = self.mods / "malformed.jar"
        with zipfile.ZipFile(path, "w") as archive:
            archive.writestr("META-INF/mods.toml", CREATE_MODS_TOML)
            archive.writestr("META-INF/jarjar/metadata.json", "{invalid")
        report = collect_report(self.mods, self.log)
        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("malformed Jar-in-Jar metadata" in item for item in report["blockers"]))

    def test_oversized_embedded_archive_entry_is_rejected(self) -> None:
        self.mods.mkdir()
        self._write_jarjar_outer(self.mods / "oversized.jar", b"x" * (MAX_ARCHIVE_ENTRY_BYTES + 1))
        report = collect_report(self.mods, self.log)
        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("exceeds its 67108864-byte limit" in item for item in report["blockers"]))

    def test_repeated_embedded_archive_hash_is_rejected(self) -> None:
        self.mods.mkdir()
        nested = io.BytesIO()
        with zipfile.ZipFile(nested, "w") as archive:
            archive.writestr("META-INF/mods.toml", CREATE_MODS_TOML)
        nested_bytes = nested.getvalue()
        path = self.mods / "repeat.jar"
        with zipfile.ZipFile(path, "w") as archive:
            archive.writestr("META-INF/mods.toml", CREATE_MODS_TOML)
            declarations = []
            for name in ("a.jar", "b.jar"):
                declarations.append({
                    "identifier":{"group":"g","artifact":name},
                    "version":{"range":"*","artifactVersion":"1"},
                    "path":f"META-INF/jarjar/{name}",
                })
                archive.writestr(f"META-INF/jarjar/{name}", nested_bytes)
            archive.writestr("META-INF/jarjar/metadata.json", json.dumps({"jars": declarations}))
        report = collect_report(self.mods, self.log)
        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("repeated or cyclic embedded archive hash" in item for item in report["blockers"]))


    def test_jarjar_archive_count_limit_is_enforced(self) -> None:
        self.mods.mkdir()
        nested_archives = {}
        for name in ("one.jar", "two.jar"):
            nested = io.BytesIO()
            with zipfile.ZipFile(nested, "w") as nested_archive:
                nested_archive.writestr("META-INF/mods.toml", CREATE_MODS_TOML)
                nested_archive.writestr("assets/marker.txt", name)
            nested_archives[name] = nested.getvalue()
        jar = self.mods / "too-many.jar"
        with zipfile.ZipFile(jar, "w") as archive:
            archive.writestr("META-INF/mods.toml", CREATE_MODS_TOML)
            declarations = []
            for name, nested_bytes in nested_archives.items():
                declarations.append({
                    "identifier":{"group":"g","artifact":name},
                    "version":{"range":"*","artifactVersion":"1"},
                    "path":f"META-INF/jarjar/{name}",
                })
                archive.writestr(f"META-INF/jarjar/{name}", nested_bytes)
            archive.writestr("META-INF/jarjar/metadata.json", json.dumps({"jars": declarations}))
        with patch("runtime_inventory.MAX_EMBEDDED_ARCHIVES", 1):
            report = collect_report(self.mods, self.log)
        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("embedded archive count exceeds limit 1" in item for item in report["blockers"]))

    def test_jarjar_depth_limit_is_enforced(self) -> None:
        self.mods.mkdir()
        grandchild = io.BytesIO()
        with zipfile.ZipFile(grandchild, "w") as archive:
            archive.writestr("META-INF/mods.toml", CREATE_MODS_TOML)
        child = io.BytesIO()
        with zipfile.ZipFile(child, "w") as archive:
            archive.writestr("META-INF/mods.toml", CREATE_MODS_TOML)
            archive.writestr("META-INF/jarjar/metadata.json", json.dumps({"jars": [{
                "identifier":{"group":"g","artifact":"grandchild"},
                "version":{"range":"*","artifactVersion":"1"},
                "path":"META-INF/jarjar/grandchild.jar"}]}))
            archive.writestr("META-INF/jarjar/grandchild.jar", grandchild.getvalue())
        self._write_jarjar_outer(self.mods / "deep.jar", child.getvalue())
        with patch("runtime_inventory.MAX_JARJAR_DEPTH", 1):
            report = collect_report(self.mods, self.log)
        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("nesting exceeds depth limit 1" in item for item in report["blockers"]))

    def test_total_decompressed_byte_budget_is_enforced(self) -> None:
        self.mods.mkdir()
        nested = io.BytesIO()
        with zipfile.ZipFile(nested, "w") as archive:
            archive.writestr("META-INF/mods.toml", CREATE_MODS_TOML)
        self._write_jarjar_outer(self.mods / "expanded.jar", nested.getvalue())
        with patch("runtime_inventory.MAX_TOTAL_DECOMPRESSED_BYTES", 256):
            report = collect_report(self.mods, self.log)
        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("archive expansion exceeds" in item for item in report["blockers"]))

    def test_jarjar_metadata_byte_limit_is_enforced(self) -> None:
        self.mods.mkdir()
        nested = io.BytesIO()
        with zipfile.ZipFile(nested, "w") as archive:
            archive.writestr("META-INF/mods.toml", CREATE_MODS_TOML)
        self._write_jarjar_outer(self.mods / "large-metadata.jar", nested.getvalue())
        with patch("runtime_inventory.MAX_JARJAR_METADATA_BYTES", 32):
            report = collect_report(self.mods, self.log)
        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("Jar-in-Jar metadata exceeds its 32-byte limit" in item for item in report["blockers"]))


    def test_embedded_archive_cap_does_not_limit_top_level_mod_count(self) -> None:
        self.mods.mkdir()
        minimal = """\
modLoader = "javafml"
loaderVersion = "[47,)"
license = "MIT"

[[mods]]
modId = "mod_one"
version = "1.0"
"""
        write_jar(self.mods / "one.jar", minimal)
        write_jar(self.mods / "two.jar", minimal.replace("mod_one", "mod_two"))
        with patch("runtime_inventory.MAX_EMBEDDED_ARCHIVES", 1):
            report = collect_report(self.mods, self.log)
        self.assertEqual(report["status"], "complete")
        self.assertEqual(report["inventory"]["jar_count"], 2)
        self.assertEqual(report["inventory"]["embedded_jar_count"], 0)


    def test_embedded_mod_candidate_is_not_misreported_as_confirmed_loaded(self) -> None:
        self.mods.mkdir()
        parent_toml = CREATE_MODS_TOML + """
[[dependencies.create]]
modId = "embedded_lib"
mandatory = true
versionRange = "[1.0,2.0)"
ordering = "NONE"
side = "BOTH"
"""
        nested = io.BytesIO()
        with zipfile.ZipFile(nested, "w") as archive:
            embedded_toml = CREATE_MODS_TOML.replace('modId = "create"', 'modId = "embedded_lib"')
            embedded_toml = embedded_toml.replace('version = "6.0.8"', 'version = "1.5.0"')
            archive.writestr("META-INF/mods.toml", embedded_toml)
        outer = self.mods / "outer.jar"
        with zipfile.ZipFile(outer, "w") as archive:
            archive.writestr("META-INF/mods.toml", parent_toml)
            archive.writestr("META-INF/jarjar/metadata.json", json.dumps({"jars": [{
                "identifier":{"group":"org.example","artifact":"embedded-lib"},
                "version":{"range":"[1.0,2.0)","artifactVersion":"1.5.0"},
                "path":"META-INF/jarjar/library.jar"}]}))
            archive.writestr("META-INF/jarjar/library.jar", nested.getvalue())

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "complete")
        dependency = next(
            item for item in report["inventory"]["dependencies"]
            if item["dependency_mod_id"] == "embedded_lib"
        )
        self.assertFalse(dependency["present"])
        self.assertTrue(dependency["embedded_candidate_present"])
        self.assertEqual(dependency["presence_assessment"], "candidate_only_unresolved")
        self.assertEqual(report["inventory"]["missing_mandatory_dependencies"], [])

    def test_complete_inventory_records_versions_ranges_and_hashes(self) -> None:
        jar = self.mods / "create-6.0.8.jar"
        write_jar(jar)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "complete")
        self.assertEqual(report["schema_version"], 2)
        self.assertEqual(report["runtime"]["minecraft_version"], "1.20.1")
        self.assertEqual(report["runtime"]["forge_version"], "47.3.0")
        self.assertEqual(report["inventory"]["jar_count"], 1)
        self.assertEqual(report["inventory"]["classified_mod_count"], 1)
        mod = report["inventory"]["mods"][0]
        self.assertEqual(mod["mod_id"], "create")
        self.assertEqual(mod["version"], "6.0.8")
        self.assertEqual(len(mod["jar_sha256"]), 64)
        minecraft_dependency = next(
            item for item in mod["dependencies"] if item["mod_id"] == "minecraft"
        )
        self.assertEqual(
            minecraft_dependency["version_range"],
            "[1.20.1,1.20.2)",
        )
        self.assertEqual(report["acceptance"]["gameplay"], "not_assessed")
        self.assertEqual(
            report["inventory"]["dependency_assessment"],
            {
                "scope": "top_level_mods_toml_presence_only",
                "jarjar_inspection": "recursive_bounded",
                "jarjar_selection": "not_evaluated",
                "version_range_semantics": "not_evaluated",
            },
        )
        self.assertIn("Only declared nested archives are inspected", report["evidence_scope"])

    def test_missing_mandatory_dependency_blocks_inventory(self) -> None:
        self.mods.mkdir()
        mods_toml = CREATE_MODS_TOML + """
[[dependencies.create]]
modId = "embeddium"
mandatory = true
versionRange = "[0.3,)"
ordering = "NONE"
side = "CLIENT"
"""
        write_jar(self.mods / "create.jar", mods_toml)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertEqual(
            [
                (item["source_mod_id"], item["dependency_mod_id"])
                for item in report["inventory"]["missing_mandatory_dependencies"]
            ],
            [("create", "embeddium")],
        )
        self.assertTrue(any("requires missing embeddium on the client side" in item for item in report["blockers"]))

    def test_missing_optional_dependency_is_reported_without_blocking(self) -> None:
        self.mods.mkdir()
        mods_toml = CREATE_MODS_TOML + """
[[dependencies.create]]
modId = "optional_compat"
mandatory = false
versionRange = ""
ordering = "NONE"
side = "BOTH"
"""
        write_jar(self.mods / "create.jar", mods_toml)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "complete")
        self.assertEqual(
            report["inventory"]["missing_optional_dependencies"][0]["dependency_mod_id"],
            "optional_compat",
        )
        self.assertEqual(report["inventory"]["missing_mandatory_dependencies"], [])

    def test_server_only_dependency_is_scoped_out_of_client_inventory(self) -> None:
        self.mods.mkdir()
        mods_toml = CREATE_MODS_TOML + """
[[dependencies.create]]
modId = "server_helper"
mandatory = true
versionRange = "[1,)"
ordering = "NONE"
side = "SERVER"
"""
        write_jar(self.mods / "create.jar", mods_toml)

        client_report = collect_report(self.mods, self.log, side="client")
        server_report = collect_report(self.mods, self.log, side="server")

        self.assertEqual(client_report["status"], "complete")
        self.assertEqual(server_report["status"], "blocked")
        self.assertEqual(
            server_report["inventory"]["missing_mandatory_dependencies"][0]["dependency_mod_id"],
            "server_helper",
        )

    def test_invalid_dependency_id_is_rejected(self) -> None:
        self.mods.mkdir()
        mods_toml = CREATE_MODS_TOML + """
[[dependencies.create]]
modId = "Invalid-Dependency"
mandatory = true
versionRange = "*"
ordering = "NONE"
side = "BOTH"
"""
        write_jar(self.mods / "create.jar", mods_toml)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("invalid or missing modId" in item for item in report["blockers"]))

    def test_non_string_dependency_ordering_and_side_are_rejected(self) -> None:
        self.mods.mkdir()
        malformed = CREATE_MODS_TOML.replace(
            'ordering = "NONE"',
            "ordering = []",
            1,
        ).replace(
            'side = "BOTH"',
            'side = ["BOTH"]',
            1,
        )
        write_jar(self.mods / "create.jar", malformed)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(
            any("invalid ordering" in item for item in report["blockers"])
            or any("invalid side" in item for item in report["blockers"])
        )

    def test_unresolved_mod_loader_placeholder_is_rejected(self) -> None:
        self.mods.mkdir()
        malformed = CREATE_MODS_TOML.replace(
            'modLoader = "javafml"',
            'modLoader = "__MOD_LOADER_PLACEHOLDER__"',
        ).replace("__MOD_LOADER_PLACEHOLDER__", "$" + "{mod_loader}")
        write_jar(self.mods / "create.jar", malformed)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("unresolved modLoader placeholder" in item for item in report["blockers"]))

    def test_dependency_metadata_requires_boolean_mandatory(self) -> None:
        self.mods.mkdir()
        mods_toml = CREATE_MODS_TOML + """
[[dependencies.create]]
modId = "broken_dependency"
versionRange = "*"
ordering = "NONE"
side = "BOTH"
"""
        write_jar(self.mods / "create.jar", mods_toml)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("must declare boolean mandatory" in item for item in report["blockers"]))

    def test_invalid_dependency_side_and_ordering_are_rejected(self) -> None:
        self.mods.mkdir()
        mods_toml = CREATE_MODS_TOML + """
[[dependencies.create]]
modId = "broken_dependency"
mandatory = true
versionRange = "*"
ordering = "SIDEWAYS"
side = "EVERYWHERE"
"""
        write_jar(self.mods / "create.jar", mods_toml)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("invalid ordering" in item or "invalid side" in item for item in report["blockers"]))

    def test_hyphenated_forge_mod_id_is_rejected(self) -> None:
        self.mods.mkdir()
        hyphenated = CREATE_MODS_TOML.replace('modId = "create"', 'modId = "create-addon"')
        write_jar(self.mods / "addon.jar", hyphenated)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("invalid or missing modId" in item for item in report["blockers"]))

    def test_runtime_parser_uses_last_forge_startup_fingerprint(self) -> None:
        earlier = "Forge mod loading, version 47.2.0, for MC 1.20.1, MCP old\n"
        runtime = parse_forge_runtime(earlier + FORGE_LOG)
        self.assertEqual(runtime["forge_version"], "47.3.0")
        self.assertEqual(runtime["minecraft_version"], "1.20.1")

    def test_unresolved_loader_version_placeholder_blocks_inventory(self) -> None:
        self.mods.mkdir()
        unresolved = CREATE_MODS_TOML.replace(
            'loaderVersion = "[47,)"',
            'loaderVersion = "__LOADER_RANGE_PLACEHOLDER__"',
        ).replace("__LOADER_RANGE_PLACEHOLDER__", "$" + "{forge_version_range}")
        write_jar(self.mods / "create.jar", unresolved)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("unresolved loaderVersion placeholder" in item for item in report["blockers"]))

    def test_unresolved_dependency_range_placeholder_blocks_inventory(self) -> None:
        self.mods.mkdir()
        unresolved = CREATE_MODS_TOML.replace(
            'versionRange = "[1.20.1,1.20.2)"',
            'versionRange = "__DEPENDENCY_RANGE_PLACEHOLDER__"',
        ).replace("__DEPENDENCY_RANGE_PLACEHOLDER__", "$" + "{minecraft_version_range}")
        write_jar(self.mods / "create.jar", unresolved)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("unresolved versionRange placeholder" in item for item in report["blockers"]))

    def test_wrong_minecraft_version_blocks_inventory(self) -> None:
        self.mods.mkdir()
        write_jar(self.mods / "create.jar")
        self.log.write_text(
            "Forge mod loading, version 47.3.0, for MC 1.20.4, MCP test\n",
            encoding="utf-8",
        )

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("project target is 1.20.1" in item for item in report["blockers"]))

    def test_wrong_forge_version_blocks_inventory(self) -> None:
        self.mods.mkdir()
        write_jar(self.mods / "create.jar")
        self.log.write_text(
            "Forge mod loading, version 47.4.0, for MC 1.20.1, MCP test\n",
            encoding="utf-8",
        )

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("project target is 47.3.0" in item for item in report["blockers"]))

    def test_missing_forge_log_blocks_inventory(self) -> None:
        self.mods.mkdir()
        write_jar(self.mods / "create.jar")
        self.log.write_text("Minecraft started\n", encoding="utf-8")

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("no recognizable Forge" in item for item in report["blockers"]))

    def test_missing_or_empty_mods_directory_blocks_inventory(self) -> None:
        missing = collect_report(self.root / "missing", self.log)
        self.assertEqual(missing["status"], "blocked")
        self.assertTrue(any("mods directory is missing" in item for item in missing["blockers"]))

        self.mods.mkdir()
        empty = collect_report(self.mods, self.log)
        self.assertEqual(empty["status"], "blocked")
        self.assertTrue(any("contains no .jar files" in item for item in empty["blockers"]))

    def test_unresolved_mod_version_placeholder_blocks_inventory(self) -> None:
        self.mods.mkdir()
        unresolved = CREATE_MODS_TOML.replace(
            'version = "6.0.8"',
            'version = "__FILE_JAR_VERSION_PLACEHOLDER__"',
        ).replace("__FILE_JAR_VERSION_PLACEHOLDER__", "$" + "{file.jarVersion}")
        write_jar(self.mods / "create.jar", unresolved, manifest="Manifest-Version: 1.0\n\n")

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertFalse(report["inventory"]["mods"][0]["version_resolved"])
        self.assertTrue(any("unresolved mods.toml placeholder" in item for item in report["blockers"]))

    def test_duplicate_mod_ids_across_jars_block_inventory(self) -> None:
        self.mods.mkdir()
        write_jar(self.mods / "create-a.jar")
        write_jar(self.mods / "create-b.jar")

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertEqual(
            report["inventory"]["duplicate_mod_ids"],
            [{"mod_id": "create", "jars": ["create-a.jar", "create-b.jar"]}],
        )

    def test_duplicate_mod_ids_inside_one_jar_are_detected(self) -> None:
        self.mods.mkdir()
        duplicate = CREATE_MODS_TOML + """
[[mods]]
modId = "create"
version = "6.0.8"
displayName = "Duplicate"
"""
        write_jar(self.mods / "bundle.jar", duplicate)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertEqual(
            report["inventory"]["duplicate_mod_ids"],
            [{"mod_id": "create", "jars": ["bundle.jar"]}],
        )

    def test_unclassified_jar_blocks_inventory_instead_of_being_ignored(self) -> None:
        self.mods.mkdir()
        write_jar(self.mods / "library.jar", mods_toml=None)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertEqual(report["inventory"]["unclassified_jars"][0]["jar"], "library.jar")

    def test_malformed_mods_toml_is_reported(self) -> None:
        self.mods.mkdir()
        write_jar(self.mods / "broken.jar", "[mods\nmodId =")

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("cannot read Forge JAR metadata" in item for item in report["blockers"]))

    def test_oversized_mods_toml_is_rejected(self) -> None:
        self.mods.mkdir()
        oversized = "x" * (1024 * 1024 + 1)
        write_jar(self.mods / "large.jar", oversized)

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("exceeds 1048576 bytes" in item for item in report["blockers"]))

    def test_symlinked_jar_is_not_followed(self) -> None:
        self.mods.mkdir()
        actual = self.root / "outside.jar"
        write_jar(actual)
        link = self.mods / "linked.jar"
        try:
            link.symlink_to(actual)
        except (OSError, NotImplementedError):
            self.skipTest("symlink creation is not supported on this runner")

        report = collect_report(self.mods, self.log)

        self.assertEqual(report["status"], "blocked")
        self.assertTrue(any("symbolic-link JAR refused" in item for item in report["blockers"]))

    def test_cli_writes_selected_side_and_valid_json(self) -> None:
        self.mods.mkdir()
        write_jar(self.mods / "create.jar")
        output = self.root / "runtime-evidence.json"

        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
            result = main(
                [
                    "--mods-dir",
                    str(self.mods),
                    "--latest-log",
                    str(self.log),
                    "--side",
                    "server",
                    "--output",
                    str(output),
                ]
            )

        self.assertEqual(result, 0)
        report = json.loads(output.read_text(encoding="utf-8"))
        self.assertEqual(report["target"]["side"], "server")
        self.assertEqual(report["status"], "complete")

    def test_cli_returns_blocked_exit_code_for_missing_runtime_evidence(self) -> None:
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
            result = main(
                [
                    "--mods-dir",
                    str(self.root / "missing-mods"),
                    "--latest-log",
                    str(self.log),
                ]
            )

        self.assertEqual(result, 2)

    def test_report_does_not_disclose_absolute_instance_paths(self) -> None:
        self.mods.mkdir()
        write_jar(self.mods / "create.jar")

        report = collect_report(self.mods, self.log)
        serialized = json.dumps(report)

        self.assertNotIn(str(self.root), serialized)
        self.assertEqual(report["inventory"]["mods"][0]["jar"], "create.jar")

    def test_report_is_written_as_valid_json_without_temporary_file(self) -> None:
        self.mods.mkdir()
        write_jar(self.mods / "create.jar")
        report = collect_report(self.mods, self.log)
        output = self.root / "runtime-evidence.json"

        write_report(report, output)

        stored = json.loads(output.read_text(encoding="utf-8"))
        self.assertEqual(stored["inventory"]["classified_mod_count"], 1)
        self.assertEqual(list(self.root.glob(f".{output.name}.*.tmp")), [])

    def test_atomic_report_write_does_not_follow_predictable_temp_symlink(self) -> None:
        self.mods.mkdir()
        write_jar(self.mods / "create.jar")
        report = collect_report(self.mods, self.log)
        output = self.root / "runtime-evidence.json"
        sentinel = self.root / "outside.txt"
        sentinel.write_text("unchanged", encoding="utf-8")
        predictable_temp = output.with_name(output.name + ".tmp")
        try:
            predictable_temp.symlink_to(sentinel)
        except (OSError, NotImplementedError):
            self.skipTest("symlink creation is not supported on this runner")

        write_report(report, output)

        self.assertEqual(sentinel.read_text(encoding="utf-8"), "unchanged")
        self.assertTrue(predictable_temp.is_symlink())
        self.assertTrue(output.is_file())
        self.assertEqual(list(self.root.glob(f".{output.name}.*.tmp")), [])

    def test_failed_atomic_replace_preserves_previous_report_and_cleans_temp(self) -> None:
        output = self.root / "runtime-evidence.json"
        output.write_text('{"previous": true}\n', encoding="utf-8")
        self.mods.mkdir()
        write_jar(self.mods / "create.jar")
        report = collect_report(self.mods, self.log)

        with patch("runtime_inventory.os.replace", side_effect=OSError("injected replace failure")):
            with self.assertRaises(OSError):
                write_report(report, output)

        self.assertEqual(output.read_text(encoding="utf-8"), '{"previous": true}\n')
        self.assertEqual(list(self.root.glob(f".{output.name}.*.tmp")), [])

    def test_manifest_version_is_read_only_from_the_main_section(self) -> None:
        manifest = (
            b"Manifest-Version: 1.0\r\n"
            b"Implementation-Version: 6.0.8\r\n"
            b"\r\n"
            b"Name: nested-entry.txt\r\n"
            b"Implementation-Version: 99.9\r\n"
        )

        parsed = parse_manifest(manifest)

        self.assertEqual(parsed["implementation-version"], "6.0.8")

    def test_manifest_continuation_is_unfolded(self) -> None:
        parsed = parse_manifest(
            b"Manifest-Version: 1.0\r\n"
            b"Implementation-Version: 6.0.8-build\r\n"
            b" 42\r\n"
            b"\r\n"
        )

        self.assertEqual(parsed["implementation-version"], "6.0.8-build42")

    def test_duplicate_manifest_main_attribute_is_rejected(self) -> None:
        with self.assertRaises(InventoryError):
            parse_manifest(
                b"Manifest-Version: 1.0\r\n"
                b"Implementation-Version: 6.0.8\r\n"
                b"implementation-version: 99.0\r\n"
                b"\r\n"
            )

    def test_inspect_jar_resolves_forge_manifest_version_placeholder(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            jar = Path(directory) / "create.jar"
            mods_toml = CREATE_MODS_TOML.replace(
                'version = "6.0.8"',
                'version = "__FILE_JAR_VERSION_PLACEHOLDER__"',
            ).replace("__FILE_JAR_VERSION_PLACEHOLDER__", "$" + "{file.jarVersion}")
            write_jar(
                jar,
                mods_toml,
                manifest="Manifest-Version: 1.0\nImplementation-Version: 6.0.8-build42\n\n",
            )

            inspected = inspect_jar(jar)

        mod = inspected["mods"][0]
        self.assertEqual(mod["version"], "6.0.8-build42")
        self.assertEqual(mod["mods_toml_version"], "$" + "{file.jarVersion}")
        self.assertEqual(mod["manifest_implementation_version"], "6.0.8-build42")
        self.assertEqual(mod["version_source"], "META-INF/MANIFEST.MF:Implementation-Version")
        self.assertTrue(mod["version_resolved"])


if __name__ == "__main__":
    unittest.main()
