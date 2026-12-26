# Round 409 交接：fan根/顺序全解（upper/lower46tri ordered topology闭合）；f80 x87重放未完成→仍无raw-exact mirror sky rows未接

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4整体仍partial；离线无新抓帧/无源码改动。p4-next：per-triangle S-H clip P→journal源fan S为循环右旋 `S[j]=P[(j−offset) mod n]`；lower offsets=[1,0×13,1]；upper=[3,2×14]；upper处理顺序swapped[(0,2,3),(0,1,2)]→row映射[1,0,3,2,5,4,7,6,9,8,11,10,13,12,14]；n4 flatten[S0,S1,S2,S0,S2,S3]6v6i,n3 3v3i；upper/lower各8条n4+7条n3→**46tri ordered topology全部闭合**。upper even rows UV seeds需q0=(1,0),q1=(1,1),q2=(0,0)，odd原seeds；uv≤6.3e-7/lower≤5.02e-6。ordered残差upper maxdx.000552/dy1.09e-5/rhw1.316e-9/dz8.18e-9；lower maxdx.000613/dy.001145/rhw1.442e-9/dz8.32e-9，仍f64非raw exact未接。

p4-hud x87：Windows numpy.longdouble=float64；/e/mingw64/bin/gcc16.2+objdump可用。sub4CB1B0 x87 flds/fsubs/fstps等；常量5BA2D8=[0,1,0,0,0],5995A3=.5,5995A7=6.2831802368,5995AB=.0625,5995BB=8,5995BF=16,7C8518=1200,7C857C=.2199999988,7C54A8=`[0,0,0]`(dynamic pairfinal0需live值)。f80逐指令重放未完成，0ULP未达。

总formula237；workspace5237；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。下一步继续MinGW inline x87/软件f80逐指令复现builder并raw exact；证据 build/recon/agent_round409/p4_hud/REPORT.md,x87_blockers.json,p4_rival/REPORT.md,fan_root_solution.json。
