# 全量逆向函数清单（6369 个函数）— 2026-12-18 新建

> 回答用户的问题「逆向出来的代码所有算法函数建立清单列表了吗？」：
> 有了一份**地址级全量清单**（`docs/data/function_inventory.json`，6369 条），
> 但**语义分类/逐函数对齐还远没做完**：4946 条 category=unknown（其中 4240 条非 lib/thunk）。
> 同样，内存 dump 也**没有彻底解析完**（见 §Dump 覆盖）。
>
> **2026-12-25 Round 663 末最新计数**：`verified=5618`,`partial=0`,`analysis_only=0`,`out_of_scope=751`（总6369）——**inventory partial 清零**：`sub_464C40` 经 full-body dump-code oracle（9 场景×7 dump=63 runs）verified。Round 653–662 为阶段 4（inventory 未变）；Round 663 另见 `docs/HANDOFF_2026-12-21_ROUND663.md`（阶段 4 gate numeric PASS [P327,P328,P447,P448]、raw-bit PASS [P327,P328,P448]、6-tick 多帧 PASS；阶段 1 gaps 44→43）。
>
> **2026-12-25 Round 652 末最新计数**：`verified=5617`,`partial=1`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 652：**4651A0** 经 full-body dump-code oracle 重证（76 场景 ×7=532 runs；修复 2 处模型错误：453090==1 → 5B26DE=0；v9=0 终结符落 index 1）→ verified；**464C40 仍 partial**（唯一）。`cargo test --workspace` **10613 passed / 0 failed**；`nfs4-align --lib` 10143 passed。
>
> **2026-12-25 Round 651 末最新计数**：`verified=5616`,`partial=2`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 651：+2 verified（4D8050 全函数 oracle FPCW=0x027F、51C6D0 post-dispatch 329/329 指令 oracle）；**降级 1 行 sub_4651A0**（原 dump 值证据 == nfs4.exe .data 静态初值，不构成证据）。剩 partial：464C40、4651A0。`cargo test --workspace` **10611 passed / 0 failed**；`nfs4-align --lib` 10141 passed。
>
> **2026-12-25 Round 650 末最新计数**：`verified=5615`,`partial=3`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 650：partial 解锁第十三波（5 子代 ×1–2 行；子代不编译）→ **+6 verified**（a0 2、a1 1、a2 0、a3 2、a4 1）。剩 3 partial：4D8050 / 464C40 / 51C6D0。模型纠错：450190 恒返回 1、476460 mode5 需 0-based、4D8050 clip 用 signed-bit 比较、588188 状态表 29 项、588438 bias 舍入。`cargo test --workspace` **10605 passed / 0 failed**；`nfs4-align --lib` 10135 passed。
>
> **2026-12-24 Round 649 末最新计数**：`verified=5609`,`partial=9`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 649：partial 解锁第十二波（8 子代 ×2–3 行；子代不编译）→ **+11 verified**（a0 3、a1 2、a2 1、a3 2、a4 0、a5 0、a6 1、a7 2）。模型纠错：4764E0 value ids、588CE0 copy 源 a1+2100、486500 16-bit 拷贝、528D40 新模型、432FE0 外门。`cargo test --workspace` **10595 passed / 0 failed**；`nfs4-align --lib` 10125 passed。
>
> **2026-12-24 Round 648 末最新计数**：`verified=5598`,`partial=20`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 648：partial 解锁第十一波（8 子代 ×4–5 行；子代不编译）→ **+16 verified**（z0 4、z1 2、z2 1、z3 1、z4 2、z5 3、z6 2、z7 1）。纠错：487D30 对象 method table 在 object+0x34、464200 dialog 552 非零 widget、49C440 读 Car.CDB、51B210 ECX=1。`cargo test --workspace` **10579 passed / 0 failed**；`nfs4-align --lib` 10109 passed。
>
> **2026-12-24 Round 647 末最新计数**：`verified=5582`,`partial=36`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 647：partial 解锁第十波（8 子代 ×5–6 行；子代不编译）→ **+10 verified**（y0 0、y1 0、y2 0、y3 1、y4 1、y5 5、y6 3、y7 0）。模型/证据纠错：40E610 81C predicate（>1）、450B50 应为 .DAM 后缀、432FE0 入参、49FF10 7C4808 措辞。`cargo test --workspace` **10560 passed / 0 failed**；`nfs4-align --lib` 10090 passed。
>
> **2026-12-24 Round 646 末最新计数**：`verified=5572`,`partial=46`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 646：partial 解锁第九波（8 子代 ×8–9 行；子代不编译）→ **+21 verified**（x0 1、x1 1、x2 0、x3 8、x4 5、x5 5、x6 1、x7 0）。模型纠错：413A80 无符号余数、556A60 v17=0x3FF/a2=EDX、489280 vsprintf 无界、406D20 negative heading +1.0、528D40 v71/camera kind。`cargo test --workspace` **10542 passed / 0 failed**；`nfs4-align --lib` 10072 passed。
>
> **2026-12-24 Round 645 末最新计数**：`verified=5551`,`partial=67`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 645：partial 解锁第八波（8 子代 ×11–12 行；子代不编译）→ **+30 verified**（w0 1、w1 6、w2 1、w3 10、w4 1、w5 2、w6 8、w7 1）。模型纠错：587FB0 per-lane bank、4BAAA0 anchor len≥194、406D70 1 ULP。`cargo test --workspace` **10523 passed / 0 failed**；`nfs4-align --lib` 10053 passed。
>
> **2026-12-24 Round 644 末最新计数**：`verified=5521`,`partial=97`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 644：partial 解锁第七波（8 子代 ×15–16 行；子代不编译）→ **+27 verified**（v0 5、v1 13、v2 1、v3 2、v4 0、v5 1、v6 1、v7 4）。合并后修 6 处子代测试/模型问题（4EF920 descriptor 位、44FC80 j>=0、553340 STYLE_B slot16、4B45A0 hidden、4A3E20 ordinal_ranks、47C2C0 deadline）。`cargo test --workspace` **10494 passed / 0 failed**；`nfs4-align --lib` 10024 passed。
>
> **2026-12-24 Round 643 末最新计数**：`verified=5494`,`partial=124`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 643：partial 解锁第六波（8 子代 ×18–19 行；子代不编译）→ **+28 verified**（u0 4、u1 2、u2 6、u3 10、u4 3、u5 0、u6 1、u7 2）。模型纠错：455870 mask 返回 (hi<<8)|lo；523520 fistp round-to-nearest-even（1466/1466）。`cargo test --workspace` **10466 passed / 0 failed**；`nfs4-align --lib` 9996 passed。
>
> **2026-12-24 Round 642 末最新计数**：`verified=5466`,`partial=152`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 642：partial 解锁第五波（8 子代 ×21–22 行；子代不编译）→ **25 条 ledger 行 verified**（唯一函数 +22；t0 5、t1 2、t2 1、t3 2、t4 3、t5 8、t6 2、t7 2）。合并后修 4 处测试期望（537F30 clip flag、56DF30 pop 前置状态、56E3A0 callback 返回值、409300 gate 极性）。`cargo test --workspace` **10438 passed / 0 failed**；`nfs4-align --lib` 9968 passed。
>
> **2026-12-24 Round 641 末最新计数**：`verified=5444`,`partial=174`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 641：partial 解锁第四波（8 子代 ×25 行；子代不编译）→ **+25 verified**（s0 2、s1 2、s2 2、s3 2、s4 4、s5 7、s6 3、s7 3）。合并后修 4 处（借用 old_head、i32 字面量、47C4F0 逐 dump words、442AB0 VALID 计数）。`cargo test --workspace` **10414 passed / 0 failed**；`nfs4-align --lib` 9944 passed。
>
> **2026-12-24 Round 640 末最新计数**：`verified=5419`,`partial=199`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 640：partial 解锁第三波（8 子代 ×31–32 行；**子代不编译**，lead 合并后一次 cargo test）→ **+53 verified**（r0 13、r1 6、r2 4、r4 1、r5 15、r6 5、r7 9；r3 0 但 3 处数据修正）。`cargo test --workspace` **10391 passed / 0 failed**；`nfs4-align --lib` 9921 passed。合并后修 3 处测试/编译问题（13-tuple Debug、packet nibble、extended_info 字段）。下一波继续。
>
> **2026-12-24 Round 639 末最新计数**：`verified=5366`,`partial=252`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 639：partial 解锁第二波（8 子代 ~36 行/组）→ **+34 verified**（q0 1、q1 5、q2 5、q4 8、q5 10、q6 5；q3/q7 无升级）。期间再次 OOM（8 并发 cargo test 崩 DSH）→ 杀孤儿 cargo、从 worktree 恢复未提交编辑、修 2 个残留失败测试后集成。`cargo test --workspace` **10345 passed / 0 failed**。下一波注意：并发编译 agent ≤2–3。
>
> **2026-12-24 Round 638 末最新计数**：`verified=5332`,`partial=286`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 638：① 代码精简 `obs_row!` 宏（43 表/4425 行→1行/项，−16K 行）；② **partial 解锁 22 行**：8 子代 × ~39 行复查（TEB/线程栈新证据层、inline-hook 归一化 code pin、caller 持久化输出、road_height 24/24 bit-exact 等）。`cargo test --workspace` **10319 passed / 0 failed**；`nfs4-align` 1,004,169 行。剩余 286 partial 多需新 runtime 采集。
>
> **2026-12-24 Round 636 末（代码梳理，不改计数）**：`verified=5310`,`partial=308`,`analysis_only=0`,`out_of_scope=751`（总6369）。Round 636 = **代码梳理**：684 个对齐模块（1,022,772 行）从 `nfs4-engine` 拆到新 crate **`crates/nfs4-align`**（9836 tests，全过）；`nfs4-engine` 现 40,187 行 / 208 tests；新增 `nfs4-align/src/common.rs`（DUMPS/FnMeta/ObsRow/obs）并 alias 59 FnMeta+49 ObsRow+240 DUMPS 常量；5,487 处 ledger rust_impl 路径改为 `crates/nfs4-align/src/...`；`cargo test --workspace` **10306 passed / 0 failed**。后续继续精简（obs 表宏化、去重复 helper 等）。
>
> **2026-12-24 Round 635 末最新计数**：`verified=5310`,`partial=308`,`analysis_only=0`,`out_of_scope=751`,`untouched=0`（总6369）。Round 635：最后 65 个 T2（1547–6130 B，按字节均衡分 8 组 LF/LG/LH/LI/LJ/LK/LL/LM）**全部 verified** → **analysis_only 归零**。新模块 retail_dump_align635_{lf,lg,lh,li,lj,lk,ll,lm}.rs；`cargo test --workspace` **10306 passed / 0 failed**。**注意：analysis_only=0 ≠ 整体完成** — 仍有 308 partial、Stage1 45 gap、Stage4 partial（默认 extra 1821、debug env 未 promote）、阶段5未开始。两次 DSH 崩溃(OOM)已恢复；此后 cargo 测试串行（CARGO_BUILD_JOBS=1 PROFILE_TEST_DEBUG=0）。
>
> **2026-12-24 Round 634 末最新计数**：`verified=5245`,`partial=308`,`analysis_only=65`,`out_of_scope=751`,`untouched=0`（总6369）。Round 634：8 子代 ×24 = 192（KX、KY、KZ、LA、LB、LC、LD、LE，704–1544 B，T2 callers=0/1）→ **192 verified**（0 partial）。**DSH 10:43 崩溃**后由 6 个 takeover 修复 kz/ld/ky/la/lc/le 并集齐 ledger；新模块 retail_dump_align634_{kx,ky,kz,la,lb,lc,ld,le}.rs；`cargo test --workspace` **10233 passed / 0 failed**。T2 已做 877/941，剩 65（1547–6130 B）。阶段4仍 partial、阶段5未开始。
>
> **2026-12-24 Round 633 末最新计数**：`verified=5053`,`partial=308`,`analysis_only=257`,`out_of_scope=751`,`untouched=0`（总6369）。Round 633：**用户要求每子代翻倍 → 8 子代 ×24 = 192**（KP–KW，259–698 B，T2 callers=0/1）→ **191 verified + 1 partial**（`sub_496260` 4/7 pin）。新模块 retail_dump_align633_{kp,kq,kr,ks,kt,ku,kv,kw}.rs；`cargo test --workspace` **10033 passed / 0 failed**。T2 已做 685/941，剩 257（704–6130 B）。阶段4仍 partial、阶段5未开始。
>
> **2026-12-24 Round 632 末最新计数**：`verified=4862`,`partial=307`,`analysis_only=449`,`out_of_scope=751`,`untouched=0`（总6369）。Round 632：T2 继续 8 子代 ×12 = 96（KH–KO，574–801 B，callers=2）→ **94 verified + 2 partial**（`sub_4E8A30` 2/7 pin、`sub_51E990` 6/7 pin → partial）。新模块 retail_dump_align632_{kh,ki,kj,kk,kl,km,kn,ko}.rs；`cargo test --workspace` **9832 passed / 0 failed**。T2 已做 493/941，剩 449。**用户指示：每子代函数数再翻倍** → Round 633 起 24/子代。阶段4仍 partial、阶段5未开始。
>
> **2026-12-24 Round 631 末最新计数**：`verified=4768`,`partial=305`,`analysis_only=545`,`out_of_scope=751`,`untouched=0`（总6369）。Round 631：T2 继续 8 子代 ×12 = 96（JZ–KG，446–573 B，callers=2）→ **95 verified + 1 partial**（`sub_51BEC0` pause 入口 hook → partial）。新模块 retail_dump_align631_{jz,ka,kb,kc,kd,ke,kf,kg}.rs（104 tests）；`cargo test --workspace` **9728 passed / 0 failed**。T2 已做 397/941，剩 545。阶段4仍 partial、阶段5未开始。
>
> **2026-12-24 Round 630 末最新计数**：`verified=4673`,`partial=304`,`analysis_only=641`,`out_of_scope=751`,`untouched=0`（总6369）。Round 630：T2 继续 8 子代 ×12 = 96（JR–JY，370–446 B，callers=2）**全部 verified**。新模块 retail_dump_align630_{jr,js,jt,ju,jv,jw,jx,jy}.rs（104 tests）；`cargo test --workspace` **9624 passed / 0 failed**。T2 已做 301/941，剩 641。阶段4仍 partial、阶段5未开始。
>
> **2026-12-24 Round 629 末最新计数**：`verified=4577`,`partial=304`,`analysis_only=737`,`out_of_scope=751`,`untouched=0`（总6369）。Round 629：T2 继续 8 子代 ×12 = 96（JJ–JQ，302–370 B，callers=2）**全部 verified**。新模块 retail_dump_align629_{jj,jk,jl,jm,jn,jo,jp,jq}.rs（104 tests）；`cargo test --workspace` **9520 passed / 0 failed**。T2 已做 205/941，剩 737。阶段4仍 partial、阶段5未开始。
>
> **2026-12-24 Round 628 末最新计数**：`verified=4481`,`partial=304`,`analysis_only=833`,`out_of_scope=751`,`untouched=0`（总6369）。Round 628：T2（≥257 B）开工 — **ja 12** + jb–ji 8 子代 96（jb 13 含最后 T1 `sub_514E50`）→ **+109 verified**，T1 清零；T2 已做 109/941。新模块 retail_dump_align628_{ja,jb,jc,jd,je,jf,jg,jh,ji}.rs（124 tests）；`cargo test --workspace` **9416 passed / 0 failed**。T2 剩 832。阶段4仍 partial、阶段5未开始。
>
> **2026-12-24 Round 627 末（中断恢复）最新计数**：`verified=4372`,`partial=304`,`analysis_only=942`,`out_of_scope=751`,`untouched=0`（总6369）。Round 627 的 8 子代（IG–IN，各 26 个 T1，callers=0，139–255 B）在 12-22 中断后由 7 个 takeover 子代补齐 ledger/测试并集成 → **+208 verified**（全部 verified，0 partial）。`cargo test --workspace` **9306 passed / 0 failed**（含 Round628 ja 模块）。随后 Round 628 首批 batch-ja（12 个 T2，257–270 B）→ **verified=4384**, analysis_only=930；Round628 jb–ji（8 子代×12，jb 含最后 T1 `sub_514E50`）进行中。阶段4仍 partial、阶段5未开始。
>
> **2026-12-22 Round 626 末最新计数**：`verified=4164`,`partial=304`,`analysis_only=1150`,`out_of_scope=751`,`untouched=0`（总6369）。8 子代 ×26 = 208 个 T1 函数（callers=0 段，85–139 B）**全部 verified**（HY–IF）。新模块 retail_dump_align626_{hy,hz,ia,ib,ic,id,ie,if}.rs（185 tests）；`cargo test --workspace` **9086 passed / 0 failed**。T1 剩 209 个（下轮 208 → 余 1，然后转 T2 ≥257 B）。阶段4仍 partial、阶段5未开始。
>
> **2026-12-22 Round 625 末最新计数**：`verified=3956`,`partial=304`,`analysis_only=1358`,`out_of_scope=751`,`untouched=0`（总6369）。按用户指示放大批次：8 子代 ×26 = 208 个 T1 函数（HQ–HX）→ **206 verified + 2 partial**（`sub_4E5CF0`、`sub_4EADA0` 栈残留 → partial）。新模块 retail_dump_align625_{hq,hr,hs,ht,hu,hv,hw,hx}.rs（197 tests）；`cargo test --workspace` **8901 passed / 0 failed**。T1 剩 417 个。注：hw 子代上下文耗尽，接手子代 hw2 同 worktree 完成（26/26 verified）。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 624 末最新计数**：`verified=3750`,`partial=302`,`analysis_only=1566`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T1 65–256 B：8 子代 ×14 = 112 个函数（192–228 B，callers=1 段）→ **111 verified + 1 partial**（HI–HP；`sub_588378` 首轮读未初始化栈槽 → partial）。新模块 retail_dump_align624_{hi,hj,hk,hl,hm,hn,ho,hp}.rs（113 tests）；`cargo test --workspace` **8704 passed / 0 failed**。T1 剩 625 个。**用户指示：每子代多处理函数、每批跑长一点** → 下轮起 8×26=208/轮。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 623 末最新计数**：`verified=3639`,`partial=301`,`analysis_only=1678`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T1 65–256 B 分层批量：8 子代 ×14 = 112 个函数（165–191 B，callers=1 段）**全部 verified**（HA–HH）。新模块 retail_dump_align623_{ha,hb,hc,hd,he,hf,hg,hh}.rs（120 tests）；`cargo test --workspace` **8591 passed / 0 failed**。T1 剩 737 个。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 622 末最新计数**：`verified=3527`,`partial=301`,`analysis_only=1790`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T1 65–256 B 分层批量：8 子代 ×14 = 112 个函数（134–165 B，callers=1 段）**全部 verified**（GS–GZ）。新模块 retail_dump_align622_{gs,gt,gu,gv,gw,gx,gy,gz}.rs（120 tests）；`cargo test --workspace` **8471 passed / 0 failed**。T1 剩 849 个。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 621 末最新计数**：`verified=3415`,`partial=301`,`analysis_only=1902`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T1 65–256 B 分层批量：8 子代 ×14 = 112 个函数（111–133 B，callers=1 段）**全部 verified**（GK–GR）。新模块 retail_dump_align621_{gk,gl,gm,gn,go,gp,gq,gr}.rs（118 tests）；`cargo test --workspace` **8351 passed / 0 failed**。T1 剩 961 个。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 620 末最新计数**：`verified=3303`,`partial=301`,`analysis_only=2014`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T1 65–256 B 分层批量：8 子代 ×14 = 112 个函数（94–111 B，callers=1 段）**全部 verified**（GC–GJ）。新模块 retail_dump_align620_{gc,gd,ge,gf,gg,gh,gi,gj}.rs（119 tests）；`cargo test --workspace` **8233 passed / 0 failed**。T1 剩 1073 个。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 619 末最新计数**：`verified=3191`,`partial=301`,`analysis_only=2126`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T1 65–256 B 分层批量：8 子代 ×14 = 112 个函数（79–93 B，callers=1 段）**全部 verified**（FU–GB）。新模块 retail_dump_align619_{fu,fv,fw,fx,fy,fz,ga,gb}.rs（120 tests）；`cargo test --workspace` **8114 passed / 0 failed**。T1 剩 1185 个。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 618 末最新计数**：`verified=3079`,`partial=301`,`analysis_only=2238`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T1 65–256 B 分层批量：8 子代 ×14 = 112 个函数（65–79 B，callers=1 段）**全部 verified**（FM–FT）。新模块 retail_dump_align618_{fm,fn,fo,fp,fq,fr,fs,ft}.rs（118 tests）；`cargo test --workspace` **7994 passed / 0 failed**。T1 剩 1297 个。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 617 末最新计数**：`verified=2967`,`partial=301`,`analysis_only=2350`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T1 65–256 B 分层批量：8 子代 ×14 = 112 个函数（142–252 B）**全部 verified**（FE–FL）。新模块 retail_dump_align617_{fe,ff,fg,fh,fi,fj,fk,fl}.rs（119 tests）；`cargo test --workspace` **7876 passed / 0 failed**。T1 剩 1409 个。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 616 末最新计数**：`verified=2855`,`partial=301`,`analysis_only=2462`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T1 65–256 B 分层批量：8 子代 ×14 = 112 个函数（85–142 B）**全部 verified**（EW–FD）。新模块 retail_dump_align616_{ew,ex,ey,ez,fa,fb,fc,fd}.rs（122 tests）；`cargo test --workspace` **7757 passed / 0 failed**。T1 剩 1521 个。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 615 末最新计数**：`verified=2743`,`partial=301`,`analysis_only=2574`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T0 ≤64 B 全部清空（EO–ER 91 个）+ T1 65–256 B 开始（ES–EV 4×14=56）→ +147 verified。新模块 retail_dump_align615_{eo,ep,eq,er,es,et,eu,ev}.rs（140 tests）；`cargo test --workspace` **7635 passed / 0 failed**。T1 剩 1633 个。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 614 末最新计数**：`verified=2596`,`partial=301`,`analysis_only=2721`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T0 分层批量：8 子代 ×28 = 224 个 ≤64 B tiny 函数（callers=0 段）**全部 verified**（EG–EN）。新模块 retail_dump_align614_{eg,eh,ei,ej,ek,el,em,en}.rs（168 tests）；`cargo test --workspace` **7495 passed / 0 failed**。T0 剩余 91 个。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 613 末最新计数**：`verified=2372`,`partial=301`,`analysis_only=2945`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T0 分层批量：8 子代 ×28 = 224 个 ≤64 B tiny 函数（callers=0 段）**全部 verified**（DY–EF）。新模块 retail_dump_align613_{dy,dz,ea,eb,ec,ed,ee,ef}.rs（125 tests）；`cargo test --workspace` **7327 passed / 0 failed**。T0 剩余 315 个。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 612 末最新计数**：`verified=2148`,`partial=301`,`analysis_only=3169`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T0 分层批量：8 子代 ×28 = 224 个 ≤64 B tiny 函数 → 223 verified + 1 partial（43A620）。新模块 retail_dump_align612_{dq,dr,ds,dt,du,dv,dw,dx}.rs（228 tests）；`cargo test --workspace` **7202 passed / 0 failed**；子代 cargo 加 CARGO_BUILD_JOBS=2（CPU 负载 ~59%）。T0 剩余 539 个。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 611 末最新计数**：`verified=1925`,`partial=300`,`analysis_only=3393`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 T0 分层批量：8 子代 ×28 = 224 个 ≤64 B tiny 函数**全部 verified**（DI–DP）。新模块 retail_dump_align611_{di,dj,dk,dl,dm,dn,do,dp}.rs（229 tests）；`cargo test --workspace` **6974 passed / 0 failed**。T0 剩余 763 个。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 610 末最新计数**：`verified=1701`,`partial=300`,`analysis_only=3617`,`out_of_scope=751`,`untouched=0`（总6369）。本轮切换到**分层批量**：8 子代 ×28 个 ≤64 B tiny 函数（224 个）→ **218 verified + 6 partial**（35 分钟，上一轮 44 verified/50 分钟）；共享 `tools/research/dump_align_kit.py`、表驱动模块、子代只跑定向 test。新模块 retail_dump_align610_{da,db,dc,dd,de,df,dg,dh}.rs（175 tests）；`cargo test --workspace` **6745 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 609 末最新计数**：`verified=1483`,`partial=294`,`analysis_only=3841`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch BY–CF 各 8 函数（64 个 analysis_only → 44 verified + 20 partial）。新增 `tools/research/dump_align_kit.py`（共享 dump 读取/code_pin/ledger 校验）+ `docs/data/abs_refs_round609.json`（7 份 dump 绝对引用扫描：2050/3905 有引用，222 个零 caller 零引用）。新模块 retail_dump_align609_{by,bz,ca,cb,cc,cd,ce,cf}.rs（84 tests）；`cargo test --workspace` **6570 passed / 0 failed**。已清 574GB 旧 target dir + 106GB cargo_targets + 39.5GB incremental + 旧 worktree；D: 剩 ~654GB。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 608 末最新计数**：`verified=1439`,`partial=274`,`analysis_only=3905`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch BQ–BX 各 8 函数（64 个 analysis_only → 44 verified + 20 partial）+ 修 sub_40D2E0 舍入（_CHP CW=0x1F7F RC=11 → truncate；2052.905→2052）。新模块 retail_dump_align608_{bq,br,bs,bt,bu,bv,bw,bx}.rs（80 tests）；`cargo test --workspace` **6486 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 607 末最新计数**：`verified=1395`,`partial=254`,`analysis_only=3969`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch BI–BP 各 8 函数（64 个 analysis_only → 53 verified + 11 partial）。新模块 retail_dump_align607_{bi,bj,bk,bl,bm,bn,bo,bp}.rs（+consts，72 tests）；`cargo test --workspace` **6406 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 606 末最新计数**：`verified=1342`,`partial=243`,`analysis_only=4033`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch BA–BH 各 8 函数（64 个 analysis_only → 59 verified + 5 partial）。新模块 retail_dump_align606_{ba,bb,bc,bd,be,bf,bg,bh}.rs（72 tests）；`cargo test --workspace` **6334 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 605 末最新计数**：`verified=1283`,`partial=238`,`analysis_only=4097`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch AS–AZ 各 8 函数（64 个 analysis_only → 53 verified + 11 partial）。新模块 retail_dump_align605_{as,at,au,av,aw,ax,ay,az}.rs（75 tests）；`cargo test --workspace` **6262 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 604 末最新计数**：`verified=1230`,`partial=227`,`analysis_only=4161`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch AK–AR 各 8 函数（64 个 analysis_only → 37 verified + 27 partial）+ 修 sub_4B9290 舍入（0x546C28 CW=0x1F7F RC=11 → truncate 不是 rint；−41×0.511811→−20）。新模块 retail_dump_align604_{ak,al,am,an,ao,ap,aq,ar}.rs（78 tests）；`cargo test --workspace` **6187 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 603 末最新计数**：`verified=1193`,`partial=200`,`analysis_only=4225`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch AC–AJ 各 8 函数（64 个 analysis_only → 41 verified + 23 partial）。新模块 retail_dump_align603_{ac,ad,ae,af,ag,ah,ai,aj}.rs（+consts，76 tests）；`cargo test --workspace` **6109 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 602 末最新计数**：`verified=1152`,`partial=177`,`analysis_only=4289`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch AC–AI 各 8 函数（56 个 analysis_only → 43 verified + 13 partial）+ bugfix-old 修 4 个旧 helper（SUB_481A00_DWORD_5CEBA0→0x5CEBA0、sub_567300 lane+0x40、sub_4ef160 漏清零、upgrade54 table+0x20C f32 48/48 bit-exact，+3 tests）。新模块 retail_dump_align602_{ac,ad,ae,af,ag,ah,ai}.rs（+consts，64 tests）；`cargo test --workspace` **6033 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 601 末最新计数**：`verified=1109`,`partial=164`,`analysis_only=4345`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch V–AB 各 8 函数（56 个 analysis_only → 32 verified + 24 partial）+ R593-E Hot Pursuit 采集两次：capture_E 用自定义 Up/Down 按键（用户纠正：错；应用历史 auto_race 18 键序列）到达自然 Hot Pursuit（7C4BF4=3, 661A7C=5）但 825D6C=0、810A7C/810ABC/5CBD4C 全0 → 4D8050 0次调用、430450 仅 loading 12对 planar_speed=0；capture_E2 按历史 auto_race 18 键序列重做（基线 Single Race 正常；dialog 时只发一次 VK Down 选 Hot Pursuit + 第2个 Enter 确认 + setup 页 Enter）同样到达 HP race，但两函数仍负结果保持 partial。新模块 retail_dump_align601_{v,w,x,y,z,aa,ab}.rs（73 tests）；`cargo test --workspace` **5966 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 600 末最新计数**：`verified=1077`,`partial=140`,`analysis_only=4401`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch O–U 各 8 函数（56 个 analysis_only → 42 verified + 14 partial）+ driver 修复 readrect frame_active 早退（ce8f7dc9：2×2 deferred read 允许在 open frame 内运行）+ 重建 i686 driver 重试 R593-D 成功：readrect 返回1 → 687BBC=0xFFFFFF → 4E41B0 gate 打开5次，捕获 args（colour 0x003B451D, x 894.67468, y 873.60034, radius 0.16118068）+ pool delta 4032B=21×192B descriptors → sub_4E41B0 partial→verified。新模块 retail_dump_align600_{o,p,q,r,s,t,u}.rs（71 tests）+ 1 driver test；`cargo test --workspace` **5893 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 599 末最新计数**：`verified=1034`,`partial=127`,`analysis_only=4457`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch H–N 各 8 函数（56 个 analysis_only → 30 verified + 26 partial）+ 受控采集 R593-D（4CCCF0 太阳输出捕获：view1 4923 + view0 look-behind 2412 命中，4E41B0 调用约定修正为 __userpurge x/y/radius；4E41B0 gate 因 nfs4-thrash-driver gpu.rs:465 readrect frame_active 早退而 5082 样本全 0 → 4CCCF0/4E41B0 保持 partial）。新模块 retail_dump_align599_{h,i,j,k,l,m,n}.rs（75 tests）；`cargo test --workspace` **5821 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 598 末最新计数**：`verified=1004`,`partial=101`,`analysis_only=4513`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch A–G 各 8 函数（56 个 analysis_only → 42 verified + 14 partial）+ near509be0（用 R593-B 捕获数据对齐 sub_509BE0 near：10236/10236 uv bit-exact、15 type-130 descriptors → partial→verified；修正 near 不调用 510A70，type-128 是 far LABEL_23）。新模块 retail_dump_align598_{a,b,c,d,e,f,g,near}.rs（80 tests）；`cargo test --workspace` **5746 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 597 末最新计数**：`verified=961`,`partial=88`,`analysis_only=4569`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch S–Y 各 8 函数（56 个 analysis_only → 46 verified + 10 partial）+ bugfix-old 修 6 个旧 helper（4ee210_hsv round-half-up 96/96、54afb0 return、535480 u16x2、489410 register、43c660 Option、545990 max(size,8) clamp，+5 tests）。新模块 retail_dump_align597_{s,t,u,v,w,x,y}.rs（69 tests）；`cargo test --workspace` **5666 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 596 末最新计数**：`verified=915`,`partial=78`,`analysis_only=4625`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch L–R 各 8 函数（56 个 analysis_only → 49 verified + 7 partial）+ 受控采集 R593-B（normal race hooks：54BB10 out=src·matrix 5190/5190 f32 逐位相等→verified；435280 view1 返回码 10/10 复算一致；454CD0 clip fallback 30 对 pre/post 90/90 字节全等；509BE0 near 输出已捕获公式未对齐→保持 partial）。新模块 retail_dump_align596_{l,m,n,o,p,q,r}.rs（81 tests）；`cargo test --workspace` **5592 passed / 0 failed**。注意 full.bin 是范围打包稀疏 dump，VA 必须经 *.ranges.json 映射。旧 bug 待修：retail_align_batch221::sub_4ee210_hsv 纯 >>16（应 round-half-up，dump 96/96 vs 69/96）。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 595 末最新计数**：`verified=865`,`partial=72`,`analysis_only=4681`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：batch E–K 各 8 函数（56 个 analysis_only dump 对齐 → 47 verified + 9 partial）+ 受控采集 R593-C（pause overlay）解锁 sub_51DC70 + sub_51E030（真实 ESC 暂停 gate 是 dword_853B24==1，非计划里的 853B74/7C4BE4==2）。新模块 retail_dump_align595_{e,f,g,h,i,j,k}.rs（73 tests）；`cargo test --workspace` **5511 passed / 0 failed**。采集 cleanup 完成、E:\NFS4 source tree unchanged。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 594 末最新计数**：`verified=816`,`partial=65`,`analysis_only=4737`,`out_of_scope=751`,`untouched=0`（总6369）。本轮：Wave4 余13（w4b1/w4b2）+ 新批 A–D 32 高调用 analysis_only 函数 → +24 verified；受控采集 R593-A 成功（attempt6, dword_729284=0 dialog 帧）解锁 sub_49F990 + sub_5384D0（partial→verified）；sub_537F30/sub_5354F0 仍未调用保持 partial。新模块 retail_dump_align594_{w4b1,w4b2,a,b,c,d}.rs（53 tests）；bugfix-old 修 6 个旧 helper（49A940 方向、53F490 文件名、49F240 fallback、473250 one-past、4CFA30 shift 语义、4E1F10 inv_depth×1.05，+3 tests）。`cargo test --workspace` **5438 passed / 0 failed**。采集 cleanup 完成、E:\NFS4 树 hash 未变。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 593 末最新计数**：`verified=790`,`partial=46`,`analysis_only=4782`,`out_of_scope=751`,`untouched=0`（总6369）。本轮 8 子代：Wave2 余 8 + Wave3 全 20 + Wave4 前 13 = 41 函数 dump 数值对齐 → **+16 verified**（434690,4CB810,43E5D0,5400A0,4448D0,46D730,466C40,56AD10,4CF010,4CB3E0,4C93B0,4BFB00,4734F0,473250,4CFA30,539120）、+24 partial 净增；新模块 retail_dump_align593_{w2c,w2d,w3a,w3b,w3c,w4a}.rs（55 tests）；修 4 个旧实现 bug（4E1F10 alpha round-nearest、5354F0 cos/sin、454100/435280 投影乘子）；capture_plan 23 gap/11 run（Top1 菜单 dword_729284==0 解锁 4 个）。`cargo test --workspace` **5382 passed / 0 failed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 592 末（证据重分级 + Wave1 全20 + Wave2 前12 后）最新计数**：`verified=774`、`partial=22`、`analysis_only=4822`、`out_of_scope=751`、`untouched=0`（总6369）。8 个并行子代新增 `retail_dump_align592_{a,b,c,d,e,f,w2a,w2b}.rs`（57 tests；`cargo test --workspace` **5325 passed/0 failed**），把 32 个 analysis_only 函数用 pairfinal/gstate/journal dump 数值重对齐：**15 verified**（469170,4543D0,454100,435280(view0),439FE0,4E1F10,4F0E00,4F0A70,481A00,51A120,537150,54B9E0,454CD0(fade分支),54BB90,5072D0(公式round-trip)）+ **17 partial**（多数因 5 份 full dump 的 gate 全 0：4E41B0/4D8050/432FE0/555C10/4D3CF0/49F990/537F30/5384D0/509BE0/51DC70/538970/51E030/5354F0/54BB10/430450/45C320/4CCCF0；缺口见 HANDOFF_ROUND592 §2.2）。发现旧实现 bug 未改：4E1F10 alpha 应 round-nearest（fistp）、5354F0 y 式 cos/sin 互换、454100/435280 旧版缺投影乘子等（见 HANDOFF §2.3）。
>
> **2026-12-21 Round 592 最新计数（证据重分级后，权威口径）**：按用户原则把 verified 收紧为“证据列有内存 dump 源引用”后：`verified=760`（原 745 dump-ref 行 + Round591 batch 17 dump-verified 行中的 15 个新名字等）、`partial=5`、`analysis_only=4853`（原 5618 verified 中 4873 行只有合成测试/反汇编、无 dump 引用，已降级；保留证据文字）、`out_of_scope=751`、`untouched=0`（总 6369）。`tools/analysis/function_inventory.py` 现支持 analysis_only/partial 状态；`scripts/check_alignment_policy.py` 要求 verified 行含 dump 源 token + 数字；`tools/analysis/reclassify_ledger_evidence.py` 可重跑核对 Round591 审计清单（4873 names 一致）。**不得再把 5618 当 dump-verified 完成度**；后续逐函数把 analysis_only 转成 verified（Wave1 20 个等）。
>
> **2026-12-21 Round 591 最新计数（含证据审计警告）**：名义 `status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0（本轮未改 status 计数）。**但 s2-inventory-audit 证据审计发现 verified=5618 是旧弱 policy 下的饱和计数**：只有 **745 行(13.3%)** 提到 dump/gstate/pairfinal/journal/golden/oracle/snapshot/内存；**4873 行(86.7%)无任何 dump 引用**（synthetic_test+disasm 2702、synthetic_test_only 1521、disasm_only 512、no_evidence 138；650 行连 test 都无）；`check_alignment_policy.py:52` 只要求任意数字。category=unknown 4946(77.7%)，其中非 lib/thunk 4240 全 verified。**按用户 2026-12-21 原则“用内存 dump 数据验证、逐函数对比”这些无 dump 引用者不算真正闭环**；审计建议先收紧 policy 并要求 dump token，再把 4873 行标 analysis-only/partial（下一轮执行，见 HANDOFF_ROUND591 §2.2）。86 个下一批候选（4 wave，前 20：469170/4543D0/454100/435280/4E41B0/4D8050/439FE0/509BE0/4E1F10/432FE0/555C10/4F0E00/49F990/481A00/51A120/4F0A70/4D3CF0/537150/537F30/5384D0）。本轮 s2-batch-align 用 pairfinal/gstate dump 数值复核 **25 函数：17 verified + 8 partial**（新 `retail_dump_align591.rs` 19 pure fns/13 tests；修 sub_4F3C90 road heading=round(atan2 turns*1024)）；s2-ledger-r590 更新 26 行 Round590 RE。Stage1：Racer +55 字段/+348B（covered 1004→1352/2772，实例 unknown 14312→11528B）；未分类 550,221,656 B 已做内容账本（88.361% 零字节、70.076% 全零页、严格 page UNKNOWN 7.840%；发现 FSH 归档 VA0x090BA838 导出40 PNG；117 SPIR-V；4 PE；64 MB payload）。cargo test **5268 passed**。阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 590 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0（本轮未改函数台账，计数保持）。best debug gate（D config+captured-state+ROAD_VISIBLE_WINDOW=1+SECTOR_VISIBLE_SET=union+SECTOR_LAYER_MASK=1）residual23→**0**：rival车牌10（按车型选 RIVAL_PLATE_CORNERS 模板，v6d captured models 改5/7槽位）+ TRF2 2（billboard 顶点按 journal 顺序 push 使 CPU clip fan 与 oracle V256 一致）+ 剩余11（prov sidecar：block10 obj0 raw123/131、block18 obj0 raw139；非 sector 可见集；debug-only sector filter 扩到 kind4 block.objects）。gate m6543/v12/e23→6553/2/13→6555/0/11→**6555/0/0 coverage1.0**；P327 numeric 仍 FAIL 仅 z_mean/z_max 阈值（z公式gap）；追加既有 debug env NFS4_RETAIL_DEPTH=1 后 P327/P328 numeric **PASS**（6555/6555,0/0,cov1.0,z_exact14482,zmean6.95e-8,raw-bit NOT_EXACT 7929/19665,脚本 overall 仍 PARTIAL_NOT_READY），NFS4_RETAIL_DEPTH 默认仍 off 未 promote。真 default m6555/v0/e1821（R582 6543/12/1833）。子代RE：kind4 retail 路径 437770→436A20→434C20→descriptor→46AFA0→THRASH_drawquad（不经434690；434C20 同型 winding cull 无 z gate）；block gate(437770 nbdData+dist+435280 bbox) 包住4个XObjChunk；TRF 顶点序 journal [j0..j3] 经434C20 record [v1,v0,v3,v2] 证实；车牌 sub_507900 用 FCE :LICENSE dummy per-model corners；TRE1 raw138 实为31 objects×3=93 polygons 全0输出。workspace **5255 passed**；fresh sparse22/22、dense target PASS。默认仅 retail-order clip/guarded horizon/exact selector/mirrorON；sector/D config/captured-model 仍 debug env 未 promote；阶段4仍 partial、阶段5未开始。
>
> **2026-12-21 Round 591 阶段 2 台账回填（s2-ledger-r590）**：把 Round590 反编译/数值结论逐函数写回 `FUNCTION_ALIGNMENT.md`，**更新 26 行**（无新增 verified 函数）：`437770`（block gate 包住 4 个 XObjChunk 436A20）、`436A20`（改写为 XObj kind 调度器）、`434C20`（record `[v1,v0,v3,v2]`、无 z gate、winding 条件）、`435280/433890/435A30/510CD0/46C970/46C900/46AFA0/53A0A0/4327B0/4325F0/437ED0/438B30/54B9E0/454E60/456C00/4584F0/507900/508000/4EDB40/510A70/434690/454100/435BD0`；补入当前 Rust file:line（`track.rs:984 emit_trf_object_billboard` / `:968 sector_visible_allowed_debug` / `:468 block.objects loop`；`retail_runtime_layers.rs:73/132/847/854`；`lib.rs:2259/2446` rival plate；`scene.rs:359/376` clip）与测试名（`chunk2_static_quad_maps_to_trf_billboard_with_baked_yaw`、`plate_corners_follow_the_loaded_car_model`）及数值证据（P327 matched 6555/6555、v4only 0、extra 0、coverage 1.0；provenance.jsonl 23 行 object_origin/5 对象/11 组）。`status.verified=5618`、`untouched=0`、`out_of_scope=751` **计数不变**；`function_inventory.json` 重新生成后与之前逐字节相同；policy OK。
>
> **2026-12-20 Round 586 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0。**回滚R585** object-origin metadata（非behavior-neutral→默认exact自动cull kind4 object raw quads, matched6543→6531 loss12）；源文件恢复64b2419b/R582状态，默认应回m6543/v4only12/e23。workspace5251此前通过。下一步debug object4需opt-in metadata不得进default exact。fresh gates预计同R583 PASS未重跑；默认mirrorON/formula271。
>
> **2026-12-20 Round 585 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0。纠正TRE2 residual=block.objects kind4 raw quads不是TREsplit;SNGP/STR3亦kind4。debug object_origin provenance+SKIP_OBJECT4_RAW+bypass object4默认off。skip gate extra23→12但matched6543→6531 −12 loss不可用；同池有合法matched。bypass=object4待R586。workspace5251 before instrument;freshgates PASS/formula271。
>
> **2026-12-20 Round 584 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；无源码改动。最终默认fresh sparse22/dense target PASS沿用。Residual23 source_kind:TRE2 7 generated TRE split cards;TRF2 2 object billboard;SNGP2/STR3 2 nonunique raw polygon not yet parent;rival10。需扩展StaticFrdPolyDebug/TRE provenance;无retail proof不调split。workspace5251/freshgates/默认mirrorON/formula271。
>
> **2026-12-20 Round 583 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；无源码改动。修复后fresh default-on mirrorON dense target/sparse22/22 PASS；best residual23全non-static: TRE2 7 generated TRE split foliage,SNGP2/STR3 2 nonunique4 raw triangle/repeated,T RF2 2 object billboard,rival10。不再动static exact；next their generator rules。workspace5251/freshgates/默认mirrorON/formula271。
>
> **2026-12-20 Round 582 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0。修horizon/static exact interaction bug（union cull set，不恢复BackCull vertices）。best debug D+window+union+object+layer exact extra58→23(−35),m6543/v12;true default extra1868→1833;residual23 TRE27,SNGP2,TRF2 2,STR32,rival10。workspace **5251passed** after fix;fresh dense/sparse需重验(pending)。默认3 filters+mirrorON;formula271。
>
> **2026-12-20 Round 580 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；debug provenance env默认off。Residual58 track48全qi=-1 NO_STATIC_QUAD_PROVENANCE;GRD129b256 globalGRD1,GRB16b225 globalGRB1,TRE27,SNGP2,TRF22,STR32,rival10 notclipped。Staticexact误accept假设否；next追globalkind1 GuardKeep/object路径。workspace5251/freshgates/formula271。
>
> **2026-12-20 Round 579 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；debug bypass env默认off。R576 oracle triples正确/residual unordered仍0；R577 retail draw dualtri∩residual full0,target quads inside; residual likely engine accepted/rejected mismatch。R578 clipped TSV maps58/58 but raw provenance gap;R579 normal f0 bypass843无gatechange/all1111 loss86→stopclip false.workspace5251/freshgates/formula271。
>
> **2026-12-20 Round 575 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；无源码改动。R574 tick451 drawquad1715全量+finalVB afterdraw451成功；R575解析finalbuffer6772/6772 worldvertices全present;GRD147/47,TRE212/12,SNGP2/2,FNC138/38,GRB1265found全写。非driver丢vertices；残差疑似drawquad index/triangulation/diagonal或跨run oracle差，需R576 inspect oracle ranges triples。workspace5251/freshgates/formula271。
>
> **2026-12-20 Round 573 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；无源码改动。tick451 drawquad1715全收state2=0;GRD1 47/47,TRE2 12/12,SNGP2/2,FNC1 38/38再次在451direct drawquad args;GRB1front265/279 same;finalVB451buffer未捕(onPresent timing),drop afterdrawquadentry confirmed;next R574 capture next present buffer。workspace5251/freshgates/formula271。
>
> **2026-12-20 Round 572 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；无源码改动。Raw→R570 drawquad crossmatch:GRD1 accepted47/47,TRE2 12/12,SNGP2/2,tick450 worlddraw args+descflags4/68,state2=0→driver收到。GRB1 front265/279+or100/15未direct可能其它route;FNC1 38/38;back/common0。Residual GRD1/TRE/SNGP不能是pre-draw丢失/state2；drop在drawquad entry之后需R573 tick451 drawquad+VB capture。workspace5251/freshgates/formula271。
>
> **2026-12-20 Round 571 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；无源码改动。R570 state2=0全部1716 tick450 drawquad,全run state2 events0→driver CPU winding cull排除;world1694/descriptor5794 args match。R571 tick451 raw434690捕获101/52/2155/4062 accepted1628 exact匹配formula同tick450,residual44仍accepted→非tick错配。Next trace residual44 inR570 drawquad args/descriptor route还是post434690丢。workspace5251/freshgates PASS/formula271。
>
> **2026-12-20 Round 569 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；无源码改动。Residual58对full oracle all9 pipelines S400/S1000 overlap全0→非routing,oracle final不含。after434690最重要候选driver drawquad CPU state2 winding cull;GRD1/TRE/SNGP normal drawquad state2待p1实测;descriptor flags route无丢;unordered reversed交集0。workspace5251/freshgates PASS/formula271。
>
> **2026-12-20 Round 568 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；无源码改动。R567 full tick450 all101calls/52positive/2155records/4062verts; formula exact1628/1628 mismatch0。R568 static residual44(GRD129/GRB16/TRE27/SNGP2)全部raw存在retail accepted非重建错；非static14 TRF2 2/STR32/rival10不走raw；需alpha/occlusion/driver或aux证据，CPU predicate已无可无损删。best debug extra58,true default+union/object/layer427。workspace5251/freshgates PASS/formula271。
>
> **2026-12-20 Round 566 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0。debug NFS4_FRD_SECTOR_LAYER_MASK=1按block/chunk captured allowed layers；best D+window+union+object+exact full gate m6543/v4only12/**extra104→58**(−46 zero loss,FNC1全清);true-default +union+object+layer e473→427。Residual58=static accepted44(GRD129,GRB16,TRE27,SNGP2)+special14(TRF2M1/E2 2,STR32,rival10)。default env off。workspace5251/freshgates/默认mirrorON/formula271。
>
> **2026-12-20 Round 565 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；无源码改动。p4-hud证实retail layer==engine FRD chunk；captured per-sector allowed layer matrix→next R566 static q.chunk mask预期解释残余FNC46/GRD9/GRB6/SNGP2/TRE7~70。p4-next tuple map1451 removed0仅次因。workspace5251/freshgates PASS/formula271。
>
> **2026-12-20 Round 564 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0。object billboard block provenance随sector env过滤：best D+window union e146→104(−42) matched6543/v12不变；LMP28+TRF1 8清，TRF2残2，STR3 2；true default+sector union e515→473；default noenv e300 unchanged。residual104 FNC146/GRD129/aux10/TRE27/GRB16/SNGP2/STR32/TRF2 2。无新规则不flip。workspace5251/freshgates PASS/formula271。
>
> **2026-12-20 Round 563 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；无源码改动。True default仅sector union:extra1868→515(−1353无loss),m6543/v12;best D+window+sector residual146=static accepted90(FNC146/TRE27/SNGP2 tex8000;GRD129/GRB16 acceptedfront)+special billboard/procedural/rival56(LMP28,TRF16,STR32,rival10)。sector候选待泛化未默认。workspace5251/freshgates PASS/默认mirrorON/formula271。
>
> **2026-12-20 Round 562 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0。p1 sector gate hook确认entered sectors union0..7,130..135;RUN1/2 blocks全skipped。debug NFS4_FRD_SECTOR_VISIBLE_SET=union过滤static block_idx；best D+window full oracle m6543/v4only12/**extra300→146**(−154无loss);P328PASS。sector gate默认off；需泛化bbox/distance/v44跨camera后promote。workspace5251/freshgates/默认mirrorON/formula271。
>
> **2026-12-20 Round 560 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；无源码改动。R553 vertices↔R556 static quads 1443 mapped；mapped residual accepted front/tex8000;SHDK/SN05 residual0。**RUN1 48+RUN2 36=84正pure在tick450 retail details0映射→疑437770 sector upstream gate(sub435280/v44)未遍历**；LMP/TRF/STR3不走static quad池billboard另案。sector gate细节与阈值offset+0x30修正记录。next p1 all sector/hook确认可无损−84。workspace5251/freshgates PASS/formula271。
>
> **2026-12-20 Round 559 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0；无源码改动。True default(mirrorON+retailorder+guardhorizon+exact quad) full gate m6543/v4only12/**extra1868**(exact前3222,−1354无loss);P328PASS。best D+window exact residual300=track pure133+mixed157+rival10;pos197/neg103多数front-ish;无更多both-back可删。Roadwindow env alone −361 e1507未default。workspace5251/freshgates PASS/formula271。
>
> **2026-12-20 Round 558 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0。**exact FRD quad cull正式默认-on**(mirrorON保留;roadwindow/D仍debug;legacy env回退)。纯helper+tests workspace **5251passed**；full mirror-on D+window gate default exact m6543/v4only12/**extra300**(legacy1010,−710无loss);P328PASS；fresh default-on sparse22/22/dense target PASS。mirror mode1 only helper/tests未接render。默认mirrorON/freshgates PASS/formula271。
>
> **2026-12-20 Round 557 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0。修exact FRD quad cull activation bug+debug trace跨process append truncation；corrected full mirror-on oracle D+window exact env=matched6543/v4only12/**extra300**(vs approx321/base1010,−710无loss),P328PASS。R553 p1 500/500 exact；engine byte20重建方向支持。exact/approx默认off；defaults retail-order+guarded horizon+mirrorON。workspace5248/默认gates PASS/formula271。
>
> **2026-12-20 Round 555 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0。mirror默认ON必须用full mirror-on oracle P3276555tris；纠正R554 filtered口径：D+window baseline m6543/v4only12/extra1010/cov.998169；FRD approx env(FRD_QUAD_BACKFACE_CULL=1) m6543/v12/e321(−689),color/rhw↑;R554 exact scaffold(env default off)无额外improvement e1010。noD default mirrorON actual m6543/v12/e3222，较旧mirroroff default6243/64/3309 +300m/−52v/−87e。P328PASS,workspace5248/defaultmirrorON/fresh dense+sparse PASS/formula271。
>
> **2026-12-20 Round 553 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0。用户更正后**默认mirror ON恢复**并回归：cargo **5248passed**，fresh mirror-ON sparse22/22/fresh dense target PASS。p1 sub434690 threshold pointer修正→**500/500 exact formula**：v1.z<=threshold(main500/mirror150)；four common vertexflags AND非零→SKIP；texflags0x8000→EMIT bypass；任一vertex byte+20&0x10→EMIT；否则b1/b2 cross emit iff ==mode(main0/mirror1)；accepted front13237+tex8000 2207+orflag10 380=15824,skip back2760+common2182,zfail0。下一步engine exact mapping。默认debug最佳仍extra321(pre-exact filter)；workspace5248/defaultgates/formula271。
>
> **2026-12-20 Round 550 最新计数**：`status.verified=5618`,`untouched=0`,`out_of_scope=751`（总6369）；pure partial=0。debug NFS4_FRD_QUAD_BACKFACE_CULL=1 + provenance实现R549 any-front(>=0)规则，texflags8000 bypass/conservative vertex guard。D+window base extra1010→321(−689),matched6295/v4only12/coverage不变;P328PASS。默认off；需hook434690验证byte+20/mode后promote。workspace5248/默认gates PASS/formula271。以下2026-12-18历史增补，最终以本段和summary为准。
>
> 2026-12-18 增量记录：`status.verified = 24`（新增 `sub_4013B0`
> AgentBlock 初始化、`sub_466B00/466A70/466C00/4E0330` 输入求值器/表选择、
> `sub_52AE40/52AF70` 排位排序/rank 重算、`sub_453FB0` 零售投影/裁界、
> `sub_4DF4B0/4DF460` gear fallback/step、`sub_43ADC0` 相机 road_node、
> `sub_4CA350` 雾 region 插值、`sub_4F0240/4F0260/4F0190/4F01C0/4F01E0/4F0280/4F0350`
> 光照全局拷贝/setter、`sub_4F0080` 光照全局初始化、`sub_4F0370` 打包RGB颜色映射、
> `sub_41D820/41D840/41D850/41E610/460950/460990/4318B0/452260/4522A0/413640`
> 小getter与位谓词（共20个getter，含sub_472DE0/475A70/480190/4819F0/4826E0/492550/487C50/488370/488C40/48E720）、
> `sub_54C348/54C355` 索引表访问器、
> `sub_5471B0/5471C0/5471E0/547200/54C7D0/54C830/54C890`
> 数学/旋转矩阵封装、`sub_54B9E0` 3×3矩阵乘、`sub_5470C0` dot3、`sub_546C50/546CB0`
> 反向 X/Y/Z 旋转矩阵、`sub_54C700` Z 旋转左乘矩阵、`sub_5470E0` 向量批量点积、
> `sub_546E80/546ED0/546F20/547030` 向量加/减/缩放/cross、`sub_547190` 浮点除法、
> `sub_49F4B0/4AA050/472060/4B6FE0` 轨道选择/菜单名称、`sub_469530/469550/4EFE80`
> 空函数与清823c对、`sub_41D590` race selector范围谓词、`sub_5474D8/54B9B0`
> 六limb计数器/timer、`sub_547600/547090/547070`
> 向量长度/归一化/归一化cross、`sub_54B5D8/54B5E4/552100` 全局flag setter、
> `sub_54B904/54B91C/54B934` 字节lane计数器和slot push、`sub_46C940/481E20` selector XOR/初始化、
> `sub_546FE0/43C1C0` view-matrix cache、`sub_54CE50` 键盘查询、
> `sub_51EDA0` 倒计时阈值、`sub_4CA170` state21 包装、`sub_46CF80`
> pending gamma/flush/pageflip 动作序列、
> `sub_466A20/4DF780` 设备/活动绑定写入；dump 数值断言见 `FUNCTION_ALIGNMENT.md` 与
> `nfs4-engine::{input,standings,projection,control,fog,camera_lookup,lighting,sky}` 测试）；
> `out_of_scope = 751`（lib/thunk，不作游戏函数对齐）；
> `untouched = 4254`（非 lib/thunk，待后续批次逐条处理）。
> 状态解析现在只看 Markdown 表格最后一列，不再把正文中任何含 `verified`
> 字样的行都算通过；`missing_ledger_names=[]` 证明 1364 个台账函数名都能在
> 6369 函数索引中命中。台账首列按反引号函数名解析（含 `_plib_*` 等下划线前缀名称），不再只认 `sub_`/`nullsub_`，以免已对齐行被静默漏计。后续以 `docs/data/function_inventory.json` 的 summary 为准。

## 生成

```bash
python tools/analysis/function_inventory.py   # -> docs/data/function_inventory.json (~1.2 MB)
```

输入是本地 gitignored 的逆向导出：`re/ida/out/functions.json`（6369 条：ea/size/name/
is_lib/is_thunk）、`callgraph.json`（14160 条边）、`function_strings.json`（699 个函数有
字符串，只记数量不存字符串）、`re/decompiled/INDEX.md`（旧粗分类）、`manifest.json`
（6369 个反编译 ok）、`docs/FUNCTION_ALIGNMENT.md`（verified 名单）。

每条记录字段：`ea,name,size,is_lib,is_thunk,category,decompiled_ok,callers,callees,strings,status`。

## 当前数字（全量）

| 指标 | 值 |
|---|---:|
| 函数总数 | **6369** |
| 反编译成功 (ok) | 6369 |
| library (FLIRT) / thunk | 514 / 243 |
| 调用边 | 14160 |
| 有字符串引用的函数 | 699 |
| 旧分类 `unknown` | **4946**（非 lib/thunk 仍 **4240**） |
| 旧分类 renderer / audio / car / engine / track / files / ui | 680 / 298 / 274 / 105 / 33 / 22 / 11 |
| status verified（台账已对齐） | **5618** |
| status untouched | 0 |

## 意义与下一步

- 这份清单是**索引**：所有 6369 个地址、名字、调用数、有没有反编译、粗分类、
  是否已进对齐台账，一查即得。它还**不是**“算法清单”：`unknown` 的 4240 条没有语义。
- 下一步（阶段 2）：用调用图 + 字符串 + import 交叉引用把 `unknown` 分类到子系统
  （renderer/audio/car/AI/physics/menu/save/timing/…），再逐函数对齐 + dump 字段验证，
  把 status 从 verified 往上加；每条必须带证据（FUNCTION_ALIGNMENT.md 规则）。
- 也可能有不是函数的库代码/CRT，先按 `is_lib` 排除优先处理游戏函数。

## Dump 覆盖（诚实）

- 已解析：41 scalars、8 Racer × 23 字段、CameraPose、4 pointer arrays、
  NFS4MEMJ 的 220 纹理 PNG / draw stream（7404 draw、25,404 verts）/ events /
  baseline（19 states + VisualBaseline）、dump overview（1064 ranges、114 modules）。
- **没解析完**：AI 决策、驾驶输入缓冲（DirectInput 轴/键）、TLS RNG、GPU-only 纹理、
  raw dump 中未归类的 heap/驱动字节；`flags` 只验证了 bit0 等。覆盖表见
  MEMORY_MAP §6 UNKNOWN；下一轮起补每项。
- 回放 oracle 保持 3 个 NFS4MEMJ journal 全 0 差（scripts/check_memory_replay.sh）。


## 手工 unknown 启发式 hint（round 15）

`function_inventory.py` 对 `category=unknown` 且非 lib/thunk 的 4240 个函数加了两列
**hint / hint_source**（不覆盖原 category；只是启发式，不是 verified）：

| hint_source | 数量 | 规则 |
|---|---:|---|
| `strings` | 45 | 函数字符串引用含子系统关键词（car/audio/renderer/track/files/save/menu/input/physics/ai/timing/net） |
| `callee_majority` | 1267 | 它的被调用者中多数已有 category/hint |
| `caller_majority` | 1029 | 没有上面两条时，用调用它的函数的多数 hint/category |
| `None` | **1899** | 仍无提示 |

hint 分布（nonlib unknown 4240）：renderer 1037、audio 486、car 365、engine 260、
track 113、files 33、ui 19、net 10、menu 9、save 5、ai 3、physics 1、none 1899。

→ 有 hint 的 2341 条只是**下一步人工/反编译对账的优先队列**；要升 verified 必须逐条
读函数、对 dump 字段、在 FUNCTION_ALIGNMENT.md 写证据。还剩 1899 条无提示的
unknown 需要按调用图聚类、import/数据引用进一步分。


## round 16：标签传播（propagation）

在上一轮 2341 条有 hint 的基础上，对剩下 1899 条无 hint 的 nonlib unknown 做迭代
标签传播（callers+callees 的 hint/category 投票，**≥2 票且 ≥60% 多数**，最多 6 轮）：

| hint_source | 数量 |
|---|---:|
| strings | 45 |
| callee_majority | 1267 |
| caller_majority | 1029 |
| **propagation** | **+345** |
| None | **1554** |

hint 分布：renderer 1230、audio 577、car 407、engine 269、track 119、files 36、
ui 19、menu 10、net 10、save 5、ai 3、physics 1。
→ 4240 nonlib unknown 中 **2686 条有 hint**、仍有 **1554 条无 hint**。
仍只是启发式优先队列，不代表验证。


## round 95 修正：inventory 的 verified 计数 16 → 15（去掉误标的 rand_）

旧脚本把整篇 ledger 里出现的任意 `sub_XXXX` / 任意 0x4/0x5 地址都当 verified，
`rand_` (0x54CFEC，仍 UNKNOWN) 被误标。现在只统计**包含 "verified" 的行**里的
`sub_XXXX` → 15 个：sub_402210,403430,41C850,432230,43A990,453F10,49EA40,4C70A0,
4CE720,4CF010,4D0760,4D5100,51B890,51BBE0,52B400。
