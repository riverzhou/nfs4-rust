# 仓库清理与全库审计记录（2026-12-26）

## 1. 分支 / worktree 清理

用户确认旧“发车内存阶段”已收尾，可以清理历史工作分支。执行内容：

| 项 | 数量 | 处理 |
|---|---:|---|
| 本地 branches | 690 → **1**（`master`） | 非 master 的 689 个分支引用删除 |
| origin 远端 branches | 235 个旧分支删除，仅保留 `master` | `git push origin --delete ...` |
| gitlab 远端 branches | 仅 `master` | 保持 |
| 临时 worktrees | 6 个（`build/tmp/wt_g730_gold` 等） | `git worktree remove --force` + prune |
| 所有旧分支 tip | 全部保留 | 归档 tag `archive/pre-branch-cleanup-2026-12-26`（commit `0829881a…`，640 个唯一历史 parent，已在 origin/gitlab 推送） |

- 归档标签是一个**历史保护标签**，不是开发分支；正常开发只在 `master` 进行。
- `git branch -a` 现在只显示本地/双远端 `master` 与 archive tag。
- 不删除旧 tag（许可证/历史提交仍可访问）。

## 2. 清理的临时工件

- 过期 worktree 内的未提交 `gold_state` FSH 副本随 worktree 删除。
- 旧抓帧 oracle 目录按此前决定不再作为验收输入；`build/recon` 清理到 27 GiB → 1.7 GiB，
  只保留 `round717`（canonical env / 诊断 SPV）与 `round725`（跟踪证据）和 `round733`–`round744`
  （R733–R744 报告/对照）；当前唯一验收数据是 `docs/gold_standard/`、`gold_state/` 与
  `build/recon/round725/` 的入库证据。
- 删除 `build/tmp`（3 GiB 旧临时物）、旧 `build/thrash_*.log`、`build/rdc` 的非 pairfinal 旧 dump
  （`pairfinal.full.bin` 保留用于全内存 dump 代码的复现）。
- **重要修正（清理中发现的隐藏依赖）**：金标准 countdown/HUD 的引擎路径原本会从
  `build/recon/extracted/pairfinal_phase1/journal/textures` 读取 220 张 HUD 阴影 PNG
  （由 `journal_extract` 从 pairfinal full dump 产生，未 tracked）。清理后首次复跑 diff 突然
  变为 1.45M px，日志显示 HUD 回退到 `draw_hud`。已用保留的 `build/rdc/pairfinal.full.bin`
  重跑 `journal_extract` 恢复，并把同一组 220 张 PNG（1.6 MB）入库到
  `gold_state/shared/pairfinal_journal_textures/`；引擎现在优先读
  `<NFS4_GOLD_STATE_DIR>/../shared/pairfinal_journal_textures`。随后临时移走
  `build/recon/extracted` 再跑 `tick451` → **0 diff**，tick640 → **1 px**，确认**新克隆仅靠 tracked
  数据即可复现金标准**。
- 本地 `build/verify_*`、`target/` 属 gitignored 构建产物，未纳入提交。

## 3. 清理后的验证

- `nfs4-state-render tick451`：**0 diff exact_equal**（exit 0）。
- `nfs4-state-render tick640`：**1 px known issue** `(1517,144)`（exit 4；与清理前相同）。
- 对比报告归档：`docs/gold_standard/verification/tick451.compare.json` / `tick640.compare.json`。
- 对比图：`docs/images/gold_compare_tick451.png` / `gold_compare_tick640.png`。

## 4. 全库审计（本轮修复）

依据 2026-12-26 全库审计（引擎/渲染/资源解析/内存工具四路只读审查）落地的修复：

### 资源解析防御
- `nfs4-assets::audio`：PT 变体上限 256；`loop_end` `checked_add(1)`；PCM 仅接受 8/16-bit；
  ADPCM `checked_mul/checked_add` 防止越界计数导致 OOM/回绕。
- `nfs4-assets::microtalk`：样本上限（16M）拒绝恶意 `frames`；pitch lag 有符号夹紧；
  立体声容量 checked。
