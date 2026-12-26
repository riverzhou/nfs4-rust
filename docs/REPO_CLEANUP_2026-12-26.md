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
  `renderer.rs` 其余 Vulkan 资源生命周期问题（swapchain rebuild 的 depth_dump 等）列入后续。
- `nfs4-staterender::image`：逐像素比对不再为每个 changed pixel 存 `u32` 行/列集合再排序，
  改为 O(width+height) 标志数组；`DecodedImage::new` checked 尺寸。
- `nfs4-tools`：`memory_replay` 非 Windows 分支修复不存在的 `hwnd_placeholder`（编译修复）；
  `frame_replay::hex` 拒绝奇数长度；`journal_extract` 对 texture slot/bytes 做上限与 total budget；
  `state_import` 在第一次写文件前预检 clusters/已有 FSH，并且只把 NotFound 当 pending；
  bundle discovery 精确匹配 `tick<N>_`；`state_bridge` 更新 strict 字段文档/饱和加法。
- `nfs4-engine`：HUD 阴影贴图 tracked 回退（`gold_state/shared/pairfinal_journal_textures`，
  见 §2）；对手/交通碰撞 yaw 用 `atan2(f.x, f.z)`（与 obb 前进轴一致）；
  `standings` comparator 在完全相等的键上返回 Equal（Rust `sort_by` 全序要求）；
  键盘 scan code 查表越界返回 0；sky 层 fallback 使用 `camera.retail_basis()`（不再水平镜像）；
  配置级 `alpha_test` 不再被每批次的默认清零覆盖；gold_state texture_refs index 上限 4096。
- 测试：新增输入越界、standings tie、MicroTalk 拒绝巨大样本、TGA 水平翻转、VFS Windows 盘符路径等回归；
  staterender dry-run smoke 测试改为不假设默认输出原本不存在（避免已有构建产物导致误报）。

### 后续仍开放（未在本次闭环）
- 审计发现的 Vulkan 资源生命周期细节（swapchain rebuild 时 depth_dump/depth view 失效、
  构造失败路径泄漏、`update_texture_rect` 走 staging 同步）需要专门的 GPU 验证环境逐项处理。
- 菜单 `menu_text_align/bias` 已计算但尚未接入默认布局（需保持默认视觉不回退）。
- `frame_replay` 未消费的 cull/front/topology/blend write_mask 字段等工具问题：非金标准路径，保留为后续加固项。
- `nfs4-align` 的 `cargo test --workspace` 全量仍可能 OOM，继续按 crate 测试。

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
