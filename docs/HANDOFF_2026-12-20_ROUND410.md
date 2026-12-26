# Round 410 交接：MinGW long-double原型证明f80精度非残差源；闭合d≠x87 builder a4→需逐指令port

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。p4-hud实际编译运行MinGW GCC long-double C prototype(-O0 -mfpmath=387 -fno-fast-math，volatile long double)，live context+pano interior24闭合d→f32结果与double同：x6/24 exact,y0,rhw0；point0 x pred4509da41 exp4509da42(-1ULP),y pred42a0f994 exp42a0f9a2(-14),rhw pred3a56bb32 exp3a56bb39(-7)。→**f80精度不是残差源；闭合d与retail x87 builder构造的v13/v14/v15不同，必须逐指令port sub4CB1B0/sub4CA730构造a4**（flt5995BB=8/5995BF=16 fistp等、动态constants live值）。0ULP未达，总formula237；workspace5237；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据 build/recon/agent_round410/p4_hud/REPORT.md,ld_proto_result.json,ld_proto.c。
