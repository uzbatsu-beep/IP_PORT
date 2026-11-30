# AGENTS.md — IP_PORT engineering rules

These rules apply to the entire repository, including automated contributors.

## Before changing code

- Read [ENGINEERING.md](ENGINEERING.md), [ARCHITECTURE.md](ARCHITECTURE.md), [DECISIONS.md](DECISIONS.md) and [ROADMAP.md](ROADMAP.md).
- Check the current main SHA and existing PRs. Work on a scoped branch; no direct changes to main or automatic merge.
- Keep unrelated dependency updates and architectural changes in separate PRs.
- Do not claim a command was executed unless an actual result is available.

## Validation

- Use the exact toolchain from rust-toolchain.toml; retain Cargo.toml MSRV 1.95.
- Run cargo fmt --all before committing Rust changes. Run the preflight script documented in [CONTRIBUTING.md](CONTRIBUTING.md).
- Preserve Cargo.lock unless a dependency change is explicitly intended. All check/clippy/test/build commands use --locked.
- Do not suppress Clippy warnings, skip tests, reduce dataset size, relax performance thresholds or change CI permissions to obtain a green result. Any justified exception requires review and documentation.
- If local execution is unavailable, disclose it and rely on actual CI evidence; do not describe unexecuted checks as passed.
- Review CI for the exact current PR head and report skipped/failed checks, reruns and flaky tests separately. Merge only after required checks pass and maintainer explicitly authorizes it.

## Architecture and OT semantics

- Use existing ScopePreview/InputCache for planned scope and the existing resolved-target exclusion path; do not add competing validators.
- Keep one authoritative results store and projections based on indices. Never equate IP, MAC OUI or port number with verified physical device identity.
- UDP Open|Filtered is not Open and has no measured RTT. Preserve profile v1, existing exports and cancellation behavior unless a change is separately approved.
- Do not perform blocking DNS, file I/O or network I/O on the GUI thread. Do not add automatic protocol writes or unapproved active probes.
- Add regression tests for changed behavior, including filter/sort/selection and clear/reset where applicable.
- Keep RU/EN, Light/Dark and compact workstation layout usable; Windows visual and bench acceptance remains manual.

## Documentation and release

- Keep roadmap, decisions, architecture, test docs and Unreleased changelog consistent. Record limitations and open work.
- Follow [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md). No tag or public release without explicit approval and verified CI for that commit.

- Preserve mandatory Quality Gate dependencies and fail-closed release verification. No advisory exceptions, new permitted licenses or automatic merges without review. Keep optimized performance scenarios complete and report cold start separately; do not discard measured samples.

- DEC-020: D1/D2/D3 preparation precedes manual D4. Do not mark a manual scenario PASS without evidence. Keep baseline JSON immutable and do not turn diagnostic live timings into gates without approval. C4.3 requires measured bottlenecks after D.

## ENG-02 — candidate preflight

Follow [DEVELOPMENT_WORKFLOW.md](DEVELOPMENT_WORKFLOW.md). Use preflight/ scoped branches; run pinned local formatting/full preflight when available. If unavailable, disclose it and require exact-SHA candidate push CI and all five jobs before opening Draft PR. Report candidate run URL, SHA and actual local checks separately. Independent PR CI and explicit merge approval remain mandatory. Never claim candidate CI is local execution.

## ENG-03 — functionality first (DEC-028)

- Prioritize product features and verified functional defects. Infrastructure is a supporting means, not a separate product; introduce only a concrete, demonstrated improvement, with narrow scope and explicit acceptance. Avoid additional tooling projects, duplicate abstractions and speculative optimization.
- Use the existing Formatting job's early diagnostics. Review any Rustfmt patch or Cargo-generated lock candidate for the exact failed SHA, apply only intended changes on the same candidate branch and rerun the full gate. Never commit from CI or treat repair generation as a PASS. Keep independent PR CI and explicit merge approval.
- Confirm dependency APIs against the pinned version and existing project usage; use actual Windows Clippy/compiler diagnostics rather than inventing APIs. Do not introduce duplicate compiler stages just to check the same code.
- Main is the permanent branch; use scoped candidate branches, automatic deletion after merge is enabled. Never delete release tags or rewrite main. Check unique diagnostic branches before deletion.
