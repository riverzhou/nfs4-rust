# Round 428 交接：sub4CA9F0纯Rust projection exact——a6/a5 world arrays→out1/out2 17/17 x/y/z/rhw raw0ULP；仅剩pose→world数组builder纯公式未port→未接engine

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。修正R427错比旧FPCW out arrays：用R413 FPCW027F out1/out2。正确纯projection：v13/v14/v15 dot double left-assoc RIGHT/UP/FWD;rhw=f32(1.0f64/v15 as f64);x=f32((F as f64)*(rhw as f64)*(v13 as f64)+(CX as f64));y同CY;z=v15;F−325.91259765625,CX1812.5,CY104；中间不先round f32只最终写输出cast。独立Rust projection_port.rs:a6_world→out1和a5_world→out2 x/y/z/rhw全17/17 bits exact0bad。当前：pose/focal→a6/a5 world arrays(sub4CB1B0/sub4CA730 x87 FPCW027F)纯Rust仍缺；world→out exact；queue attrs可纯Rust；R425 pureRust clipper30/30calls106verts全字段exact。未用固定oracle嵌engine，mirror sky未接总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据build/recon/agent_round428/p4_rival/REPORT.md,projection_port.rs;p4_hud/REPORT.md,projection_exact.json。