- `nfs4-assets::fsh`：按 offset 缓存解码结果；累计解码预算 512 MiB，阻止磁贴 `offset` 放大 OOM。
- `nfs4-assets::frd`：对象计数上限 4096；`Reader::need` checked_add；跳过长度 u64 checked；
  `n_blocks` 溢出检查。
- `nfs4-assets::fce`：拒绝 >64 parts；三角形必须有归属 part；顶点下标用 u64 检查防溢出。
- `nfs4-assets::text`：NUL 扫描按 offset memoize；累计字符串预算 256 MiB。
- `nfs4-assets::tga`：支持 descriptor bit4 水平翻转。
- `nfs4-assets::ltb`：过短文件的 table offset 访问不再 panic。
- `nfs4-assets::track`：TRF billboard 的多边形顶点索引先做范围检查。
- `nfs4-vfs`：Windows 盘符前缀/根组件不再逃出 `GameData` root；`is_safe_relative` 公开；
  VIV 入口容量按输入长度限制、offset+size checked_add；`viv-extract` 拒绝不安全 member 名。
- `nfs4-staterender::statefs`：manifest 路径拒绝 Prefix/RootDir/ParentDir，并 canonicalize 后检查仍在 root。

### 渲染 / 工具 / 引擎
- `nfs4-gfx`：GPU freeze 路径完成后清除 `freeze_request`（修复 load-slide 快照反复覆盖）；
  CPU capture 分支释放旧 freeze texture；主 fence 改到 `queue_submit` 前 reset（避免帧中错误后永久超时）；
  typed `PushUniform`（96 B，`#[repr(C)]` + bytemuck，替代 20 处手写偏移）；
  draw trace env 改为 `OnceLock`（去掉每 draw 的环境变量分配）；`set_clip` 负起点正确裁剪；
  `write_rect` 尺寸变化释放旧 scratch；`read_rect`/`lock_window`/`writerect` 溢出检查。
  （Vulkan 生命周期剩余项在第二轮复审闭环，见下。）
- `nfs4-staterender::image`：逐像素比对不再为每个 changed pixel 存 `u32` 行/列集合再排序，
  改为 O(width+height) 标志数组；`DecodedImage::new` checked 尺寸。
- `nfs4-tools`：`memory_replay` 非 Windows 分支修复不存在的 `hwnd_placeholder`（编译修复）；
  `frame_replay::hex` 拒绝奇数长度；`journal_extract` 对 texture slot/bytes 做上限与 total budget；
  `state_import` 在第一次写文件前预检 clusters/已有 FSH，并且只把 NotFound 当 pending；
  bundle discovery 精确匹配 `tick<N>_`；`state_bridge` 更新 strict 字段文档/饱和加法。
- `nfs4-engine`：HUD 阴影贴图 tracked 回退（`gold_state/shared/pairfinal_journal_textures`，
  见 §2）；对手/交通碰撞 yaw 用 `atan2(f.x, f.z)`（与 obb 前进轴一致）；
  `standings` comparator 在完全相等的键上返回 Equal（Rust `sort_by` 全序要求）；
  键盘 scan code 查表越界返回 0；配置级 `alpha_test` 不再被每批次的默认清零覆盖；
  gold_state texture_refs index 上限 4096。注：曾尝试把 sky fallback 改为 `camera.retail_basis()`，
  但这会改变 tick451 捕获路径并造成 1.45M px 回归；已回退并在复审中记录为不可应用。
- 测试：新增输入越界、standings tie、MicroTalk 拒绝巨大样本、TGA 水平翻转、VFS Windows 盘符路径等回归；
  staterender dry-run smoke 测试改为不假设默认输出原本不存在（避免已有构建产物导致误报）。

### 第二轮全库复审（2026-12-26，最终；第 2–5 轮独立只读审查）

