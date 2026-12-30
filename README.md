# 网易云音乐电台播放器

把网易云音乐桌面版接入 GTA VI 的电台轮盘。选中「网易云音乐」后，游戏用自身的车载音响、公寓电台、耳机和手提音响播放网易云的歌，轮盘上显示歌名、歌手和专辑封面。

当前版本 **v0.0.2**。主要功能已经可用，但仍是早期版本，可能还有小问题；遇到问题请带上 `vi_radio.log` 提 Issue。

[English README](README.en.md)

![网易云音乐电台图标](assets/icon.png)

## 功能

### 电台与播放

- 在 GTA VI 电台轮盘里新增一个独立的 **「网易云音乐」** 电台，台标默认是网易云图标，不会覆盖任何原版电台。
- 播放的是电脑上**网易云音乐桌面版正在放的歌**：在桌面端切歌、暂停、换歌单，游戏里的电台同步跟上，不需要在游戏里再选歌。
- 车载电台、公寓电台、手提音响，以及步行时戴耳机用轮盘调到本台都会播放，跟原版电台的调台方式一致。
- **切到其他电台再切回来**、**下车后戴上耳机再切回来**都会自动恢复播放，不会卡死。
- 下车、关电台或调到别的台后约 2 秒自动暂停桌面网易云；期间有 2 秒左右的缓冲（grace），轮盘快速滑过本台不会来回暂停和恢复。
- 路人和其它车辆的电台不会自动播放本台（`world_radios = true` 可放开）。
- 没打开网易云音乐时，轮盘标题会显示「请打开网易云音乐」；打开后自动接上。
- 游戏启动约 15 秒后，如果桌面网易云正在播放，会自动暂停它（`pause_on_start`）。

### 混音与音量

- 网易云的声音走游戏自己的电台混音：车内音响、距离衰减和原版电台一致，不再单独从桌面外放。
- 播放时把网易云自己的会话音量压到 -80 dB 再喂进游戏，离开后恢复原音量，不会有桌面和游戏两份声音。
- 下车后不再往车辆电台送音频，游戏电话、对话等声音正常播放，不会被电台盖掉。
- 音量相对游戏自带电台可调：`volume_db`，默认 `0` dB，范围 -20 到 +10。

### 轮盘显示与封面

- 轮盘上显示当前歌曲名和歌手。
- `album_art = true` 时，台标显示当前专辑封面；SMTC 没给缩略图时用歌名 + 歌手查网易云公开接口补封面（`album_art_api`）。
- 查不到封面或关闭兜底时保持网易云图标，不会显示错图。

### 控制

- 键盘：`[` 上一首，`]` 下一首（仅游戏窗口在前台）。
- Xbox 手柄：按住十字键左（电台轮盘）+ `B` 下一首，`X` 上一首。
- DualSense / DualShock 4：按住十字键左 + `Circle` 下一首，`Square` 上一首。
- 切歌只在本台正在播放时生效，别的电台不会误触。

### SMTC 自动修复

