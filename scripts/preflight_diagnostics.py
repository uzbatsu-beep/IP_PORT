#!/usr/bin/env python3
"""Early CI checks; emit reviewable repairs without committing or passing a failed check.

Run only in a disposable, clean Git checkout (the existing Formatting job).
The checked-out revision is restored even when a diagnostic repair fails.
"""
from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import preflight

ROOT = preflight.ROOT
OUT = ROOT / "target" / "preflight-diagnostics"
TARGET = "x86_64-pc-windows-msvc"


def call(command: list[str]) -> int:
    print("+ " + " ".join(command), flush=True)
    return subprocess.run(command, cwd=ROOT, check=False).returncode


def git_output(*args: str) -> bytes:
    return subprocess.check_output(["git", *args], cwd=ROOT)


def require_clean() -> None:
    if git_output("status", "--porcelain", "--untracked-files=no"):
        raise RuntimeError("Diagnostic checks require a clean tracked checkout")


def restore(path: str) -> None:
    subprocess.run(["git", "restore", "--worktree", "--", path], cwd=ROOT, check=True)
    require_clean()


def write_patch(name: str, patch: bytes) -> None:
    if patch:
        OUT.mkdir(parents=True, exist_ok=True)
        (OUT / name).write_bytes(patch)
        # The artifact is authoritative; bounded log output also supports API-only review.
        print(f"Diagnostic artifact: {name} ({len(patch)} bytes)", flush=True)
        if len(patch) <= 65536:
            print(patch.decode("utf-8", errors="replace"), flush=True)


def format_check(cargo: list[str]) -> int:
    status = call([*cargo, "fmt", "--all", "--check"])
    if status:
        try:
            if call([*cargo, "fmt", "--all"]) == 0:
                write_patch("rustfmt.patch", git_output("diff", "--binary", "--", "*.rs"))
        finally:
            restore("*.rs")
    return status


def metadata(cargo: list[str], locked: bool) -> tuple[int, str]:
    command = [*cargo, "metadata", "--format-version", "1", "--filter-platform", TARGET]
    if locked:
        command.append("--locked")
    print("+ " + " ".join(command), flush=True)
    result = subprocess.run(
        command, cwd=ROOT, check=False, stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE, text=True, encoding="utf-8", errors="replace",
    )
    if result.stderr:
        print(result.stderr, file=sys.stderr, end="", flush=True)
    return result.returncode, result.stderr


def lock_needs_update(stderr: str) -> bool:
    # Do not resolve unlocked dependencies for registry/network/manifest errors.
    message = stderr.lower()
    return "lock file" in message and "--locked" in message and (
        "needs to be updated" in message or "cannot update" in message
    )


def lock_check(cargo: list[str]) -> int:
    status, stderr = metadata(cargo, locked=True)
    if status and lock_needs_update(stderr):
        try:
            # Keep the existing lock as resolution input; no cargo update or fresh lock.
            repaired, _ = metadata(cargo, locked=False)
            if repaired == 0 and metadata(cargo, locked=True)[0] == 0:
                patch = git_output("diff", "--binary", "--", "Cargo.lock")
                if patch:
                    OUT.mkdir(parents=True, exist_ok=True)
                    (OUT / "Cargo.lock").write_bytes((ROOT / "Cargo.lock").read_bytes())
                    write_patch("cargo-lock.patch", patch)
        finally:
            restore("Cargo.lock")
    return status


def main() -> int:
    try:
        require_clean()
        cargo = ["cargo", f"+{preflight.pinned_channel()}"]
        checks = [
            format_check(cargo),
            call([sys.executable, "scripts/check_docs.py"]),
            lock_check(cargo),
        ]
        require_clean()
        # Repair artifacts never turn a failed source revision green.
        return 1 if any(checks) else 0
    except (OSError, ValueError, RuntimeError, subprocess.CalledProcessError) as error:
        print(f"Early preflight failed: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