在第一次提交后，用户要求“审计全部彻底完成、反复审核直到发现不了错误”。随后 4 路独立只读审查
（gfx / engine / assets-vfs-memory / tools-staterender）→ 修复 → 再次 4 路复审 → 2 路 delta 复审
→ 最后一次定点复核，全部高/中置信度发现均在本轮修复；最终复审返回 **NO_FINDINGS**。

**Vulkan / 渲染**
- `depth_dump`：修正 MSAA depth probe 的 barrier source stage（含 COLOR_ATTACHMENT_OUTPUT/EARLY+LATE_FRAGMENT_TESTS）；
  仅在有效 8× MSAA 时创建/使用（`depth_dump_enabled_for(samples)`），CI/4× 不再采样非法 sample；
  SAMPLED 与 TRANSIENT_ATTACHMENT 不再同时使用（VUID-00963）；swapchain 重建时销毁-重建 probe 并清零
  recorded/written；Drop 释放 probe 资源；shutdown/错误路径不再留 destroyed descriptor。
- `update_texture_rect`：改成 upload ring 异步路径，去掉每调用 `device_wait_idle`/临时 command pool；
  大 rect 仍走安全临时 buffer，factor 完整检查并在 wait 错误时 poison device + 保留临时 buffer/slot；
  两个 rect barrier 的 source scope 含 TRANSFER/TRANSFER_WRITE；失败路径不再 UAF。
- 纹理创建：descriptor 分配提前到 async upload 前；TextureCleanup 仅在 `!device_lost` 清理，
  防止 post-submit 错误销毁仍在 GPU 使用的 image；缓存复用错误路径同样 guard。
- `freeze`：销毁前 `device_wait_idle`；fence reset 只在 submit 前；`draw_range` 索引/顶点范围校验；
  `set_clip`/`rect` 边界和 overflow 检查；`draw_movie` 的 blend 注释/语义改为 retail（blendEnable=1，
  preset 0 是标准混合，不是“关闭混合”）。
- swapchain 重建：销毁后立即 null swapchain/depth/MSAA 句柄，重建中失败置 `device_lost=true` 防下一帧
  acquire 悬空句柄；完整成功后清除（不 latch）；`replace_win32_window` 允许的失败路径先清理新 surface；
  Drop 全部 null guard；depth probe 在 surface 格式验证之后才 take。
- `memjournal` FORMAT_VERSION → 2（reader 仍接受 v1）；新增 `Event::UpdateTextureRect`（opcode 24）并打通
  encode/decode、memory_replay、journal_extract 以及 shadow/fullframe hash 维护。

**Engine / 性能**
- 菜单 `menu_text_y` 真正接入列表/底栏，默认 bias 从 3.5 修正为 −0.55（按 640.FFN 实际 glyph 高 18
  与 scale 0.95 推导，保持默认视觉与旧公式逐像素等价）；`sync.fixed_hz==0` 在 Config::load 报错，
  FramePacer 仍 clamp(1)。
- `SceneEnv` 将 per-vertex env 读取提升到每次 transform/draw 调用一次（tree scale/no-billboard/
  ignore-shading/spec/sheen/tunnel/car-fill）；仍每次调用重新读取以便 A/B 测试即时生效。
- `Spline` 改 `Arc<Spline>`（所有 clone O(1)）；clip-space/retail clip 用 16 元素栈数组替代
  每平面/每三角形 Vec 分配（clipper 输出仍返回 Vec，数学与顶点顺序不变）；retail fan 发射改为
  内联循环避免每三角形分配；props 排序的 horizon/flags/avg-depth 在 sort 前预计算（含 leftover
  non-prop batches），成为 O(total indices + P log P)；car/rival Lighting 调用使用共享 SceneEnv。
- 修复 `standings` comparator 全序（相等键 reversal 模拟 retail qsort 的 tie 顺序）并同步回归测试；
  键盘 scan code 越界安全；`gold_state` texture_refs index ≤4096；
  HUD 阴影贴图 tracked 回退见 §2。

