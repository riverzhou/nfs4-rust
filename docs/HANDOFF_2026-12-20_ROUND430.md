# Round 430 交接：sub4CA930 world f32递推全解17/17 exact；缺口缩到每层首两seed vectors生成的x87序列；未改engine

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。p4-next：step=f32(a2[3]−a2[0]),f32(a2[4]−a2[1]),f32(a2[5]−a2[2]);out[0..5]=a2[0..5];for i=2..16 out[i]=f32(out[i−1]+step)。用R414 world first2+f32 step：a6/a5 x/z各17/17 raw bits exact,y exact。仅剩sub4CB1B0生成每层首两seed vectors(6floats)的x87序列未复刻：a6 seed0(-3214.227294921875,-8.642099380493164,-2394.479736328125) bits xc548e3a3 zc515a7ad;seed1(-2937.94580078125,同y,-2012.728271484375) bitsxc5379f22/zc4fb974e;a5同x/z,y1291.35791015625;step bits x438a2408=276.281494140625,z43bee030=381.75146484375,y0。p4-hud读sub4CA730 helper链(sub547090/sub547600范数/sub547250 atan2/sub547070/sub547030/sub4E99D0 wrap)未完成闭式。下一步Unicorn hook sub4CA930 entry读EDX六floats+watch sub4CB1B0/v74/v75写。R428 projection17/17exact;R425 clipper30/30calls106verts exact;R426 attrs明确。未改engine总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据build/recon/agent_round430/p4_rival/REPORT.md;p4_hud/REPORT.md,seed_formula_progress.json。
