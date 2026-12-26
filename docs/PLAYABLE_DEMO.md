# 可玩 Demo：从片头到发车（`--demo`）

> 状态：**可玩里程碑（2026-12-26）**。**用户实机手动试玩确认：`--demo` 能从标题卡走进赛道。**
> 自动帧脚本走查覆盖 标题卡 → 主菜单 → 比赛类型 → 单场比赛设置 → 车辆展示 → 赛道
> 幻灯片 → 读盘卡 → 发车格倒计时 → GO → 比赛 → 成绩页 → 再来一局/
> 改设置/回主菜单。它使用玩家自有 `E:\NFS4` 数据，不发布任何游戏数据。
> 这不是“完整生涯/网络/回放”的完成声明，边界见下文。里程碑 tag：`playable-demo-2026-12-26`。

## 运行

```bash
cargo build -p nfs4
./target/debug/nfs4.exe --game E:/NFS4 --demo
```

（在 workspace 根用 `cargo run` 需要 `-p nfs4`：`cargo run --release -p nfs4 -- --game E:/NFS4 --demo`；
workspace 里有多个二进制。也可以直接跑构建产物：`./target/release/nfs4.exe --game E:/NFS4 --demo`。）

- **键盘**：`↑/↓/←/→` 选择/切换，`Enter`（或空格）确认，`Esc` 返回 / 暂停。
  比赛中 `W` 油门、`S` 刹车/倒车、`A/D` 转向、`F11` 全屏、`Esc` 暂停。
- `--demo` 需要可解析到的 NFS4 安装（`--game <dir>`，或内置自动探测 `E:/NFS4` 等）；都找不到时会明确报错。
- `--demo` 与 `--selftest` 互斥；`--demo-script` 必须配合 `--demo`；`--track/--car/--no-car/--drive/--car-view/--replay/--menu` 在 Demo 下被忽略并打 warning（车/赛道在菜单里选）。
- 默认 `nfs4.yaml` 现在打开 SDL3 音频（引擎/打滑/撞击）并循环 `MENU1.ASF`；
  没有可用音频设备时只是 warning，不影响流程。

### 实机手动确认（2026-12-26）

用户在自己的 Windows 11 + RTX 4090 机器上手动运行 `nfs4 --demo`，确认能从标题卡经菜单
进入赛道。本次手动确认到「进赛道」为止；自动帧脚本另覆盖到成绩页与再来一局（见下）。

### 自动走查（帧脚本）

```bash
# 固定 1/60 s/帧的自动运行：标题→主菜单→单场比赛→选车→选赛道→RACE。
NAV="70:enter,80:enter,90:enter,100:enter,110:right,120:enter,130:down,140:enter,150:right,160:enter,170:down,180:down,190:right,200:down,210:enter"
./target/debug/nfs4.exe --game E:/NFS4 --demo --demo-script "$NAV" --frames 300 \
  --screenshot build/demo/grid.png --state-json build/demo/grid.json
```

`--demo-script` 是 `帧:动作` 的逗号分隔列表：`enter esc up down left right space`；
`+w/-w`（以及 `+a/-a`、`+d/-d`、`+s/-s`、`+shift/-shift`）按下/松开驾驶键；
`finish` 是**诊断用**动作，把当前计时折算成圈速并结束比赛，用于验证成绩页和
后续按钮（不出现在无脚本运行中）。凡是带 `--frames` / `--screenshot` 的自动
运行，Demo 都以固定 `1/60 s` 每帧推进（标题淡入、计时和脚本时序因此可复现）；
手动运行仍用 `sync.mode` 配置的节拍。

`--state-json` 写出与主程序相同的 `HudRaceView`。例如上面的 1920×1080 走查在
第 300 帧时应看到 `countdown_s≈6.53`、`speed_kmh=0`；把 `+w` 放到发车之后
（实测脚本：`…,210:enter,680:+w,1200:-w`，`--frames 1500`）得到
`countdown_s=0.0`、`speed_kmh≈44.96`、`time_s≈13.47`、`lap=1/2`，并且日志里有
`race start` —— 说明倒计时结束后玩家输入能真正驱动车辆。

`scripts/demo_walkthrough.sh` 会重生成 `docs/images/demo/` 下的全部截图。

## 流程与原版证据

