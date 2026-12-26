# Round 415 交接：exact raw端点接入clip/fan/UV原型残差~1ULP；发现sub4543D0/sub4584F0 double clipper；sub4CA190最终color/UV部分

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。p4-next用FPCW027F exact raw端点接入R409 S-H clip/fan/UV原型：upper maxdx1.064e-4px/dy6.01e-6/drhw2.705e-11/dz8.44e-9/du5.19e-8/dv6.93e-7；lower maxdx1.210e-4/dy6.89e-5/drhw2.705e-11/dz8.60e-9/du4.75e-7/dv2.30e-7；仍约1ULP非raw exact，未接。找到clipper候选sub_4543D0/sub_4584F0：double t=(out-bound)/(out-in),x=x1−(x1−x0)*t等（边界bits dword680F68..74/nearfar680F8C+flt5B0830/34 depth remap），与weighted homogeneous lerp不等价。p4-hud sub4CA190最终写4×32B Rvx；color=a34..a37|FF000000(caller from dword7C84C8/CC/D0 palette)，spec不覆写(spec0)，UV固定种子(0,0)(1,0)(1,1)(0,1)常量；journal clipped中间UV来自后续clip/raster；upper final颜色非base palette中间色baba94等最终混合stage未完成；clipped UV/sub456C00/sub454E60未验证；z law R412已证。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据 build/recon/agent_round415/p4_hud/REPORT.md,final_field_analysis.json,p4_rival/REPORT.md,clip_residual.json。
