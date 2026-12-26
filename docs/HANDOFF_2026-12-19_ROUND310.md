# Round 310 交接：chunk0过滤、state key106、dense审计发现隐藏差异；measured-row仅诊断

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段1/2/4仍 **partial**，
阶段3强制，阶段5 **未开始**。本轮全程未用参考图/MAE/SSIM/截图调参；所有修复由
journal/RVX/FRD/state数值与反编译证据驱动。

## 1. 阶段2：新批次 +146 verified / +6 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch170.rs` | 55 | 0 | 32 |
| `retail_align_batch171.rs` | 51 | 2 | 37 |
| `retail_align_batch172.rs` | 40 | 4 | 23 |

- 合并台账139+152行总量：`docs/FUNCTION_ALIGNMENT.md` 已并入本轮152行，
  `function_inventory.json` 重算 **1874 verified / 3744 untouched / 751 out_of_scope**
  （总6369），`missing_ledger_names=[]`；纯 partial **82** 条，不计入verified。
- `cargo test --workspace`：**1029 passed / 0 failed**（engine 818）。
  新批次92个数值测试；engine/assets `clippy --no-deps` 无 hard error。
- 本轮未改共享 docs/inventory 的 agent 产物已由主代理合并。

## 2. 阶段4数值修复（默认真实引擎）

### 2.1 chunk0 coarse 基底层过滤（通用）

- journal干净普通block polygon的chunk分布：`{4}=638,{7}=186,{0,2,4}=126,{9}=78,
  {2,4}=13,{1,3,5}=8,{5}=8`；**没有只依赖chunk0的journal draw**。
- engine同时提交chunk0 coarse和chunk4 fine，3个TRB top错配来自coarse chunk0：
  `block135 chunk0 poly6` (raw134) vs journal fine `block135 chunk4 poly41/55/27/13`；
  `block0 chunk0 poly14` (raw136) vs journal fine `block0 chunk4 poly75/63`。
- `nfs4-assets/src/track.rs` 默认 chunk_filter 改为跳过 `{0,2,6}`（NFS4_TRACK_CHUNKS
  override 不变）。通用引擎默认（`NFS4_HILLS_MEASURED_ROWS` off）实测：
  interior **252/0/0/36 agreement1.0**；top pairs **249/252**；
  z mean **0.000535**/max0.007888；rhw mean **0.000668**/max0.009861。
  剩余3个top错配是 road/marking 行近似（见下）。

### 2.2 row resampling：实测表是 env-gated 诊断，不得算算法通过

- 精确闭式未找到：STEP=4.61438沿chord递推i=58漂移1.933m；沿forward 3.768m；
  Catmull-Rom/Hermite(forward·L) mean .0345/.0346m；arc-length更差(.11m)；
  局部基LSQ RMSE .0187m、固定卷积LSQ .0148m → **UNKNOWN**。
- 从journal texture192 clean顶点反投影得80个ZR01 row中心表（rows 0..=58,
  1066..=1086）；marking relation `far=row(q)+chord_unit*.24655+Y*.0248`,
  `near=row(q-1)-chord_unit*.24655+Y*.0248`。把表作为 `HILLS_MEASURED_ROWS`
  启用（env `NFS4_HILLS_MEASURED_ROWS=1`）可得到 sparse z mean **3.9e-5**/
  max2.84e-4、rhw4.8e-5/3.55e-4、top pairs252/252，所有near/SHDD错配消失。
- **但此表来自同一journal帧反投影，是 per-frame calibration，不是独立算法**。
  最终代码将其设为 env-gated diagnostic（默认关闭），默认 `row_center` 仍
  `ref_i.lerp(ref_{i+1}, .522)`、shadow lift .0707；不得使用该表声称阶段4通过
  （否则循环自证）。要修 row/marking 必须找独立公式或更多帧约束。

### 2.3 state key106=Z_WRITE_ENABLE 已默认接线；key1=TEXTURE_HANDLE

- 反编译 `vulkana/all/100202A0_sub_100202A0.c:12-14` state1=`TEXTURE_HANDLE`；
  `:96-99` state106(0x6A)=`Z_WRITE_ENABLE`（state57别名），`:316-319`→
  `sub_10034B50`→`byte_1008BB58`，参与 pipeline 选择，是真实深度写开关。
- journal 252 interior top：**252/252 key1=`0x1000|(slot+1)`**；
  **234 FSH-content tops key106=1**、**18 marking/shadow tops key106=0**；
  其余 top state恒定。
- 已实现：`retail_variant.rs` + `lib.rs` scene loop 在 `set_texture`后
  per-batch `set_state(0x6A,zwrite)`（默认真实生效，content=1/slot1/7/11=0）；
  key1默认写本driver texture handle `0x1000|(Texture.0+1)`；仅
  `NFS4_HILLS_JOURNAL_STATE=1` 时用HILLS TR0缓存顺序映射journal slot
  （HILLS pairfinal diagnostic）；`NFS4_SCENE_STATE_DUMP=<path>` 输出每batch
  JSONL（用get_state()回读）。
- 实测 `NFS4_BACKDROP_NEAR=1`（让near TRB进draw loop）：727/727 batch dump
  `key1==mapped_key1`、`depth_write`跟随key106 727/727；journal top
  simultaneous key1/key106匹配 **249/252**（3个正是已知top pair残差）。
  默认render cull少画4个TRB batch（5个top点无实际state），是另一待对齐项。
  key706只是stored state，不能简单置1（live flag会被清除）。