| 步骤 | 实装内容 | 原版依据 | 置信度 |
|---|---|---|---|
| 标题/片头 | `TITLE_<LANG>.QFS` 的 `back` 640×480 图，淡入，`PRESS ANY KEY`；任意键进入主菜单 | 该图来自原版 FEART；原版开机是 EA logo + `NFSTITLE.MAD` 等 FMV（**未解码**） | 视觉资产 VERIFIED；片头顺序 PARTIAL |
| 主菜单 | 标题 + 8 行：`Single Player Arcade`(可用)、`Split Screen Arcade`、`Career Play`、`Connect Players`、`Load`、`Credits`、`Options`（以上提示未包含）、`Exit Game` | `DATA/MENUS/SETUP.MNU`：`B01 nextmenu=main`、`B02 nextmenu=mainsplt`、`SETUP_CIRCUITRACING→mainCR`、`SETUP_CONNECTPLAYERS→connect`、`SETUP_LOADBUTTON→loadsave`、`B00→credits`、`options`、`exitprogram escape`；文字取自 `TEXT.ENG`（kEnum374/373/439/1064/1066/1174/1118/1119） | 标签与 nextmenu VERIFIED；可用分支为 Demo 子集 |
| 比赛类型对话框 | `Select race type:`：`Single Race`(可用)、`Hot Pursuit`、`Knockout`、`Tournament`、`Cancel` | 内存对话框 dump（`sub_49F990` 观测）：标题与 5 个标签 | VERIFIED（标签）；其余分支未实现 |
| 单场比赛设置 | `Player Car`、`Location`、`Laps`、`Difficulty Level`、`RACE`、`Back`；左右改值，Enter 打开车/赛道或发车 | `DATA/MENUS/MAIN.MNU`：`Difficulty Level`、`Player Car`→`car1`、`Location`→`location`、`racenow`；`racenow` 的消费见 `sub_499910`/`sub_490340` | 行标签 VERIFIED；**只实现单场比赛子集**（对手车/辅助/玩家名/车色等未做） |
| 车辆选择 | 22 辆，零售 `cars` 列表顺序；6 张 `SL<dir>01..06.QFS` 幻灯片自动轮播（0.8 s）；右侧为 `fedata.<LANG>` 规格（有规格页的 13 辆显示马力/极速/0-60/重量/引擎/价格，其余显示无规格说明） | `cars` 选项表的 u16 值 `2415..=2436`（22 项；**不是 TEXT 下标**，`TEXT.ENG` 只有 2363 串）；`R597_CAR_CATALOG_NAMES[0..22]` 与本表显示名逐项一致（`Knockout` 是第 23 项、不在 `cars` 表）；目录由零售商目录名与各车 `fedata` 的匹配关系建立（`frontend.rs::RETAIL_CARS`，单测覆盖数量/唯一性/名称） | 车表/顺序/名称 VERIFIED；`fedata` 字段顺序为观测解析（PARTIAL）；展示页布局为 Demo 自绘 |
| 赛道选择 | 19 条，目录/名称顺序与零售 `tracks` 列表一致；背景 `T{n}_00.QFS` 幻灯片 | `tracks` = TEXT id `301..=319`；赛道目录顺序 `0x5BA21C`（Hills,Germany,Coastal,Park,France,Uk,Snowy,Gt1,Gt2,Gt3,Hometown,Redrock,Atlantic,RockyPas,Country,LostCany,Aquatica,Summit,Empire）；幻灯片下标 `0x5BA1D0=[1,0,4,5,2,3,6,7]`（前 8 个为 dump 表值，其余按幻灯片标题逐张核对） | 名称/目录/幻灯片映射 VERIFIED；布局 Demo 自绘 |
| Loading | 原版 `TITLE` 图（图内即 “LOADING”），叠赛道/车名；先呈现本帧，再阻塞解码 | 读盘卡沿用原版标题图；解码是现有 `Engine::load_track` | 卡面 PARTIAL；流程自洽 |
| 发车 | 原版倒计时语义：`RaceState::countdown` 默认 512 tick @64 Hz=8 s，最后 192 tick 亮灯；结束后 `GO!`、计时开始，W/S/A/D 驾驶 | 已有 `timing::RETAIL_START_SECONDS` / `RETAIL_START_TICK`、`retail_countdown_light`、倒计时 HUD；见 [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md) | 沿用已对齐的实现；不改金标准路径 |
| 成绩页 | `RACE COMPLETE`；名次、总时间、最快圈、每圈时间、`Race Again` / `Change Setup` / `Main Menu` / `Quit` | 名次 = 冲线时按 `laps*track_len+s` 统计领先对手；时间格式用零售 1/64 s 取整规则（`100*(t%64)/64`） | Demo 自绘（非零售版式） |
| 暂停 | 比赛中 `Esc` → `GAME PAUSED`：`Continue`、`Race Again`、`Quit to Main Menu` | 原版使用 `PAUSE.MNU`（Continue/Race Again/Quit/Audio/…）；Demo 只做可用子集 | 行为自洽；版式 PARTIAL |

