# 自动进入比赛：可用的键盘控制序列

> 目的：不要再重新发明一次自动进比赛脚本。本页记录**实测能进入 HILLS /
> Celtic Ruins 起跑格**的路径、来源与限制。

## 脚本

[`tools/memory_recon/auto_race.py`](../tools/memory_recon/auto_race.py)

它做三件事：

1. 按 PID 找 `Need for Speed` 窗口，用 `AttachThreadInput + SetForegroundWindow`
   把游戏置前（DirectInput 只读前台输入）；
2. 用历史可用序列发送 **Win32 `keybd_event` 虚拟键**（不是 SendInput scancode；
   也不是 `NFS4_AUTORACE` 的线程——那个会崩）；
3. 等比赛加载完，写 `--trigger` 指定的文件，让 instrumented driver 保存
   `NFS4MEMJ` 内存快照和同帧 live PNG。

## 等主菜单就绪再启动（Round 665）

`auto_race.py` 是 open-loop 的：它在自己的 `t0` 之后按固定时间表发键，不看游戏状态。
所以**调用方必须在游戏真正到主菜单之后才启动它**。窗口刚出现、还在放 intro FMV /
attract demo 时启动，18 个键会全部丢在 demo 里（Round 664 attempt 1/3/4 的根因：
副本 `nfs4.ini` 是 `NoMovies=0`，launch+4.5 s 发键；R601 baseline 的副本是
`NoMovies=1`，同一命令 `tick 7` 出现在 launch+22.84 s，R505 也是 ~22.4 s）。

[`tools/memory_recon/menu_ready_launcher.py`](../tools/memory_recon/menu_ready_launcher.py)
只做“等主菜单 + 调老脚本”，不发任何键：

```bash
python tools/memory_recon/menu_ready_launcher.py --pid <pid> --trigger <file> \
  --menu-settle 0.3 --race-load 30 --snapshot-timeout 0.2
```

它在只读 dword 上等下面这个联合谓词连续成立 0.25 s 再调用 `auto_race.py`（命令行与
R505/R601 完全相同）：

```text
0x729284==0, 0x853B5C==0, 0x8ADA84!=0, 0x8ADBF4==0, 0<=0x8ADC00<=9,
0x8ADBFC>0, 0x9E6D54>0, 0x726C20==0 (无 dialog), 0x8287C0==8
```

`0x8ADA84` 由 `sub_492E50`（建菜单）写到非 0，`0x8ADC00` 是主菜单当前高亮项（循环
0..9），`0x8ADBFC/0x9E6D54` 是菜单动画计数；加载/attract 时它们都是 0（R594
`attempt3_early_loading_abort` 的加载样本 8ADA84=0/8ADC00=0；R664 demo 全 0）。
该谓词在 R601 baseline 成功 run 的第一个键之前连续 32 个样本为真、加载样本为假，
离线回归在 `tools/memory_recon/test_menu_ready_predicate.py`。采集脚本仍应在**全新
副本 + `NoMovies=1`** 上启动，并用该 launcher 替换任何“launch+4.5 s 直接起
auto_race”的固定计时。

## 精确序列

18 个键，相对第一个 Down 的时间（秒）：

| t | 键 | VK |
|---:|---|---|
| 0.00 | Down | `0x28` |
| 0.44 | Left | `0x26` |
| 0.62 | Left | `0x26` |
| 0.80 | Left | `0x26` |
| 1.37 | Left | `0x26` |
| 2.48 | Enter | `0x0D` |
| 3.59 | Enter | `0x0D` |
| 5.76 | Down | `0x28` |
| 5.95 | Down | `0x28` |
| 6.12 | Down | `0x28` |
| 6.29 | Down | `0x28` |
| 6.47 | Down | `0x28` |
| 6.64 | Down | `0x28` |
| 6.81 | Down | `0x28` |
| 6.98 | Down | `0x28` |
| 7.16 | Down | `0x28` |
| 7.59 | Down | `0x28` |
| 8.94 | Enter | `0x0D` |

即：

```text
Down, Left×4, Enter×2, Down×10, Enter
```

每个键 `keybd_event(vk, 0, 0/2, 0)`，按住 50 ms。

## 历史证据

- 2026-12-16 之前的工作脚本在
  `C:\Users\River\AppData\Local\Temp\replay.py`；
- 全局键盘记录器 `build/tools/keyrec.py` / `keypoll.py` 的完整日志在
  `build/keylog.txt`（按 `foreground` 与窗口标题过滤 `Need For Speed 4:
  High Stakes`，可看到同一 18 键模板反复出现）；
- 2026-12-18 用上面脚本从全新启动的 `build/game_test/nfs4.exe` 实测到
  HILLS 起跑格，快照 `build/recon/journals/raceauto.mfs` 成功（有
  `.done` 与 `.live.png`）。

## 启动与触发（与内存回放配套）

测试副本（`build/game_test`，`NoMovies=1`，使用项目自己的 32 位
`drivers/vulkan/vulkana.dll`）启动时带：

```text
NFS4_MEMORY_SNAPSHOT=D:\GitHub\nfs4\build\recon\journals\raceauto.mfs
```

然后在菜单出现（约 5 秒后）执行：

```bash
python tools/memory_recon/auto_race.py \
  --pid <nfs4-pid> \
  --trigger build/recon/journals/raceauto.mfs.trigger \
  --menu-settle 5 --race-load 15
```

`auto_race.py` 会自己等待 `.done`。之后：

```bash
target/release/memory_replay.exe \
  build/recon/journals/raceauto.mfs \
  --out build/recon/journals/raceauto.replay.png
python tools/memory_recon/compare_replay.py \
  build/recon/journals/raceauto.mfs.live.png \
  build/recon/journals/raceauto.replay.png
```

## 易错点（踩过的坑）

- **不要**用 `SendInput` + `KEYEVENTF_SCANCODE` 代替 `keybd_event`。同样的
  `Down, Left×4, Enter×2, Down×10, Enter` 时间表，实测只到 Opponent Car
  普通菜单页，不是比赛。
- **不要**用 `NFS4_AUTORACE=1`：测试副本会 `ACCESS_VIOLATION` 崩溃。
- 输入前必须把游戏置前（AttachThreadInput 方案见脚本）。游戏不在前台时
  DirectInput 不消费键。
- **不要在 attract/demo 时发键**；先用 `menu_ready_launcher.py` 等主菜单谓词
  （见上）。`--menu-settle` 只是主菜单已经就绪后的额外稳定时间，不能替代该等待。
- 这个序列以**全新启动、默认存档/菜单焦点**为前提。若存档焦点或菜单页变了，
  先看 `build/keylog.txt` 里对应会话的键序，或重新人工走一遍并用
  `tools/memory_recon/auto_race.py` 的 SendInput 形式录制。
- 脚本只负责“进比赛 + 触发快照”，不修改 `E:\NFS4`，也不读取任何抓帧文件。
