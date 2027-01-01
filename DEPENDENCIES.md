# Dependency policy (ENG-01.B)

RustSec cargo-audit 0.23.0 and cargo-deny 0.22.1 are pinned tool installs with --locked. Audit the committed Cargo.lock; cargo deny --locked checks advisories, licenses, bans and sources for all four release targets. Vulnerabilities, yanked packages, unsupported licenses and unapproved sources block CI. Direct unmaintained dependencies block; transitive unmaintained advisories and duplicate versions require review, not automatic suppression. No advisory exceptions. The initial permissive SPDX allowlist is a project policy, not a legal opinion; review license obligations before distribution. Report unknown or incompatible licenses rather than broadening the list to make CI green.

Dependabot checks Cargo and GitHub Actions weekly, with at most five open version-update PRs per ecosystem and no automatic merge. DEP-01.5 groups routine updates to `eframe`, `egui` and `egui_extras` in `egui-stack`. Other crates and security updates retain their existing behavior. For a GUI release, verify that the lockfile resolves one compatible egui version and review the exact bundled-font version and notices before merging. Review upstream release notes, lockfile diff, MSRV, compatibility, security and regressions. Audit tools may fail on real existing dependency findings; remediation must be explicit and independently reviewed. Advisory database changes are expected even for an unchanged lockfile. Reports are retained in CI for 30 days. See [ENGINEERING.md](ENGINEERING.md).

