"""Configuration for the 4HEN-RS Discord companion.

The bot token is read from the environment only.  Never commit a real
token; copy ``discord/.env.example`` to ``discord/.env`` locally instead.
"""

from __future__ import annotations

import os
from dataclasses import dataclass
from pathlib import Path

try:
    from dotenv import load_dotenv
except ImportError:  # python-dotenv is optional at import time
    load_dotenv = None  # type: ignore[assignment]


@dataclass(frozen=True)
class BotConfig:
    """Runtime settings resolved from environment variables."""

    token: str
    ps4rs_binary: str = "ps4rs"
    command_prefix: str = "!4hen "


def load_config(env_file: Path | None = None) -> BotConfig:
    """Load configuration, raising a clear error when the token is missing."""
    if load_dotenv is not None:
        load_dotenv(env_file or Path(__file__).with_name(".env"))
    token = os.environ.get("DISCORD_TOKEN", "").strip()
    if not token:
        raise RuntimeError(
            "DISCORD_TOKEN is not set. Copy discord/.env.example to "
            "discord/.env and fill in your bot token."
        )
    return BotConfig(
        token=token,
        ps4rs_binary=os.environ.get("PS4RS_BINARY", "ps4rs").strip() or "ps4rs",
        command_prefix=os.environ.get("DISCORD_PREFIX", "!4hen "),
    )
