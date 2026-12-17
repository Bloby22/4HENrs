# 4HEN-RS Discord companion

An optional Python bot that exposes a small, read-only subset of the
`ps4rs` CLI in Discord. The Rust toolkit does not depend on it.

## Commands

| Slash command | What it does |
| --- | --- |
| `/title CUSA12345` | Validate a PS4 title ID |
| `/firmware 9.00 11.00` | Compare two firmware versions |
| `/about` | Describe 4HEN-RS and its scope |

Only allow-listed, read-only commands are exposed. Arguments are validated
in Python and again in the Rust binary, and the subprocess runs without a
shell, so chat input can never become a shell command.

## Setup

```sh
cargo build --release            # builds target/release/ps4rs
pip install -r requirements.txt  # from the repository root
cp discord/.env.example discord/.env
# edit discord/.env: set DISCORD_TOKEN and PS4RS_BINARY
python -m discord.bot
```

Create the bot application in the
[Discord Developer Portal](https://discord.com/developers/applications),
invite it with the `bot` and `applications.commands` scopes, and keep the
token secret — `discord/.env` is git-ignored and must never be committed.

## Tests

```sh
python -m unittest discover -s discord/tests
```

The tests cover argument validation and the command allow-list; they do
not need a Discord token or network access.
