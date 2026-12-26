# Round 389 交接：marker8公式接入→40 formula-backed draws（main28+mirror2+tail10）；x87 f64中间精度确证；damage动态输入追到racer+1368..1404

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（动态inputs/racer state未接、剩余HUD rows、同state oracle需用户同意才新抓帧），阶段1/2
partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target PASS后
report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. marker8公式接入engine（p4-next）

- 只改`retail_hud_formula_data.rs`(+120/-3)，新增`sub_4dba60_centers()`使用
  `gstate_frame1435_state.json`8 racer position.x/z+固定常量/颜色表；关键发现：Round379
  strict-f32 center 1–2ULP差异来自**x87 extended中间精度**，Rust用**f64 intermediates、
  每个C float赋值处cast f32**，8/8 centers与journal完全同bits：
  - racer1 `(0x42bbdd72,0x434fb595)=(93.93251037597656,207.7093048095703)`
  - racer0 `(0x42b99c7c,0x43528e80)=(92.80563354492188,210.556640625)`
- 新`sub_4dbb70_markers()`：racer顺序 rows158..165=**racer1..7(60px)→racer0(84px)**；
  x0=cx−w/2,y0=cy−h/2,x1=w/2+cx,y1=h/2+cy；静态UV`.015625/.984375` bits
  3c800000/3f7c0000、8色表、spec0、z0x37800080、rhw0x3f7fff00；每draw4v/6i [0,1,2,0,2,3],
  texture class3(slot217)。`main_vertices(row)`新增rows158..165分支，生成vertices/indices
  与snapshot全部**256 raw words逐u32一致**；其它rows保持snapshot。**累计40条 formula-backed
  draws=main28+mirror2+tail10**。
- 新测试`marker_rows_equal_journal_snapshot_7147_to_7154`：8rows对snapshot逐word相等，
  显式断言颜色/UV/首末边界words/centers bits。formula tests**8 passed**；workspace
  **5231 passed**；fullframe `fullframe_markers.tsv` SHA337a4bfb…与Round388 cmp=0；
  sparse22/22,dense target/regression PASS；present report-only基线0.005283042/max111/
  diff37924/PSNR56.188884/alpha0。**边界**：marker公式使用gstate_frame1435固定8 racer
  位置/静态尺寸颜色表；尚未动态接engine当前racer state到sub_4DBA60投影/racing变化逻辑。

## 2. p4-hud追damage bars8动态输入源

- sub_4D6080 a2=v75=player racer ptr；IDA sub_4CF560 call前mov edx,[var_14]=v6，
  v6=sub_43C660(v5)返回dword_661950[camera]+8 racer ptr/fallback dword_661A88[0]。
- `v70=(int)((racer+1404)*100)`; `v71=(int)((racer+1384+1388+1392+1396)*.25*100)`;
  `v72=(int)((racer+1400)*100)`; `v73=(int)((racer+1368+1372+1376+1380)*.25*100)`。
  gstatecheck2(frame1435)/pairfinal full.bin全8racers这10字段(raw1368..1404)全0→
  v70..73=0→v96=0→journal fill quad宽0 ✓。这些offset memory_symbols未命名(damage
  aggregates)，不能证具体damage类别但字段路径公式确定。
- v66..69=7CB0CC[5][1]=`[0,3282,342,3831]`(R384),v87=3309,v88=69.75,v94=18,v95=495(R381),
  v93=sub_52FB30()=51.75(row height)。engine CarInstance/RaceState目前没有这些damage
  fields(hud_damage只是UI bool)→dynamic bar需加racer1368..1404或4aggregate。
  marker/needle缺口仍engine无per-racer positions/local_velocity_forward。

## 3. 最终状态

- lead重跑`cargo test --workspace` **5231 passed/0 failed**；formula tests8；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS(p4-next)；
  present report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. 动态化：racer state字段（per-racer positions, local_velocity_forward, damage aggregates
   1368..1404）；7CB0CC scaled POS rect；目前formula inputs固定gstate1435本帧值。
2. 剩余HUD main rows仍snapshot；继续builder。
3. 同state真retail oracle：不自动新抓帧，先征得用户同意。
4. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round389/p4_rival/REPORT.md`、`p4_hud/REPORT.md`、
`p4_hud/damage_inputs_evidence.json`、`p4_rival/fullframe_markers.tsv`。
