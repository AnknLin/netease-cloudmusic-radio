# 网易云音乐电台播放器

把网易云音乐桌面版接入 GTA VI 的电台轮盘。选中「网易云音乐」后，游戏用自身的车载音响、公寓电台、耳机和手提音响播放网易云的歌，轮盘上显示歌名、歌手和专辑封面。

当前版本 **v0.0.1**。这是第一个公开版本，主要功能已经能正常使用，但可能还有小问题；遇到问题请带上 `vi_radio.log` 提 Issue。

[English README](README.en.md)

![网易云音乐电台图标](assets/icon.png)

## 功能

- 在 GTA VI 电台轮盘里新增「网易云音乐」，台标默认使用网易云图标。
- 播放/暂停跟随游戏电台：上车调到本台、公寓/耳机/手提音响调到本台时播放；下车、关电台、调到别的台后约 2 秒暂停桌面网易云。
- 路人和其他车辆的电台不会自动播放本台。
- 轮盘显示当前歌曲名和歌手；`album_art = true` 时台标显示当前专辑封面。
- 网易云的 Windows 媒体会话没给封面时，会用歌名和歌手查网易云公开接口补封面。
- 键盘 `[` 上一首、`]` 下一首（仅游戏窗口在前台）。
- 手柄按住十字键左（电台轮盘）+ B / Circle 下一首，X / Square 上一首。
- 游戏启动约 15 秒后，如果桌面网易云正在播放，自动暂停。
- 音量相对游戏自带电台可调，默认 0 dB，范围 -20 到 +10。
- 关闭了原项目的自动更新，避免把本插件替换回 Spotify 版。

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
2. 从 [Releases](https://github.com/AnknLin/netease-cloudmusic-radio/releases) 下载 `vi_radio-v0.0.1.zip`，或单独下载需要的文件。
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

插件内置了修复流程：检测到「网易云在跑，但没有 SMTC 会话」时，会调用 `netease_smtc.cmd`，关闭网易云、带本地调试端口重启，并调用网易云自己的 `player.setSMTCEnable(true)` 绕过灰度。大约 10 秒后电台自动接上。

相关配置：

```toml
auto_enable_smtc = true
```

不想让插件自动重启网易云就改成 `false`，每次玩之前手动运行 `启动网易云-开启SMTC.cmd`。

如果自动修复失败，先看 `mods\netease_smtc.log`，再手动运行一次 `启动网易云-开启SMTC.cmd`，然后重启游戏。

## 使用

1. 启动网易云，选好要听的歌或歌单。
2. 进游戏，上车后按住十字键左打开电台轮盘，选「网易云音乐」。
3. 第一次选中时如果没声，等约 10 秒让 SMTC 修复流程跑完；歌名出现后就有声音。
4. 下车、关电台或调到别的台，网易云会在约 2 秒内暂停。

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
2. 等 10–40 秒；还没声就看 `netease_smtc.log` 最后有没有 `NetEase SMTC session is visible.`。
3. 手动运行 `mods\启动网易云-开启SMTC.cmd`，再进游戏。
4. 确认网易云音量滑块在 100%。它自己的滑块比较陡，70% 已经小很多。
5. Windows 音量混合器里网易云不能是静音；插件播放时会把它压到 -80 dB 再捕获，调走后恢复。

如果先开游戏、后开网易云：插件会在检测到网易云进程后自动重启它并重复开启 SMTC，直到 Windows 里能看到会话。第一次可能要等 20–40 秒，期间不要反复点电台；`netease_smtc.log` 里会看到 `enabled (1)` 和 `session is visible (1)`。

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
- v0.0.1 是早期版本，崩溃或兼容性问题请附日志反馈。

## 来源与许可

本项目基于 [c4k3ss/GTA-VI-Spotify-Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio) **v0.3.4** 改造，原项目 MIT License。

原项目提供了电台克隆、游戏内 hook、音频捕获/注入、图标纹理等核心代码；本仓库替换了桌面播放器适配层（网易云进程/SMTC 识别、中文台名、网易云图标、键盘/手柄切歌、SMTC 灰度修复、封面接口兜底、默认音量、关闭自动更新），并补充了中文文档。

网易云音乐是网易公司的商标，本项目与网易官方无关。游戏相关内容版权归原权利人所有。

许可证见 [LICENSE](LICENSE)，来源和改动说明见 [CREDITS.md](CREDITS.md)。