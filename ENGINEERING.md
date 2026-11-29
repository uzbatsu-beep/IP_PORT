# Engineering Quality & Architecture — ENG-01

Approved 2026-11-26 (DEC-015). The objective is reproducible dependency resolution, consistent toolchain, reliable quality checks and incremental architecture improvement. This is not a claim of byte-identical binaries across operating systems or runner images.

## Plan and boundaries

| Stage | Scope | Acceptance |
|---|---|---|
| ENG-01.A | Pin Rust 1.100.0, preserve MSRV 1.95.0, locked builds, preflight, Actions revision, engineering rules | Existing five CI jobs pass; no Rust application behavior changes |
| ENG-01.B | Separate performance QA, machine-readable reports, Cargo Audit/Deny, Dependabot, Quality Gate and Ruleset preparation, release commit CI verification | Required gates fail closed; thresholds unchanged; policy reviewed before enforcement |
| ENG-01.C | Extract ResultsStore, ResultsProjection, typed SelectionState | Existing storage limits, scope/profile/export semantics, selection and live updates preserved; regressions and stress tests pass |
| ENG-01.D | Engineering acceptance, documentation and Windows test artifact | Green CI, compare performance, manual Windows smoke/bench test; no public release without approval |

No stages B–D are claimed implemented by A. No scanner probes or catalog changes in A.

## Toolchain

Development and release: Rust 1.100.0, Rust 2024; MSRV: 1.95.0. The root rust-toolchain.toml is the primary pin; MSRV uses explicit cargo +1.95.0. The manifest's rust-version remains 1.95. Use --locked for check, Clippy, tests and builds. Cargo fmt does not accept --locked. No dependency upgrades in A. Future stable compatibility check is proposed for B, nonblocking until agreed.

## Preflight

Python 3.10+ and rustup required. From repository root:

- Windows: `powershell -File scripts/preflight.ps1`
- Linux/macOS: `bash scripts/preflight.sh`
- Cross-platform: `python scripts/preflight.py` (or python3)

Use --format-only for the lightweight Rustfmt/docs check, not a substitute for full preflight. Run cargo fmt --all before committing Rust changes. The preflight stops at the first failed command; it never changes Cargo.lock or formats files automatically. CI runs the same format/docs stage and the existing matrix; the Python preflight regression tests run without Rust subprocesses.

## Actions revision

Exact upstream release commits, verified against public GitHub release tags and action.yml Node.js 24 runtime on 2026-11-26:

