import json
from pathlib import Path
import tempfile
import unittest

from fetch_ieee_oui import SOURCES, stage, validate


def fixture(kind, width):
    return (
        "Registry,Assignment,Organization Name,Organization Address\n"
        f"{kind},{'A' * width},Test Organization,Test Address\n"
    ).encode()


class IeeeStageTests(unittest.TestCase):
    def test_validate_class_and_reject_html(self):
        self.assertEqual(validate(fixture("MA-L", 6), "MA-L", 6), 1)
        with self.assertRaises(ValueError):
            validate(fixture("MA-M", 7), "MA-L", 6)
        with self.assertRaises(ValueError):
            validate(b"<html>error</html>", "MA-L", 6)

    def test_stage_all_three_and_manifest(self):
        sources = {url: fixture(kind, width)
                   for kind, (url, _, width) in SOURCES.items()}
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root) / "stage"
            manifest = stage(directory, sources.__getitem__)
            self.assertEqual(len(manifest["files"]), 3)
            self.assertEqual(json.loads((directory / "manifest.json").read_text()), manifest)
            self.assertEqual(len(list(directory.glob("*.csv"))), 3)
            with self.assertRaises(FileExistsError):
                stage(directory, sources.__getitem__)

    def test_failed_download_does_not_create_stage(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root) / "stage"
            with self.assertRaises(ValueError):
                stage(directory, lambda _: b"not CSV")
            self.assertFalse(directory.exists())


if __name__ == "__main__":
    unittest.main()
