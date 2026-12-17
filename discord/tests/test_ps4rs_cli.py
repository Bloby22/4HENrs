"""Tests for the Discord companion's ps4rs command allow-list."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from discord.ps4rs_cli import (  # noqa: E402
    build_firmware_command,
    build_title_command,
    run_command,
)


class BuildCommandTests(unittest.TestCase):
    def test_title_command_normalises_case(self) -> None:
        self.assertEqual(
            build_title_command("ps4rs", " cusa12345 "),
            ["ps4rs", "title", "validate", "CUSA12345"],
        )

    def test_title_command_rejects_shell_input(self) -> None:
        with self.assertRaises(ValueError):
            build_title_command("ps4rs", "CUSA12345; rm -rf /")

    def test_firmware_command(self) -> None:
        self.assertEqual(
            build_firmware_command("ps4rs", "9.00", "11.00"),
            ["ps4rs", "firmware", "compare", "9.00", "11.00"],
        )

    def test_firmware_command_rejects_bad_version(self) -> None:
        with self.assertRaises(ValueError):
            build_firmware_command("ps4rs", "9", "11.00")

    def test_missing_binary_is_reported(self) -> None:
        result = run_command(["/nonexistent/ps4rs", "title", "validate", "CUSA12345"])
        self.assertFalse(result.ok)
        self.assertIn("not found", result.output)


if __name__ == "__main__":
    unittest.main()
