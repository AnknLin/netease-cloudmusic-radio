# 网易云音乐电台播放器（GTA6 移植版 / VODKA）

把桌面网易云音乐变成 GTA6 电台轮盘里的一个真实频道：声音走游戏自己的车载音响、公寓电台、耳机和手提音响，轮盘上显示歌名、歌手和封面。

当前版本 **v0.0.2**，早期版本，可能还有小问题。

基于开源项目 **c4k3ss/GTA-VI-Spotify-Radio v0.3.4**（MIT）改造，把 Spotify 适配换成了网易云音乐桌面版。

## 文件

| 文件 | 作用 |
|---|---|
| `vi_radio.asi` | 插件本体（64 位 ASI/DLL） |
| `vi_radio.toml` | 设置（音量、封面、暂停规则、按键等） |
| `icon_rgba.bin` | 256×256 网易云图标（透明底 RGBA，覆盖内置图标） |
| `netease_smtc.cmd` | 插件自动调用的修复脚本：重启网易云并打开 SMTC |
| `enable_netease_smtc.ps1` | 上面脚本实际干活的 PowerShell（调用网易云内部接口） |
| `启动网易云-开启SMTC.cmd` | 手动版一键启动（和 `netease_smtc.cmd` 等价，带中文提示） |

前三个是插件本体；后三个是解决网易云 SMTC 灰度问题的工具，放在同一个 `mods` 目录即可。

## 功能

**电台与播放**

- 电台轮盘新增独立电台「网易云音乐」，台标默认网易云图标，不覆盖原版电台。
- 播放的是桌面网易云正在放的歌：桌面端切歌、暂停、换歌单，游戏里同步跟上。
- 车载电台、公寓电台、手提音响、步行戴耳机都能用轮盘调到本台播放。
- 切到其他电台再切回来、下车戴耳机再切回来，都会自动恢复播放。
- 下车、关电台、调到别的台后约 2 秒暂停桌面网易云；2 秒左右的缓冲（grace）让轮盘滑过本台不会来回暂停。
- 路人和其它车辆的电台不会自动播放本台（`world_radios = true` 可放开）。
- 选中本台时网易云没运行，轮盘标题提示「请打开网易云音乐」。
- 游戏启动约 15 秒后自动暂停正在播放的桌面网易云（`pause_on_start`）。

**混音与音量**

- 网易云声音走游戏自己的电台混音，车内音响、距离衰减和原版电台一致。
- 播放时把网易云自己会话音量压到 -80 dB 再捕获，离开后恢复，不会桌面+游戏两份声音。
- 下车后不再往车辆电台送音频，游戏电话、对话声音正常。
- `volume_db` 相对游戏自带电台可调，默认 0 dB，范围 -20 到 +10。

**轮盘显示与封面**

- 显示歌名和歌手。
- `album_art = true` 时台标显示当前专辑封面；SMTC 没缩略图时用歌名+歌手查网易云公开接口补图（`album_art_api`）。
- 查不到封面时保持网易云图标，不会显示错图。

**控制**

- 键盘 `[` 上一首、`]` 下一首（游戏窗口在前台）。
- Xbox 手柄：按住十字键左（电台轮盘）+ `B` 下一首 / `X` 上一首。
- DualSense / DualShock 4：按住十字键左 + `Circle` 下一首 / `Square` 上一首。
- 只在本台播放时生效，别的电台不会误触。

**SMTC 自动修复**

- 网易云在跑但没有 SMTC 会话时，自动带 9222 调试端口重启网易云并调用 `player.setSMTCEnable(true)` 绕过灰度，约 10–15 秒接上；已经开着调试端口的网易云直接复用，不再重启。
- 会话中途掉了会自动重新调用 helper 恢复（8 秒/24 秒重试，连续失败退避 90 秒），不用重开游戏。

## 安装

