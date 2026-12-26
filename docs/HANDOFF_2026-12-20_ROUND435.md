# Round 435 交接：upper mirror sky rows1..15纯Rust公式实际接入engine，全字段raw u32 exact；5238 tests/dense/sparse PASS；总formula-backed252

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

Round433 p4-hud闭合upper完整pure公式：u=normalize([fx,0,fz]);angle=atan2(u.x,u.z)*0.159154958;v23=f32(f32(angle+0.5)+0.22);frac=f32(v23*16−9);vB=f32(1200*u);stepdir=normalize(cross(−u,[0,1,0]−u));v27=f32(f32(1200*6.2831802368)*.0625)=471.2385254;step=f32(stepdir*v27);vA=f32(vB+step);step2=f32(vA−vB);seed_xz=f32(vB−f32((8+frac)*step2)),seed_y=−cam_y,top seed_y+1300；worldx/z递推delta bits438a2408/43bee030；串R428 projection→R426 attrs→R425 clipper→upper rows1..15全字段raw exact。R434发现lower有独立y舍入（lo_out2 vs fp279_out1差4bytes y at0,7,8,14),不能复用upper raw；lower bottom y=−1200−cam_y；lower仍snapshot。

R435实际改`crates/nfs4-engine/src/retail_hud_formula_data.rs` (+122/−2)；新增SkyV/sky_v/sky_out/sky_lerp/sky_cut/sky_clip/sky_pack/sky_upper_raw_arrays/sky_upper_draw；mirror_vertices rows1..15公式，rows17..31 lower/pano32..41 snapshot，lensflare/bezel不变。新增test `mirror_sky_upper_rows1_to_15_match_journal_full_raw_u32`：15行vertices全u32==journal VERTS且indices==INDICES。targeted test PASS；workspace5238passed；dense target/regression PASS；sparse22/22 PASS；mirror formula6→21，总formula-backed237→252；inventory5618 verified/0 untouched/751oos，purepartial0。present report-only logs在build/recon/agent_round435/p4_rival/。无retail/新抓帧，不看参考图/MAE。阶段4仍partial：lower rows17..31独立y舍入/pano/reflected scene136等未解；阶段5关闭。
