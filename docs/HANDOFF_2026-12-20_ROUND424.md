# Round 424 交接：pure sub456C00 port修复成功——upper15/15calls、53/53vertices全8字段raw exact；根因prev-first crossing；lower待验，Rust接入待做

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。p4-hud发现crossing交点必须始终用polygon遍历顺序intersect(prev,cur)，不能因cur outside swap成outside-first；Retail循环v116=prev,v121=cur(即使prev inside),t=(prev.coord−bound)/(prev.coord−cur.coord),new=prev−(prev−cur)*t；代数等价但f32舍入不同。Round423 trace rec06第一个ymin交点actual t=3ed8e97d(0.4236564 prev inside rv0)非old3f138b42；改prev-first后uh39a42274 matches oracle。算法：uh=f32(u*rhw),vh=f32(v*rhw);f32 t/f32 stores;plane ymax,ymin,xmin,xmax;final inv=f32(1/rhw),u=f32(uh*inv),v=f32(vh*inv),z=f32(.2*(1-rhw)),color round-nearest floor(x+.5) pack,spec0；对比需cyclic rotate poly。**结果upper15/15calls、53/53vertices全8字段raw u32 exact，0 mismatch**。lower direct oracle本轮未验证。未改Rust engine/未接mirror sky，总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据 build/recon/agent_round424/p4_hud/REPORT.md,final_result.json,port_sub456c00.py；p4_rival/REPORT.md,test_uv_variants_ext.py。
