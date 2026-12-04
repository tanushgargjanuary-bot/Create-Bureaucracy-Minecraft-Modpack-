# Smart Sync Launcher-Discovery Regression Tests

**Target:** Windows PowerShell 5.1  
**Owner:** `tools/sync_pack.ps1` and `tools/tests/sync_gpu_rollback.tests.ps1`  
**Execution:** `.github/workflows/windows-tooling-tests.yml`

## Discovery behavior under test

`Resolve-InstanceDir` uses the saved instance when valid, then the current/local context, then ranked launcher candidates. Candidates are scored by:
1. folder name matching `Bureaucracy`;
2. presence of both a Create 1.20.1 JAR and KubeJS JAR;
3. recency of `logs/latest.log` or `options.txt`.

A unique best score is selected automatically. If the best score is tied, the resolver must ask the user through `FolderBrowserDialog`; it must not silently pick the first candidate. A cancelled picker must stop resolution without persisting a new instance path.

## New deterministic cases

The Windows PowerShell 5.1 tooling suite now injects candidate lists, deterministic timestamps and a mocked picker. No native UI, launcher installation or GitHub credentials are needed for these tests.

| Case | Setup | Expected result |
|---|---|---|
| Equal-ranked candidates | Two valid instances have equal name, mod-pair and recency scores | Picker is invoked exactly once; the mocked user's selected second candidate is returned and persisted |
| Unique best candidate | A valid `Create-Bureaucracy` instance with Create + KubeJS ranks above a generic instance | Best candidate is selected automatically; picker is not invoked |
| Cancelled tie | Two tied candidates and picker returns cancellation | Resolution fails safely; no new state file/path is persisted |

These augment existing coverage for saved instance precedence, all five launcher roots, same-SHA/Force behavior, deploy/rollback lifecycle and Nvidium filename reconciliation.

## CI evidence

Windows Tooling Tests run `47293514394` passed on commit `f671f880ab981a96e7ba82ea6f71670fd3223e38` under Windows PowerShell 5.1. The job reported six GPU Guard scenarios, five Nvidium rollback scenarios, and ten deterministic Smart Sync discovery/deployment scenarios. This is mocked Windows test coverage, not a real user's interactive GUI or credentials.

## Acceptance boundary

A mocked picker verifies resolver control flow and persistence, not WinForms rendering, DPI behavior, manual folder navigation or the end-user executable's window lifecycle. Real public/private GitHub authentication and token permissions also require credentialed testing on Windows 10/11. Keep the overall Smart Sync acceptance item open until those interactive checks pass.
