# Round 423 交接：pure port upper11/15calls48/53verts；lower9/15calls变体仍UV1ULP；Unicorn trace rec06_023显示UV交点重用t/写顺序异常；未改engine

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。p4-next用p4-hud pure port对lower oracle：x/y/z/rhw/color/spec全53/53exact,u45/53,v39/53;仅5/15calls全exact,10calls14bad顶点只差UV1ULP。变体uh=f32(out.uh-(out.uh-in.uh)*t)不先round乘积→lower9/15calls,u50,v47,bad14→6，upper仍11/15(u50/v50)。final inv=f32(1/rhw)正确，double inv退化。p4-hud Unicorn mem-write trace rec06_023：0x457588 t=3f138b42；0x4575a3 uh写两次dest0x67f3d4/67f3f8均39a42274；0x4575be vh均39a42274;rhw3a511bc7/3a511bc9；pure第二交点t3f138b42/uh39a42274一致，第一交点t3f138b41→uh39a42275(+1ULP)，actual两次39a42274且两次uh写间只观察一次t store；全局套用同triangle最后t会坏多个exact(36/53)非通用。仍48/53 vertices全8字段exact,11/15calls；未full exact→未接mirror sky总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据 build/recon/agent_round423/p4_hud/REPORT.md,uv_trace.json,trace_rec06.py/log,p4_rival/REPORT.md,lower_pureport_eval.json,eval_lower.py,test_uv_variants.py。
