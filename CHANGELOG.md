# Changelog

## v0.0.1 — 2026-12-27

First public release.

- NetEase Cloud Music station on the GTA VI radio wheel.
- Playback follows the car radio, apartment radio, headphones, and boombox.
- Song title and artist on the wheel.
- Album cover on the station icon, with a NetEase public API fallback when SMTC has no thumbnail.
- Keyboard and controller track skipping.
- NetEase SMTC A/B gate repair helper.
- Fixed SMTC registration when the game is started before NetEase: the helper now retries and verifies the Windows media session.
- Configurable gain, default 0 dB.
- Upstream auto-update disabled.

Known issues:

- Only GTA VI Xbox Series 1.0.2.1 / VODKA 0.9.x is supported.
- NetEase 3.x may need the SMTC repair on first use.
- Cover lookup depends on NetEase's public API and can miss obscure or local tracks.