### 车辆目录（22 辆，零售 `cars` 顺序）

`BMW5, BZ3R, BCAM, B911, CCAM, CCOR, FM50, FF50, JXKR, ELNI, LDIA, MCF1,
MCLK, MSLK, PFIR, P911, PBMW, PCAM, PCOR, PDIA, PELN, PP91`（`frontend.rs::RETAIL_CARS`
里同时保存了零售目录名，如 `BMW M5`、`Lamborghini Diablo SV`、`Pursuit Diablo SV`）。

- 默认选车是 `LDIA / Lamborghini Diablo SV`，默认赛道 `HILLS / Celtic Ruins`、2 圈、Normal。
- 缺 `SLLDIA` 类幻灯片的车（Bonus/Pursuit）复用基础车型的幻灯片（`B911→P911`、
   `PDIA→LDIA` 等，`frontend_draw.rs::showcase_alias`）；`ELNI`/`PELN` 没有
   showcase 图，显示名称占位卡。
- Bonus/Pursuit 的 `fedata` 只有名字运行（`has_specs=false`），所以选车页显示
  “No spec sheet …”，不会把颜色名误当价格（`fedata.rs` 单测覆盖）。

### 关于 `fedata.<LANG>`（新增解析器）

`crates/nfs4-assets/src/fedata.rs` 读 `DATA/CARS/<ID>/CAR.VIV` 里的
`fedata.<LANG>`：在 NUL 分隔字符串中取最长可打印运行；前 22 项依次是
manufacturer/model/full name/price/production/weight/weight distribution/length/
width/height/engine/displacement/power/torque/redline/brakes/tyres/top speed/
0-60/0-100/transmission/gears，其后是历史与漆色名。字段顺序来自
`LDIA`/`FF50`/`P911`/`MSLK` 等实际文件的观测（**PARTIAL**，不是内存 dump
逐字段证明）；`has_specs=false` 的短文件形态也已覆盖测试。

零售短文件并不都形如 “manufacturer/model/full name”：`ELNI` 的最长可打印串是
`La Niña / La Niña / Electronic Arts / Yellow…Black`，`PELN` 是
`Pursuit La Niña / Pursuit La Niña / Electronic Arts`。解析器对第 3 项为
`Electronic Arts` 的形态把 `full_name` 取第 1 项、manufacturer/model 留空
（否则会误把 `Electronic Arts` 当全名、出现重复的 “La Niña La Niña”），并有
对应单测。22 辆里 13 辆有完整规格页、9 辆没有。

## 与零售的边界（不夸大）

1. **片头 FMV 未解码**。`NFSTITLE.MAD`（16 MB）、`EATUMBLE.MAD`、EA logo 等没有
   播放；标题卡只是用零售 `TITLE_E` 美术做的站内卡，按任意键即走。它不代表
   已经复刻原版片头动画/时长/音频。MAD 视频解码器仍是 UNKNOWN。
2. **不是完整前端**：Career、Split Screen、Hot Pursuit、Knockout、Tournament、
   Connect Players、Load、Credits、Options 等只显示原版行并在确认时提示
   “not included in this demo”。原版的车色/对手车/玩家名/辅助/手柄/多项设置
   没有实现。
3. **UI 布局是自绘近似**：用原版 MMNU 的 `ib01/ib02` 胶囊条、`B_no/B_hi` 箭头
   帽与 FFN 640 字体；菜单标题/行距/面板位置不是零售像素布局。原版选车是
   3D 展厅，这里用原版”Showcase”幻灯片 + 静态规格页。
4. **未对齐的 value 表**：`Laps` 的 1..=8 与 `Difficulty Level` 的
   `Easy/Normal/Hard` 是 Demo 自己的选项（零售 `laps`/`gamelevel` 列表未在本轮
   从 dump 中钉死）。难度只把对手橡皮筋目标速度加减 4 m/s（`DIFFICULTY_RIVAL_BONUS`），
   不代表零售难度算法。
5. **玩法取自现有引擎**：驾驶物理、7 个对手、HUD、碰撞、圈数/成绩是仓库已有
   的可运行预览（见 README 状态矩阵“引擎玩法”），仍非 1:1 零售玩法。成绩页
   与暂停页是 Demo 自绘。没有回放/幽灵/存档/生涯。
