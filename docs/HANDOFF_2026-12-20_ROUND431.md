# Round 431 交接：seed生成Unicorn trace：vB/vA→step/vB8→frac→seed exact组合；仍缺vA旋转角和frac输入源；未改engine

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。p4-hud：hook sub4CA930 entry得p0/p1；memory write trace sub4CA730/sub4CB1B0得所有中间world vector。组合：vB=1200*normalized_horizontal_forward=[−972.12347,0,703.54535];vA(rotated)=[−695.84204,0,1085.297];step=vA−vB=[276.281433,0,381.751648];step*8=[2210.251,0,3054.013];vB8=vB−8step=[−3182.375,−8.642099,−2350.4678];读float[ebp+0x24]*16→round→frac≈.1152895;temp=frac*step;seed=vB8−frac*step=[−3214.2273,−8.642099,−2394.4797] exact;a5=a6+up*1300。trace EIPs4ca858 vB,4ca8f5 vA,4cb20d step,4cb252 vB8,4cb29c frac read,4cb2fe seed。仍缺：vA从ctx如何旋转(sub547250 atan2+angle约22.5°)和frac输入*(float*)(ebp+0x24)来源/值(≈.1152895)。p4-next：step方向≈normalized right，dot(step,right)=471.1956≈W但差~1e-6；sub4CA730 helper链x87 trig/axis需port。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据build/recon/agent_round431/p4_hud/REPORT.md,seed_trace.json,trace_seed_writes.log;p4_rival/REPORT.md。