Upstream: [cargo-audit 0.23.0](https://github.com/rustsec/rustsec/releases/tag/cargo-audit%2Fv0.23.0), [cargo-deny 0.22.1](https://github.com/EmbarkStudios/cargo-deny/releases/tag/0.22.1).

## First audit — 2026-11-26

CI run [45852849715](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/45852849715) audited 337 lockfile entries: zero RustSec vulnerabilities; one informational unmaintained advisory, RUSTSEC-2025-0121 (gcc 0.3.55). Cargo Deny reported one license error for epaint_default_fonts 0.37.0, two unused license allowances and 15 duplicate-version warnings; no advisories/source errors. Audit database commit c9f6c91a44dbad9d71742329e9df061279f9c4be. These findings are retained; no RustSec ignores and no change to the severity policy.

The exact package's upstream manifest declares (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0. Both font licenses permit redistribution subject to their terms; they are not globally approved. Proposed scoped exception for epaint_default_fonts@=0.37.0 only, with the original upstream notices and license texts in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and accompanying directory, distributed with CI and release archives. Maintainer review of this policy change is required before merge. Future egui version changes must review the exception and notices. See [upstream manifest](https://github.com/emilk/egui/blob/841a328ba2dd8f6996beb7189ebb7fc00e668a2a/crates/epaint_default_fonts/Cargo.toml), [OFL](https://openfontlicense.org/ofl-faq/) and [Canonical UFL](https://canonical.com/legal/font-licence).

The unmaintained gcc dependency is reached via get_if_addrs-sys 0.1.1 (from get_if_addrs 0.5). Investigate a maintained replacement in a separate PR: compare IPv4/IPv6 enumeration, interface names, binding and supported operating systems; verify lockfile and MSRV. Do not replace network interface enumeration incidentally in this policy PR. Keep the informational advisory visible. Duplicate transitive versions are warnings, not 15 vulnerabilities; inspect upstream convergence separately.

## DNS resolver migration (PR #22)

PR #22 merged dns-lookup 2.1.1 to 4.0.2; the following paragraph records the migration history. The original update fails E0308 because lookup_addr now returns LookupError instead of io::Error. [Upstream error mapping at 4.0.2](https://github.com/keeperofdakeys/dns-lookup/blob/75872a9dec39319c7e122471b5a53b1cb61c6c80/src/err.rs) exposes LookupErrorKind and the native code. Use NoName/NoData for resolver-reported absence, retain all other errors (including generic IO NotFound, Again/SERVFAIL) as Failed with bounded diagnostics. No conversion to io::Error or inference of DNS response code. IPv4/IPv6 literal and empty names do not count as hostnames. The lookup remains on the existing worker, with elapsed time and soft deadline unchanged; forward DNS for scan targets still uses tokio. Tests use synthetic errors and native WinSock codes without live DNS requests. The lockfile update is Dependabot's original change: Windows bindings converge on windows-sys 0.61.2, obsolete 0.60.2 and its exclusive target packages are removed. No unrelated dependency update; Windows-first CI required before merge, other platforms deferred. get_if_addrs migration is separate.


D1: get_if_addrs migration remains separate and the informational unmaintained advisory stays visible. See [TECHNICAL_DEBT.md](TECHNICAL_DEBT.md). No dependency or policy changes in ENG-01.D preparation.

## DEC-027 — clipboard feature restoration

Enable eframe 0.37 `clipboard` explicitly (default features disabled). Existing Cargo.lock contains arboard and clipboard-win, but enabling clipboard also activates the Wayland clipboard dependency graph. Initial locked MSRV check failed. Isolated read-only repair workflow run 46292658951 used pinned Cargo 1.100.0 metadata with the existing lock, followed by successful locked metadata; its exact Cargo.lock diff adds six transitive packages and updates dependency edges without unrelated version upgrades. Candidate locked compilation and dependency audit remain required. The temporary diagnostic workflow is not part of the PR. Upstream feature: https://docs.rs/crate/eframe/0.37.0/source/Cargo.toml.orig .

## 2026-12-04 — targeted dependency remediation

PR #39/#40 initially failed cargo-deny on existing yanked pin-project-lite 0.2.17, not on their proposed changes. PR #41 replaces it with 0.2.19 (registry version/checksum, locked CI validated; local cargo update not executed). Candidate 47363068322, PR 47364234465, main 47366584270 passed. Both Dependabot branches updated against fixed main, original changes preserved: #39 softprops/action-gh-release 3.0.5, #40 ipnet 2.12.3. PR runs 47371272535 and 47371337107 passed; final [main CI](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/47373058465) passed all five jobs. No deny policy or gate relaxation. Historical advisory and license notes above remain historical, not a new audit of every dependency.

## 2026-12-07 — serde_json security remediation (#45)

PR #44 candidate/PR dependency audit detected RUSTSEC-2026-0649 and RUSTSEC-2026-0650 in existing serde_json 1.0.154. PR #45 updated only serde_json to 1.0.157 in manifest/lockfile. Candidate [#195](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/47866160580), PR [#196](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/47867440695) and main [#197](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/47871527921) succeeded. At audited main 29e39a44, resolved versions pin-project-lite 0.2.19, ipnet 2.12.3, serde_json 1.0.157 verified from Cargo.lock. C.1 candidate/PR dependency audits passed; no new exceptions or version changes. Not a fresh independent advisory scan.

## DEP-01 — Dependency Recovery & GUI Compatibility (2026-12-30)

At main `50e7d2e4`, the lockfile still selected the yanked 1.0.229 releases of `serde`, `serde_core` and `serde_derive`. All six open dependency PRs failed the same policy check, including [#58](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/51574804077/job/159402253447), which changes only the release workflow.

PR #59 moved `serde`, `serde_core` and `serde_derive` to 1.0.230. The dependency edges, `serde_json` 1.0.157 and `yanked = "deny"` stayed unchanged. PRs #58, #57 and #52 then updated the release action, Tokio and Windows bindings. The tested build uses Tokio 1.55.1 (#62) and directly depends on `windows-sys` 0.101.0. PR #63 pinned `softprops/action-gh-release` v3.1.1 in the release workflow.

[CI #272](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/53109651961) passed all five jobs on main `0ff62017`. The [audit of 342 packages](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/53109651961/artifacts/18390086139) found zero known vulnerabilities and no cargo-deny errors. Existing warnings cover the unmaintained transitive crate `gcc 0.3.55` (RUSTSEC-2025-0121), duplicate versions and unused license allowances.

### DEP-01.4 — egui 0.38.1 compatibility

PR #60 moved `eframe`, `egui` and `egui_extras` together to 0.38.1, retaining the explicit eframe features and Rust 1.95 MSRV. Dependabot closed #53–55 after the coordinated update. PR #61 configured the `egui-stack` group for routine version updates. Each egui-family crate resolves to one locked version. [Native GUI acceptance](qa/acceptance/windows-dep-01.md) passed 8/8 on 2027-01-01.

The [upstream 0.38.1 font package](https://github.com/emilk/egui/blob/4c9460b644b27168d16fdadf646f4390aab2250f/crates/epaint_default_fonts/Cargo.toml) retains the same license expression. Git blob IDs for every file in its fonts directory match 0.37.0. The seven distributed notice files match upstream, including the root MIT and Apache licenses. Update only the existing exact-version exception for this package. See [font notices](THIRD_PARTY_NOTICES.md) and [acceptance](TESTING.md).
