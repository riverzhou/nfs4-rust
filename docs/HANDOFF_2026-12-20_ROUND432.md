# Round 432 交接：frac来源解出——forward.xz atan2相位 exact bits3f11d83a；seed=vB−(8+frac)*(vA−vB)，仍缺vA旋转

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。p4-hud/p4-next：v23=f32(atan2(forward.x,forward.z)/(2π)+0.5+0.22) bits3f11d83a=0.569705605506897 exact（eip4ca7a6 call sub547090;4ca7b6 call sub547250(a4[0],a4[8]);4ca7bb fadd[.5];4ca7c1 fld[.22];4ca7cc fstp[v23]）。frac=v23*16−round_nearest(v23*16)≈.115289688; seed=vB−(8+frac)*(vA−vB); vB=1200*normalized_horizontal_forward=[−972.123474,0,703.545349]。仍缺vA=[−695.842041,0,1085.296997],|vA|≈1289.211非1200,方向角122.666°vs vB144.106°Δ≈−21.4399°；sub547070/sub547090旋转/变换未decode；需trace4ca7d6..4ca8f5 helper/返回值/a4写入。其余链R430 recurrence17/17,R428 projection17/17,R425 clipper30calls106verts,R426 attrs全exact。未接engine总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据build/recon/agent_round432/p4_hud/REPORT.md,trace_args_result.json,trace_args.py/log;p4_rival/REPORT.md,trace_frac.py/log,trace_v23.py/log。
