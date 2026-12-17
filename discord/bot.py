"""Optional Discord companion for 4HEN-RS.

Exposes a small, read-only subset of the ``ps4rs`` CLI in Discord:

- ``/title CUSA12345``      validate a PS4 title ID
- ``/firmware 9.00 11.00``  compare two firmware versions
- ``/about``                describe the toolkit and its scope

Run it with::

    pip install -r requirements.txt
    cp discord/.env.example discord/.env   # then add your token
    python -m discord.bot

The bot never runs shell commands and never touches console files; every
invocation goes through the allow-list in :mod:`discord.ps4rs_cli`.
"""

from __future__ import annotations

import asyncio

import discord
from discord import app_commands
from discord.ext import commands

from discord.config import load_config
from discord.ps4rs_cli import (
    build_firmware_command,
    build_title_command,
    run_command,
)

ABOUT = (
    "**4HEN-RS** — a Rust toolkit for PS4 homebrew development and "
    "console management.\n"
    "Scope: developer utilities only. No exploit, no HEN payload, "
    "no decryption keys and no DRM circumvention."
)


class FourHenBot(commands.Bot):
    """Discord bot wiring slash commands to the ps4rs binary."""

    def __init__(self, ps4rs_binary: str, command_prefix: str) -> None:
        intents = discord.Intents.default()
        super().__init__(command_prefix=command_prefix, intents=intents)
        self.ps4rs_binary = ps4rs_binary

    async def setup_hook(self) -> None:
        await self.tree.sync()


def register_commands(bot: FourHenBot) -> None:
    """Register the slash commands on ``bot``."""

    @bot.tree.command(name="title", description="Validate a PS4 title ID")
    @app_commands.describe(title_id="Title ID, for example CUSA12345")
    async def title(interaction: discord.Interaction, title_id: str) -> None:
        try:
            argv = build_title_command(bot.ps4rs_binary, title_id)
        except ValueError as error:
            await interaction.response.send_message(str(error), ephemeral=True)
            return
        result = await asyncio.to_thread(run_command, argv)
        await interaction.response.send_message(f"```\n{result.output}\n```")

    @bot.tree.command(name="firmware", description="Compare firmware versions")
    @app_commands.describe(left="First version, e.g. 9.00", right="Second, e.g. 11.00")
    async def firmware(
        interaction: discord.Interaction, left: str, right: str
    ) -> None:
        try:
            argv = build_firmware_command(bot.ps4rs_binary, left, right)
        except ValueError as error:
            await interaction.response.send_message(str(error), ephemeral=True)
            return
        result = await asyncio.to_thread(run_command, argv)
        await interaction.response.send_message(f"```\n{result.output}\n```")

    @bot.tree.command(name="about", description="About 4HEN-RS")
    async def about(interaction: discord.Interaction) -> None:
        await interaction.response.send_message(ABOUT)


def main() -> None:
    """Load configuration and start the bot."""
    config = load_config()
    bot = FourHenBot(config.ps4rs_binary, config.command_prefix)
    register_commands(bot)
    bot.run(config.token)


if __name__ == "__main__":
    main()