| Action | Version |
|---|---|
| actions/checkout | [v7.0.1](https://github.com/actions/checkout/releases/tag/v7.0.1) |
| actions/upload-artifact | [v7.0.2](https://github.com/actions/upload-artifact/releases/tag/v7.0.2) |
| actions/download-artifact | [v8.0.2](https://github.com/actions/download-artifact/releases/tag/v8.0.2) |
| Swatinem/rust-cache | [v2.9.3](https://github.com/Swatinem/rust-cache/releases/tag/v2.9.3) |
| softprops/action-gh-release | [v3.0.4](https://github.com/softprops/action-gh-release/releases/tag/v3.0.4) |

Actions are pinned by full SHA with version comments. Checkout credentials are not persisted; use rustup directly rather than floating toolchain action refs. Release workflow still requires the exact tag and four packages. Tag-to-green-CI enforcement and dependency audit are B. Release workflow execution cannot be validated by ordinary PR CI; no tag is created for A.

## Open verification

After two Windows failures in A, the 20k and 100k tests run sequentially in separate Cargo test processes after functional tests. Preflight verifies both exact names exist before filtering the suite. The 20k benchmark reports five fixed cold/warm-up frames separately and measures all subsequent 60 frames with the original strict mean <16 ms and P95 <25 ms thresholds. Runner noise is still possible; cold-start delay is reported but has no separately approved limit. This is a measurement-method change, not evidence that application latency improved. Optimized-profile scenarios and JSON reports remain B. Rulesets are not changed by A. Previous API check returned no repository Rulesets and branch protection read was forbidden; maintainer must verify branch settings before activating Quality Gate. A retains existing job names to avoid breaking required checks. OS images, linker and system packages are not fixed by the Rust pin; exact byte reproducibility is out of scope.


## ENG-01.B implementation

See [PERFORMANCE.md](PERFORMANCE.md) and [DEPENDENCIES.md](DEPENDENCIES.md). The existing matrix remains mandatory; it runs isolated debug tests and optimized eight-scenario QA with validated JSON artifacts. Dependency Audit is a separate mandatory job. Quality Gate uses always() and requires success from formatting, matrix, MSRV and dependency audit (fail/skip/cancel blocks). Release checks exact checkout SHA against latest CI push run on main and successful Quality Gate, with actions:read only. No tag created; release gate unit-tested in CI but real tag execution pending. Ruleset JSON at [.github/rulesets/main-quality-gate.json](.github/rulesets/main-quality-gate.json) is a preparation artifact, not applied. Import only after green main Quality Gate; check existing protections and repository plan, select GitHub Actions as expected check source if available. Zero required approvals supports solo maintainer; PR and green CI remain required. No branch settings modified.


## ENG-01.C — Windows-first (DEC-016)

C1 encapsulates ResultsStore; a single row owns its ScanResult plus immutable derived display text. App exposes read-only results, not mutable Vec. IDs are generation/index pairs, stable during a session and invalid after clear. Revision changes on successful insert and clear; dropped count does not invalidate cached RTT. Existing index-based projection and selection compatibility remain until C2/C3. C2 moves the projection without algorithm changes, C3 replaces two-field selection, C4 adds live QA and integration. get_if_addrs replacement remains separate.

Routine PR and main CI now builds/tests Windows x64 only; MSRV check moves to Windows. Formatting and dependency audit retain Linux tooling but do not build the application. Quality Gate still requires all configured jobs. Linux/macOS QA moves to manually dispatched Cross-platform Acceptance workflow; run on the exact main SHA at stable-release acceptance (DEC-020), before the stable multi-platform release; Windows Preview has its own prerelease gate. Release verification requires successful main push CI and successful exact-SHA manual Cross-platform Gate. Four release targets remain supported, not claimed tested in ordinary development. No release tag created. Existing Ruleset remains unchanged; if old platform-specific required contexts exist, replace them with Quality Gate after checking settings. See [ARCHITECTURE.md](ARCHITECTURE.md).


DEC-017: C2 variant B approved, keep Windows-first, preserve UX and algorithm semantics, use revision keys and stage counters, remove duplicated protocol/state search checks. Existing counters and timing gates stay intact. No incremental insertion algorithm, new UI or dependency changes.


DEC-018: C3 typed selection approved. Keep selection outside filters and collapsed groups, typed action guards, Ports boundary navigation, Windows-first CI and current layout. C4 live performance and D acceptance remain separate. No dependency changes.


DEC-019: C4 baseline and integration in one PR; optimize separately only after evidence. Keep existing Quality Gate, Windows-first and exact-SHA release acceptance. Windows 0.5.0 package requested; public publication requires authorized release tooling and compliance with release workflow, not a PR artifact.


## ENG-01.D — DEC-020

D1/D2/D3 preparation: [audit](qa/ENG-01.D-AUDIT.md), [baseline](qa/baselines/v0.5.0-eng-01/README.md), [manual acceptance](qa/acceptance/windows-v0.5.0-preview-1.md), [technical debt](TECHNICAL_DEBT.md). D4 remains pending actual Windows evidence. No P0/P1 may remain open at acceptance; absence of open issues alone is not evidence. Quality Gate workflow is green, but branch enforcement is not confirmed: rulesets GET returned an empty list, branch protection GET 403. Maintainer imports the existing active template after checking protection settings and confirms enforcement. No bypass or automatic merge. C4.3 is discussed after D, no new timing barriers.

## ENG-02 — pre-PR validation

[Development workflow](DEVELOPMENT_WORKFLOW.md) adds a local toolchain check/bootstrap, explicit formatting repair, and preflight/ candidate push trigger for the existing five-job CI. Candidate checks are a pre-PR fallback, not local pre-commit checks. No changes to job bodies, mandatory gate, release validation, performance or dependencies. Candidate and independent PR evidence required; manual Windows acceptance remains open.

## Approved engineering follow-up (DEC-024)

ENG-02 (#32) merged: candidate run 46254004728, PR run 46254514096 and main run 46256182097 passed. Apply the same five checks on each exact preflight/ SHA, then independent PR CI. Local Rust toolchain availability and setup execution remain unverified on a workstation. ENG-01.D4 remains open: D-01–20 sequential native Windows and equipment evidence, UDP semantics, record defects and close P0/P1, confirm mandatory ruleset enforcement separately. ENG-01.C4.3 only after D with measured bottlenecks, immutable historical baseline and no relaxed thresholds. HD-P01–10 added during DISC-01.F, not replacements. UI-05.2.G retains 100k and DPI/contrast/keyboard QA. Preview 3 only on explicit approval and successful exact-main release checks, with unique tag. Linux/macOS deferred to stable release. See [ROADMAP.md](ROADMAP.md).

## DISC-01.B.5–B.6 engineering evidence

PR #34 exact candidate, PR and post-merge CI passed (46272925500, 46272930582, 46274163857). B.5–B.6 follows ENG-02; distinguish offline codec tests from real driver QA. No test-count target or relaxed gates. Document hard native-call/cancellation limitations before coordinator integration. See [NETWORK_CONTEXT.md](NETWORK_CONTEXT.md).
