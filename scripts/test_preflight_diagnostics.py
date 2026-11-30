"""Early CI regression tests; mock Cargo calls, never fetch dependencies."""
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import preflight_diagnostics as diag


class DiagnosticsTests(unittest.TestCase):
    cargo = ["cargo", "+1.100.0"]

    @patch.object(diag, "restore")
    @patch.object(diag, "write_patch")
    @patch.object(diag, "git_output", return_value=b"format patch\n")
    @patch.object(diag, "call", side_effect=[1, 0])
    def test_format_repair_keeps_failed_status(self, call, diff, write, restore):
        self.assertEqual(diag.format_check(self.cargo), 1)
        self.assertEqual(call.call_count, 2)
        write.assert_called_once_with("rustfmt.patch", b"format patch\n")
        restore.assert_called_once_with("*.rs")

    @patch.object(diag, "restore")
    @patch.object(diag, "write_patch")
    @patch.object(diag, "call", side_effect=[1, 2])
    def test_failed_format_repair_is_not_published(self, call, write, restore):
        self.assertEqual(diag.format_check(self.cargo), 1)
        write.assert_not_called()
        restore.assert_called_once_with("*.rs")

    @patch.object(diag, "restore")
    @patch.object(diag, "metadata", return_value=(1, "registry connection refused"))
    def test_registry_failure_does_not_resolve_unlocked(self, metadata, restore):
        self.assertEqual(diag.lock_check(self.cargo), 1)
        metadata.assert_called_once_with(self.cargo, locked=True)
        restore.assert_not_called()

    @patch.object(diag, "restore")
    @patch.object(diag, "git_output", return_value=b"lock patch\n")
    @patch.object(diag, "metadata", side_effect=[
        (101, "the lock file needs to be updated but --locked was passed"),
        (0, ""), (0, ""),
    ])
    def test_lock_candidate_is_validated_and_original_failure_retained(self, metadata, diff, restore):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "Cargo.lock").write_bytes(b"resolved by Cargo\n")
            with patch.object(diag, "ROOT", root), patch.object(diag, "OUT", root / "out"):
                self.assertEqual(diag.lock_check(self.cargo), 101)
                self.assertEqual((root / "out" / "Cargo.lock").read_bytes(), b"resolved by Cargo\n")
                self.assertEqual((root / "out" / "cargo-lock.patch").read_bytes(), b"lock patch\n")
        self.assertEqual([c.kwargs["locked"] for c in metadata.call_args_list], [True, False, True])
        restore.assert_called_once_with("Cargo.lock")

    @patch.object(diag, "restore")
    @patch.object(diag, "write_patch")
    @patch.object(diag, "metadata", side_effect=[
        (101, "the lock file needs to be updated but --locked was passed"),
        (0, ""), (101, "still invalid"),
    ])
    def test_unvalidated_lock_is_not_published(self, metadata, write, restore):
        self.assertEqual(diag.lock_check(self.cargo), 101)
        write.assert_not_called()
        restore.assert_called_once_with("Cargo.lock")

    @patch.object(diag, "git_output", return_value=b" M Cargo.lock\n")
    def test_dirty_checkout_is_rejected(self, diff):
        with self.assertRaises(RuntimeError):
            diag.require_clean()

    @patch.object(diag, "require_clean")
    @patch.object(diag, "lock_check", return_value=101)
    @patch.object(diag, "call", return_value=0)
    @patch.object(diag, "format_check", return_value=0)
    def test_early_gate_fails_on_lock_error(self, fmt, call, lock, clean):
        self.assertEqual(diag.main(), 1)


if __name__ == "__main__":
    unittest.main()