1. 关闭游戏。
2. 把上面所有文件复制到 VODKA 的 `mods` 文件夹，也就是和 `vodka.exe`、`MenyooDX12.dll` 同级：
   `...\VODKA\mods\`
3. 打开 `vodka-launcher.exe` → **Mods（模组）**，确认 `vi_radio.asi` 已启用；新文件在当前配置里默认启用。
4. 进游戏，上车打开电台轮盘，选「网易云音乐」。

## 网易云 SMTC 的问题（重要）

插件通过 **Windows SMTC（系统媒体控制）** 读取网易云的播放状态、歌名、歌手和封面，并控制播放/暂停/切歌。

网易云 3.1.41 把 SMTC 放在灰度实验里（`PH-PC-SMTC` / `PH-PC-newSMTCoff`）。部分账号即使设置里显示 SMTC 已开，也**不会注册系统媒体会话**，表现就是：轮盘有「网易云音乐」、也能选中，但按 A 没有声音、没有歌名。日志里会写：

```
link: ours=true radio_on=true netease=not running
link: 网易云音乐正在运行，但还没有出现在 Windows 媒体控制（SMTC）里
```

插件已经内置自动修复：检测到「网易云在跑但没有 SMTC 会话」时，会调用 `netease_smtc.cmd`，关掉网易云、带本地调试端口重启，并调用网易云自己的 `player.setSMTCEnable(true)` 绕过灰度。整个过程约 10 秒，之后电台自动接上。默认开启，对应 `vi_radio.toml`：

```toml
auto_enable_smtc = true
```

不想让插件重启网易云就改成 `false`，然后每次玩之前手动运行 `启动网易云-开启SMTC.cmd`。

验证 SMTC 是否真的开了：按一下键盘媒体键（播放/暂停），Windows 通知中心应出现网易云的媒体卡片；或者看 `netease_smtc.log` 最后的 `NetEase SMTC enabled.`。

## 行为

- 轮盘名称「网易云音乐」，图标是网易云；`album_art = true` 时显示当前歌曲封面。
- 如果选中本台时网易云没有运行，轮盘标题会提示「请打开网易云音乐」。
- 下车后不再接管车辆电台的音频，游戏电话、对话等声音正常播放。
- 音量相对游戏电台可调，默认 **0 dB**（`volume_db = 0`，范围 -20 到 +10）。
- **下车、关电台、调到别的台**：桌面网易云在约 2 秒内暂停；切回本台自动继续。
- **公寓电台、耳机、手提音响**：用轮盘手动调到「网易云音乐」后正常播放；调走或关掉后暂停。
- **路人 / 其他车辆**：不会自动播放（`world_radios = false`）。
- **游戏启动约 15 秒**：如果桌面网易云正在播放，自动暂停。
- **键盘 `[` 上一首，`]` 下一首**（游戏窗口在前台时）。
- 手柄：按住十字键左（电台轮盘）+ `B` 下一首 / `X` 上一首。

## 专辑封面（轮盘台标）

`album_art = true` 时，电台轮盘里「网易云音乐」的台标会变成当前歌曲的专辑封面，打开轮盘就能看到；切歌后自动换。

网易云的 Windows 媒体会话经常不给缩略图（`thumb=False`，尤其是一些上传/冷门歌曲），所以插件加了一层兜底：

1. 先读 Windows SMTC 的缩略图；
2. 没有缩略图时，用歌名 + 歌手查网易云公开搜索接口，再取歌曲详情里的 `album.picUrl`；
3. 下载并裁成 256×256，作为轮盘台标。

这个过程只发送歌名/歌手，不登录、不带 Cookie；封面只缓存于内存。默认开启，对应：

```toml
album_art = true
album_art_api = true
```

- 不需要联网查封面：把 `album_art_api` 改成 `false`，只使用 SMTC 缩略图；没有就显示网易云图标。
- 完全不要封面：`album_art = false`。
- 查不到（本地歌曲、网易云下架、网络不通）时保持网易云图标，不会显示错图；如果搜索到的版本不对，可以在日志里看到 `covers: ... -> ...`。

## 常见问题

**轮盘里没有「网易云音乐」**
看 `mods\vi_radio.log`：正常会有 `vi_radio loaded`、`game image ... code of build 1.0.2.1`、`step 2 done`。没有加载日志说明 VODKA 没启用这个 ASI，或游戏版本不是 1.0.2.1。

**有电台但没声音 / 没歌名**
1. 先看 `mods\vi_radio.log` 有没有 `link: 网易云没有 SMTC 会话，已调用 netease_smtc.cmd...`。有的话等 10–20 秒；还没声就看 `mods\netease_smtc.log` 最后有没有 `NetEase SMTC session is visible.`。
2. 手动运行一次 `mods\启动网易云-开启SMTC.cmd`，再进游戏。
3. 确认网易云音量滑块拉到 100%（它自己的滑块很陡，70% 已经小很多）。
4. Windows 音量混合器里网易云被静音：插件播放时会把它压到 -80 dB 再捕获，调走后恢复；如果游戏崩溃残留，重启游戏会自动恢复。

如果先开游戏、后开网易云，插件会在检测到网易云进程后自动重启它并重复开启 SMTC，直到 Windows 里能看到会话；第一次通常等 10–20 秒，期间不要反复点电台。

**切台回来 / 下车戴耳机不播放**
切到别的台再切回来、或下车戴耳机用轮盘调回本台，都应自动恢复播放；日志里会有 `via=tuned` 或 `wheel lookup -> our station (on foot: counts...)`。如果还不行，把 `vi_radio.log` 最后 30 行发出来。

**声音比游戏电台小 / 大**
`vi_radio.toml` 的 `volume_db` 默认 0，范围 -20 到 +10；觉得电台比游戏音效响就调到 -3 或 -6，觉得小就调到 +2 或 +3。它只改网易云电台，不改游戏音效。

**封面不显示**
先看 `mods\vi_radio.log`：
- `art: no session thumbnail; asking NetEase for the cover of ...`：SMTC 没缩略图，正在走网易云接口兜底；
- `art: cover from NetEase's API -> the wheel icon`：兜底成功；
- `covers: ... -> no picture` / `no matching song`：网易云也没有这张图或没搜到，轮盘保持网易云图标。

如果不想让插件联网查封面，把 `vi_radio.toml` 的 `album_art_api` 改成 `false`。本地歌曲、网易云下架的歌通常没有公开封面。

**卸载**
删除 `vi_radio.asi`、`vi_radio.toml`、`icon_rgba.bin`，以及运行后生成的 `vi_radio*.txt`/`vi_radio.log`、`netease_smtc.log`。`netease_smtc.cmd` / `enable_netease_smtc.ps1` 可留着，也可以一起删。

## 兼容性

- GTA VI Xbox Series 构建 **1.0.2.1**（VODKA 0.9.x 整合包）。
- Windows 11；Windows 10 未测试（进程音频捕获需要较新的 Windows）。
- 网易云音乐桌面版 3.x（`cloudmusic.exe`），Free/Premium 均可。

## 来源与许可

改造自 [c4k3ss/GTA-VI-Spotify-Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio) v0.3.4，MIT License。原项目所有逆向、注入、音频捕获代码版权归原作者；本改造只替换了桌面播放器适配层（进程名、SMTC 会话识别、显示文案、图标、暂停规则、键盘切歌），并关闭了指向原项目的自动更新。