**资源 / 路径安全**
- FSH offset cache 改为存 slot index（不再为每个 unique offset 克隆一份 RGBA），budget 对所有 unique
  与 alias slot 的 live 字节计数；TEXT budget 改为先计算精确 UTF-8 decoded 长度再分配；FRD/FCE/
  MicroTalk/BNK 等上限/checked 逻辑保持。
- FCE 支持 legacy 7940-byte header（COP1.FCE..COP4.FCE：nTriangles@+4、nVertices@+8、triOff@+24、
  nParts@+248、part 表/names/dummies 均 −36，数据表基址 +7940）；modern 8248-byte 布局不变；
  仅 genuinely part-less mesh 用 implicit part。真实 retail COP1-4 回归测试通过。
- LTB relocation 用 u64 再判 raw.len，sentinel 不再受 32-bit wrap 影响；VFS 额外拒绝尾随 `.`/空格、
  colon、CONIN$/CONOUT$/CLOCK$ 以及 COM/LPT 上标数字设备名；LTB/FCE/FRD/TEXT/TGA 等 retail
  compatibility 扫描通过（344 SHPI/7,224 entries 等）。

**Tools / staterender**
- `frame_replay`：支持 RenderDoc 16-byte padded mip blob（tight 或 padded 两种偏移布局），校验 mip 上限/
  bytes/尺寸；按 manifest 使用 topology/cull/front/write_mask；command 缺 pipeline/set 明确报错；
  缺失 extraction image 的 set 保留原 1×1 fallback（build_manifest 本来只导出存在的 image）；
  overlay 缺 pipeline/set 报错；descriptor 引用缺 sampler 退默认并 warning。
- `state_import`：首写前预检 clusters/FSH/roster 8 项/racer_count+all non-NULL racer dumps 长度
  （错误不再留下半写状态）；只将 NotFound 作为 pending；bundle tick 匹配用精确前缀。
- `journal_extract`：baseline rgba len == w*h*4 校验，budget 从 baseline 字节起算并在 free/update/reset
  中正确维护，UpdateTextureRect 完整 bounds check；`dump_scan` 改 serde_json 读取 ranges、bounds/arg
  检查；`state_capture` 对 cdb 脚本路径无条件拒绝 `;`/换行，CommandString 内引号转义；
  `dump_state --gstate` 与 positional dump 冲突由 clap 拒绝；`car-obj` 的 vt 计数改 O(1)；
  `state_capture --dry-run` 帮助文案与实际写脚本行为一致；`state_bridge` strict 字段文档/饱和加法。
- staterender 无新增遗留；docs/golden 校验与 dry-run smoke test 保持通过。

**最终验证（本轮）**
- `nfs4-state-render tick451` → **0 diff exact**（exit 0）；`tick640` → **1 px known issue**（exit 4）。
- engine 306、assets 53、memory 59、staterender 25+8、vfs 5、gfx 24、tools 测试通过；
  `cargo check --workspace --all-targets` 通过；`check_gold_standard`/`check_gold_state`/`check_doc_links` 通过。
- 最终复审：audit4-gfx（swapchain 失败 latch）→ 修复后 audit5-gfx **NO_FINDINGS**；
  audit5-rest **NO_FINDINGS**。`cargo test --workspace` 仍因 `nfs4-align` 的 ~1M 行语料有 OOM 风险，
  继续按 crate 测试（非代码缺陷）。

### 第三轮增量（2026-12-26 续）：双语 README、VkPipelineCache、THRASH 驱动改名

用户追加要求：模块化评估、`VkPipelineCache` 加速（含 Linux Snapdragon 870 说明）、README
中英文两版、解释 Windows/MSVC 与“纯 Rust”的边界、原版 Rust Vulkan 驱动整理并改名
`vulkan.dll`、文档完成后再次提交 tag。

