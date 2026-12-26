# Round 692 交接：**default gamma 改为 memory-verified 0.9828767**；**fallback HUD hud_gamma 的 StateValue 类型不匹配修复**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。HEAD 前 `47ae1644`。本轮 2 engine commits。

## 1. 计数 / 测试
- inventory verified 5618 / out_of_scope 751；阶段 1 layout 698/3508/0/0。
- `cargo test -p nfs4-engine --lib` **271 passed**（+3）；`-p nfs4-gfx --lib` **24 passed**（lead 复核）；doc links OK。
- 合并：gammadef `f800eeab`→`92751065`；hudgamma `238675ef`→`bd79193a`。

## 2. s4-gammadefault692（`f800eeab`→`92751065`）：default gamma → memory-verified
- `RenderConfig::default().gamma` 0.68 → **0.9828767**（=0.982876718044281，f32 bits 0x3F7B9DCF，retail 0x7C3D60）。3 个新单测（default bits；YAML 省略 gamma 继承 default；显式 gamma 仍覆盖）。
- 5 个省略 gamma 的 config（4k, 4k_road, hud_capture, s3_start, 根 nfs4.yaml）→ 接受新 memory-verified default；三 legacy reference config（s1 0.68 / s2 0.695 / hud 0.68）与 capture.yaml 不动。已文档化后果。
- gates 重跑（新 binary）：canonical default numeric/raw PASS 7 pending [P208]；run8 numeric 8/8 raw pending [P208]；6-tick 6/6；113/113 断言；与 R689 逐字段同、8 traces masked 0 diff。
- 行为证明：s3_start（省略 gamma）旧 binary gamma 0.68×3285 → 新 0.982876718×3285；s1_road（显式 0.68）仍 0.68×3236；old-vs-new s3_start 只差 hash 与 gamma bytes。
- 其它 RenderConfig defaults 无 gamma 依赖。

## 3. s4-hudgamma692（`238675ef`→`bd79193a`）：fallback HUD hud_gamma 类型修复
- `lib.rs` draw_hud 的 4 个 GAMMA sites 用 `set_state_f32(..., f32)`（原来 `.to_bits()` 生成 StateValue::U32）→ 新 lines 10332/11421/11460/11554。
- `thrash.rs` GAMMA handler 经 `host_gamma_state`（F32-only）+ 测试；retail/journal HUD 路径不动。
- 验证：engine 268（那轮）、gfx 24；canonical default gate 不变（numeric/raw PASS 7、pending [P208]，无 fallback 警告、countdown 0.953125）→ retail HUD path。
- fallback functional trace：s1_road（hud_gamma=1.0, gamma=0.68）旧 6472 records 全 0.68 → 新：5516 records 1.0、956 records 0.68；顶点数不变（6472/53748）；16 draw-order swaps 为既存 nondeterminism。

## 4. 下一步
- 唯一 numeric pending P208（R690 pairing 最优）；参考观感未达最低通过（darker 已归因 legacy config）。
- 清理 `build/tmp/wt_round692_*` 与 target。
