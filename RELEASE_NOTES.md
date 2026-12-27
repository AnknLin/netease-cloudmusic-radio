# v0.0.1

First public release. GTA VI Xbox Series 1.0.2.1 / VODKA 0.9.x only.

## 中文

- 网易云音乐作为真实电台加入 GTA VI 电台轮盘。
- 车载音响、公寓电台、耳机、手提音响跟随电台播放；下车/切台/关电台后约 2 秒暂停桌面网易云。
- 轮盘显示歌名、歌手和专辑封面；SMTC 没有缩略图时使用网易云公开接口补封面。
- 键盘 `[` / `]` 切歌；Xbox 按住十字键左 + B / X，DualSense 按住十字键左 + Circle / Square。
- 内置网易云 SMTC 灰度修复脚本。
- 音量增益默认 0 dB，可在 `vi_radio.toml` 调整。
- 修复：先开游戏、后开网易云时，SMTC 第一次调用可能未注册成功；现在会重复开启并检查 Windows 会话，最多等待约 45 秒。

这是早期版本，可能还有小问题。反馈请附 `vi_radio.log`。

## English

- NetEase Cloud Music as a real station on the GTA VI radio wheel.
- Follows the car radio, apartment radio, headphones, and boombox; pauses the desktop player about 2 seconds after leaving the station, switching away, or turning the radio off.
- Title, artist, and album cover on the wheel; falls back to NetEase's public API when SMTC has no thumbnail.
- Keyboard `[` / `]`; Xbox hold D-pad Left + B / X; DualSense hold D-pad Left + Circle / Square.
- Built-in workaround for NetEase's SMTC A/B gate.
- Default gain 0 dB, configurable in `vi_radio.toml`.
- Fixed: when the game is started before NetEase, the first SMTC call could return before the session was registered. The helper now retries and checks Windows' session list for up to about 45 seconds.

Early release; expect a few rough edges. Include `vi_radio.log` when reporting an issue.

## Requirements

- GTA VI Xbox Series build 1.0.2.1 (VODKA 0.9.x)
- Windows 11 x64
- NetEase Cloud Music desktop 3.x

## Credits

Based on [c4k3ss/GTA-VI-Spotify-Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio) v0.3.4, MIT License.