- 网易云 3.1.41 的 SMTC 受灰度实验控制。插件检测到「网易云在跑，但没有 SMTC 会话」时，会自动带上调试端口重启网易云并调用 `player.setSMTCEnable(true)` 绕过灰度，约 10–15 秒后电台自动接上；已经开着调试端口的网易云会直接复用，不再重启。
- 会话中途掉了（网易云自己注销了 SMTC）会自动重试恢复，不需要重开游戏。
- 完整流程和手动开关见下面「[网易云 SMTC](#网易云-smtc)」。

### 其它

- 关闭了原项目的自动更新，避免把本插件替换回 Spotify 版。
- 运行日志写到 `mods\vi_radio.log`，选台、播放、暂停、封面等关键状态都有记录，方便排查。

## 环境

| 项目 | 要求 |
|---|---|
| 游戏 | GTA VI Xbox Series 构建 **1.0.2.1**（VODKA 0.9.x 整合包） |
| 启动器 | VODKA，`mods` 目录可用 |
| 系统 | Windows 11 x64；Windows 10 未测试 |
| 播放器 | 网易云音乐桌面版 3.x（`cloudmusic.exe`），Free/Premium 均可 |
| 网络 | 仅封面兜底和 SMTC 修复脚本需要；不登录、不上传数据 |

只支持这个游戏构建。游戏或 VODKA 升级后，插件里的函数地址可能失效，需要重新适配。

## 安装

1. 关闭游戏。
2. 从 [Releases](https://github.com/AnknLin/netease-cloudmusic-radio/releases) 下载 `vi_radio-v0.0.2.zip`，或单独下载需要的文件。
3. 把下面这些文件放到 VODKA 的 `mods` 目录，也就是和 `vodka.exe`、`MenyooDX12.dll` 同级：

   ```
   vi_radio.asi
   vi_radio.toml
   icon_rgba.bin
   netease_smtc.cmd
   enable_netease_smtc.ps1
   启动网易云-开启SMTC.cmd
   ```

   `vi_radio.asi` 必须放；其余是配置、图标和网易云 SMTC 修复脚本，建议一起放。

4. 打开 `vodka-launcher.exe` → **Mods**，确认 `vi_radio.asi` 已启用。
5. 启动游戏，进世界后上车，打开电台轮盘，选「网易云音乐」。

不要把这个 ASI 放进游戏根目录；VODKA 只从 `mods` 加载。

## 网易云 SMTC

插件通过 Windows SMTC（系统媒体控制）读取网易云的播放状态、歌名、歌手和封面，并控制播放/暂停/切歌。

网易云 3.1.41 把 SMTC 放在灰度实验里（`PH-PC-SMTC` / `PH-PC-newSMTCoff`）。部分账号即使设置里显示已开启，也不会注册系统媒体会话，表现是：轮盘有「网易云音乐」、也能选中，但按 A 没有声音、没有歌名。

插件内置了修复流程：检测到「网易云在跑，但没有 SMTC 会话」时，会调用 `netease_smtc.cmd`，关闭网易云、带本地调试端口重启，并调用网易云自己的 `player.setSMTCEnable(true)` 绕过灰度。网易云已经带调试端口在跑时直接复用，不再重启。大约 10 秒后电台自动接上。如果会话之后又掉了，插件会自动再调一次 helper 恢复。

相关配置：

```toml
auto_enable_smtc = true
```

不想让插件自动重启网易云就改成 `false`，每次玩之前手动运行 `启动网易云-开启SMTC.cmd`。

也可以在网易云自己的设置里手动打开：**设置 → 系统 → 开启SMTC（开启后播放信息同步到系统菜单栏及壁纸等第三方软件）**，改完彻底退出并重启网易云。部分账号被灰度分到不显示这个开关，那就用上面的脚本。

如果自动修复失败，先看 `mods\netease_smtc.log`，再手动运行一次 `启动网易云-开启SMTC.cmd`，然后重启游戏。

## 使用

1. 启动网易云，选好要听的歌或歌单。
2. 进游戏，上车后按住十字键左打开电台轮盘，选「网易云音乐」。
3. 第一次选中时如果没声，等约 10 秒让 SMTC 修复流程跑完；歌名出现后就有声音。
4. 下车、关电台或调到别的台，网易云会在约 2 秒内暂停；切回本台会自动继续。
5. 下车后想继续听：戴上耳机，用轮盘重新调到「网易云音乐」。

### 切歌

| 输入 | 操作 |
|---|---|
| 键盘 | `[` 上一首，`]` 下一首 |
| Xbox 手柄 | 按住十字键左 + B 下一首，X 上一首 |
| DualSense / DualShock | 按住十字键左 + Circle 下一首，Square 上一首 |

手柄切歌只在本台正在播放时生效；调到别的台或关掉电台不会切歌。`controller_skip = false` 可关闭手柄切歌，`keyboard_skip = false` 可关闭键盘切歌。

## 配置

配置文件是 `mods\vi_radio.toml`，改完重启游戏生效。

| 键 | 默认 | 说明 |
|---|---|---|
| `volume_db` | `0` | 相对游戏自带电台的音量，范围 -20 到 +10；觉得电台比游戏音效响就调低 |
| `album_art` | `true` | 轮盘台标显示当前歌曲封面 |
| `album_art_api` | `true` | SMTC 没缩略图时，用歌名/歌手查网易云公开接口补封面 |
| `world_radios` | `false` | 路人和其他车辆的电台不自动播放本台 |
| `continuous_playback` | `false` | `false`：下车/切台后暂停桌面网易云 |
| `pause_on_start` | `true` | 游戏启动约 15 秒后暂停正在播放的桌面网易云 |
| `pause_on_start_delay_secs` | `15` | 上面的等待秒数 |
| `auto_enable_smtc` | `true` | 检测到网易云没有 SMTC 会话时自动重启并打开 |
| `controller_skip` | `true` | 手柄切歌 |
| `keyboard_skip` | `true` | 键盘 `[` / `]` 切歌 |
| `auto_update` | `off` | 保持关闭；本项目不提供原项目的 Spotify 更新 |

## 排错

先看 `mods\vi_radio.log`。正常加载会有：

```
vi_radio loaded from ...
game image ... code of build 1.0.2.1 (18/18 sites)
custom station inserted at wheel slot ...
icon: texture ... the wheel shows it
```

### 轮盘里没有「网易云音乐」

- VODKA 的 Mods 页面里没有启用 `vi_radio.asi`。
- 游戏不是 1.0.2.1，或 VODKA 升级后地址不匹配；日志里会写 `unsupported game build` 或签名站点不足。
- ASI 放错目录，或者和另一个 `vi_radio.dll` 冲突。一个游戏进程只允许一个活动副本。

### 有电台但没声音 / 没歌名

1. 看 `vi_radio.log` 有没有 `link: 网易云没有 SMTC 会话，已调用 netease_smtc.cmd...`。
2. 等 10–20 秒；还没声就看 `netease_smtc.log` 最后有没有 `NetEase SMTC session is visible.`。
3. 手动运行 `mods\启动网易云-开启SMTC.cmd`，再进游戏。
4. 确认网易云音量滑块在 100%。它自己的滑块比较陡，70% 已经小很多。
5. Windows 音量混合器里网易云不能是静音；插件播放时会把它压到 -80 dB 再捕获，调走后恢复。

如果先开游戏、后开网易云：插件会在检测到网易云进程后自动重启它并重复开启 SMTC，直到 Windows 里能看到会话。第一次通常等 10–20 秒，期间不要反复点电台；`netease_smtc.log` 里会看到 `enabled (1)` 和 `session is visible (1)`。

### 切台/下车后不播放

- 切到别的电台再切回本台不播放：日志应出现 `via=tuned` 或 `ours=true`；若没有，把 `vi_radio.log` 最后 30 行发出来。
- 下车戴耳机用轮盘调本台不播放/不能切歌：日志里应有 `link: wheel lookup -> our station (on foot: counts; left_car=...)`，跟随的应是 `a radio on foot was tuned to the station`。
- 会话掉线时日志会出现 `网易云's SMTC session disappeared` 和重新调用 helper 的记录。

### 游戏声音小、电台声音正常

先看 Windows 输出设备的主音量，再看游戏内 `Settings → Audio` 的 Master / Music / SFX / Dialogue。

`volume_db` 是相对游戏自带电台的增益，不是相对枪声/脚步。默认 0 dB；如果电台还是明显比游戏音效响，把它改成 `-3` 或 `-6`。插件只改网易云自己的会话音量，不会改游戏进程的音量。

### 封面不显示

看日志：

- `art: no session thumbnail; asking NetEase for the cover of ...`：SMTC 没缩略图，正在走接口兜底。
- `art: cover from NetEase's API -> the wheel icon`：兜底成功。
- `covers: ... -> no picture` / `no matching song`：网易云也没有这张图，或没搜到。

不想联网查封面就把 `album_art_api = false`。本地歌曲、下架歌曲通常没有公开封面。

### 手柄不切歌

日志里应有 `pad: controller 1 connected`。没有的话检查手柄连接和 Steam Input / DS4Windows 之类的映射。切歌只在本台播放时生效，且游戏窗口必须在前台。

## 构建

源码在 `asi/`，Rust 项目。游戏构建是 1.0.2.1，代码里的地址只对这一个版本有效。

```bash
cd asi
cargo build --release
```

产物是 `asi/target/release/vi_radio.dll`，改名为 `vi_radio.asi` 使用。

本仓库的 Release 使用 `1.100.1-x86_64-pc-windows-gnu` 工具链构建，需要 MinGW binutils（`dlltool.exe`、`as.exe`）。用 MSVC 工具链也能编译，但需要对应环境。

## 已知限制

- 只适配 GTA VI Xbox Series 1.0.2.1 + VODKA 0.9.x；其他版本不要直接套用。
- 网易云 SMTC 受灰度影响，首次使用可能需要自动/手动修复。
- 封面兜底依赖网易云公开接口；搜不到或接口变动时保持网易云图标。
- 只处理玩家手动调到本台的车载/公寓/耳机/手提音响；路人和其它车辆不自动播放。
- 仍是早期版本，崩溃或兼容性问题请附日志反馈。

## 来源与许可

本项目基于 [c4k3ss/GTA-VI-Spotify-Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio) **v0.3.4** 改造，原项目 MIT License。

原项目提供了电台克隆、游戏内 hook、音频捕获/注入、图标纹理等核心代码；本仓库替换了桌面播放器适配层（网易云进程/SMTC 识别、中文台名、网易云图标、键盘/手柄切歌、SMTC 灰度修复与自愈、封面接口兜底、默认音量、关闭自动更新），并补充了中文文档。

网易云音乐是网易公司的商标，本项目与网易官方无关。游戏相关内容版权归原权利人所有。

许可证见 [LICENSE](LICENSE)，来源和改动说明见 [CREDITS.md](CREDITS.md)。