- **VkPipelineCache**：新增 `crates/nfs4-gfx/src/pipeline_cache.rs`，在 `Renderer::new_inner`
  创建并传给全部 graphics/overlay/composite/depth-probe compute pipeline，Drop 时保存；
  默认 `cache/pipeline_cache.bin`，`NFS4_PIPELINE_CACHE` 可改路径、空/`0` 关闭。磁盘格式带
  `NFS4VKC2` magic/version/u64 长度/FNV 校验，头文件先校验后按长度读取，保存用唯一临时文件 +
  `MoveFileExW`/rename 原子替换，**不设大小上限**；初始化失败由 `LifetimeGuard` 销毁 cache。
  冷/热启动均验证 tick451 0 diff（tick640 1 px 不变），日志显示 loaded/saved。
- **README 双语**：重写 [README.md](../README.md) 并新增 [README.en.md](../README.en.md)
  （语言切换、状态矩阵、YAML 示例修正、纯 Rust/MSVC FAQ、pipeline cache、Snapdragon 870 指南、
  THRASH 驱动编译/使用）。新增 [MODULARITY.md](MODULARITY.md)（该时点的评估：crate 层次清晰，
  engine/lib.rs 17k 行与 gfx/renderer.rs 8k 行仍是单体；**该拆分已在随后的第四轮完成**）、
  [PIPELINE_CACHE.md](PIPELINE_CACHE.md)、[SNAPDRAGON_870_LINUX.md](SNAPDRAGON_870_LINUX.md)。
- **THRASH 驱动**：`nfs4-thrash-driver` 的 Cargo lib 名改为 `vulkan`，32 位产物即
  `vulkan.dll`（不覆盖零售 `vulkana.dll`）；host 依赖/导入同步改名。原按硬编码 `vulkana.dll`
  查模块目录改为 `GetModuleHandleExW(FROM_ADDRESS|UNCHANGED_REFCOUNT)`，保证改名后
  `vulkan.yaml`/`vulkan.ini` 仍能在 DLL 旁找到。更新 [THRASH_DLL.md](THRASH_DLL.md) 为当前
  构建/使用/配置/架构指南，旧 D1/D2/MAD 日志移到 [THRASH_DLL_DEVLOG.md](THRASH_DLL_DEVLOG.md)；
  测试副本脚本/文档改用 `vulkan.dll`。验证：64 位 lib 114、32 位 lib 128 tests 通过，
  32/64 host 冒烟通过，32 位完整 48 导出，驱动→测试副本实机记录见 12-18 交接。
- **本轮独立只读复审（audit6）**：gfx 发现 pipeline cache wrapper/原子写/有界读/guard/
  文档语义 6 项（均已修复；其中 `payload_len % 4` 校验经实际驱动数据 `151030` 非 4 倍数验证
  后移除，不引入错误约束）；driver 发现 3 项文档过期（测试副本 DLL 名、32 位 loader 路径、
  CPU shadow fallback 描述，已修）；docs 发现 6 项文档准确性（assets 53 (+1 ignored)、Ninja 可选、WindowMode 4
  回退、EN 像素单位、默认 YAML track、校验说明，均已修）。修复后再次编译/测试/金标准复验通过。

### 第四轮增量（2026-12-26 续二）：彻底模块化、缓存无上限、驱动去日志

- **模块化**：`nfs4-engine/src/lib.rs` 17k→约 1.1k 行，按职责拆为 14 个 `engine_*.rs` 方法模块 +
  `engine_helpers/assets/journal/types.rs`；`nfs4-gfx/src/renderer.rs` 8k→约 1.8k 行，拆为
  `renderer/{init,texture,state,overlay,draw,depth_frame,window,helpers}.rs`。私有方法改为
  `pub(crate)`/`pub(super)` 并保持原可见性，`pub use` re-export 保持外部 API；纯移动不改数学/顺序/WGSL。
  模块清单/剩余规模见 [MODULARITY.md](MODULARITY.md)。
- **`VkPipelineCache` 无大小上限**：删除 64 MiB payload/file 上限，wrapper 升级 `NFS4VKC2`
  + u64 length + FNV；读取普通文件完整内容（仍先拒绝 FIFO/设备，避免阻塞），写回全部；
  原子替换与初始化 guard 保留。
