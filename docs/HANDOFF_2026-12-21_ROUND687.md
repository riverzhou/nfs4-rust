# Round 687 交接：**rival_extra_parts 也解了（sub_50DD60 深度谓词 80/30 + ODL）→ 最后一个 oracle-derived UNKNOWN 可去**；文档同步 R686 状态

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。HEAD 前 `ec2ccd25`。本轮 docs-only（`c1a6fcd0`→`16599e17`）。

## 1. 计数
- inventory verified 5618 / out_of_scope 751；阶段 1 layout 698/3508/0/0；doc links OK（451 links/427 md）。

## 2. s4-extra687（无 commit）：rival_extra_parts = sub_50DD60 的 part 选择谓词
- **可由 state 算出**（不用 v4 counts/probe）：用 tick451 camera pos/forward + racer pos（+ car_catalog_id）逐项复现 R505/run8 的 7 段表。
- 谓词（re/decompiled/all/0050DD60_sub_50DD60.c，v63=0 即 :HB 高 LOD）：
  - v61: `0x908 <= 80`（flt_5BECCC=80.0）；`0x908 <= 30`（flt_5BECD0=30.0）→ :OH + :OD（0xA14==0，否则 :OND）。
  - `0x5F4 != 0 || RacerInfo+0x10 (car_catalog_id)==1` → :ODL。
  - 名字表：5BEDC4[0]=:OC, 5BEE14[0]=:ODL, 5BEDA4[0]=:OD, 5BEDB4[0]=:OH, 5BED14[0]=:HB…；sub_50ED00:19-61 按 0x904 选 v63；:OL 需 0x5F4||0x6EC（全 0 → 不画）；:ORB/:OLB 在 8287C8!=0 且 flags 位 0 时对 FF50 生效（caveat）。
  - 字段：0x5F4/0x6EC/0xA0C/0xA14 全 0；0xAD0 仅 FF50 的 racer =2；**0x904/0x908 在 tick451 快照是未刷新缓存（0xFFFFFFFF/0.0）**，sub_50FC70 每帧写，sub_50ED00 读 0x904=-1 不会调 sub_50DD60（与同 tick v4 有 rival 图元矛盾）→ **要用 depth = forward·(racer.pos − camera.pos)**；该公式在 pairfinal full dump 上精确 <1e-3（stored 0x908 = 14.47,27.93,41.90,55.85,69.10,83.18,97.11; 0x904=0）。
  - R505: depths 12.588,26.457,40.272,54.123,67.818,81.768,96.031 → 2 个 <30、3 个 30..80、2 个 >80 → i0 BMW5 OC,OH,OD；i1 FF50 +ODL；i2 LDIA,i3 P911,i4 FM50→OC；i5 P911,i6 LDIA→空 → 与 overlay 7/7。
  - run8: depths 12.597,26.437,40.272,54.136,67.817,81.768,96.031 → i0 FM50、i1 BMW5→OC,OH,OD；i2 LDIA→OC；i3 FF50→OC,ODL；i4 P911→OC；i5 P911、i6 FM50 空 → 7/7。
  - run683 预测（无 P327 oracle）：i0 FF50→OC,OH,OD,ODL；i1 BMW5→OC,OH,OD；i2 FM50→OC；i3 P911→OC；i4 LDIA→OC；i5 FM50 空；i6 LDIA 空。
  - :ORB/:OLB 只在 FF50 2+2 tri，源码谓词下应画但 v4 无 → 疑 1-sided cull（未闭合）；8387C8=1、8287C0=8、7C4CF8=0、7C3D2C=0 只在 5 full dump 读过。
- 下一步（需改代码）：`build_rival_mesh` 的 extra_parts 改 depth 谓词（depth≤80→OC；depth≤30→OH,OD；catalog_id==1 或 0x5F4→ODL）→ 删 overlay `rival_extra_parts`，复跑 P327。

## 3. s4-docsync687（`c1a6fcd0`→`16599e17`）：STAGE4/5 文档同步
- STAGE4_STATUS、STAGE4_CLOSEOUT 更新到 R686（gate 工件路径/sha、run8 no-K、6-tick、oracle list、present/ref 数字、Stage1）；STAGE5_FINAL reference 53.018380/40.629711/41.529386、present (A)0.247662117/(B)1.024205769、R682→R686 归因 marker driver scale 0.75（6,686 px、8 marker quads；HSV 无像素变化）。
- gate sha: canonical 295e627d… / trace e6404434… / run8 gate 2aafc57f…；ready=false，pending [P208]；oracle list 只剩 rival_extra_parts UNKNOWN。
- caveat：STAGE4_FINAL header 还留历史“草案/阶段 5 未开始”字样；PHASE_GOALS R681 blockquote 数字未更新（R687 只建议 addendum）。

## 4. 下一步
1. 实现 rival_extra_parts depth 谓词 → 删 overlay 字段 → 复跑 P327。
2. P208 1 ULP；清理 `build/tmp/wt_round687_*`。
