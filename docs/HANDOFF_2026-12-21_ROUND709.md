# Round 709 交接（goal tick451 收尾）：**x87 顺序修复 rival-206 UV 链 + shadow-strip UV（retail 公式）→ P328/P447 uv_affine 全 0 ULP；非云 68→67**；386 的 2 px 归因被否

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `cade9d11`。commit `40bdd6ff`→`052876b4`（4 files +255/−24：retail_math.rs、retail_runtime_layers.rs、retail_markings.rs、lib.rs）。

## 1. R709 结果
- **owner 397 根因**：rival slot-206 additive pass（`Engine::draw_opponents` lib.rs:2582, `r.mesh206`）。**raw u,v 本身** 513/834 顶点 differ（u361 v257），非只 uvAffine；UV 链用 x87 extended accumulations，我们的 Rust 每步 f32 取整。修：sub_54B9E0 mat3 mul、sub_54BB10 normal dot、sub_4F09D0 parabola → f64 intermediates（x87 FPCW=53-bit, validated 53/64）+ 单次 f32 store，保 disasm 顺序。Python x87 model：old f32 810/5415 bit-exact → x87 5415/5415。
  - 效果：P328 uv_affine_abs_max **1.192e-7 → 0.0**（5415/5415 bit-exact）；P447 3.576e-7→0.0（1536/1536）。
- **owner 386**：scene batch 3963 slot11（66 idx，vmin 86015..86058）；36/66 UV mismatch = strip-index vertices。retail 链 sub_509BE0/sub_509AB0/sub_5092F0：frame rows from basis via cross/normalize；tile=max(|row·v|)*shadow_box+0.1f32；x87 1/tile scale → transpose → dot(p−racer_pos) → u=(dot+1)*0.5。加 shadow_strip_uv_retail/frame/normalize/tile 并接 tick451 strip block；新 trace 386 UV 66/66 bit-exact（36/36 strips）。
  - 但 386 的 2 px **没消失**（diff set 只少 (1941,997)）→ R708 因果链接被否，根因仍 UNKNOWN。
- **数字**：4K cloud ablation 非云 **68→67**（hist 66/1）、MAE 0.008038234897、all 119,938、max 33、gt16 3；base 9,858→**9,857**（hist 8394/909/301/253）、MAE 0.715550899506、all 728,972。只 fixed pixel = (1941,997) owner 397 d=1→0。gate 7/7 numeric+raw PASS、pending [P208]；tests **281 passed**。
- 剩余 67 owner hist：mirror 22；36=17；251=13；248=4；37=2；369=2；825=2；386=2；583=1；372=1；247=1。本轮无其它数字线索。

## 2. 下一步
- Round 710：继续挖 67 px（top owners 36=17, 251=13, 248=4, 37=2, 369=2）— fragment arithmetic ±1；可能的 shader float chain / FMA vs mul+add / interpolation precision 来源。
- 文档 sync R706–709 数字 + 最终收尾。
- 清理 build/tmp/wt_g709_uvaffine。
