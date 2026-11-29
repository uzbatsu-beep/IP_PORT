import unittest

from verify_candidate_ci import REQUIRED, select_candidate, verify_jobs

SHA = "a" * 40
BRANCH = "preflight/example"


def run(**changes):
    return dict({"head_sha": SHA, "head_branch": BRANCH, "event": "push",
                 "id": 1, "status": "completed", "conclusion": "success",
                 "created_at": "2026-11-29T00:00:00Z"}, **changes)


def jobs():
    return [{"name": name, "status": "completed", "conclusion": "success"}
            for name in REQUIRED]


class CandidateTests(unittest.TestCase):
    def test_exact_branch_and_sha(self):
        self.assertEqual(select_candidate([run()], SHA, BRANCH)["id"], 1)
        self.assertEqual(len(verify_jobs(jobs())), len(REQUIRED))

    def test_wrong_branch_sha_event_or_missing(self):
        for runs in ([], [run(head_branch="main")], [run(head_sha="b" * 40)],
                     [run(event="pull_request")]):
            with self.assertRaises(ValueError):
                select_candidate(runs, SHA, BRANCH)
        with self.assertRaises(ValueError):
            select_candidate([run(head_branch="main")], SHA, "main")

    def test_newer_failed_or_pending_run_blocks(self):
        for changes in ({"conclusion": "failure"}, {"status": "in_progress",
                                                     "conclusion": None}):
            with self.assertRaises(ValueError):
                select_candidate([run(), run(id=2, **changes)], SHA, BRANCH)

    def test_missing_duplicate_skipped_or_failed_job(self):
        bad = [jobs()[1:], jobs() + jobs()[:1]]
        for status in ("failure", "skipped", "cancelled"):
            current = jobs()
            current[0]["conclusion"] = status
            bad.append(current)
        for current in bad:
            with self.assertRaises(ValueError):
                verify_jobs(current)


if __name__ == "__main__":
    unittest.main()
