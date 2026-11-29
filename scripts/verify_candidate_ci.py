#!/usr/bin/env python3
"""Read-only exact-SHA pre-PR check. Requires authenticated GitHub CLI.

Use on a clean checkout of a preflight/ branch. Does not push, open PRs,
change permissions or publish releases.
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import urlencode

ROOT = Path(__file__).resolve().parents[1]
REQUIRED = (
    "Formatting",
    "Test & Clippy (windows-latest)",
    "Minimum Supported Rust Version (MSRV 1.95.0)",
    "Dependency Audit",
    "Quality Gate",
)


def select_candidate(runs, sha, branch):
    if not branch.startswith("preflight/") or not re.fullmatch(r"[0-9a-f]{40}", sha):
        raise ValueError("Expected a preflight/ branch and full commit SHA")
    exact = [r for r in runs if r.get("head_sha") == sha
             and r.get("head_branch") == branch and r.get("event") == "push"]
    if not exact:
        raise ValueError("No exact-SHA candidate push CI")
    latest = max(exact, key=lambda r: (r.get("created_at", ""), r["id"]))
    if latest.get("status") != "completed" or latest.get("conclusion") != "success":
        raise ValueError(f"Latest candidate CI {latest['id']} is not successful")
    return latest


def verify_jobs(jobs):
    results = {}
    for name in REQUIRED:
        found = [job for job in jobs if job.get("name") == name]
        if len(found) != 1 or found[0].get("status") != "completed" or found[0].get("conclusion") != "success":
            raise ValueError(f"Missing or unsuccessful required job: {name}")
        results[name] = "PASS"
    return results


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def api(repo, path):
    output = subprocess.check_output(["gh", "api", f"repos/{repo}/{path}"],
                                     cwd=ROOT, text=True)
    return json.loads(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", default="uzbatsu-beep/IP_PORT")
    args = parser.parse_args()
    try:
        if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", args.repo):
            raise ValueError("Invalid GitHub repository")
        if git("status", "--porcelain"):
            raise ValueError("Working tree is dirty; commit or remove changes first")
        sha = git("rev-parse", "HEAD")
        branch = git("branch", "--show-current")
        if not branch.startswith("preflight/"):
            raise ValueError("Checkout a preflight/ candidate branch")
        remote = api(args.repo, "git/ref/heads/" + branch)
        if remote["object"]["sha"] != sha:
            raise ValueError("Remote candidate SHA differs from local HEAD")
        query = urlencode({"head_sha": sha, "branch": branch, "event": "push", "per_page": 100})
        runs = api(args.repo, "actions/workflows/ci.yml/runs?" + query)
        if runs["total_count"] > len(runs["workflow_runs"]):
            raise ValueError("Incomplete run listing")
        run = select_candidate(runs["workflow_runs"], sha, branch)
        jobs = api(args.repo, f"actions/runs/{run['id']}/jobs?filter=latest&per_page=100")
        if jobs["total_count"] > len(jobs["jobs"]):
            raise ValueError("Incomplete job listing")
        results = verify_jobs(jobs["jobs"])
        if api(args.repo, "git/ref/heads/" + branch)["object"]["sha"] != sha:
            raise ValueError("Remote candidate changed during verification")
        print(json.dumps({"schema": 1, "repository": args.repo, "branch": branch,
                          "sha": sha, "run_id": run["id"],
                          "run_attempt": run["run_attempt"],
                          "url": run["html_url"], "checks": results,
                          "status": "PASS"}, indent=2))
        return 0
    except (OSError, ValueError, KeyError, TypeError, subprocess.CalledProcessError) as error:
        print(f"Candidate not approved: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
