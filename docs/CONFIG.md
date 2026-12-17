# Configuration

ps4rs reads a small TOML-style config (parsed by `src/core/config.rs`,
no external dependencies).

## Files

| File | Tracked | Purpose |
| --- | --- | --- |
| `config/default.toml` | yes | Example/default values |
| `config/local.toml` | no | Personal overrides |
| `ps4rs.toml` (root) | no | Created by `ps4rs config init <path>` |

## Keys

```toml
host = "192.168.1.100"   # your console on your own LAN
port = 8080              # service port used by `ps4rs probe`
profile = "default"      # label for save-backup manifests
```