6. **音频**：只用到现有引擎声、打滑、撞击和 `MENU1.ASF` 循环；没有做逐赛道
   BGM 切换、原版菜单音效计时刻或 eacsnd 事件对齐。
7. **只在 Windows 11 + RTX 4090 实机走查**；2026-12-26 起在 WSL 里补齐 Rust 1.98.0 + `aarch64-unknown-linux-gnu` + `gcc-aarch64-linux-gnu`/`libc6-dev-arm64-cross`，`cargo check --target aarch64-unknown-linux-gnu --workspace --exclude nfs4-align --all-targets` 通过（覆盖 `nfs4-assets`（含新 `fedata`）、`nfs4-engine`、`nfs4` 等）；**没有做 aarch64 实机运行验证**。

## 实现位置

| 文件 | 作用 |
|---|---|
| `crates/nfs4-engine/src/frontend.rs` | 纯状态机 `Frontend`（Title/Main/RaceType/Setup/CarSelect/TrackSelect/Loading/Racing/Paused/Results）、`FrontendKey/Event`、`RaceRequest/RaceSummary`、车/赛道数据表、`FrontendCatalog::from_game`、`format_race_time`；11 个单测 |
| `crates/nfs4-engine/src/frontend_draw.rs` | 引擎侧：美术纹理缓存（标题/`mmbg`/`gnbg`/`cigb`/Showcase/幻灯片/MMNU atlas）、`begin_frontend`、`frontend_key`、`start_frontend_race`、`frontend_check_finish`、9 个前端屏幕的绘制（Racing 走既有引擎） |
| `crates/nfs4-engine/src/engine_gameplay.rs` | 前端屏幕时冻结模拟；Racing 下的 finish 钩子；难度对对手目标速度的偏移（默认 0，不影响金标准路径） |
| `crates/nfs4-engine/src/engine_render.rs` | 前端覆盖帧（4:3 logical canvas，先于赛道场景绘制）；**顺带修复**赛车接触阴影 `draw_indices` 的索引数：循环按 6 个 quad 生成 36 个索引，但实际只上传 4 层=16 个顶点 → 16 个索引越界，`draw_range` 每帧丢 draw 并刷 557 条 warning。现按 `shadow.len()/4` 生成 quad 索引，发车后不再有 `range out of bounds` warning |
| `crates/nfs4-assets/src/fedata.rs` | `fedata.<LANG>` 解析器（最长可打印串、22 字段规格、EA/短文件形态、Latin-1）+ 6 个单测 |
| `crates/nfs4/src/demo.rs` | `--demo` 的 SDL3 事件循环、键路由、Loading 先呈现再阻塞解码、固定 1/60 帧步进、`DemoScript`、暂停/成绩/退出处理 + 8 个单测（含 diagnostic finish） |
| `crates/nfs4/src/main.rs` | `--demo`、`--demo-script`；demo 模式跳过默认 `--track` 预加载；在建立鼠标捕获前进入 demo 生命周期；其它 CLI 行为不变 |
| `crates/nfs4-engine/src/engine_menu.rs` | 抽出 `read_qfs_fsh` 共用 QFS→FSH 读取（行为不变，去重复） |
| `nfs4.yaml` | `audio.enabled: true` + `music: MENU1`（Demo 与手动运行都受益） |

**为什么状态机放 engine 而不是 app**：`Frontend` 只依赖数据表与纯逻辑，能脱离
Vulkan/窗口做单元测试；`frontend_draw.rs` 才接触 `ThrashDriver`/纹理/字体。
app 只负责 SDL 事件、脚本时序和阻塞读盘，不重复前端规则。

## 复现与验证（本轮实测）

```bash
cargo test -p nfs4-assets --lib fedata      # 6 passed
cargo test -p nfs4-engine --lib frontend::   # 11 passed (engine 318 total)
cargo test -p nfs4 --bin nfs4 demo::         # 8 passed (含诊断 finish / 驾驶键测试)
RUSTFLAGS="-D warnings" cargo check --workspace --all-targets          # 0 warnings
RUSTFLAGS="-D warnings" cargo check --target i686-pc-windows-msvc \
  -p nfs4-thrash-driver -p nfs4-thrash-host                             # 0 warnings
RUSTFLAGS="-D warnings" cargo check --target aarch64-unknown-linux-gnu \
  -p nfs4-vfs -p nfs4-assets -p nfs4-memory -p nfs4-tools               # 0 warnings
# 2026-12-26：WSL（Rust 1.98.0 + gcc-aarch64-linux-gnu + libc6-dev-arm64-cross）另跑：
#   cargo check --target aarch64-unknown-linux-gnu --workspace --exclude nfs4-align --all-targets
#   → 0 warnings；含 nfs4-engine/nfs4 与 SDL3 交叉构建。仍无 aarch64 实机运行验证。
./target/debug/nfs4-state-render tick451   # exit 0, 0 diff
./target/debug/nfs4-state-render tick640   # exit 4, 1 px known issue（不变）
bash scripts/demo_walkthrough.sh E:/NFS4    # 重生成 docs/images/demo/*.png
```

