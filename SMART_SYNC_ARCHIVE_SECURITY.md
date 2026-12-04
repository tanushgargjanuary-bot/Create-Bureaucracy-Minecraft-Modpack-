# Smart Sync — Safe GitHub ZIP Archive Extraction

**Runtime:** Windows PowerShell 5.1 / .NET Framework  
**Implementation:** `tools/sync_pack.ps1`  
**Regression suite:** `tools/tests/sync_gpu_rollback.tests.ps1`  
**CI:** `.github/workflows/windows-tooling-tests.yml`

## Threat boundary

Smart Sync downloads the GitHub branch ZIP archive before it copies any deployment root into the selected Minecraft instance. The archive is untrusted input at the extraction boundary even though it normally comes from the project's GitHub repository. A malformed archive entry must not escape the temporary extraction directory, overwrite an unintended file, create a link outside the checkout or consume unbounded disk space.

## Extraction policy

The sync engine now uses `Expand-SafeArchive` instead of `.NET ExtractToDirectory`. It validates each ZIP entry before creating it:

- Rejects empty, rooted, drive/alternate-stream, backslash and parent-traversal paths.
- Rejects empty, `.`, `..`, trailing-dot, trailing-space and invalid Windows path segments.
- Rejects reserved Windows device names, control characters and Windows-invalid punctuation.
- Rejects Unix symbolic-link entries based on ZIP external-attribute file-type bits.
- Rejects duplicate/case-colliding entry paths.
- Canonicalizes the destination and proves it remains beneath the extraction root.
- Uses `FileMode.CreateNew`, so an entry cannot overwrite an existing extracted file.
- Limits each uncompressed file to 512 MiB and total uncompressed extraction to 1 GiB.
- Requires the extracted root to contain exactly one repository directory and no top-level files.

Any failure occurs while the archive is still in the temporary directory and before `New-SaveBackup`, `New-Snapshot`, or deployment-root copying. The existing live instance is not modified by an archive-validation error.

## Windows PowerShell 5.1 regression cases

The Windows Tooling Tests job executes nine isolated archive scenarios:

1. Extract a normal GitHub-style single-root archive and verify contents.
2. Reject parent-directory traversal and verify no outside file is created.
3. Reject a drive-rooted entry.
4. Reject backslash-separated entry paths.
5. Reject a reserved Windows device filename.
6. Reject invalid Windows filename punctuation.
7. Reject case-insensitive duplicate entry paths.
8. Reject a ZIP entry marked as a Unix symbolic link.
9. Reject a ZIP containing a stray top-level file alongside its repository directory.

The implementation is tested against synthetic ZIPs; the CI suite does not call GitHub or require a launcher installation.

## Acceptance boundary

These tests establish the extractor's path and entry policy under Windows PowerShell 5.1. They do not validate real GitHub authentication, end-user UI, network failures, a release's branch/commit provenance, or actual Forge deployment. Keep the interactive Windows 10/11 and credentialed sync acceptance tasks open.
