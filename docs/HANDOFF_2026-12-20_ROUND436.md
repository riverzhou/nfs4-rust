# Round 436 交接：lower mirror sky rows17..31纯Rust公式接入engine——upper+lower30rows全字段raw u32 exact；workspace5239 tests/dense/sparse PASS；总formula267

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

离线无新抓帧。p4-hud解lower独立Y bits：top ybitsc10a4600=−8.64208984375,bottom c497148c=−1208.64208984375；upper top44a16b74,bottom c10a460a；x/z seed/delta同upper。公式lower y_bottom=f32(f32(0+(−cam_y))−1200),y_top=f32(f32(1200+(−cam_y))−1200)；upper a2=0,a3=1300。lower world→R428 projection17/17 x,y,rhw exact。p4-next改`retail_hud_formula_data.rs`：sky_raw_arrays(top_y_bits,bottom_y_bits);sky_lower_draw rows17..31复SkyV/sky_clip；lower records order[out2i,out2i+1,out1i+1,out1i],colorff667573,spec0,UVcanonical；mirror_vertices lower分支。新增test `mirror_sky_lower_rows17_to_31_match_journal_full_raw_u32` 15/15rows全字段raw u32==journal&indices;upper test仍PASS;targeted2 PASS;workspace5239passed;dense target/regression PASS;sparse22/22 PASS；mirror formula rows21→36；总formula-backed252→267；inventory5618 verified/0 untouched/751oos,purepartial0。pano rows32..41仍snapshot;reflected scene136/动态inputs/同state oracle未解。阶段4仍partial，阶段5关闭。present report-only日志build/recon/agent_round436/p4_rival/。
