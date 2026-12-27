# Credits

This project is a modified fork of **c4k3ss/GTA-VI-Spotify-Radio v0.3.4**:

- Upstream: https://github.com/c4k3ss/GTA-VI-Spotify-Radio
- Upstream license: MIT
- Upstream author: c4k3ss

The upstream project provides the station clone, radio wheel row, game hooks, song text lookup, audio capture/injection, process-loopback capture, icon texture path, and the original Rust codebase.

Changes in this repository:

- Desktop player adapter changed from Spotify to NetEase Cloud Music (`cloudmusic.exe`).
- Station name changed to `网易云音乐`; defaults and log messages adjusted.
- NetEase icon replaces the Spotify icon.
- Keyboard `[` / `]` track skipping added.
- Controller D-pad Left + B / X skipping added.
- NetEase SMTC A/B gate workaround (`netease_smtc.cmd`, `enable_netease_smtc.ps1`).
- NetEase public API cover fallback for songs whose SMTC session has no thumbnail.
- Default gain changed to 0 dB; auto-update disabled.
- Chinese and English documentation added.

NetEase Cloud Music is a trademark of NetEase, Inc. This project is not affiliated with or endorsed by NetEase.

GTA VI and related assets are property of their respective owners. No game assets are distributed in this repository.