实机走查（1920×1080，`--frames 1500`）：

- 日志出现 `frontend: title -> main -> race_type -> setup -> car_select -> setup ->
  track_select -> setup -> loading`；`demo: grid loaded in 0.4s (MCF1 / GERMANY / 2
  laps)`；`race start`；`demo state: lap 1/2 position 8/8 time 13.47s speed 45.0 km/h`。
- 该走查选了 `MCF1`（McLaren F1 GTR）、`GERMANY`（Landstrasse）、2 圈、Hard，
  发车后按住 `W`（脚本第 680 帧按下、1200 帧松开，约 8.7 s）：`countdown_s=0`、
  `speed_kmh=44.96`、`time_s=13.47`、
  `sim_tick=1374`。全日志 0 WARN/0 ERROR。
- 不按油门（等待帧）时 `countdown_s` 仍按 64 Hz 从 8 s 递减到 0，8 s 内
  `race start` 只触发一次，之后 `GO!` 与 HUD 正常。
- 暂停：`Esc` → `racing -> paused`；`Enter`（Continue）→ 继续；`Race Again` 请求
  同一配置；`Quit to Main Menu` 回主菜单。成绩页四行同理；`Race Again` 同赛道
  时不再阻塞解码（日志 `grid loaded in 0.1s`），不同赛道会重解码。
- 诊断 `finish`（见上）把比赛结束 → `frontend: race finished -> results` →
  成绩页；`Enter`（Race Again）→ Loading → 倒计时重新开始。`finish` **不改**
  `race.lap`：名次仍按当时的 live 进度算（所以 `10_results.png` 的 `POSITION 8 / 8`
  不是完赛成绩；圈速是把已跑时间折算后的诊断值）。真实冲线走正常
  `update_drive` 的 lap 递增路径，名次/圈速相应来自该路径。
- 资源回收：`Race Again`/换车/换赛道会释放旧的 car/rival 纹理、旧 HUD 与旧
  track-scoped 纹理（load_track 前）；`start_engine_sound` 在清空列表前先
  `stop_voice` 旧的引擎/打滑 voice。反复重开时日志里的 `… live textures`
  计数保持稳定（见 `build/tmp/demoshots/` 的 walkthrough 日志）。
- 脚本按住状态：离开 Racing（暂停/成绩）或进入新一局时会清空
  `W/A/S/D/Shift/Space` 的按住状态，避免上一局油门泄漏；需要继续加速请重新 `+w`。

### 截图（自动走查重生成）

| 标题卡（原版 TITLE 美术 + 站内提示） | 主菜单（原版 SETUP.MNU 文字） |
|---|---|
| ![title](images/demo/01_title.png) | ![main](images/demo/02_main.png) |
| **选车（SLLDIA 幻灯片 + fedata 规格）** | **选赛道（原版 T1 幻灯片：Celtic Ruins）** |
| ![car](images/demo/05_car_select.png) | ![track](images/demo/06_track_select.png) |
| **发车格倒计时（原版 start-light 面板）** | **发车后（GERMANY / MCF1，脚本按住 W 加速中，第 840 帧）** |
| ![countdown](images/demo/07_countdown.png) | ![race](images/demo/08_racing.png) |

其余：`03_race_type.png`、`04_setup.png`、`09_paused.png`、`10_results.png`
（同在 `docs/images/demo/`；`10_results.png` 由诊断 `finish` 触发，名次按当时 live 进度、圈速为折算值）。

## 未做 / UNKNOWN（待后续）

- MAD 视频解码（EA logo、`NFSTITLE.MAD` 片头与过场）、片头音频。
- 生涯/锦标赛/CDB、Split Screen、网络多人、Load/Save、Credits、Options 全页。
- 原版 3D 选车展厅、车辆改色/对比/Showcase、真正的车/赛道列表 UI 像素对齐。
- 原版 difficulty/laps/opponent/assist 数据表与算法、手柄/死区等输入选项。
- 按赛道 BGM、eacsnd 菜单音效、发车灯语音。
- macOS / Linux / ARM64 的窗口与 Vulkan 实机验证。
