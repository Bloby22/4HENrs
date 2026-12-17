"""Safe, allow-listed wrapper around the ``ps4rs`` command line binary.

Only read-only validation commands are exposed to Discord.  Arguments are
validated here as well as in the Rust binary, and the subprocess is always
started without a shell, so chat input can never become a shell command.
"""

from __future__ import annotations

import re
import subprocess
from dataclasses import dataclass
from pathlib import Path

TITLE_ID = re.compile(r"^[A-Za-z]{4}\d{5}$")
FIRMWARE = re.compile(r"^\d{1,2}\.\d{2}$")
MAX_OUTPUT = 1800  # stay below Discord's 2000 character message limit


@dataclass(frozen=True)
class CommandResult:
    """Result of one allow-listed ``ps4rs`` invocation."""

    ok: bool
    output: str


def build_title_command(binary: str, title_id: str) -> list[str]:
    """Build the argv for validating a title ID such as ``CUSA12345``."""
    value = title_id.strip().upper()
    if not TITLE_ID.fullmatch(value):
        raise ValueError("Title ID must look like CUSA12345.")
    return [binary, "title", "validate", value]


def build_firmware_command(binary: str, left: str, right: str) -> list[str]:
    """Build the argv for comparing two firmware versions such as ``9.00``."""
    for value in (left, right):
        if not FIRMWARE.fullmatch(value.strip()):
            raise ValueError("Firmware must look like 9.00 or 11.00.")
    return [binary, "firmware", "compare", left.strip(), right.strip()]


def run_command(argv: list[str], timeout: float = 10.0) -> CommandResult:
    """Run an allow-listed command without a shell and trim its output."""
    if not Path(argv[0]).exists() and "/" in argv[0]:
        return CommandResult(False, f"ps4rs binary not found: {argv[0]}")
    try:
        completed = subprocess.run(
            argv,
            capture_output=True,
            text=True,
            timeout=timeout,
            check=False,
        )
    except (OSError, subprocess.TimeoutExpired) as error:
        return CommandResult(False, f"Could not run ps4rs: {error}")
    output = (completed.stdout or completed.stderr).strip()
    if len(output) > MAX_OUTPUT:
        output = output[:MAX_OUTPUT].rstrip() + "\n… (truncated)"
    return CommandResult(completed.returncode == 0, output or "(no output)")
