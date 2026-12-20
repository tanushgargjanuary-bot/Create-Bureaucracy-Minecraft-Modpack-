# Security Policy

## Reporting a Vulnerability

Please do not disclose security vulnerabilities, exploits, or credentials in public issues or pull requests.

Use GitHub's private vulnerability reporting flow:

1. Open the repository's **Security** tab.
2. Select **Advisories**.
3. Select **Report a vulnerability**.

Include the affected component (e.g., `kubejs/`, `tools/meta_chain/`, `tools/validator/`, `tools/native_kernel/`, `tools/sync_launcher/`, `tools/runtime_inventory.py`, or `.github/workflows/`), reproduction steps, impact, and sanitized logs with no secrets or private paths.

## Scope & Related Docs

This repository already documents archive extraction and smart-sync safety invariants in `SMART_SYNC_ARCHIVE_SECURITY.md`. Security fixes should preserve those invariants and offline validation checks.
