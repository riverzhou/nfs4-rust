# Round 420 交接：Unicorn FPCW027F直接执行retail sub456C00，upper rows1..15全字段raw exact oracle（待port纯公式/接入）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。p4-next按p4-hud约定在Unicorn FPCW027F直接执行retail sub456C00，upper rows1..15全部15行全字段(x/y/z/rhw/color/spec/u/v)逐raw bits exact（clip插入点/palette）。配方：R419 upper queue records(+0x40 4输入)；patch mirror bounds0x680F68=1380,6C=2245,70=14,74=311（否则main fullscreen clip错）；a1@eax ptrarray,a2@edx flags bytes,a3@bl OR;outcode x<1380→1,x>2245→2,y<14→8,y>311→4；FPCW027F from456C00；末尾写global0x680660+dword9E8000；EAX=count,count+2 final verts,count2 flatten[v0,v1,v2,v0,v2,v3]。rec04_023→row1,rec05_012→row2,rec05_023→row3,...rec11_012→row14,rec11_023→row15；15有效调用逐8u32×nv全等；records0–3/12–15全在屏外不draw。未接engine：需port纯公式或用oracle验证port；lower未直调。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据 build/recon/agent_round420/p4_rival/REPORT.md,upper_exact_final_rows.json,upper_calls_index.json,call456c00.py,call_upper_all.py。
