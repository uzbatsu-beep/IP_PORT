# UI-01 — Appearance foundation

## Usage

Settings → Appearance offers Light/Dark, eight palettes and Standard/Compact; changes apply live and do not restart scans. Reset appearance retains the current language; Reset all settings restores Dark / Classic Blue / Standard / English. A unified status reports pending/saved/failed/recovery-required state. Retry saves the current values; explicit recovery preserves an invalid unified file before replacement.

## Persistence (DEC-029 SET-07)

Version 1 JSON: `{"schema_version":1,"appearance":{"theme":"dark","palette":"blue","density":"compact"},"language":"russian"}`. Missing density defaults to Standard and Standard may be omitted.

- Windows: `%LOCALAPPDATA%\IP_PORT\settings.json` (APPDATA fallback).
- Linux: `$XDG_DATA_HOME/ip_port/settings.json` (fallback `~/.local/share/ip_port/settings.json`).
- macOS: `~/Library/Application Support/IP_PORT/settings.json`.

With no unified file, read `appearance.json` and `workspace-language.json` independently. Missing files use defaults; valid legacy values migrate once. Originals are never deleted or rewritten. A valid unified file wins; malformed, unsupported or oversized unified files are not automatically overwritten or replaced by stale legacy values. If either legacy file is invalid, valid counterpart values are retained in memory, migration pauses, and explicit recovery is required. On explicit unified recovery a unique settings-*.backup.json preserves the original bytes; backup failure prevents replacement.

Writes are serialized off the GUI event loop, coalescing pending snapshots; the latest revision owns the status. A unique same-directory temporary file is synced and renamed over the prior file. The previous configuration is preserved on write/rename failure. Normal close drains accepted writes; abrupt termination or power loss is not guaranteed durable. Concurrent application instances retain last successful writer wins semantics. No scan targets, credentials, results or panel dimensions are saved.

## Design constraints

Centralize appearance in src/ui/theme.rs. Accent affects selection, links and active controls, while success, warning, error and RTT severity keep their meaning independent of palette. Theme-specific semantic shades maintain legibility. Existing layout and scan logic remain unchanged.

## Acceptance

Automated tests cover both themes, eight palettes, both densities and languages, contrast, semantic colors, migration, repeated writes, recovery and retry. Current routine CI is Windows-first; Linux/macOS acceptance is deferred until stable release.

Manual Windows acceptance: switch all palettes in each theme, inspect sidebar, results, status, RTT visualization and toast, switch while a scan is active, close/reopen, launch from a different working directory, test reset, and verify recovery from a malformed settings file. Verify failed saves are visible and retry succeeds after write access is restored. Windows visual acceptance is required before publishing a release.


## Component usage

UI-02 introduces reusable elements in [UI design system](UI_DESIGN_SYSTEM.md). Accent selection stays independent of semantic tones and RTT severity.