- 证据 `build/recon/agent_round310/state_report.md`、`journal_top_states.json`、
  `engine_scene_state.jsonl`、`engine_state_evidence*.json`。

## 3. **重要负面证据**：240×136 稠密审计发现稀疏24×14未覆盖的大量差异

`tools/memory_recon/rvx_dense_audit.py`（取自本轮 `build/recon/agent_round310/dense_audit.py` 的 tracked 副本）同口径 rasterizer 在24×14精确复现
Round309 baseline；扩到 **240×136（32640点，interior28800点）**：

**Round309 baseline（先于本轮修复）**：
- interior **both25317 / engine_only2 / journal_only84 / neither3397**，
  agreement **0.997014**；z mean/max **0.001138/0.050517**；rhw
  **0.001423/0.063147**；top pair **错707/25317（正确率97.21%）**。
- 707错配：**runtime slots205..216=221**（z mean.025727/max.050517，独占
  z>.01 的179/184点；slot209 172点；journal scene里数千个3顶点极小三角形，
  x1870..2733/y949..1163，128²/256²，engine无同名材质）；**marking=240**
  （SHDD←MARK1 91、MARK1/MARK7↔ZR01等）；**TRB family=190**（z差~9e-5，选层/
  源多边形不同）；other49；flg_anim7（FLG1←FLG3，animflags43）。
- 覆盖：84 journal_only中**83个GRB1**（slot110 draws1517..1531，x1432..1864/
  y722..802,z≈.9983-.9987，engine 0 hit），另1个RN03；2 engine_only为TRB1
  batch593（block135 chunk0 poly6，已被本轮的chunk0过滤修掉）。
- both点平均材质覆盖 journal1.335/engine1.625（overdraw×1.51）；60个exact-top
  相同三角形点中49个journal仍多GRB1层。总几何：journal scene8494tris/
  22356verts/6889draws；engine world pre-clip56920tris/727batches，clip后
  6917tris（本round310 filter后）/前8399tris，实际引用25,197 verts；head
  `verts=138893` 不是索引顶点数。

**Round310 最终通用引擎（measured-row off, chunk0 filter on,state wiring）重跑 dense**：
- interior **both25317 / engine_only0 / journal_only84 / neither3399**，
  agreement **0.997083**；z mean/max **0.000762/0.051328**，rhw
  **0.000952/0.064160**；top pair **错470/25317**（基线707→470，仍远未清零）。
- 120×68 interior both6353/eonly0/jonly18/neither829，z .000760/.051328，
  pair错121；random interior20k both17567/eonly0/jonly55/neither2378，
  z .000793/.049567，pair错328。
- 因此 `scripts/check_stage4_rvx.sh` 的24×14 PASS 只是 **sparse regression gate**，
  不是阶段4出口；脚本头部已注明。阶段4出口未满足：runtime slots205–216、
  marking边界/层序、GRB1隐藏层/缺覆盖、TRB选层、FLG动画、state/cull均仍待；
  同帧 Vulkan present图对照未做。**阶段4 partial / 未过门，阶段5关闭。**

## 4. 下一轮入口（按影响排序）

1. **P4-runtime_slots205-216**：确认这些运行期纹理槽（128²/256²、数千个3顶点
   极小三角形集中x1870..2733/y949..1163）的来源/更新/场记几何+纹理+状态；
   它贡献221个错配、z max .0505，是第一优先。
2. **P4-marking**：240个错配/边界层序；不能单靠env-gated measured row表。
   需要真正的独立 row resampling 公式（目前UNKNOWN）或多帧约束；先对
   SHDD←MARK1 91、MARK1/MARK7↔ZR01等。
3. **P4-GRB1-cover**：83 journal_only GRB1（draws1517..1531）+RN03 1点；
   检查是否漏 chunk/遮挡/透明度层或三角被剔除。
4. **P4-TRB/other/FLG**：选层190、other49、FLG1→FLG3 animflags43 7。
5. **P4-state/cull**：把default render cull少画4 TRB batch与state对齐；随后
   建 denses 回归门并做同帧Vulkan present最终对照。
6. 阶段2继续从未完成3744条按渲染/相机/HUD优先；阶段1仍需非零模拟轴采集/活跃AI。

## 5. 验证命令

```bash
python scripts/check_alignment_policy.py           # 1874 verified
python scripts/check_doc_links.py
cargo test --workspace                             # 1029 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc 0
bash scripts/check_stage4_rvx.sh                   # sparse 22/22 PASS（非出口）
bash scripts/check_memory_replay.sh                # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py \
  --rvx build/recon/agent_round308/rvx_stage4_clipped_rhw.tsv \
  --world build/recon/agent_round308/rvx_stage4_world.tsv \
  --out-json build/recon/agent_round310/dense_audit_results_final.json \
  --out-mismatch-csv build/recon/agent_round310/dense_audit_mismatches_final.csv \
  --out-worst-csv build/recon/agent_round310/dense_audit_worst_final.csv
```

证据报告：`build/recon/agent_round310/ROUND310_DENSE_AUDIT_REPORT.md`（基线）、
`dense_audit_final.log` / `dense_audit_results_final.json`（Round310最终）、
`trb_order_report.md`、`state_report.md`、`row_resample_report.md`。
