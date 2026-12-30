# v0.0.2

GTA VI Xbox Series 1.0.2.1 / VODKA 0.9.x only.

## 中文

- 首次连接更快：helper 不再固定等 12 秒；网易云已经带 9222 调试端口在跑时直接复用，不再重启；会话稳定确认改为 4 秒；插件刷新 SMTC Manager 改为 3 秒。从选台到出声约 10–15 秒（之前 20–40 秒）。
- SMTC 会话中途消失会自动恢复：会话掉了会重新调用 helper 开启（会话出现过又掉了约 8 秒后重试，否则 24 秒重试，连续失败退避到 90 秒），不用重开游戏。
- 修复切到其他电台再切回网易云不播放：车辆电台调在本台且游戏正在播本台的 wave player 时即视为在播，不再依赖会抖动的 `radio_on` / emitter 标志。
- 修复下车戴耳机后用轮盘调本台不播放、不能切歌：轮盘「在车内」判定改用玩家车辆指针，不再被耳机也会点亮的 `radio_on` 标志误判。
- 新增 `wheel lookup -> our station (on foot: counts / in a vehicle: ignored; left_car=...)` 诊断日志。
- README 中英文功能说明扩充。

反馈请附 `vi_radio.log`。

## English

- Faster first connect: the helper no longer waits 12 s after starting NetEase, reuses a NetEase that already has debug port 9222 open instead of restarting it, confirms the session for 4 s, and the mod refreshes its SMTC manager every 3 s. Tuning in now takes about 10–15 s instead of 20–40 s.
- SMTC self-heal: when NetEase's SMTC session disappears mid-game, the helper is run again (about 8 s after the session was last seen, 24 s otherwise, backing off to 90 s after repeated failures); no game restart needed.
- Fixed switching to another station and back not playing when the game's radio-on flag is off: the station also counts as playing while the player's car radio is tuned to it and the game is running its wave players.
- Fixed the station not playing or skipping after getting out of a car and tuning it on the headphones: the radio-wheel "in a car" mark now comes from the player's vehicle pointer instead of the radio-on flag (which headphones also set).
- Added a `wheel lookup -> our station (on foot: counts / in a vehicle: ignored; left_car=...)` diagnostic log line.
- Expanded the feature overview in both READMEs.

Include `vi_radio.log` when reporting an issue.

## Requirements

- GTA VI Xbox Series build 1.0.2.1 (VODKA 0.9.x)
- Windows 11 x64
- NetEase Cloud Music desktop 3.x (Free or Premium)

## Credits

Based on [c4k3ss/GTA-VI-Spotify-Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio) v0.3.4, MIT License.
