#!/usr/bin/env python3
"""Check pinned development tools; install Rust components only on explicit request."""
from __future__ import annotations

import argparse
import platform
import shutil
import subprocess
import sys

from preflight import ROOT, pinned_channel


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--install-toolchain", action="store_true",
                        help="Install the pinned toolchain using existing rustup")
    args = parser.parse_args()
    try:
        if sys.version_info < (3, 10):
            raise ValueError("Python 3.10+ required")
        for tool in ("git", "rustup"):
            if not shutil.which(tool):
                raise ValueError(f"{tool} is missing from PATH; install it first")
        channel = pinned_channel()
        if args.install_toolchain:
            subprocess.run(["rustup", "toolchain", "install", channel, "--profile", "minimal",
                            "--component", "rustfmt", "--component", "clippy"], cwd=ROOT, check=True)
        for command in (
            ["rustup", "run", channel, "rustc", "--version", "--verbose"],
            ["rustup", "run", channel, "cargo", "--version"],
            ["rustup", "run", channel, "rustfmt", "--version"],
            ["rustup", "run", channel, "cargo", "clippy", "--version"],
        ):
            subprocess.run(command, cwd=ROOT, check=True)
        print(f"Pinned Rust tools available on {platform.system()}; "
              "compiler/linker and dependencies must still pass full preflight.")
        return 0
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"Development setup incomplete: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
