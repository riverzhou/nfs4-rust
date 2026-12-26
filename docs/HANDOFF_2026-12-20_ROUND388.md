# Round 388 交接：needle公式接入engine→32 formula-backed draws（main20+mirror2+tail10）；speed动态输入路径追到local_velocity_forward

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（公式动态输入未全接、剩余builder、同state oracle需用户同意才新抓帧），阶段1/2 partial，
阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target PASS后report-only。
maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. needle公式接入engine（p4-next）

- 只改`retail_hud_formula_data.rs`(+71/-3)，新增`sub_4d3a70_speedo_needles(a2=0.0)`：
  rect2 `[y0=1755,x0=3381,y1=2151,x1=3827]`，已证常数/严格f32顺序算三顶点；
  dark pass y−1.0,color0xff202020→**7164/row175**；red pass y恢复base,color0xffff0000→
  **7165/row176**；UV0,spec0,z0x37800080,rhw0x3f7fff00,indices[0,1,2]。
- `main_vertices`新增rows175/176，`draw_retail_hud_main`自动使用，无需改lib.rs/gfx/HUD表。
  新test`speedometer_needle_rows_equal_journal_snapshot_7164_7165`：生成vertices对snapshot
  rows175/176逐word相等、indices相等、6组x/y bits/color/z/rhw显式断言；
  `formula_rows_leave_other_hud_rows_untouched`更新main formula rows=**20**；总**32条
  formula-backed**=main20+mirror2+tail10。formula tests**7 passed**；full workspace
  **5230 passed/0 failed**；fullframe trace `fullframe_needle.tsv` SHA337a4bfb…与Round387
  cmp=0（输出与snapshot完全等价、其他HUD不变）；fresh sparse22/22、dense target PASS、
  regression PASS；present report-only基线0.005283042/max111/diff37924/PSNR56.188884/alpha0。
  **边界**：输入固定speed=0.0/rect2数值，未动态接实时abs(speed)/运行期7CB0CC；本轮未
  额外接marker8/动态POS。

## 2. p4-hud追speedometer needle动态输入路径

- sub_4D3950调sub_4D3A70(v10)前 `v10=min(abs(*(float*)(v7+1084)),
  *(float*)(*(DWORD*)(v7+1140)+384))`，v7=racer ptr；racer+1084=0x43C
  `local_velocity_forward`（sub_40E340处理+1076/1080/1084 right/up/forward局部速度；
  pairfinal racer1=5.73062）；+1140→spec+384速度上限（本轮未取具体值，a2=0时不作用）。
  gstate1435 8 racers local_velocity_forward全0→a2=0→v8=.35,angle=.35*2π=2.1991148rad
  与Round387 bit-exact公式符。动态链路 racer+0x43C→abs→clamp spec+384→a2→
  v8=a2*.00639114296+.35→angle→cos/sin→sub_4D3A70。**仅a2=0数值验证；非零角未验证
  (无同tick非零journal sample)**。
- engine `CarInstance`(lib.rs1221)有speed/vx/vz但无local_velocity_forward；`RaceState`
  无per-racer velocity/position；动态speed接入可先用self.car.speed(countdown0一致)，
  非零与retail等价待证。marker8 racer positions engine缺(仅玩家CarInstance.pos)，
  damage v70..v73字段来源未解。

## 3. 最终状态

- lead重跑`cargo test --workspace` **5230 passed/0 failed**；formula tests7；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22、dense target/regression PASS（p4-next）；
  present report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. 动态化公式输入：racer+0x43C local_velocity_forward/spec+384→speed a2；7CB0CC POS
   scaled rect；damage v70..v73；marker8 racer positions。engine当前只有CarInstance.speed/
   vx/vz，无per-racer state。
2. 剩余HUD main rows仍snapshot；继续离线builder。
3. 同state真retail oracle：不自动新抓帧，先征得用户同意。
4. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round388/p4_rival/REPORT.md`、`p4_hud/REPORT.md`、
`p4_hud/speed_needle_input_evidence.json`、`p4_rival/fullframe_needle.tsv`。
