# Round 427 交接：pure builder仍差1–3ULP；world arrays线性化简确认；未改engine

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。p4-hud：a6_world(bottom)/a5_world(top)线性：a6[0]=[-3214.2273,-8.642099,-2394.4797] bits c548e3a3/c10a460a/c515a7ad；a5[0]=同x,z,y1291.3579=a6.y+1300 exact；step=[276.2815,0,381.75146] bits438a2408/0/43bee030；x/z两行相同，sub4CA930 prev+step double→f32递推。用exact world arrays纯sub4CA9F0投影：out1 x15/17,y12/17,rhw12/17(max1/1/2ULP);out2 x15/17,y4/17,rhw13/17(max1/3/2ULP)；projection x87运算顺序差1–3ULP，未完成pose/focal→world seed/step→project pure builder；lower world未dump/推导。p4-next：queue attrs完全可纯Rust生成；a4→projection用Unicorn world arrays得out1 12/17 exact z/rhw17/17, out2 14/17 exact z/rhw17/17，dot求和/乘加括号/存储顺序未全复刻；缺pose/focal→a4 pure公式；不嵌固定queue冒充formula、未改engine。R425 pure Rust clipper30calls106verts全字段exact仍成立。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据 build/recon/agent_round427/p4_hud/REPORT.md,builder_partial.json;p4_rival/REPORT.md。
