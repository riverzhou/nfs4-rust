# Round 411 交接：Unicorn CPU emulator直接执行retail sub_4CB3E0；upper out1 5/17点 x/y/rhw 0ULP exact；剩余tick globals未patch，z后处理待找

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。p4-hud用Unicorn CPU emulator直接执行retail sub_4CB3E0：安装unicorn2.1.4；映射pairfinal.full.bin 0x400000..0x900000，写Round406 live mirror context raw到0x828FE8；patch projection globals 0x5B0950=0x5B0954=−325.91259765625,0x680F98=1812.5,0x680F9C=104.0；EAX=828fe8从0x4CB3E0跑实际x87 sub4CB1B0+4CA730+4CA9F0，停在0x4CB48C(draw前)，dump stack out1@ebp−0x3d6,out2@ebp−0x5f6。**upper out1 5/17点 x/y/rhw原始bits与journal全等**：index5,8,9,10,11→upper rows1..3 vertex1、row7v0、row9v0、row11v0、row13v0。剩余12点near非exact因full.bin是另一tick sky globals(7C84A4..D0等)未patch；out2 y偏同因；不是指令错。out z=4494a852(~1189 v15)尚未做depth/z变换→journal z≈.1998需找后续公式。clip/UV/spec未做。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据 build/recon/agent_round411/p4_hud/REPORT.md,unicorn_result.json,unicorn_try.py。
