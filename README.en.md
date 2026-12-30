# NetEase Cloud Music Radio for GTA VI

Adds NetEase Cloud Music (desktop) as a real radio station on the GTA VI radio wheel. Select **NetEase Cloud Music** and the game plays it through its own car speakers, apartment radio, headphones, and boombox. The wheel shows the current title, artist, and album cover.

Current version: **v0.0.2**. The main path works, but this is still an early release; expect a few rough edges. If something breaks, open an issue with `vi_radio.log`.

[中文 README](README.md)

![NetEase Cloud Music Radio icon](assets/icon.png)

## Features

### Station and playback

- Adds an independent **NetEase Cloud Music** station to the GTA VI radio wheel, with the NetEase icon as its default logo. No stock station is replaced.
- Plays **whatever the NetEase Cloud Music desktop app is playing**: change track, pause, or switch playlists on the desktop and the in-game station follows; there is no in-game song picker.
- Plays on the car radio, apartment radio, boombox, and on headphones on foot when you tune to it with the radio wheel, just like a stock station.
- **Switching to another station and back** and **getting out, putting on headphones, and tuning back** both resume playback automatically; the station no longer gets stuck.
- Leaving the station (getting out of the car, turning the radio off, or switching away) pauses the desktop app after about 2 seconds. A ~2 second grace period bridges the radio wheel passing over the station, so it does not pause/resume in a loop.
- Ped and traffic radios never start this station automatically (`world_radios = true` lifts that).
- If NetEase is not running when the station is selected, the wheel title shows **请打开网易云音乐**; the station connects once the app starts.
- About 15 seconds after game start, pauses NetEase if it is already playing on the desktop (`pause_on_start`).

### Mixing and volume

- NetEase's audio goes through the game's own radio mixer: car speakers, distance attenuation, and the rest match a stock station, instead of playing separately from the desktop.
- While the station plays, NetEase's own session volume is lowered to -80 dB and its audio is fed into the game; the volume is restored when you leave. No double audio.
- After leaving the car the plugin stops feeding the vehicle radio, so phone calls and dialogue play normally and are not covered by the station.
- Adjustable gain relative to the game's own stations: `volume_db`, default `0` dB, range -20 to +10.

### Wheel display and cover

- Shows the current title and artist on the wheel.
- With `album_art = true`, the station logo becomes the current album cover; when SMTC has no thumbnail, the title and artist are looked up through NetEase's public API (`album_art_api`).
- When no cover is found (or the fallback is off), the NetEase icon stays; no wrong artwork is shown.

### Controls

- Keyboard: `[` previous track, `]` next track (game window must be in front).
- Xbox controller: hold D-pad Left (radio wheel) + `B` next, `X` previous.
- DualSense / DualShock 4: hold D-pad Left + `Circle` next, `Square` previous.
- Skipping only works while this station is playing; other stations are never affected.

### SMTC self-repair

