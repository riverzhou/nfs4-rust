# Round 414 交接：FPCW=0x027F(53bit)后所有visible原始lattice角点x/y/rhw 0ULP exact；z law 788/788 exact；仍差clip交点/UV/color/spec未接mirror sky

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

阶段4仍partial；离线无新抓帧/无源码改动。Round413 Unicorn内存读trace50 globals两dump/patch后相同→无缺失tick globals；默认FPCW037F仅5/17 triple exact。**设UC_X86_REG_FPCW=0x027F(x87 precision53-bit)后 upper_out1 visible idx5..11 7/7 x/y/rhw raw bits exact0ULP**。p4-next确认upper out2是顶行y−168未clip输出；lower sub4CB610 stop0x4CB6B4, pano sub4CB810 stop0x4CBAE6。FPCW027F全可见：upper_out1 idx5..11 7/7；lower_out2 top idx5..11 7/7；pano_out1/2 idx5..11、pano_out3 idx4..10各7/7；所有visible原始lattice角点x/y/rhw raw0ULP。R412 z=0.2f32*(1−rhw) 788/788 z bits exact。原始格点x/y/rhw/z全闭。
仍未整行raw exact：clip交点/插值未逐bit验收；最终color/palette/spec未闭(raw中间FFFFFFFF/0,后续sub456C00生成)；UV未0ULP(raw u=v0/clip插值/upper even seeds仅~1e-6–1e-5)；需R409 fan根/顺序+FPCW027F raw实际clipper算术。无完整row全字段raw u32相等→未接mirror_vertices；总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据 build/recon/agent_round413/p4_hud/REPORT.md,unicorn_fpcw_result.json；agent_round414/p4_hud/REPORT.md,results.json；p4_rival/REPORT.md,exact_raw_audit_fpcw027f.json。
