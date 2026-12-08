# ENG-02 — Development Environment & Preflight Automation

Maintainer authorized work on ENG-02 on 2026-11-29 after DISC-01.A (#31) merge. Merged as PR #32. Candidate push CI 46254004728, independent PR CI 46254514096 and main CI 46256182097 succeeded. Local workstation setup still requires evidence.

## Problem and constraints

ENG-01 already provides exact Rust 1.100.0, MSRV 1.95.0, locked Cargo operations, preflight and five mandatory CI jobs. PRs #29–31 nevertheless reached Draft with Rustfmt defects because the API-only authoring environment had no Rust executables. Direct check on 2026-11-29: git and Python exist; cargo/rustc/rustfmt/rustup absent; static.rust-lang.org DNS resolution failed. No local Rust test or actual toolchain installation is claimed.

Do not change application code, dependencies, performance thresholds, mandatory job names, Quality Gate logic, release verification, or branch permissions. Windows-first remains; a Linux local run is not Windows acceptance. Manual Windows and equipment tests remain separate.

## ENG-02.1–02.6

| ID | Implementation / acceptance |
|---|---|
| 02.1 | scripts/setup_dev.py checks the pinned tools; explicit --install-toolchain uses existing rustup. Windows requires MSVC linker/SDK and Python/Git separately; full preflight validates real build. |
| 02.2 | scripts/preflight.py --fix-format explicitly runs pinned Rustfmt and rechecks format/docs; existing check-only and CI behavior unchanged. |
| 02.3 | Candidate branch triggers the existing full CI, including Windows Clippy. |
| 02.4 | Same full CI runs functional/isolated/optimized performance, MSRV and dependency checks before opening PR. |
| 02.5 | Exact candidate SHA, branch, latest push CI run and all five jobs verified; JSON evidence via scripts/verify_candidate_ci.py or equivalent direct GitHub API checks. |
| 02.6 | PR CI remains mandatory and independent; after every head/base change verify again. No merge without maintainer authorization. |

## Local path (Windows developer or capable coding environment)

Install Git, Python 3.10+, rustup, Visual Studio Build Tools with Desktop development with C++ and Windows SDK from trusted official installers. The repository does not silently install these or request administrator access. No new Rust pin or dependency.

```powershell
python scripts/setup_dev.py --install-toolchain
python scripts/preflight.py --fix-format
git diff
python scripts/preflight.py
```

Run full preflight before committing whenever the toolchain is available. This does not include the separate CI MSRV and dependency audit; candidate CI is still required. An optional coding agent with real terminal access can use the same commands. Its availability is not assumed.

## Remote fallback (API-only authoring)

1. Read main SHA and engineering rules. Create a scoped branch named preflight/<work>.
2. Commit changes to this branch only. This is a remote pre-PR check, not a pre-commit check.
3. Existing CI triggers on candidate branch pushes. Inspect actual formatting/Clippy/test/audit output; fix on the candidate branch. Never suppress warnings or lower thresholds.
4. Require latest completed successful push CI for the exact current branch/SHA, and all five named jobs. If head changes, previous evidence is stale. With GitHub CLI installed/authenticated and clean candidate checkout, run:

```powershell
python scripts/verify_candidate_ci.py
```

The script emits JSON to stdout on success; use the run link and SHA in the PR. GitHub API contributors may obtain equivalent evidence from the exact run/jobs endpoints. No new tokens or secrets needed in the repository.
5. Only then open a Draft PR against main. Mandatory PR CI independently checks its merge candidate. If changes are needed after opening PR, both push and PR CI may run; record the latest PR evidence. Do not auto-merge or release.

The first ENG-02 candidate adds the trigger itself. It must demonstrate an actual candidate push run before opening its PR. If GitHub does not schedule it, report the limitation; do not mark PASS. Candidate checks consume Actions minutes and Windows runner capacity; no auto-format commits from CI or write permissions. Cancel-in-progress remains scoped by GitHub ref. Existing release script requires push CI on main only; candidate success cannot satisfy it.

## Acceptance

- E02-01: missing toolchain is explicit; no fake local PASS.
- E02-02: explicit fix-format command followed by strict check; regression test.
- E02-03: candidate push runs same five jobs with unchanged Quality Gate.
- E02-04: verifier rejects wrong SHA/branch/event, pending/failed/latest run, missing/skipped/duplicate job; regression tests.
- E02-05: successful candidate evidence recorded in PR, then independent PR CI.
- E02-06: main/release rules unchanged; no application files changed.

CI may still fail on first candidate; the improvement is that it happens before the PR is opened. This does not guarantee defect-free source or replace a real local toolchain. Setup script Windows execution and candidate/PR CI need actual evidence.

## ENG-03 — targeted preflight efficiency (DEC-028)

Approved 2026-11-30: one infrastructure PR, then return to QA Tooling, Multi-NIC and series acceptance, followed by functional DISC-01.C discussion. Do not expand infrastructure for its own sake. Repository cleanup completed: 34 redundant branches removed, main unchanged at `9964847a926b3aaec4e406c5919f8843cde90265`, automatic head branch deletion enabled. Branch protection remains a separate owner action.

The existing Formatting job now runs `scripts/preflight_diagnostics.py` in a clean disposable checkout: exact pinned Rustfmt, existing Markdown link check and Cargo metadata with `--locked` for the Windows target. Metadata resolves dependencies, not a Linux application build. If Rustfmt fails, run the pinned formatter and publish the resulting `rustfmt.patch`; if Cargo explicitly requires lock regeneration, run metadata without `--locked` using the existing lock, validate it with locked metadata and publish `Cargo.lock` and `cargo-lock.patch` only when validation succeeds. Unrelated registry/manifest failures do not trigger unlocked resolution. Restore the tracked checkout after diagnostics; original failure remains red. Artifacts are review-only, seven-day retention, no credentials/write permissions or automatic commits. Small patches are also emitted in the job log for API-only contributors.

All four existing component jobs and Quality Gate keep their names and checks. Windows Clippy/tests/build, MSRV, and dependency audit start only after Formatting passes; a skipped job cannot pass Quality Gate. API checks use existing version-pinned source and actual Windows compiler/Clippy diagnostics, not a second duplicate build. No change to dependency versions, MSRV, performance thresholds, release workflow, network or GUI code.

Acceptance PE-01–05: early failure blocks expensive jobs; formatter repair generated by pinned Rustfmt; lock repair generated and verified by pinned Cargo (original revision still fails); no repair on registry error; clean checkout restored; full exact-SHA candidate/independent PR CI; concise rules in AGENTS.md. Mocked Python regressions cover failure/repair branches; actual runner diagnostics still require observed evidence. No local Git installation is required for the maintainer.

## ENG-03 operational evidence (2026-12-08)

PR #38 merged; [main CI](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/46381364955) passed. Actual failed-run repair artifact is now demonstrated: [CI #220](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/48075354582) failed the early formatting step and published `preflight-diagnostics`; PR #49 records application of its exact Rustfmt patch and subsequent #221/#222 success. This is not a claim that every diagnostic recovery branch has been exercised. C.1 #225 and #226 failures were corrected before #227; independent #228 passed. No new infrastructure expansion; local toolchain validation remains unconfirmed.