- NetEase 3.1.41 gates SMTC behind an A/B test. When NetEase is running without an SMTC session, the plugin restarts it with a local debugging port and calls its own `player.setSMTCEnable(true)` to bypass the gate; the station connects after about 10–15 seconds. A NetEase that already has the debugging port open is reused instead of restarted.
- If the session disappears mid-game (NetEase unregisters SMTC), the plugin retries the helper and recovers without restarting the game.
- See [NetEase SMTC](#netease-smtc) below for details and the manual switch.

### Other

- Upstream auto-update is disabled, so the plugin cannot replace itself with the Spotify build.
- A run log is written to `mods\vi_radio.log` with the key tuning, playback, pause, and cover events.

## Requirements

| Item | Requirement |
|---|---|
| Game | GTA VI Xbox Series build **1.0.2.1** (VODKA 0.9.x package) |
| Launcher | VODKA with a working `mods` directory |
| OS | Windows 11 x64; Windows 10 untested |
| Player | NetEase Cloud Music desktop 3.x (`cloudmusic.exe`), Free or Premium |
| Network | Only for the cover fallback and the SMTC repair script; no login, no telemetry |

Only this game build is supported. A game or VODKA update can move the function addresses and require a new port.

## Installation

1. Close the game.
2. Download `vi_radio-v0.0.2.zip` from [Releases](https://github.com/AnknLin/netease-cloudmusic-radio/releases), or grab the individual files.
3. Copy these files into VODKA's `mods` directory, next to `vodka.exe` and `MenyooDX12.dll`:

   ```
   vi_radio.asi
   vi_radio.toml
   icon_rgba.bin
   netease_smtc.cmd
   enable_netease_smtc.ps1
   启动网易云-开启SMTC.cmd
   ```

   `vi_radio.asi` is required. The rest are the config, icon, and NetEase SMTC repair scripts; install them together.

4. Open `vodka-launcher.exe` → **Mods** and make sure `vi_radio.asi` is enabled.
5. Start the game, get in a car, open the radio wheel, and select **NetEase Cloud Music**.

Do not put the ASI in the game root; VODKA loads ASIs from `mods`.

## NetEase SMTC

The plugin uses Windows SMTC (System Media Transport Controls) to read NetEase's playback state, title, artist, and artwork, and to send play/pause/skip commands.

NetEase 3.1.41 gates SMTC behind an A/B test (`PH-PC-SMTC` / `PH-PC-newSMTCoff`). Some accounts never register a media session even when the setting looks enabled. The symptom is: the wheel has the station and you can select it, but pressing A produces no audio and no title.

The plugin handles this: when NetEase is running but has no SMTC session, it calls `netease_smtc.cmd`, closes NetEase, restarts it with a local debugging port, and calls NetEase's own `player.setSMTCEnable(true)` to bypass the gate. A NetEase already running with the debugging port is reused instead of restarted. The station connects after about 10 seconds. If the session goes away later, the plugin runs the helper again.

Config:

```toml
auto_enable_smtc = true
```

Set it to `false` if you do not want the plugin to restart NetEase. In that case, run `启动网易云-开启SMTC.cmd` manually before playing.

You can also turn it on inside NetEase itself: **Settings → 系统 → 开启SMTC（开启后播放信息同步到系统菜单栏及壁纸等第三方软件）**, then fully quit and restart NetEase. For some accounts the switch is hidden by the A/B test; use the script then.

If the automatic repair fails, check `mods\netease_smtc.log`, run `启动网易云-开启SMTC.cmd` once, then restart the game.

## Usage

1. Start NetEase and pick a song or playlist.
2. In game, get in a car and hold D-pad Left to open the radio wheel, then select **NetEase Cloud Music**.
3. If there is no sound on first selection, wait about 10 seconds for the SMTC repair; once the title appears, audio should follow.
4. Leaving the car, turning the radio off, or switching stations pauses NetEase within about 2 seconds; tuning back resumes it.
5. To keep listening on foot, put on the headphones and tune back to **NetEase Cloud Music** with the wheel.

### Track skipping

| Input | Action |
|---|---|
| Keyboard | `[` previous, `]` next |
| Xbox controller | Hold D-pad Left + B next, X previous |
| DualSense / DualShock | Hold D-pad Left + Circle next, Square previous |

Controller skipping only works while this station is playing. `controller_skip = false` disables it; `keyboard_skip = false` disables the keyboard keys.

## Configuration

The config file is `mods\vi_radio.toml`. Restart the game after editing.

| Key | Default | Description |
|---|---|---|
| `volume_db` | `0` | Gain relative to the game's own stations, range -20 to +10 |
| `album_art` | `true` | Use the current album cover as the wheel logo |
| `album_art_api` | `true` | Look up a missing cover through NetEase's public API |
| `world_radios` | `false` | Do not auto-play on ped/traffic radios |
| `continuous_playback` | `false` | `false`: pause the desktop player after leaving the station |
| `pause_on_start` | `true` | Pause a playing desktop player about 15 seconds after game start |
| `pause_on_start_delay_secs` | `15` | Delay for the above |
| `auto_enable_smtc` | `true` | Restart NetEase and enable SMTC when the session is missing |
| `controller_skip` | `true` | Controller track skipping |
| `keyboard_skip` | `true` | Keyboard `[` / `]` skipping |
| `auto_update` | `off` | Keep off; this project does not use the upstream Spotify updater |

## Troubleshooting

Start with `mods\vi_radio.log`. A healthy load looks like:

```
vi_radio loaded from ...
game image ... code of build 1.0.2.1 (18/18 sites)
custom station inserted at wheel slot ...
icon: texture ... the wheel shows it
```

### The station is missing from the wheel

- `vi_radio.asi` is not enabled in VODKA's Mods page.
- The game is not 1.0.2.1, or VODKA changed the image; the log will say `unsupported game build` or show too few signature sites.
- The ASI is in the wrong directory, or another `vi_radio.dll` is already active. Only one active copy is allowed per game process.

### Station exists but there is no audio or title

1. Check `vi_radio.log` for `link: 网易云没有 SMTC 会话，已调用 netease_smtc.cmd...`.
2. Wait 10–20 seconds; then check the end of `netease_smtc.log` for `NetEase SMTC session is visible.`.
3. Run `mods\启动网易云-开启SMTC.cmd` manually and restart the game.
4. Make sure NetEase's own volume slider is at 100%. Its slider is steep; 70% is already much quieter.
5. Make sure NetEase is not muted in the Windows volume mixer. While the station plays, the plugin lowers its session to -80 dB for capture and restores it when you leave.

If the game is started before NetEase, the plugin restarts NetEase after it appears and keeps enabling SMTC until Windows lists the session. The first time usually takes 10–20 seconds; do not click the station repeatedly. `netease_smtc.log` should show `enabled (1)` and `session is visible (1)`.

### Station does not play after switching stations or getting out

- Switching to another station and back: the log should show `via=tuned` or `ours=true`; if not, post the last 30 lines of `vi_radio.log`.
- Tuning on the headphones after getting out: the log should show `link: wheel lookup -> our station (on foot: counts; left_car=...)` followed by `a radio on foot was tuned to the station`.
- When the SMTC session drops, the log shows `网易云's SMTC session disappeared` and the helper call.

### Game audio is quiet but the radio is loud

Check the Windows output device's master volume first, then the game's `Settings → Audio` levels for Master / Music / SFX / Dialogue.

`volume_db` is relative to the game's own radio stations, not to gunshots or footsteps. Default is 0 dB. If the station is still much louder than game SFX, set it to `-3` or `-6`. The plugin only changes NetEase's own session volume; it does not change the game process volume.

### No album cover

Check the log:

- `art: no session thumbnail; asking NetEase for the cover of ...`: SMTC had no thumbnail; the API fallback is running.
- `art: cover from NetEase's API -> the wheel icon`: fallback succeeded.
- `covers: ... -> no picture` / `no matching song`: NetEase has no picture or the search missed.

Set `album_art_api = false` to disable the network lookup. Local files and delisted songs often have no public cover.

### Controller skipping does not work

The log should contain `pad: controller 1 connected`. If it does not, check the controller connection and any Steam Input / DS4Windows mapping. Skipping only works while this station is playing and the game window is in front.

## Building

Source lives in `asi/`, a Rust project. All addresses target game build 1.0.2.1 only.

```bash
cd asi
cargo build --release
```

The output is `asi/target/release/vi_radio.dll`; rename it to `vi_radio.asi`.

The published release is built with the `1.100.1-x86_64-pc-windows-gnu` toolchain and MinGW binutils (`dlltool.exe`, `as.exe`). The MSVC toolchain should also work with the corresponding environment.

## Known limitations

- Only GTA VI Xbox Series 1.0.2.1 + VODKA 0.9.x.
- NetEase's SMTC A/B gate may require the automatic or manual repair on first use.
- Cover fallback depends on NetEase's public API; if it changes, the wheel keeps the NetEase icon.
- Only the player's own car radio, apartment radio, headphones, and boombox are handled; ped and traffic radios stay quiet.
- Still an early release; report crashes or compatibility issues with the log.

## Credits and license

Based on [c4k3ss/GTA-VI-Spotify-Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio) **v0.3.4**, MIT License.

The upstream project provides the station clone, game hooks, audio capture/injection, and icon texture path. This repository replaces the desktop-player adapter (NetEase process/SMTC matching, Chinese station name, NetEase icon, keyboard/controller skipping, SMTC gate workaround with retry, cover API fallback, default gain, disabled auto-update) and adds the Chinese/English documentation.

NetEase Cloud Music is a trademark of NetEase, Inc. This project is not affiliated with NetEase. Game-related content remains the property of its respective owners.

See [LICENSE](LICENSE) and [CREDITS.md](CREDITS.md).
