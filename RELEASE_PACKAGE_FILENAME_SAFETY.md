# Release Packager — Modrinth Filename Safety

**Implementation:** `tools/meta_chain/src/release.rs`  
**Scope:** names returned by the Modrinth version-file hash API before they are joined beneath `overrides/mods/`.

## Required filename policy

A remotely supplied filename is accepted only when it:
- is non-empty and has no leading/trailing whitespace;
- ends in `.jar` case-insensitively;
- contains no control characters;
- contains no path separators, drive-prefix/alternate-stream colon, or Windows-invalid filename characters (`< > " | ? *`);
- does not end in a dot or space; and
- is not a reserved Windows device name (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`).

Resolved remote output filenames are also deduplicated case-insensitively before any copy or index entry is produced. This avoids cross-platform collisions on Windows filesystems.

## Offline regression coverage

The Meta-Chain unit tests cover:
1. Rejecting path traversal, drive-relative and alternate-stream syntax, reserved device names, non-JAR extensions, trailing dot/space, control characters and Windows-invalid punctuation.
2. Rejecting a traversal filename before a file can be copied outside the mods override directory.
3. Rejecting case-insensitive duplicate remote filenames.
4. Preserving the local fallback path for a mod whose SHA-512 is not present in the Modrinth response.
5. Rejecting an unsafe local-fallback filename even when the mod is not found by the Modrinth hash lookup.
6. Restoring the previously active package directory when staged-package activation fails.
7. Replacing an existing package successfully and removing the temporary previous-package directory.
8. Refusing to follow symlinks during release-tree copying (Unix-only test; Windows path-name rules are covered by the portable filename predicate).

Release mode also preflights the installed mod inventory before starting any generator. Tests in `tools/meta_chain/src/main.rs` verify a missing inventory fails without modifying a repository marker/output file and a non-empty JAR directory is accepted. The Modrinth API response is supplied as an in-memory test fixture; no external network request is made by these tests.

## Acceptance boundary

These tests do not prove that the actual installed mod set is complete, versions/dependencies are compatible, remote download URLs remain available, the staged Modrinth index imports successfully, or the CurseForge manifest contains verified projectID/fileID pairs. Release staging still requires the user's real non-empty `mods/` directory and import tests in both launchers.
