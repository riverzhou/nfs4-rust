# Round 429 交接：a4 world seed/step/lattice反推、pure recurrence16/16 exact；闭式candidate仅21/51bits exact→仍缺pose→world a4精确x87顺序；未改engine

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。p4-hud确认world arrays pure recurrence：a6 seed bits c548e3a3/c10a460a/c515a7ad;a5 seed same x/z,y44a16b74;step438a2408/0/43bee030；for i=1..16 p[i]=f32(p[i−1]+step)16/16 exact。p4-next lattice lat_i=X0+(i−4)W X0−1939.1074,W471.19565→seed lat−3823.8904,step471.1959；闭式world_bottom=(fh.x*1200+right.x*q,−cam_y,fh.z*1200+right.z*q),world_top same x/z,y=1300−cam_y,q=lat_i/dot(right,right)，double→f32仅21/51components bits exact（y全exact,x/z余1–若干ULP，i0 x c548e3a2 vs actuala3,i5 z差7ULP）→sub4CB1B0/sub4CA730 x87矩阵/顺序未全复刻需trace。全链其他段pureRust exact：R428 projection a4→out17/17;R426 attrs;R425 clipper30calls106verts。仅剩pose→world a4舍入纯公式；未接engine总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据build/recon/agent_round429/p4_hud/REPORT.md,seed_step_recurrence.json;p4_rival/REPORT.md。
