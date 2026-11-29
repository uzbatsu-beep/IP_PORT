# Dependency policy (ENG-01.B)

RustSec cargo-audit 0.23.0 and cargo-deny 0.22.1 are pinned tool installs with --locked. Audit the committed Cargo.lock; cargo deny --locked checks advisories, licenses, bans and sources for all four release targets. Vulnerabilities, yanked packages, unsupported licenses and unapproved sources block CI. Direct unmaintained dependencies block; transitive unmaintained advisories and duplicate versions require review, not automatic suppression. No advisory exceptions. The initial permissive SPDX allowlist is a project policy, not a legal opinion; review license obligations before distribution. Report unknown or incompatible licenses rather than broadening the list to make CI green.

Dependabot opens weekly Cargo and Actions PRs (limit five per ecosystem); no automatic merge. Review upstream release notes, lockfile diff, MSRV, compatibility, security and regressions. Audit tools may fail on real existing dependency findings; remediation must be explicit and independently reviewed. Advisory database changes are expected even for an unchanged lockfile. Reports are retained in CI for 30 days. See [ENGINEERING.md](ENGINEERING.md).

Upstream: [cargo-audit 0.23.0](https://github.com/rustsec/rustsec/releases/tag/cargo-audit%2Fv0.23.0), [cargo-deny 0.22.1](https://github.com/EmbarkStudios/cargo-deny/releases/tag/0.22.1).

## First audit — 2026-11-26

CI run [45852849715](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/45852849715) audited 337 lockfile entries: zero RustSec vulnerabilities; one informational unmaintained advisory, RUSTSEC-2025-0121 (gcc 0.3.55). Cargo Deny reported one license error for epaint_default_fonts 0.37.0, two unused license allowances and 15 duplicate-version warnings; no advisories/source errors. Audit database commit c9f6c91a44dbad9d71742329e9df061279f9c4be. These findings are retained; no RustSec ignores and no change to the severity policy.

The exact package's upstream manifest declares (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0. Both font licenses permit redistribution subject to their terms; they are not globally approved. Proposed scoped exception for epaint_default_fonts@=0.37.0 only, with the original upstream notices and license texts in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and accompanying directory, distributed with CI and release archives. Maintainer review of this policy change is required before merge. Future egui version changes must review the exception and notices. See [upstream manifest](https://github.com/emilk/egui/blob/841a328ba2dd8f6996beb7189ebb7fc00e668a2a/crates/epaint_default_fonts/Cargo.toml), [OFL](https://openfontlicense.org/ofl-faq/) and [Canonical UFL](https://canonical.com/legal/font-licence).

The unmaintained gcc dependency is reached via get_if_addrs-sys 0.1.1 (from get_if_addrs 0.5). Investigate a maintained replacement in a separate PR: compare IPv4/IPv6 enumeration, interface names, binding and supported operating systems; verify lockfile and MSRV. Do not replace network interface enumeration incidentally in this policy PR. Keep the informational advisory visible. Duplicate transitive versions are warnings, not 15 vulnerabilities; inspect upstream convergence separately.

## DNS resolver migration (PR #22)

PR #22 merged dns-lookup 2.1.1 to 4.0.2; the following paragraph records the migration history. The original update fails E0308 because lookup_addr now returns LookupError instead of io::Error. [Upstream error mapping at 4.0.2](https://github.com/keeperofdakeys/dns-lookup/blob/75872a9dec39319c7e122471b5a53b1cb61c6c80/src/err.rs) exposes LookupErrorKind and the native code. Use NoName/NoData for resolver-reported absence, retain all other errors (including generic IO NotFound, Again/SERVFAIL) as Failed with bounded diagnostics. No conversion to io::Error or inference of DNS response code. IPv4/IPv6 literal and empty names do not count as hostnames. The lookup remains on the existing worker, with elapsed time and soft deadline unchanged; forward DNS for scan targets still uses tokio. Tests use synthetic errors and native WinSock codes without live DNS requests. The lockfile update is Dependabot's original change: Windows bindings converge on windows-sys 0.61.2, obsolete 0.60.2 and its exclusive target packages are removed. No unrelated dependency update; Windows-first CI required before merge, other platforms deferred. get_if_addrs migration is separate.


D1: get_if_addrs migration remains separate and the informational unmaintained advisory stays visible. See [TECHNICAL_DEBT.md](TECHNICAL_DEBT.md). No dependency or policy changes in ENG-01.D preparation.

## DEC-027 — clipboard feature restoration

Enable eframe 0.37 `clipboard` explicitly (default features disabled). Existing Cargo.lock already contains arboard and clipboard-win; no version updates or lockfile edits intended. Actual locked compile and audit must confirm. Upstream feature: https://docs.rs/crate/eframe/0.37.0/source/Cargo.toml.orig .