- **THRASH 驱动去日志**：删除 `LogState`/日志文件/allowlist/缩略过滤/`DriverGfxLogger`/
  `install_gfx_logger`/DLL attach marker/`NFS4_THRASH_LOG`/`THRASH_DIAG_LOG`；`log_line!`/
  `diag_line!` 改为不评估参数的 no-op 宏，`log_active()` 恒 false；移除 driver 的 `log` 依赖；
  日志相关测试删除（driver tests 64 位 114、32 位 128）。README/THRASH_DLL 的日志说明删除。
- **复验**：engine 306、assets 53(+1 ignored)、memory 59、staterender 25+8、vfs 5、gfx 24；
  driver 114/128 及 host 冒烟；tick451 0 diff / tick640 1 px；pipeline cache v2 冷/热加载通过。
- **第四轮独立只读复审（audit7，4 路）**：engine 纯移动校验（158 methods/51 free fns，全部等价，仅
  hud_scales 文档归属修复）；gfx 拆分校验（205 top-level items 完全一致）、cache
  头优先读取/无 64 MiB 上限/无重复拷贝、helpers 私有导入、无 `%4` 误约束；driver 去日志后再扫清
  所有 logging-only 计数器/分支（FRAME_*/STREAM_*/INPUT_*/camera/fov/about/config/HITS/gpu/mad/
  pose gap），最终复审 **NO_FINDINGS**；docs 准确性（FSH 113/帧、MODULARITY 索引、架构图、
  memory_recon 去日志环境变量等）修正后 **NO_FINDINGS**。

### 零 warning 清理（同日）

`cargo check --workspace --all-targets` 与 32 位 driver/host check 已通过
`RUSTFLAGS="-D warnings"`：无任何 `#![allow(warnings)]`。修复/清理 engine/gfx 的 unsafe/常量/赋值
警告；`props_for_phase` 改为真实定值初始化；保留的零售证据数据模块与少数对齐 helper 使用
**文件/单项作用域**的 `#[allow(dead_code)]` 并附理由。driver 清除日志后修复/恢复了 32 位专用
变量、`mut`、import 与实际逻辑（不再用 crate 根 allow）；仅对 vehicle_hooks/pose_runtime/win32/
autorace 这四个明确保留的 hook/FFI 模块使用文件级 `allow(dead_code)`、对 hud/maptext 单 helper
使用单项 allow；删除未读取的 `broken`、修正所有函数指针 cast、删除未使用 `ok/aux_ok/caller/name`
等。`cargo build -p nfs4 -p nfs4-staterender` 0 warnings。最终三个 target（x64 workspace、32 位 driver/host、Linux ARM64 core/tools）的 check 均 **0 warnings**；
tests/金标准复验不变。独立 audit8 复审后又收窄全部 allow：engine 无 crate 根 allow（仅 6 个
生成证据文件级 + 6 个对齐 helper/方法单项）；driver 无 crate 根 allow（仅 vehicle_hooks/pose_runtime/
win32/autorace 文件级 + hud/maptext 单项）；gfx 的 no-SDL/non-Windows 例外只作用于 renderer 模块树、
pipeline_cache 模块和 ThrashDriver::wrap 单项，且 `memory_replay` 改为真实 `cfg(windows)`；
同时修复 ARM64 `c_char` 符号差异（frame_replay/rdcap/replay）并通过 Linux ARM64 core/tools
`RUSTFLAGS=-D warnings` check。audit8 最终复审（engine/gfx、driver、docs、repo）全部 **NO_FINDINGS**。

## 5. 复现命令

```bash
cargo build -p nfs4 -p nfs4-staterender
./target/debug/nfs4-state-render tick451
./target/debug/nfs4-state-render tick640 --allow-diff
cargo test -p nfs4-engine --lib
cargo test -p nfs4-assets -p nfs4-memory -p nfs4-staterender -p nfs4-vfs -p nfs4-gfx
python scripts/check_doc_links.py
python scripts/check_gold_standard.py
python scripts/make_gold_compare.py
```
