# Round 637 交接：r634le_535b40_clip 纠正（inv-z 位 vs y 界限）+ 计数不变

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `1191c698`。计数不变：verified 5310 / partial 308 / analysis_only 0 / out_of_scope 751。`cargo test --workspace` 最近一次 10306 passed（R636 末）。

## 1. 本轮改动

**Bug（Round635 由 li 子代发现并记录，本轮由 lead 验证并修）**：
`crates/nfs4-align/src/retail_dump_align634_le.rs::r634le_535b40_clip` 的 16 分支写成了
`if y < 0 || y >= zmax`（把 1.0f 阈值当 y 上界），与反编译不符。

证据 `re/decompiled/all/00535B40_sub_535B40.c:57`：
```
if ( flt_5C2EC8 < 0.0 || SLODWORD(flt_5C2EC8) >= dword_680F94 ) v5 = 16;
```
- `flt_5C2EC8` 来自 `dword_5C2EB8`（7/7 dump = 0x37800080 = 2^-16），即顶点 w/rhw 的倒数深度位型；
- `dword_680F94` = 0x3F800000 = 1.0f（7/7）；不是坐标上界；
- 过了 16 门以后才检查 `flt_5C2EC0`（y，+4）对 dword_680F80/84 及 `flt_5C2EBC`（x，+0）对 680F78/7C，且先做 `flt < 0.0`（符号位）。

修复：
- `r634le_535b40_clip(x,y,xlo,xhi,ylo,yhi,inv_z_bits,inv_z_max_bits)`：16 判 `inv_z_bits < 0 || inv_z_bits >= inv_z_max_bits`；
  y/x 段补 `y < 0 || y < ylo`、`x < 0 || x < xlo`。
- 测试改写（仍 25 passed in `retail_dump_align634_le`）：用 dump 的 w=0x37800080, wmax=0x3F800000 过门；新增 16 的四个断言（0x3F800000 / 0x40000000 / −1 / 0x3F7FFFFF 边界）、y/x 负号断言。
- `docs/FUNCTION_ALIGNMENT.md` 的 `sub_535B40` 行 semantic/evidence 同步补充（clip16 是 1/z 门，不是 y 界；680F94=0x3F800000 7/7）。
- commit `910c9f3f`。

## 2. 检查了同类 `zmax` 写法（未改，判断为命名差异）

`retail_dump_align629_jm.rs::r629jm_4dace0_flags`、`retail_dump_align634_le.rs::r634le_543640_clip`、
`retail_dump_align635_lg.rs::r635lg_4b1ba0_clip` 仍有 `z < 0 || z >= zmax`，但其 `z` 参数对应的是
模板里的第 4 个 dword（rhw）槽（v7[3]/v7[11]、v4、unk_5B9290 等），不是 3D 的 z 坐标；反编译
同样对 680F94（1.0f）比较，故是命名（z）问题而非错误。`retail_dump_align635_li.rs::r635li_529580_clip`
已用 `inv_z_bits/zmax_bits` 命名（Round635 已改对）。

## 3. 下一步

1. 继续 R636 的精简候选：ObsRow 表宏化（49 模块 74 块 5053 项 25,347 行 → 1 行/项，约 −20K 行；注意 17 种
   Obs 字段形态、`bits`/`bytes`/`vals` 三种字段以及 68 块里有 63 块带注释、多行数组等 → 需逐块脚本/子代处理）；
   helper 去重；早期批次的模板收敛。
2. 回主线：308 partial / Stage1 45 gap / Stage4 debug env 未 promote（默认 extra 1821）。
3. 改完必须串行 `CARGO_BUILD_JOBS=1 CARGO_PROFILE_TEST_DEBUG=0 cargo test -p nfs4-align --lib` + `--workspace`。
