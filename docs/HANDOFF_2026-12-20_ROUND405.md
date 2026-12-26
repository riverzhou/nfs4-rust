# Round 405：用户批准后完成单run live mirror采集（mirror clip×1480/4draw callers/args/stacks）；矩阵内容未读到，需第二次受控短run

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（live mirror clip/view caller/args已抓到，但view context矩阵内容未读到；需用户再次批准
一次受控短run读0x828FE8..0x829050），阶段1/2 partial，阶段3强制，阶段5 **未开始**。
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。

## 1. 单run采集（p1，pid11560）

- 用户明确批准一次受控非循环采集后，只启动retail副本一次，无重试/参数扫描/F12/RDC；
  finally清理无残留。采集`build/recon/agent_round405/live_mirror_camera/live_mirror_capture.json`
  3.39MB/44samples + summary/capture脚本。
- `_THRASH_clip@16` mirror rect **[1380,14,2245,311]** 调用1480次，caller return0x51A1C9→
  sub_51A120；mirror active draw共128,239次4key：drawquad0x46B319→sub46AFA0 63,303；
  drawtrifan0x457ED7→sub456C00 62,459；drawtri0x4555C5→sub454E60 2,193；ret0x4552D7→
  sub454E60 284。deeper stack mirror draw→sub_510E30→sub_511120(index1)→…。
- stack出现view context指针**0x828FE8/0x828FF0/0x829050/0x853A70**，但只是地址字面量，
  其指向内容本轮未读(argReads/stack不覆盖0x828xxx)。

## 2. 候选矩阵被否证/无其它camera数据

- 0x19D3DC tick320偶samples 3x3=`[-.586299896,.102136031,-.803630114;0,.99202019,
  .126079232;-.810094059,-.073920242,.581620753]`，det−1正交，转置行≈main[right,up,
  −forward] gstate diff8e-5；来自even clip samples栈sub_4E9A50范围(road/collision helper/
  main相邻basis)，套sky::strip_project拟合pano24最好max143.7px(cost285k)→**不是mirror
  camera**。p4-hud扫描44samples114,688B+regs/args无其它正交3x3/4x4 view矩阵、无focal
  1446.8259/±325.9125/mirror pose/translation；1920/1080只是scratch。

## 3. captured args→journal mapping / topology clue

- drawquad samples rows[0,16,34,35,36,37,38,39]；drawtrifan rows1..8(args pattern对应nv6/3)；
  drawtri4555C5 rows[56,58,101,158] ticks320/328；drawtri4552D7 later dynamic ticks832..839
  不匹配journal snapshot row。72匹配顶点中53全8word exact、19仅spec不同。
- **关键发现：mirror upper sky用`_THRASH_drawtrifan`，不是R404原型逐triangle输出**→解释
  topology/grouping差异；后续生成必须按trifan/fan实现。

## 4. 最窄下一步（需用户再次批准，不自动）

- 在mirror clip hit时读`0x828FE8..0x829050`建议0x100 bytes：
  - +0 view index u32(mirror期待1)，+4 a2
  - `0x828FF0..0x82904F` 0x60 camera pose struct(sub_43A620→sub_43C260 qmemcpy0x60)
  - `0x829020`+0x38 translation3f、`0x82902C`+0x44 rotation/basis9f
  - `0x829050..0x82905F` scratch
- 同时sub_510E30 entry记dword828FE8/context确认mirror pass中view1；0x853A70低优先是HUD/
  clip rect结构指针。focal/projection若不在pose struct，下一次可在sub_510E30 entry/draw时
  扩大stack dump。本轮不重试，等待许可。

## 5. 最终状态

- 无源码/测试变更，workspace5237 passed/formula14/237 formula-backed不变；present旧Rust
  replay基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## 6. 下一步（需用户批准第二次受控短run）

1. 读`0x828FE8..0x829050` 0x100 bytes（view context/pose/translation/rotation）并在
   sub_510E30 entry确认view index1；如果focal不在struct，扩大stack dump找projection/focal。
2. 若拿到mirror view/projection，再对照R402/R400 H/upper-lower，验证并接入mirror sky rows。
3. 动态inputs需engine per-racer state/POS cache等；同state oracle需额外许可。
4. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 7. 证据

`build/recon/agent_round405/live_mirror_camera/live_mirror_capture.json`、`summary.json`、
`stage1_progress_report.md`、`p4_hud/REPORT.md`、`p4_rival/REPORT.md`。
