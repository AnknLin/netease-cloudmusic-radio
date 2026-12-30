# Changelog

## v0.0.2 — 2026-12-30

- Faster first connect: the helper no longer waits 12 s after starting NetEase, reuses a NetEase that already has the debug port (9222) open instead of restarting it, confirms the session for 4 s instead of 12 s, and the mod refreshes its SMTC manager every 3 s. First connect is now about 10–15 s instead of 20–40 s.
- SMTC self-heal: when NetEase's SMTC session disappears again while the station is in use, the helper is run again (about 8 s after the session was last seen, 24 s otherwise, backing off to 90 s after repeated failures) instead of leaving the station dead for the rest of the game session.
- Fixed switching to another station and back not playing when the game's radio-on flag is off: the station also counts as playing while the player's car radio is tuned to it and the game is running its wave players.
- Fixed the station not playing or skipping after getting out of a car and tuning it on the headphones: the radio-wheel "in a car" mark now comes from the player's vehicle pointer instead of the radio-on flag (which headphones also set).
- Added a `link: wheel lookup -> our station (on foot: counts / in a vehicle: ignored; left_car=...)` diagnostic log line.
- README: expanded feature overview in Chinese and English.

## v0.0.1 — 2026-12-27

First public release.

- NetEase Cloud Music station on the GTA VI radio wheel.
- Playback follows the car radio, apartment radio, headphones, and boombox.
- Song title and artist on the wheel.
- Album cover on the station icon, with a NetEase public API fallback when SMTC has no thumbnail.
- Keyboard and controller track skipping.
- NetEase SMTC A/B gate repair helper.
- Fixed SMTC registration when the game is started before NetEase: the helper retries and verifies the Windows media session.
- Fixed game phone/dialogue audio being silent after leaving the car: the vehicle radio is no longer fed once the player is on foot.
- Added a 「请打开网易云音乐」 prompt in the wheel title when NetEase is not running.
- Configurable gain, default 0 dB.
- Upstream auto-update disabled.

Known issues:

- Only GTA VI Xbox Series 1.0.2.1 / VODKA 0.9.x is supported.
- NetEase 3.x may need the SMTC repair on first use.
- Cover lookup depends on NetEase's public API and can miss obscure or local tracks.
