# bocchibot

**Author:** River Cook  
**License:** MIT

`bocchibot` is a Discord bot built in Rust for personal use. Anyone is free to use, modify, or host it, and contributions are welcome. This open-source project will continue to be developed at my own pace.

## AI Disclosure

Portions of this project—including Rust troubleshooting, Raspberry Pi deployment (`systemd` and Samba setup), and documentation—were developed with guidance and assistance from Google Gemini.

## Updating & Running on the Raspberry Pi

The bot runs as a `systemd` service (`bocchibot`) out of `~/projects/bocchibot`.

### Pull, Rebuild, and Restart (One-Liner)

After pushing changes to GitHub, SSH into the Pi and run:

```bash
cd ~/projects/bocchibot && git pull && cargo build --release && sudo systemctl restart bocchibot
```

### Managing the Service

| Action | Command |
| :--- | :--- |
| Check status | `sudo systemctl status bocchibot --no-pager` |
| View live logs | `journalctl -u bocchibot -f` |
| Start the bot | `sudo systemctl start bocchibot` |
| Stop the bot | `sudo systemctl stop bocchibot` |
| Restart the bot | `sudo systemctl restart bocchibot` |

> **Note:** Quotes and images live in `~/projects/bocchibot/resources` (accessible from Windows via `\\<pi-ip>\bocchibot-resources` / `Z:\`) and are read at runtime, no rebuild or restart is needed when adding new files. If you edit `.env`, run `sudo systemctl restart bocchibot` to apply the changes.