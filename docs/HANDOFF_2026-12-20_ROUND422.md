# Round 422 交接：pure sub456C00 port仍11/15 calls/48/53verts exact，剩3顶点UV1ULP在clip插入点；未改engine，待Unicorn trace UV store修ULP+port builder纯公式

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。p4-hud：double t更差(47verts all exact)，f32 per-op同best，final inv double更差(36verts)，v94确为f32；mismatch全在clip插入点rec04_023(xmax)v idx2/3,rec06_023(ymin)u,v,rec07_012u,rec08_012u；orig角点全exact，几何/color exact→仅ymin/xmax clipped UV分子最后舍入；需Unicorn在v88[3]/v88[4]写store处记录x87中间值/指令trace。p4-next：upper+lower30/30 rows全字段raw exact oracle已闭合；纯Python/Rust port未全字段0ULP→未改Rust engine/未替换snapshot；builder→queue纯Rust公式尚未port(当前中间records为固定gstate1435 oracle，不可冒充动态公式)；未加死码/tests/gates/present。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据 build/recon/agent_round422/p4_hud/REPORT.md,uv_ulp_refine.json,p4_rival/REPORT.md,port_sub456c00.py,port_result.json。
