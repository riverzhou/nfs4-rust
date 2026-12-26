# Round 587 交接：object_origin metadata重加但默认behavior-neutral：exact/approx skip object_origin unless NFS4_FRD_OBJECT4_EXACT=1；bypass=object4实验失败extra23→516/regression，否决。noenv baseline m6543/v12/e23/workspace5251保持。TRE2/SNGP/STR3 kind4 object raw quads不走raw4 drawquad;需真实drawtri/fan/billboard路径。源码debug-only已commit；docs本轮简记

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；R587 p4-next debug-only Rust:
- track.rs StaticFrdQuadDebug.object_origin恢复；block.objects/global objects kind4 unique4 raw metadata→17094 quads(原16836+258 object-origin)
- lib.rs exact main/approx loop `if object_origin && NFS4_FRD_OBJECT4_EXACT !=1 {continue;}`默认object-origin不进入exact/sector/layer selector/counters，只debug provenance；NFS4_FRD_OBJECT4_EXACT=1才纳入诊断
- NFS4_FRD_QUAD_BYPASS_CPU_CLIP=object4：object_origin quads放raw4 dualtri map，默认exact不删，clip可找到
Gate best D+window+union+object+layer exact full oracle:P327 noenv baseline m6543/v12/e23/P328PASS log17094 metadata但exact处理16836 identicalR582;bypassobject4 m6543/v12/**e516(+493)**/P328PASS log bypass258raw quads/raw4 dualtri;不可用。workspace5251passed。noenv behavior-neutral确认；R585 regression not repeated。下一步object4真实driver path需drawtri/fan/alpha/billboard provenance。
