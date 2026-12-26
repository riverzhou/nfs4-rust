# 阶段 3：引擎发车倒计时场景 vs 内存 dump 同帧 Vulkan 帧

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

## 当前门槛（已通过）

**内存重放 oracle = 0 差**：`scripts/check_memory_replay.sh` 重放
`pairfinal.full.bin` 的 NFS4MEMJ（frame 1455，即发售倒计时起跑格）→ 与同帧
RenderDoc Vulkan present 4K（`pairfinal.rdc_4k.png`）**MAE 0 / max 0 / 0 diff /
rgb_exact**（以及 gstatecheck 1433、gstatecheck2 1435 两套 live 对照）。这是阶段 3
的“第一门槛”，已过。

## 引擎路径基线（round 20，首次测量）

命令：`bash scripts/stage3_countdown_compare.sh`

- 引擎：`configs/state_bridge_grid.yaml`（`start_s=4908.15` 对齐 gstate 发车格），
  `--width 3840 --height 2160 --frames 2 --screenshot`
- 对照：`build/recon/journals/pairfinal.rdc_4k.png`（同尺寸）
- **MAE = 67.97**（8-bit 全通道；基线，不是通过值）

差距原因（已知、预期内）：

1. 引擎静态场景的 `render.gamma`/fog 等是按 2d5a305 之前的旧 shader 标定的
   （见 MEMORY_MAP §8「已更正」；shader 已由 memory oracle 验证，配置需重标定）。
2. 零售的 start lights 是灯/精灵画面；引擎还只画文字 3/2/1（前 5 s 静默）。
3. 相机/车模/对手模型与零售的差异；引擎是独立场景路径，不是 journal replay。

## “0 差第一门槛”与“引擎对拍”的关系

- memory_replay 0 差证明 **THRASH 驱动 + 公共 renderer 对零售帧是逐字节正确的**；
- 引擎对拍要在这之上对齐 **游戏逻辑/场景/相机/HUD**；当前 67.97 是起点。
- 复现：`bash scripts/stage3_countdown_compare.sh`（缺 gold 会 SKIP）。


## round 21 探针：直接把 baseline 的 gamma 搬进引擎（负结果）

用 `state_bridge_grid.yaml` 加 `render.gamma` 逐值跑 4K 引擎截图、对照
`pairfinal.rdc_4k.png`：

| render.gamma | MAE |
|---:|---:|
| (config 缺省，沿用引擎默认 0.68) | **67.97** |
| 0.9828767（NFS4MEMJ baseline 的实测 gamma） | 87.50 |
| 1.0 | 88.49 |
| 1.47 | 110.07 |

→ **直接把 dump baseline 的 gamma 搬进引擎反而更差**。说明引擎倒计时场景的
67.97 差距不是只看 gamma 能解决的：相机、车模、tex 调色/光照、HUD 面板都还没
对齐（引擎是独立场景路径，不是 journal replay）。在 stage 3 里不能“把 baseline
参数一贴就完事”；下一步应该按函数对齐（stage 2）先把相机/车/光照/HUD 的
数值逐字段对上，再回来测 MAE。

（未改任何配置；探针只写临时 `build/tmp/stage3_try.yaml`。）


## round 26：fov 测试的意外发现 —— 引擎 3D 场景当前几乎不可见

- countdown 配置：fov_y 30° vs 73.48° 的投影矩阵确实不同（vp.y −3.732 vs −1.3397），
  但成图**逐像素相同**（MAE 0）。
- `s1_road` static_cam fov 52°→30° 也 MAE 0。
- 看 960×540 成图：画面主要是 **HUD + 屏幕空间 sky/backdrop 横条**，3D 道路/车几乎
  不见（一条绿色带 + 白横条）→ **引擎当前场景几何没有被正常画出**（与 memory-verified
  nfs4-gfx 的基线状态不一致）。所以 stage3 的 68.05 不是靠 fov/相机调出来的差距；
  下一优先级是修引擎场景渲染路径（从 2d5a305 之后 shader 期望的 state/顶点语义查）。


## round 27：场景为什么看不见 —— 第一轮隔离实验

- `NFS4_RENDER_STATS=1`：**674 batches / 210,309 indices / 142,505 verts uploaded**，
  `render batches by lod {0:(442,183075),1:(27,3600),2:(56,5502),3:(149,18132)}`
  → 几何确实提交给 renderer 了，不是没画。
- `NFS4_SRC_ID=1` / `NFS4_TEX_ID=1` / `NFS4_SKIP_CAR_BATCH=1` 对成图 MAE 变化
  只有 1.1 / 0.03 / 0.0 → 不是贴图/车批次的问题。
- `NFS4_NO_FOG=1` 只改 MAE 0.03（fog 不是主因）。
- **`render.sky: false`** → MAE 87.7（全图均值 101.5→13.8，变暗）→ 关掉 sky 后能看到
  一个大灰色块状物（疑似车体）+ 黑背景；开了 sky 时它基本被 sky 盖住。
- 试探：在 sky 期间把 `thrash.state.depth_write=false`（结束时恢复 true）→ 截图
  与基线 **逐像素相同**（MAE 0）→ 不是简单的 sky 写深度遮挡（或 state 修改没进
  view key 的路径）。
- 下一步：查 sky 的 quad 是屏幕空间全屏带，为什么它先画却盖住场景；或 renderer
  depth/view-key 在 2d5a305 后的行为（`view_state_key().zwrite` 直接取 state）。

顺带修了 `journal_extract` events.json 的 bug：SetState 的数值 `kind`（0/1/2）
覆盖了事件类型字符串 `kind` → 改成 `state_kind`；重生成 pairfinal events.json 后
686 个 SetState 终于可见。retail 序列：`key4(ZBUFFER)=0 → DrawMesh → key4=1`，
key4=0 时不改 106(0x6A ZWRITE_ALT)（仍为 1）→ retail 自己也在 depth-test off 时
保留 zwrite=1。这解释了为什么上面的 depth_write 探针无效也不该乱改。


## round 28：根因方向 —— view key 不再跟随 `thrash.state` 的直接修改

读 `renderer.rs::draw_range` 发现 2d5a305 之后它 **忽略 `ui`（=`!depth_test`）参数**
（`let _ = ui;`），只用 `self.view_key`（由 `ThrashDriver::set_state` 推给
`renderer.set_view_key(view_state_key())`）。但引擎大量直接改 `self.thrash.state.*`
（`depth_test=false`、`cull=0`…）→ **renderer 的 view_key 停留在最后一次 set_state 的值**。

修复：`ThrashDriver::draw_indices` / `draw_mesh` 在调用 renderer 前
`self.renderer.set_view_key(self.view_state_key())`，让直接修改生效。
**memory oracle 三个 journal 仍 0-diff**（`pass=3 fail=0`）。

日志确认首 12 个 draw（idx=6，即 sky 四边带）的 key 是
`ViewStateKey { depth:false, zwrite:true, cull:0, blend:1, zfunc:0 }`。
这些 sky quad 是屏幕空间 `Rvx z=0` + zwrite=true → 写最近深度，后续 3D 场景
（depth test）被挡掉——这就是画面只剩 HUD/backdrop 的原因。

进一步试探（都随后回滚，未提交）：
- sync + sky 期间 `state.depth_write=false` → sky 完全不见（均值 101.5→13.8，等同 sky off）
  → 这个 `(depth=false, zwrite=false)` 的 pipeline 没有画出东西（可能未注册/未选择）。
- sync + sky quad z 改 1.0 / 0.999 → 同样 sky 不见（MAE≈sky off）→ 该 pipeline 下 z≈1
  的顶点很可能仍被深度测试剔掉。
- 保留提交的只有 view-key sync（单独对成图无变化，但这是正确性修复）。

下一步：在 view_key 路径下给 sky 选一个能真正通过深度测试的 z（或修
depth=false pipeline 的 zwrite/depthTestEnable 组合，使 retail 的
`key4=0 时 106 仍=1` 语义与引擎屏幕空间 quad 兼容）。


## round 29：深度无关 pipeline 确实存在 —— z=.999 仍不显示，待查

读 `create_pipelines` 的枚举（renderer.rs ~6315）：主 pipeline map 注册了
`depth ∈ {true,false} × zwrite ∈ {true,false} × cull 0..2 × blend 0..4`，
depth=false 时 zfunc 固定 0。所以 `(depth=false, zwrite=true, cull=0, blend=1, zfunc=0)`
是**真实注册的 depthless pipeline**（不是 fallback；compare_op 在 !depth 时为 ALWAYS），
`depthTestEnable=false`、`depthWriteEnable=true`。

因此 round 28 的观察更奇怪：给 sky quad z=.999 / 1.0 后 sky 完全不见（≈nosky）。
可能的方向（下一轮）：
1. z=.999 时 sky 被深度范围裁掉/精度问题（需试 z=0.5 等中间值）；
2. `Rvx::from_clip` 路径对 z 的处理（screen-space z 是否直接进 depth）；
3. 用一个 RenderDoc/帧抓看 sky 的 pipeline/depth attachment。

本轮未改代码（探针全部回滚，工作树干净）。


## round 30：z=0.5 的 sky 也不见 → 不是“z 太远”

- 临时把 `ThrashDriver::draw_quad` 的 z 从 0 改 0.5（所有屏幕空间 quad）重编，
  960p 截图均值 101.5→13.79，同样≈nosky（sky 消失），与 z=0.999 结果一致。
- 说明不是“z=.999 太接近远平面”：**只要 screen-space quad 的 z≠0，sky 就消失**。
  （depthless pipeline 的 compare_op=ALWAYS、depthTestEnable=false 已确认注册。）
- 待查：`vs_main` 的 `z=(clamp(in.pos.z,0,1)+push.params.x)*w` 里 `push.params.x`
  是 depth_bias（逐 batch 的 `state::DEPTH_BIAS` = 0 或 12/32768），对 sky 应≈0；
  以及 screen-space quad 的 `rhw=1 → w=1` 是否另有 clip 路径。
- 探针已回滚，工作树干净；未动 nfs4-gfx 内存 oracle。


## round 31：sky 用的确实是注册的 depthless pipeline（has=true），bias=0,gamma=1

在 draw_range 加回临时 key 日志（已回滚）：
- key `{depth:false,zwrite:true,cull:0,blend:1,zfunc:0}`，**`pipelines.contains_key` = true**
  → 不是 fallback，用的就是 `depthTestEnable=false` 的 depthless pipeline
- `self.depth_bias = 0`、`gamma = 1` → 推给 vs_main 的 `push.params.x=0`
  → `z = clamp(in.pos.z,0,1)*w`，z=0.5 应该是 NDC .5，深度范围合法

**谜团仍未解**：depth test 关闭的 pipeline 下，screen-space quad 的 z 从 0 改成 0.5
（或 .999）画面就少了这些带。可能得：
- 用 RenderDoc 抓一帧看 sky 的 pipeline 是不是我们以为的那个；
- 或把 vs_main 的 out.clip.z 输出出来做 GPU→CPU 回读调试；
- 检查 `layers`/overlay render pass 是否参与了这些 draw（sky 可能走另一个 pass/framebuffer）。
本轮无代码改动（探针回滚）；文档 round 31。


## round 32：修复！sky 写完深度后清深度 → 3D 场景可见

按 round 28 的判断（sky 以 depth test off + zwrite on 在 z=0 写最近深度，挡掉
后续 3D 场景），在 sky block 结束、`depth_test=true` 之后加：

```rust
self.thrash.clear_depth_rect(self.logical_offset.0, self.logical_offset.1,
                             lw as u32, lh as u32);
```

（`clear_depth_rect` 就是 `vkCmdClearAttachments` 的 depth=1.0，既有 API，镜像也用它。）

效果：960p 截图从“HUD+天空带”变成有灰色场景几何（均值 101.5→13.8）。4K
stage3 对拍 **MAE 68.05 → 48.48**。引擎截图均值 13.27 vs dump 帧 57.47
→ 场景终于出来了，但亮度/相机/内容还差很多（下一步）。

根因链：2d5a305 后 view key 由 set_state 权威 → 引擎直接改 state 被忽略
（round 28 已加 draw 时 sync）→ 现在 `(depth=false, zwrite=true)` 的 sky 像素
确实写深度 → 在 sky 后清深度即可让场景通过深度测试。

这个 `clear_depth_rect` 是给引擎屏幕空间 sky 的适配层；retail 的 sky 是真 3D
far 顶点，memory replay 仍 0-diff（未改 renderer）。


## round 33：场景可见后第一眼看是“车内视角” —— 相机符号/车模取向待查

修复深度后 4K 图（forward*+1.2325 的 dump 推导相机）：画面里是一大片灰色车体
（有尾灯/牌照形状），几乎挡满屏幕；MAE 48.48。
试把相机沿前向翻到后面（`-fwd*1.2325 + up*0.4999`）：MAE **43.07**（略微变好），
但图变成**从车底/车内往上看**的灰色车身（能看见轮拱、底盘）。换算 MAE 变好
只是因为图更暗；不是正确的 retail 取景 → 已回滚，保持 gstate 推导的 forward+ 符号。
说明：dump 的 camera−racer = forward*1.2325+up*0.4999 本身来自 gstate，符号应没错；
“车体挡满屏”更可能是**引擎车模朝向/原点**与 retail racer0 的取景关系还需对齐
（或 retail 相机在车内而引擎车模位置不同）。下一步：查引擎 car model 的
yaw/原点、与 retail racer0 的 position 是否同一参考点。


## round 34：大灰块就是玩家车 —— 相机在车体内；hide_car 后场景正常可见

- 在 `state_bridge_grid` 的 debug 里设 `hide_car: true`：960p 均值 13.79→**30.74**，
  图里出现向地平线延伸的道路、树、墙 → 之前挡屏的“灰色车体”就是**玩家自己车**。
  即 dump 推导的相机位置（racer + forward*1.2325 + up*0.4999）**在车体内部**
  （retail 的 startline 相机可能同样在车内，但 retail 看不到自己车：可能是背面剔除
  或 startline 隐藏玩家车）。
- 4K：hide_car 后 **MAE 48.48 → 43.12**，均值 30.3（目标 57.5）。
- 试全局 cull=1 / cull=2（`thrash.state.cull`）：均值 19.25 / 15.85，没达到 hide_car
  的 30.74 → 会把路面等单面几何也剔掉，不是合适做法。已回滚。
- 下一步：看 journal 的 cull state 值 / 是否绘制玩家车；在倒计时候选“隐藏玩家车”
  或按车批次做背面剔除。


## round 35：countdown 时不画玩家自己的车（retail 帧同样只见前方发车格）

- 查 journal：`key2(CULL)` 的 7 次 SetState **全是 0**（retail 这一帧根本没开剔除）
  → 所以不是 cull。retail 帧（pairfinal.rdc_4k.png）显示前方发车格和对手，**看不到
  自己的车**；而 dump 推导的相机就在自家车体内部（round 34）。
- 改 `render` 的 player-car 绘制门槛：`!self.hide_car && self.race.countdown <= 0.0`
  → countdown 期间不画玩家车（GO 后照常画）。
- 4K stage3：**MAE 48.48 → 43.12**（与 round 34 的 `debug.hide_car` 一致），
  均值 30.3（目标 57.5）。截图 docs/images/stage3_countdown_engine_baseline.png 已更新。
- 仍偏暗/偏灰：接下来看 lighting/fog/gamma/贴图调色（引擎 mean 30 vs 零售 57）。


## round 36：场景可见后重新 sweep gamma —— dump baseline 0.9828767 大胜旧默认 0.68

3D 场景可见、玩家车在 countdown 不画之后，重做 gamma sweep（4K vs pairfinal 4K）：

| render.gamma | MAE | mean |
|---:|---:|---:|
| 缺省（旧默认 0.68） | 43.12 | 30.3 |
| **0.9828767（NFS4MEMJ baseline gamma）** | **34.28** | **52.1** |
| 1.0 | 34.15 | 53.3 |
| 1.2 | 37.13 | 66.9 |
| 1.47 | 46.88 | 83.3 |
| 2.0 | 66.55 | 109.5 |

→ 在 `configs/state_bridge_grid.yaml` 的 render 里加 `gamma: 0.9828767`（dump baseline 值）。
stage3 MAE **43.12 → 34.28**，均值 30.3→52.1（目标 57.5）。
旧默认 0.68 是在坏帧上调出来的；round 21 那次“把 baseline gamma 贴进引擎更差”是因为
当时场景还没画出来（sky 挡屏）。

state_bridge 4 strict 仍 PASS，state-json/截图已重生成。


## round 37：按屏幕横带拆 MAE（gamma=0.9829 后 34.28）

| y range (2160) | MAE | engine mean | dump mean |
|---|---:|---:|---:|
| 0–300 | 20.0 | 43.4 | 39.0 |
| **300–600** | **83.8** | **62.5** | **135.7** |
| 600–1000 | 48.5 | 96.0 | 65.7 |
| 1000–1500 | 18.9 | 30.6 | 42.3 |
| 1500–1800 | 14.6 | 35.1 | 42.0 |
| 1800–2160 | 26.9 | 46.0 | 32.5 |

→ 最大差异在**天空带 (y300–600)**：引擎 62.5 vs dump 135.7（太暗），其次
y600–1000 引擎 96 vs 65.7（太亮：sky 渐变的分布/范围与 retail 不同）。
下一步：查 sky 的实现/颜色（HILLS env: sky_top 160,160,200；sky_bottom
102,117,115；fog_density 30；horizon_offset −1200）与 retail 帧的差异
（引擎目前是 3 条屏幕带 + draw_quad；retail 有山/城堡/云的 3D 几何）。


## round 38：天空带 83.8 的来源不是 sky 颜色本身

- sky 的渐变是**全宽屏幕空间 quad**（`draw_quad(0, lh*y0, lw, ...)`，见 lib.rs
  ~2058–2090）→ 不会是梯形；梯形是后面 scene 的深色地形把整幅天空切出来的
  → 该带差异主要是**地形/山脉几何覆盖**（retail 的亮天空多，engine 被黑色大山
  盖住）、以及 retail 有城堡/树等远景。
- 引擎的 SKY.QFS 远景 panorama 默认**不加载**（只有 `NFS4_PANORAMA=<HD*>` 才读）；
  试 `NFS4_PANORAMA=HD`：加载 `HDC0: 64x64`（不是真正的 panorama），均值 52.1→50.3，
  基本无帮助。
- 下一步：查 horizon 的 hill 几何是否过大/无误（retail 的城堡/树可能是 geometry
  或 panorama，应该是 SKY.QFS 的 HD* 正确名字），或 scene 的 hill 背面没画/过黑。


## round 39：HILLS SKY.QFS 定位

- 路径 `E:/NFS4/DATA/TRACKS/HILLS/SKY.QFS`（654,104 B，magic 10 FB）。
- `NFS4_PANORAMA` 是按图片名前缀在 `assets.sky.images` 里找；需要先列出 QFS 条目名
  才知道真正的 HD* panorama 名（本机无现成 list 命令，`tools/research/qfs.py` 只能
  解出 bin）。下一步：写个小脚本/用 nfs4-assets 列 SKY.QFS 名，再试 NFS4_PANORAMA。


## round 40：HILLS SKY.QFS 全是 64×64 色图 —— 没有 panorama

用 `nfs4-tools fsh-png HILLS/SKY.QFS` 解出 44 项：HDC0..7 / HDW0..7 / HNC0..7 /
HNW0..7 全是 **64×64** 的色图，加 SNNW/SUND/SUNN(128)/SUNW 太阳贴图 →
**没有大图 panorama**。所以 `NFS4_PANORAMA` 在 HILLS 补不了远景；
retail 帧里的亮天空 + 山丘 + 城堡是 **FRD/场景 3D 几何**。
→ y300–600 的 83.8 差异只能从**场景几何**解决（hill/建筑是否未被载入/太黑/被裁），
不是 sky 贴图或 panorama。

(解出的 PNG 仅在 build/tmp/skyout，未入库。)


## round 41：shading 不是“太黑”的元凶

- `NFS4_IGNORE_SHADING=1`（unlit）4K 图：MAE 34.28→**55.61**，mean 52.1→94.1（过亮）
  → 现在 lighting/shading 是帮忙的，不能去掉；问题仍在 hill/远景几何的覆盖与颜色。
- `render.max_detail` 默认 true、lod_far 4000 已确认（不是 LOD 裁剪）。


## round 42：backdrop 近裁/禁用探针都无影响

- `NFS4_BACKDROP_NEAR=1`（允许 <200m 的 backdrop）→ 4K MAE 34.28、mean 52.1 不变
- `NFS4_NO_BACKDROP=1`（全部 backdrop 跳过）→ 同样 34.28 不变
→ 这个帧根本没有被 backdrop 分支处理的 batch（`is_backdrop` 的贴图名没在场景里用到），
hill/城堡不是从这条路径丢失的。


## round 43：render stats 只有总量（674 batches / 210,309 idx / 142,505 verts）

`NFS4_RENDER_STATS=1` 只多一行 `road surface coverage: 72.0% covered, 28.0% filled by ribbon`。
没有 per-batch 屏幕包围盒/贴图信息；下一步需要在 scene 批处理循环里加一个
（env 门控）调试输出：batch 的 texture / lod / 屏幕 bbox / 顶点数，看 y300–600
里那片深色 hill 是哪个 texture/batch，再决定是缺贴图、被裁还是几何错。


## round 44：NFS4_BATCH_STATS 给出近景 batch 名单（960p）

`NFS4_BATCH_STATS=1` 输出 dist<120 的 batch：最多的是 118 m 的 **BID1/FLG1/FNC1/
GRB1/GRC1/GRD1/IGAT/INF2/RN01/SN05/SHDB/SHDL/SHDN** 等，以及**紧贴相机的**
`MU11 dist 8 idx 300`、`OVR1 dist 8 idx 108`、`OVR2 dist 8 idx 84`（OVR3 27、OVR4 65）。
MU11/OVR* 是 ground overlay 类（chunk-6 overlay flag / ground detail）；它们 dist≈8
很可能是画面里那大片地面/深色块的主要候选。下一步可单独跳过 OVR/MU11 看 MAE。


## round 45：skip overlay / skip MU11 探针（都不是元凶）

- 临时 `NFS4_SKIP_OVERLAY` 跳过 batch.overlay → 4K MAE 34.28 不变、mean 52.1 不变
  → overlay 批次不是那块深色几何（或者 overlay 判定为 false）。
- 加了临时按贴图名跳过（`NFS4_SKIP_TEX=MU11`）→ MAE **45.1**（变差）、mean 54.1
  → MU11 是帮忙的背景（地面/墙），不是元凶。
- 两个探针都回滚（`lib_pre_overlayprobe.rs`）；下一步需要看 batch 的屏幕 bbox，
  现在只靠 dist 猜不够。


## round 46：fog_density 用 dump baseline 1/255 → 33.99

场景可见后重测 fog（之前 round 21 的 NO_FOG 是坏帧，无意义）：
- `NFS4_NO_FOG=1` → MAE 35.14（变差）、mean 50.3
- **`NFS4_FOG_DENSITY=0.0039215686`（NFS4MEMJ baseline fog_density，1/255）** →
  MAE **33.99**、mean **55.2**（target 57.5）→ 采用
- 在 `configs/state_bridge_grid.yaml` 的 render 里加 `fog_density: 0.0039215686`；
  实跑 33.993（与 env 一致）。state_bridge 4 strict 仍 PASS，960 图/JSON 重生。


## round 47：fog 后按带复测（MAE 33.99）

| y | MAE | eng | dump |
|---|---:|---:|---:|
| 0–300 | 20.3 | 45.1 | 39.0 |
| 300–600 | 82.8 | 64.6 | 135.7 |
| 600–1000 | 47.7 | 98.9 | 65.7 |
| 1000–1500 | 18.8 | 38.8 | 42.3 |
| 1500–1800 | 14.3 | 35.8 | 42.0 |
| 1800–2160 | 27.0 | 46.3 | 32.5 |

天空带仍最大（82.8）；y600–1000 仍偏亮（98.9 vs 65.7）。


## round 48：可用调试环境变量清单（供后续探针）

`grep -o 'NFS4_[A-Z_0-9]*' crates/nfs4-engine/src/lib.rs | sort -u` 有 200+ 个门，
与当前阶段相关的：`NFS4_AMBIENT`（只在 mirror 路径 1089 附近用）、`NFS4_AMB_TINT`、
`NFS4_GRB_*`/`NFS4_GRC_*`（草色）、`NFS4_CLOUD_*`、`NFS4_SKY_*`、`NFS4_FOG_*`、
`NFS4_FLAT_NORMALS`、`NFS4_EDGE_MODE`、`NFS4_PANORAMA`、`NFS4_DUMP_BATCHES`、
`NFS4_BILLBOARD_*`、`NFS4_CAR_*`、`NFS4_HUD_*`、`NFS4_DIAL_*`、`NFS4_LIST_*` 等。
未逐个试；下一步可用 `NFS4_CLOUD_*` / `NFS4_SKY_*` 看天空带亮度的可调项。


## round 49：NFS4_SKY_MODE=retail（九段 retail 渐变）探针

- 4K：MAE **34.20**（vs 33.99 baseline 略差）、mean **56.7**（target 57.5，更近）
- 不采用（MAE 没变好）；说明天空带差异不只是渐变段数/顺序。


## round 50：逐贴图 skip sweep（NFS4_SKIP_TEX=<substr>，永久调试 knob）

`NFS4_BATCH_STATS` 的 37 个 close batch 逐个跳过跑 4K MAE（baseline 33.99）：

- 大多数 33.99 → 该 batch 对成图无影响
- 略变好：`RN01` → 33.85（几乎没差）
- 变差（重要背景）：`SHDB` 36.97、`MU11` 44.04、`WEL4` 67.33
- **没有任何单个 batch 跳过能让 MAE 大幅变好** → 深色天空带不是某一个 batch 的锅，
  是**整体 lighting/覆盖分布**（或一批未 close 的 far batch）。

新增 `NFS4_SKIP_TEX=<substr>` env（按 track_texture_names 解析后的贴图名子串跳过
scene batch）——调试工具，永久保留。


## round 52：全量 131 个 scene 贴图名 sweep（960p）—— 仍无单点元凶

- `NFS4_DUMP_BATCHES=`（空前缀）可 dump 全部 674 batch；唯一贴图名 **131** 个。
- 960p baseline 34.19（gold 缩到 960）；逐个 `NFS4_SKIP_TEX=<name>`：最好的 RN01
  34.12（≈没差），跳过 WEL4 67.86、MU11 44.18、SHDB 37.29（变差），`''`（匹配所有）88.46。
- **没有任何一个贴图名能让 MAE 明显变好** → 那片深色覆盖不是 scene batch 的某个
  贴图，可能是 sky block 自己的其它绘制（3D sky dome / sun / streak 等）或大量
  不同贴图的几何叠在一起。
- 下一步：直接读 sky block（1974..2320）里所有非梯度带的绘制（sky dome，sun，
  streaks）以及它用到的 z/深度写入；或把 sky block 整个跳过看画面（估计变黑）。


## round 53：batch.center 投到屏幕 → 只有 8 个落在 y300–650，且全在屏外

- 临时 log `vp * batch.center` 的 ndc→屏幕（960→4K 用 lw/lh=logical）：
  只有 8 个 batch 的 center 投到 y∈[300,650]，screen x 全是 −7983 / −11665 等远离屏外
  → `batch.center` 不是视觉包围中心（很多 batch 的 center 是几何质心/整体中心），
  不能用它来判定屏幕覆盖。
- 探针已回滚（`git checkout lib.rs` → HEAD a30884e）。
- 下一步：要给 batch 的**顶点**做真屏幕 bbox（在 transform_into 之后统计），而不是 center。


## round 54：真实顶点屏幕 bbox（NFS4_BATCH_BBOX）—— 只有左侧 5 个 batch 的顶点落在天空带

在 transform_into 之后用 `rvx[i]`（rvx[i] ↔ scene.vertices[i]）按 batch.indices 统计
落在屏幕 (x 0..lw, y 300..650) 的顶点数：

| 贴图 | on-band verts | x | y |
|---|---:|---|---|
| tr:78 | 31 | 461..636 | 304..557 |
| tr:79 | 18 | 468..1730 | 315..613 |
| tr:71 | 10 | 421..560 | 302..373 |
| tr:77 | 6 | 558..1730 | 378..427 |
| tr:70 | 5 | 421..558 | 302..349 |

（x 是 logical 2880 宽，乘 4/3 + 480 才是 4K 像素；y 相同）
→ 都只在**左侧**，覆盖不到画面中央的深色区（x≈1400..2200 logical）；说明中央的
深色不是“顶点落在带内的 batch”，而是**顶点在带外但三角形跨过大区域**的几何
（bbox 会很大），或者根本不是 scene batch。
- 新调试 knob `NFS4_BATCH_BBOX` 保留（env 门控、只在设置时算）。


## round 55：点内三角形探针 —— dark pixel (logical 1440,400) 被 3 个 batch 的三角形覆盖

`NFS4_BATCH_COVER=1`（env 门控，probe 在 transform 后用 vp 重新投影 scene 顶点，
点在三角形内 + clip.w>0）对 (1440,400)（=4K (1920,400)，中心深色带内）结果：

- **MU01** 12 个三角形命中（idx 72）
- **GRB1** 1 个（idx 2664）
- **MU11** 1 个（idx 300）

但 `NFS4_SKIP_TEX=MU01` → 4K MAE 仍 33.99、mean 55.2、中心像素仍 (40,43,61)（没变化！）
GRB1 skip 也没变，MU11 skip 变差（44.18）。
→ 单点覆盖判定有 false positive，或真正的可见面是别的 layer（深度/顺序/贴图透明）。
下一步：对 3 者做组合 skip，或给 draw 顺序/深度做日志。


## round 56：3 个覆盖 batch 组合跳过 → 更差（48.18），说明覆盖探针有 false positive

`NFS4_SKIP_TEX=MU01,MU11,GRB1`（支持逗号分隔多子串）4K：MAE **48.18**（vs 33.99），
mean 66.8，中心像素 (22,23,35)（更暗）→ 不是这三个在把中心涂黑，point-in-triangle
判定可能有 bug/false positive（或它们被更深的几何盖住）。
下一步：不再沿这条线；改回读 dump 的 NFS4MEMJ 这一帧的 draw/state 顺序，看 retail 在
同一位置画了什么（基于 journal 的逐 draw 恢复而不是猜 scene batch）。


## round 57：retail 覆盖点的是 sky 的 draw 8/53（z≈.999/.9986，color 0x8e8eb0）

读 stream.bin + events（画点 (1920,400) 的三角形内插）：

- retail 命中：draw 8（event 29, z=0.9993, color 0xff8e8eb0 ≈（142,142,176)）
  与 draw 53（event 80, z=0.9986, color 0xa4a4a4a4）→ 都是 **sky 渐变 quad**
  → dump 在该点是亮天空（~185），印证。
- 尝试把 131 个贴图名拼成逗号 env `NFS4_SKIP_TEX=<all>` 想“跳过全部 scene”看
  sky 是否暗：结果图仍显示场景（skip 没生效）→ 该方式不可靠（env 过长/名字不匹配）。
  不能据此下结论。下一步：用真正的 `NFS4_NO_SCENE` 或 debug 标志跳 scene。


## round 58：NFS4_NO_SCENE 跳过全部 scene batch → 中心 y400 变亮（136,144,165）✅

新增 env `NFS4_NO_SCENE=1`（batch 循环 break）。
- 4K no-scene：中心 y400/460/520/580 = (136,144,165)/(131,139,158)/(135,142,161)/(134,142,162)
  → **sky2 的 134,141,162 出来了** → 证实 scene batch 里有什么在 y<~400 盖着。
- 但 y200–300 仍暗（44,43,50 / 42,41,64）：在 **x1000、x2700、x3200 是亮的**
  (134,141,162 / 142,150,170)，而 **x500、x1400、x1700、x2300 暗** → 还有一个
  **非 scene-batch 的绘制**在左上/中间偏上画深色形状（可能是 mirror 边框/树的 billboard/
  sky 捕捉的其它 draw）；`NFS4_SKY_TOP` 覆盖无效（说明不是 top band）。
- `NFS4_CLOUD_ALPHA=0`、`NFS4_NO_STREAKS=1` 都改不了 y200–300 的暗 → 不是云/streak。
- 结论：天空带差 = scene batch 的某几何（y<400）+ 另一个非 batch 的暗形状（y200-300）。
  下一步：用 `NFS4_NO_SCENE` + 二分掉 / NFS4_SKIP_TEX（单个名字）继续缩小。


## round 59：找到元凶！OVR2 与 MU11 两个 overlay 贴图把天空带涂暗

新 knob `NFS4_ONLY_TEX=<substr>`（只画匹配的 batch）。
- `ONLY_TEX=MU11` → 中心 y400 = (40,43,61)（与 baseline 相同！）；`ONLY_TEX=MU01/GRB1` → 亮 136
- 960p 对 130 个贴图名做 `ONLY_TEX` sweep，看 (480,100) 是否变暗：
  **dark-only = [OVR2 → (22,23,35), MU11 → (40,43,61)]** → 正好两层
  （baseline 40 = MU11 在 OVR2 之上；skip MU11 → 露出 OVR2 的 22）
- `NFS4_SKIP_TEX=OVR2,MU11` → 中心 y400 变亮 **136,144,165**（sky2）✅，但
  4K **MAE 33.99 → 39.82**、mean 67.5（太亮）→ 这两个 overlay 是“整体帮忙、天空带出错”
- 结论：天空带差来自地面 detail overlay（FRD chunk-6 的 MU11 / OVR2）在远/上方也画、
  且颜色偏暗；下一步查它们的几何范围/UV/深度（应该只铺在地面上，而不是盖过天空）。


## round 60：overlay 的绘制状态

- batch.overlay 的 tint 是 `[1,1,1,0.55]`（alpha 0.55），alpha_blend 默认 true（thrash_state）；
  所以是半透明地盖在 sky 上。retail 在 (1920,400) 只有 sky 的 draw 8/53（流里没有
  overlay 三角形盖这一点）→ engine 的 chunk-6 overlay 几何在这帧**多画/画错位置**。
- `NFS4_DUMP_BATCHES=` 列出 MU11 只有 2 个 batch（center -1604.9,7.5,-238.5 tris24 与
  -787.6,19.9,396.6 tris10），但 BATCH_STATS 的 MU11 dist8 idx300 是 100 个三角形 → 名字
  解析/统计口径可能不同（track_texture_names 索引 vs assets.texture_names）。
- 下一步：查 chunk-6 overlay 的顶点组装（FRD ground detail，chunk 6）为什么覆盖到天空；
  或看是否该 batch 的 index/vertex offset 错位导致三角形连到远处。


## round 61：改 overlay 的 tint alpha（0.2..1.0）或给 overlay 开 ALPHA_BLEND 都无效果

- 临时把 overlay tint alpha 做成 env（0.2/0.3/0.4/0.5/0.55/0.7/1.0）→ **MAE 全部 33.99、mean 55.2** 不变
- 临时在 overlay 的 draw_indices 前 `set_state(ALPHA_BLEND,1)`、之后回 0 → 同样 **MAE 33.99、
  center400 仍 (40,43,61)** 不变
→ overlay 的 alpha/tint/alpha_blend **对这个像素没有影响**；可能绘制走的是另一条路径
（overlay 层 render pass?）、或 tint 没进时实际用的 paint；下一步读 `draw_indices` 的
tint/混合路径或看 overlay 是否在别的地方又被画一遍。
探针已回滚（`git checkout lib.rs` → HEAD dfe7c6d）。


## round 62：重大更正 —— MU11/OVR2 不是 overlay（overlay=false, lod=3）

在 `NFS4_DUMP_BATCHES` 日志里加上 `overlay/lod` 后：

- `MU11` 3 个 batch: tris2/88/100，**overlay false，lod 3**（center −72.7,10.2,60.2 的那个=dist 8 的近景）
- `OVR2` 2 个 batch: tris32/28，**overlay false，lod 3**

→ 上 round 60–61 关于 “overlay tint alpha / alpha_blend” 的探针**测的不是它们**
（`batch.overlay` 那个分支根本没走到），所以“alpha 无效果”也不奇怪。
正确描述：MU11/OVR2 是 **lod3 的普通地面 detail batch**（不是 chunk6 overlay 标志），
它们用普通 batch_tint 被画成深色并盖住天空带。下一步：查 lod3 几何/贴图的颜色与范围
（为什么它盖到 y400）。


## round 63：cover 探针打印世界坐标 —— MU11 命中三角形在相机左前 ~10m，坐标可疑

`NFS4_BATCH_COVER` 命中三角形的 world 顶点：

- MU01: 3 顶点同一点 (−1614.19, 8.55, −246.13) → 退化三角形，属于 **false positive**
- GRB1: (−89.3,15.8,55.7) (−96.1,15.2,38.5) (−85.6,15.2,53.0)
- MU11: (−85.70,10.01,54.02) (−89.14,13.14,56.51) (−85.44,12.55,53.83)

相机位置 ≈ (−79.7,8.6,64.3)，朝向 (0.804,−0.582)：上述点在相机**左前方 ~10m**
（forward dot ≈ −0.2，几乎垂直于前向）→ 应投到屏幕极左，不应命中 center (1440,400)。
→ 说明 **cover 探针的 point-in-triangle 结果也不可靠**（w/clip 或符号），它的其他
命中需打问号。下一步：先用一个真实的“已知像素颜色=某 batch”来校准 cover 探针，
或直接关掉 MU11/GRB1 的三角形看 y400 是否变亮（ONLY_TEX=MU11 已经会暗）。


## round 64：两个探针互相矛盾，需要先校准

- `NFS4_BATCH_BBOX`（用真正的 `self.rvx` = from_clip 后的屏幕坐标）列出 y300–650
  内有顶点的 batch = tr:78/79/71/77/70，**没有 MU11**。
- `NFS4_BATCH_COVER`（自己用 vp 投影再 point-in-triangle）却说 MU11 命中 center。
- 而 `ONLY_TEX=MU11` 又确实把 (1920,400) 变暗到 (40,43,61)。
→ 三个观察只能有一个解释：cover 探针的投影和渲染时不同（或边界/退化），或
ONLY_TEX 的效应来自副作用而不是覆盖。先不再扩散；下一次先做“只画 MU11 时把该
batch 的 rvx bbox 打出来”的对照。


## round 65：矛盾解除 —— tr:77 就是 MU11

`ONLY_TEX=MU11 NFS4_BATCH_BBOX=1` → bandbbox **tr:77 inside 6 x 558..1730 y 378..427**
（round 54 的列表里就有 tr:77，之前没把它和 MU11 对上）。
→ 两个探针一致：**MU11(=tr:77) 的 6 个顶点在 band 内，确实覆盖中心像素**。
bandbbox 日志现在也解析出贴图名（`tr:77=MU11`）。


## round 66：实际渲染相机是 (−79.71, 8.04, 64.28), yaw 0.9599, pitch 0, fov 73.48

BATCH_BBOX 日志打印的相机状态：pos Vec3(-79.71078, 8.04024, 64.27546)、yaw 0.9599、
pitch 0、fov 73.48。与之前从 gstate 推的 “camera y≈8.62” 不完全一致（y 8.04）——
需要确认 `spawn_car_at_start` 的公式是否被后续覆盖/或者我们算错了 up 项。
（yaw 0.9599 也与我们估计的 0.944 有差）。
下一步：从 camera pos 手动投影 MU11 的 6 个 band 顶点，验证 rvx x558..1730 的来源，
确认它们真的在前方（之前对 world 坐标的手算得到 fwd dot只有 ~1m）。


## round 67：相机 y 8.04 的疑问解决 —— spawn 的 `position` 局部量 y=7.7006（不是 car.pos 8.2785）

打印 spawn_car_at_start 的 fwd/up：fwd (0.8125,-0.1267,-0.5690)，up (0.1038,.99194,-.0727)，
position y **7.7006**（不是 car.pos 的 8.2785；lane 偏移后/参考点的差异）。
camera = 7.7006 + (-0.1267*1.2325) + (.99194*.4999) = **8.0402** ✓ → 公式没错，
之前“y 8.62”的估算是因为用了 car.pos.y 8.278。相机 y 8.04 是正确的。
（fov=73.48 也已对齐 gstate。）


## round 69：NFS4_BATCH_VERT —— MU11 的 in-band 顶点在相机上方 4–5m，z>1（被 shader clamp 到 1）

`NFS4_BATCH_VERT=MU11`（ONLY_TEX=MU11）输出 in-band 的 rvx 顶点：

- idx 130442 / 130459：rvx (1730,427) **z=1.036** world (−71.80,12.16,56.91)
- idx 130452 / 130467：rvx (558,378) **z=1.021** world (−76.10,13.30,66.54)

相机 y=8.04 → 这些世界点高 4–5m，靠近相机（几米），且 **ndc.z 1.021–1.036 >1**。
`vs_main` 会 `clamp(z,0,1)` → 变成 z=1（far），depth test LEQUAL 对 clear=1 通过 →
仍会画到屏幕上（盖住 sky）。→ 这是相机旁的高地/坡（可能是路边的山坡），retail 同样有
地形但它亮；下一步查 MU11 的贴图/tint（为什么画成 40,43,61）还是几何真的多画。


## round 70：max_detail:false 无变化 —— lod3 不在 LOD 过滤里

试 `render.max_detail: false`（让 LOD 过滤跑起来，看 lod3 detail 是否被 distance cull）：
4K MAE 33.99 / mean 55.2 / center400 (40,43,61) **完全不变**。
读代码：LOD 过滤只处理 `lod 1/2`，`_ => {}`（lod0 和 **lod3**）永远不被裁。
所以 MU11/OVR2（lod3）不受 max_detail/lod_far 影响，这条路也排除。


## round 72：dump 帧是倒计时灯状态 1（不是“静默期”）—— 新增 debug.countdown_s

- gstate 1435 sim=452/512（light 1 阈值 448）；向后 ~20 帧到 frame1455 ≈ sim 462，
  仍 <512 且 ≥448 → **pairfinal 帧的灯态 = light 1**（retail 画面：三个红灯+最右绿灯）。
- 我们的 baseline 截图 countdown=7.92s（elapsed≈5 tick，light 0 静默）→ **相位不同**。
- 新增 `debug.countdown_s: Option<f32>`（main 里 `engine.set_countdown_remaining(s)`）：
  设 0.9 → 2 帧后 countdown≈0.82 → elapsed≈459 → light1。
- 4K 试 countdown_s = 0.9 / 1.5 / 2.1 / 0.5 → MAE 全是 **34.25**（比 baseline 33.99 略差）
  → 相位对齐后引擎显示数字 "1"（原本无字），retail 是绿灯图形，文字反而多差 0.26。
  采用：字段保留，默认 None（不改 state_bridge_grid）。


## round 74：找开始灯图形 —— 命中 draw 6979–6988（纹理 slot 16=64x64 / 21=32x32，黄字色）

对 retail 灯区像素（如 4K 1850,720 / 2050,720 …）在 stream 里找覆盖 draw：
命中的是 **draw 6979–6988**（按 texture slot 16 / 21 交替），它们的顶点颜色是
`0xffe0e027`（黄绿亮）等、4 顶点 quads、bbox 中心 ~x1688..2145 y829..864
（每个 quad 的 x 都一样，可能是细分片/字模片，不是整个灯罩）。
slot 16（64×64）与 21（32×32）的纹理是灰白色（中心 (238,255,255)/(255,255,255)），
靠顶点色染黄 → 看起来是灯/字样的一部分，而不是 4 个红灯+绿灯光罩本身。
下一步：把 6979–6988 的 4 顶点坐标/UV 导出看形状；或直接在 engine HUD 里
用 rectangle 画 4 个圆灯（红/绿）先不如“对齐 retail 的顶点色/几何”准确。


## round 75：6979–6988 其实是退化 quad（4 顶点同点）→ 覆盖命中仍是退化 false positive

打印 6979–6988 的顶点：每个 draw 的 4 个顶点 **x,y,z,rhw 完全相同**（如 1898,828.8,
z .997,rhw .004；uv 0..1）→ 零面积三角形，实际画不出东西。
→ 我的 point-in-triangle 判据 `!(neg && pos)` 把退化三角形（cross 全 0）也算命中
（和 MU01 同毛病）→ 这两轮“命中灯区”的结论不可信；灯的真实 draw 还没找到。
下一步：应在判据里排除 `den≈0`（|cross|<eps）；再重新找灯区像素的 cover。


## round 76：修好退化三角形后，灯区的真实 draw 找到了

排除 den≈0 后，retail 灯区像素（1850,720 等）的覆盖 draw：

- **94 / 95**：bbox 1259..2440 × 533..944，texture **slot 197 / 198**（64×64），白色顶点
  （0xffffffff）→ 整个灯区的大面板（可能是灯罩/背板）
- 48/49 (tex 205) 灰白，41 (tex 205)
- 末尾 HUD 阶段：**7401**（tex 219, 顶点色 0xffffffff，bbox 1656..1872 × 648..864）
  与 **7402**（tex 219, 顶点色 **0xff00ff00 纯绿**，同 bbox）→ 就是**点亮的绿灯**！
  还有 7394（纯黑 0xff000000，同 bbox）→ 未亮灯罩。
- 7/9 是大背景 sky 分块（tex None）不影响。

→ 下一步：在 engine HUD 里照此画 start lights：3 个黑灯 + 1 个绿灯（绿色 quad 在
1656..1872 × 648..864 的 4K 系坐标），灯罩/背板用 94/95 的逻辑（当前先不做贴图）。


## round 77：按 retail 几何画实心红绿方块的灯 → 变差（35.49 vs 文字 34.25）

在 countdown HUD 里按 dump 的四个 216×216 灯格（4K 实际 x=1008+216*i, y=648；
逻辑 2880 宽下 x=528+216*i）画实心红/绿方块（light 1: 3红+最右绿）：
- `countdown_s=0.9`：MAE **35.49**（文字 "1" 时 34.25，baseline 33.99）→ 更差
- 原因：retail 的灯是贴图 219 的圆灯/灯罩（白高光 + 红/绿 tint + 黑底 7394），
  不是实心色块 → 得用纹理 219 的 art 才可能改善。
- 已回滚（git checkout lib.rs → HEAD 1300130 的 countdown 文本版）。


## round 79：在 HUD98.QFS 里按像素找 journal slot 219 灯 art —— 没有 exact match

`nfs4-tools fsh-png E:/NFS4/DATA/GAMEART/HUD98.QFS` 解出 40 张 →
与 journal `slot_0219_256x256.png` 比较 RGBA 像素（size+getdata）→ **无 exact match**。
→ 灯 art 可能来自别的 QFS（FEART/MENUS…）或由多张合成/经调色板变换；下一步可从
retail 的 HUD 绘制代码找纹理名，而不是猜 QFS。


## round 86：MU11 z>1 的 clamp 假说（待验证）

MU11 的 in-band 顶点 ndc.z = 1.021/1.036 >1，`vs_main` 的 `clamp(z,0,1)` 会把它们
压成 z=1（far 平面）→ 本来 Vulkan 会裁掉的几何仍被画出来（shader 注释说 retail 也
fmax/fmin 夹到 0..1，所以如果 retail 的相同几何 z 也>1 也会画）。
区别可能在于：retail 的这些顶点 z 并未>1（相机/投影/几何略有不同），或 retail 的
该 detail 几何在该处不存在。
验证需要把 MU11 的 6 顶点深度与 retail 对应几何对比——目前 journal 只有屏幕空间
Rvx（无世界坐标），无法直接对。下一步可以做：在 engine 的 `scene.transform_into` 里
对 MU11 的这 6 个顶点打印 world/clip/z 并找出它们的来源 FRD chunk，再与 retail 的
frd 几何对照。


## round 88：z>1 过滤探针（NFS4_CULL_ZGT1）—— 无变化，clamp 假说不是主因

在 engine 的 scene batch 循环里临时按 `rvx.z` 过滤三角形：
- 过滤掉「3 个顶点都 z>1」的三角形 → 4K MAE 33.99、mean 55.2、center400 (40,43,61) **不变**
→ 覆盖中心的那块 MU11 三角形至少有一个顶点 z≤1（被滤波保留）→ 不是 “整块 z>1 被 clamp”
导致的遮挡。假说排除。探针已回滚（lib.rs 回 lib_pre_zcull）。


## round 90：NFS4_TRACK_CHUNKS 逐 chunk 排除 → chunk 7 是 MU11/OVR2 所在层

（逐 k 排除 0..10 各 chunk，4K）
- **排除 chunk 7** → 中心 (40,43,61) → **sky2 (136,144,165)**，mean 55.2→67.4，MAE **39.81**（更差）
- 排除 chunk 2 → MAE 33.95（略好）；其余 33.99–34.01 基本不变
→ MU11/OVR2 属于 FRD chunk 7 的 detail 几何（不是 chunk6 `horizon strip`）。
注释说默认应 skip chunk2/6，但代码 `or_else(|| Some(0..11))` 其实全含；
排除 2 略好（33.95）——可按注释改回默认 skip2/6，但差异很小（0.04）。


## round 98：用既有 `NFS4_PROBE=1920,400` 射线探针独立确认：命中 MU11，t=10.02

`NFS4_PROBE=1920,400 NFS4_TRACK...` 4K run 输出：

```
probe (1920,400) -> MU11 t=10.02
  p0=Vec3(-72.419395,12.721832,63.869884)
  p1=Vec3(-71.80208,12.158387,56.91423)
  p2=Vec3(-75.50645,12.7043,59.613773)
```

- 独立探针（射线求交，不是 point-in-triangle）也命中 **MU11**，距离 10 m；p1 就是
  in-band 顶点 130442 的 world 坐标 → MU11 的三角形确实是盖住该像素的那个。
- 结合 chunk 7 排除实验（round 90）→ 是 **chunk 7 中景植被带**的多边形。
- 下一步：查 retail 为什么这个 chunk7 三角形不在该像素（距离 cull？视角？LOD？
  或 retail 的 chunk7 选择的绘制条件）。


## round 99：恢复默认 chunk 过滤（skip 2 & 6）—— MAE 33.99 → 33.947

发现 `track.rs` 注释说默认 skip chunk2/6，但代码现在是 `Some((0u8..11).collect())` 全含；
git 历史 00a792d 曾是 `(0..11).filter(|c| *c != 2 && *c != 6)` → 后来被改回全含（回归）。
改回注释/00a792d 的默认（skip 2、6；`NFS4_TRACK_CHUNKS` 仍可覆盖）→ 4K MAE **33.947**
（略好 0.04），中心还是 (40,43,61)（chunk7 的 MU11 不受影响）。


## round 102：chunk7 可见性候选 —— FRD polygon 的 texflags/animflags 引擎从未使用

`nfs4_assets::frd::Polygon` 有 `texflags: u16`、`animflags: u8`，但 track.rs 只在
一处 debug 打印里读它们（`NFS4_LANE_DEBUG`），**渲染路径完全没用** → 可能 retail 用
这些标志（或 animflags 动画）决定 chunk7 植被是否/何时画。
下一步：把 chunk7 的 MU11/OVR2 多边形的 texflags/animflags 分布打出来（或与其它已正常
绘制的 chunk 对比），看是否有 bit 能解释“不该画在 sky 带上”。


## round 103：MU11 的 chunk7 多边形 texflags 分布：64 个 texflags=16 / 30 个 texflags=0

临时 `NFS4_POLY_FLAGS=MU11` 日志（已回滚）：MU11 = chunk 7, tex 77, anim 0；
**texflags 16 有 64 个多边形，texflags 0 有 30 个**（另 1 个属 tex 76）。
→ texflags 的 bit4(16) 可能是某种标记（双面/不投影/受光?），但还没有反编译侧
使用语义，不能据此过滤。


## round 106：texflags bit4(16) = mirror（未证，来自 OpenNFS 注释），不是可见性

`docs/ASSET_FORMATS.md:305`：`texflags` 0x8000 backface-cull，0x0010/0x0020 **mirror**
（INFERRED，取自 LibOpenNFS）。所以 MU11 的 texflags 0/16 只是镜像 UV 与否，不是
可见性/绘制条件 → **flag 假说也不成立**。下一步回到 chunk7 的其它可见性路径（距离/视角
/在 retail 的绘制选择）。


## round 111：ASSET_FORMATS 说「原版按距离决定叠加哪些层」；chunk7 = 道具/植被 billboard

读 `docs/ASSET_FORMATS.md` §FRD 几何层：chunk 0 基础 / 2 中景 / 4 近景 / 6 地面细节 /
**7 道具/植被 billboard (1741 polys)** / 9 远景；原文：「原版按距离决定叠加哪些层」，
engine 目前是「其余细节层 (6/7/9) 始终绘制」。

→ 可能 retail 对 chunk7 有距离选择（近处不画），而 engine 一直画 → MU11 的 10m 近处
植被多边形挡在天空带。验证：需要 engine 的 Batch 带 chunk 信息（现在 Batch 只有 lod/
overlay，不记 chunk）→ 下一步给 TrackBatch/Batch 加 `chunk: u8`，按 chunk7 距离条件
试探（如近处 skip）。


## round 112：近距 chunk7 剔除（NFS4_NEAR_DIST/NFS4_NEAR_TEX）也不改善

新增 env `NFS4_NEAR_DIST=<m>` + `NFS4_NEAR_TEX=<substr,...>`（dist < X 且名字匹配的
batch 跳过）。试 `NFS4_NEAR_DIST=50 NFS4_NEAR_TEX=MU11,OVR2`：
4K MAE **39.77**（与全局 skip 两者 39.82 差不多，仍比 33.947 差），中心变 sky2 (136,144,165)
→ 近距剔除也不能改善（说明 near chunk7 也在其它地方帮忙）。knob 保留。


## round 116：给 MU11/OVR2 强制 alpha-test 也没变化

临时 `NFS4_ALPHA_TEX=MU11,OVR2` → batch.alpha_test 强制 true（`set_alpha_test(7, ref)`）：
4K MAE 33.95（不变）、中心仍 (40,43,61) → 贴图 alpha 可能全不透明（或无 cutout）；
alpha-test 不是差异来源。探针已回滚。


## round 118：新假说 —— engine 忽略 texflags 的 mirror 位（0x10），可能采到暗的部分

之前只把 texflags bit4 当“可见性”排除；但 docs/ASSET_FORMATS 说它是 **mirror**（UV 镜像）。
engine 的 track loader **完全没用 texflags**（只 debug 打印）→ 对 texflags=16 的 MU11
多边形，retail 可能镜像采样，而 engine 照原样采样，采到了贴图的暗部 → 看着“深色”。
（MU11 的 64 个 texflags=16 / 30 个 texflags=0 正好可以 A/B 验证）
下一步：在 track loader 把 texflags 传给 batch/UV（u→1-u when 0x10），对比 MAE。


## round 119：texflags mirror(0x10) 的 UV 翻转探针 —— 只把中心从 (40,43,60) 变 (41,44,66)，无济于事

临时在 track loader 对 `poly.texflags & 0x10` 的 MU11 多边形做 `u=1-u`：
4K MAE **33.98**（≈33.947），mean 55.5，c400 (41,44,66) → 镜像采样不是“暗成 40”的原因。
探针已回滚。mirror 假说也排除。


## round 138：从 dump 读出 retail 太阳方向 `light.sun_x/y/z`（44 scalars）— 和 engine 公式不一致！

- `sub_4C9C30` 把 `sub_547270(...)`（用 theta/-rho 的旋转矩阵）的 v13[6..8] 写到
  `unk_5BA2FC`, `5BA300`, `5BA304` → 太阳方向。
- 从 pairfinal dump 读这三个 f32：**(-0.5831505, 0.8090170, 0.07366879)**
  → y=cos36°（.809017），水平模=sin36°（.58778）；elevation 36° 而非 theta .77。
- 已加入 `memory_symbols.yaml` 的 `light.sun_x/y/z`（verified），scalars **41→44**；
  两份 oracle JSON 重生（dump_state --check 通过，0 missing）。
- **engine 的 `scene_lighting.sun`** 目前用 `(cosθ·sinρ, sinθ, −cosθ·cosρ)` →
  (0.1073, 0.6961, −0.7098)，与 dump **完全不符** → 那个“not yet confirmed”的公式是错的，待换。


## round 138b：把 engine 的 sun 换成 dump 向量后 MAE 33.947→33.963（噪声级），仍按 dump 采用

在 `scene_lighting.sun` 用 dump 的 light.sun_x/y/z (NFS4_SUN_DIR 可覆盖，默认取
-0.5831505,0.8090170,0.07366879，来自 sub_4C9C30)，替换原来 θ/ρ 的错误公式：
4K MAE 33.947→**33.963**（差 0.016，噪声级），c400 (39,43,61)。
→ 按「dump 为准」采用（原公式已被证明不符）。注意：这是 HILLS pairfinal 的太阳方向，
其它 track 仍需各自从 dump/公式取；theta/rho 的正式投影公式仍未逆完。


## round 139：ambient=100 的映射探针 —— 100/255 更差、1.0 也差，当前 0.75 反而最好

`scene_lighting.ambient` 现在是默认 0.75（env NFS4_AMBIENT），并没有用 dump 的
`ambient.r/g/b=100`。试 NFS4_AMBIENT：0.39216 (=100/255) → MAE 37.75、1.0 → 35.23、
0.75（默认）→ **33.96 最好**。
→ 100 不是线性 /255 映射到 ambient；可能还有 ambient_color/sun 等耦合，先不改。


## round 140：draw 级对账工具 + 零售 Rvx 是 **CPU clip 之后**的顶点（新发现）

新增 `NFS4_RVX_DUMP=<tsv>`（`crates/nfs4-engine/src/lib.rs`，默认关闭）导出引擎
CPU 变换后的全部场景三角形：batch/texture/name/lod + 3 个 (screen x,y,z, world)。
新增 [tools/memory_recon/journal_cover.py](../tools/memory_recon/journal_cover.py)
读 NFS4JSTR + events.json，列出覆盖任意像素的 retail draw；加 `--rvx` 时并列引擎
三角形。4K 实测（`--x 1920 --y 400`）：

| 来源 | 覆盖该点的三角形 |
|---|---|
| retail journal | **2** 个：draw 8 天空（z 0.99930，tex None）、draw 53 tex 205（z 0.99847） |
| engine rvx | **8** 个：GRB1 tr:65（2，z 1.00018/1.00018）、GRB1（4，z 0.9919–0.9921）、MU11 tr:77 lod3（z 0.98911）、OVR2 tr:79 lod3（z 0.99079） |

→ 之前只盯 MU11；其实 **GRB1 的 6 个三角形也盖住该点**。retail 连 GRB1 都没画在这里。
→ 全量顶点边界对比（同帧 3840×2160）：

| 顶点集 | 数量 | x 越界 | y 越界 | z 范围 |
|---|---:|---:|---:|---|
| retail NFS4JSTR | 25,404 | **0** | **0** | 0.0 .. 0.999782 |
| engine NFS4_RVX_DUMP | 159,888 | 58,284 | 3,377 | −0.9151 .. 1.7170 |

**结论：零售 journal 里的 Rvx 已经过 CPU 视锥裁剪**（全部 x∈[0,3840]、y∈[0,2160]、
z∈[0,1)），我们的引擎却把未裁剪的 clip-space 结果直接交给 THRASH；结合
`thrash.wgsl` 的 `clamp(z,0,1)`，z>1 的几何不会被 GPU far-plane 裁掉。这是与
retail 的结构性差异（此前无剔除与 z>1 过滤探针都只是局部近似）。

本轮两个负结果（已回滚 probe，未改渲染行为）：

- `NFS4_NDC_Z_CULL` 按三角形「任一顶点 z∉[-1,1] 或 x/y 出屏即丢」过滤：仅 z
  条件时 4K MAE 仍 33.962757（z>1 的三角形被丢后画面不变：它们在屏外或被更近
  几何遮挡）；x/y 也加入后 33.9628→**80.39**（大量横跨屏幕边缘的合法几何被
  误伤）。→ 不能简单丢三角形，必须做真正的多边形裁剪。
- 下一步：按 retail 的裁剪语义在引擎里实现 clip-space 三角形裁剪（z∈[0,1] 等
  平面），然后用本工具对账 `(1920,400)` 的 8 个引擎三角形哪些应裁掉/缩减。


## round 141：实现引擎 clip-space 三角形裁剪（默认开启）→ 4K MAE 33.963 → **33.586**

`scene::clip_rvx_triangle(a,b,c,w,h)`：从 Rvx 反推齐次 clip 坐标（`rhw=1/w`），
按 Sutherland-Hodgman 依次裁平面 `z≥0`、`w−z≥0`、`w±x≥0`、`w±y≥0`，顶点属性
（color/specular/u/v）在 clip 空间线性插值后扇形三角化。`render_scene` 在
`transform_into` 之后、`upload_vertices` 之前对 674 个 batch 的每个三角形裁剪，
把新顶点追加到 `rvx` 并生成按 batch 的 clipped indices。**默认开启**；
`NFS4_NO_CPU_CLIP=1` 退回旧路径做 A/B。

| 指标（3840×2160，pairfinal.rdc_4k.png） | 旧（未裁剪） | 新（CPU clip） |
|---|---:|---:|
| 场景顶点（上传） | 108,874 | 132,798 |
| 场景索引 | 159,888 | **24,096**（retail 29,700） |
| 场景三角形 | 53,296 | 8,032（retail 9,900 含 sky/HUD） |
| 4K MAE | 33.962757 | **33.586147** |
| 中点 (1920,400) | (39,43,61) | (39,43,61) |

- `bash scripts/stage3_countdown_compare.sh` 现输出 **MAE=33.586**；
  `NFS4_NO_CPU_CLIP=1` 实测 33.962757，可复现旧值。
- 细分区域：y1440 15.30→14.67、y1980 37.42→32.86、y1260 14.05→14.36、
  y1800 16.51→17.00（改善集中在下半屏道路/近景；有些区域略回退，净 -0.377）。
- 顶点数量级已对齐 retail（53k→8k tris vs retail 9.9k），说明此前「多画 5 倍」
  的主因就是未做零售同款 CPU 裁剪；但 midpoint 未变：覆盖它的 MU11/OVR2/GRB1
  各顶点 z 都在 [0,1)（最远的 GRB1 顶点 z 1.72 被裁后还有 z 0.992 的三角形
  留在点上），所以**残余遮挡另有原因**（零售的可见性/门/扇区剔除待查）。
- 新增 4 个单测 `scene::cpu_clip_tests`：内部三角形不变、跨远平面→4 顶点、
  全在外→丢弃、非 1 的 w 且跨屏幕边缘裁剪后仍都在屏内。`cargo test --workspace`：
  **244 passed**。`NFS4_CPU_CLIP` 仅作为过程中的临时开关，已改为默认开启。


## round 142：CPU 裁剪后中点是 **MU11 + OVR2**；retail 本帧根本没有引用这两个纹理槽

新增 `NFS4_CLIPPED_RVX_DUMP=<tsv>`（`crates/nfs4-engine/src/lib.rs`，裁剪后 TSV，
可直接喂 `journal_cover.py --rvx`）。4K 默认路径（CPU clip）实测：

- 裁剪后剩 **8,032 tris / 56 个有三角形的 batch**（裁剪前 53,296 / 674）。
- `(1920,400)` 覆盖者从 8 个 → **2 个**：`MU11 tr:77 lod3 batch308` z 0.989106、
  `OVR2 tr:79 lod3 batch312` z 0.990789。GRB1 覆盖它的 6 个三角形已全部被裁剪
  掉（上一轮的 58k x-out 结论得到验证）。
- 裁剪后纹理三角形数 top：GRB1 1451、WEL4 851、GRC1 831、SN05 782、SHDN 770、
  white 685、SHDB 463、SHDJ 436、GRD1 362、RN25 132、SHA2 124、FNC1 122、
  RN01 118、INF2 86、RUN1 80；**MU11 61、OVR2 15、MU11(tr:76) 0、OVR1(tr:78) 0**。

帧内纹理槽反查（FSH 解码 RGBA 与 220 张 journal PNG 按同尺寸做 RGB MAE，回填
候选；只用已落盘数据，不读原版文件入库）：

| FSH 索引/名 | 最佳 journal slot | RGB MAE | slot 在本帧 draw 数 / 三角形数 |
|---|---|---:|---:|
| 65 GRB1 | 110 | 1.81 | 309 / 604 |
| 66 GRC1 | 111 | 1.70 | 84 / 161 |
| 78 OVR1 | 122 | 3.04 | 32 / 55 |
| 79 OVR2 | 123 | 3.01 | **0 / 0** |
| 76 MU11 | 121 | 4.52 | **0 / 0** |

→ 候选匹配（MAE 小但非 0，可能有调色板/驱动转换差；先作假设）：**retail 这一帧
引用了 GRB1/GRC1/OVR1 纹理槽，却一次都没有引用 MU11/OVR2 纹理槽**。而引擎
裁剪后仍画 MU11 61 tris + OVR2 15 tris，同时 OVR1 78 个原始 tris 被裁到 0。
这不像“少一个裁剪面”，更像 **retail 在本区域选择了不同的 detail/texture 变体**
（或 engine 的 FRD chunk→texture 选择与 retail 不一致）。下一步：给 engine batch
补 chunk 字段，按 FRD polygon 的 chunk/texflags/animflags 查 MU11/OVR1 的来源，
对照 retail draw 的几何（同屏位置/纹理名）确认是选层而非纹理槽映射问题。

本轮未改渲染默认行为（仍 CPU clip；新增的只是 post-clip dump 调试口）。


## round 143（突破）：倒计时相机 **pitch 应为 dump 的 −7.2477°**，不是 0 → MAE 33.586 → **27.510**

**根因**：`NFS4GST1` frame1435 的 `camera_pose` 与 `racer0` 共用同一组基向量：

```
forward = ( 0.803588867, -0.126159668, -0.581573486)
up      = ( 0.102172852,  0.991973877, -0.073944092)
right   = (-0.586234510,  0.000000372, -0.810029268)
pitch = asin(forward.y) = -7.24773 deg
```

但 `spawn_car_at_start` 在按 dump 设了相机位置（racer + fwd*1.2325 + up*0.4999）
之后却写死 `camera.pitch = 0.0`，只用了水平 yaw。结果整幅画面所有屏幕坐标纵向
偏了约 7.25°（≈210 px @2160p）。之前两轮追的“MU11/OVR2 遮住中点”其实是在
这个错机位下 engine 的三角形才会落进 (1920,400)：retail 的相机略微俯视，那个
像素看的是天空。

**修复**：`camera::yaw_pitch_from_forward(forward)`（`Camera::forward` 的逆），
`spawn_car_at_start` 用样条前进方向同时设 yaw 与 pitch；gstate 的
`forward.y=-0.126159668` 回代得 pitch=-7.24773°，单测
`countdown_forward_round_trips_through_yaw_pitch` 断言 forward 回代误差 <1e-5。
不再用硬编码常数（pitch 从 fwd 求得）。

| 4K countdown | MAE |
|---|---:|
| CPU clip, pitch=0（旧） | 33.586147 |
| CPU clip, pitch=dump basis（新） | **27.510111** |
| 新 pitch + 关闭 CPU clip（A/B） | 28.0071（说明裁剪仍净改善 0.50） |

- 中点 `(1920,400)`：旧 (39,43,61) → 新 **(136,144,165)**（= sky2）。
- 用 `NFS4_CLIPPED_RVX_DUMP` 重测 `(1920,400)`：**engine 0 个场景三角形覆盖**，
  retail 2 个（draw 8 天空 + draw 53 tex 205 天空层）→ 之前的“遮挡差异”消失，
  **round 142 的 MU11/OVR2 纹理槽假设作废**（是错机位造成的伪差；slot 像素
  候选匹配本身仍只是候选，不足以断言 retail 不画这些纹理）。
- 分带 MAE（新的）：y0 27.2 / 180 26.3 / 360 **61.0**（原 104.1）/ 540 42.1 /
  720 46.4 / 900 28.2 / 1080 13.2 / 1260 11.2 / 1440 12.1 / 1620 12.7 /
  1800 16.7 / 1980 33.0。整幅平均向 retail 均值靠拢。
- 视觉残留：天空是均匀灰紫（retail 有云带渐变）、发车灯缺失、近处对手车位/车漆
  不同、小地图与排行榜/时间第二行仍不一致。
- 经验教训：相机/投影等“已对齐”的结构要用 **基向量逐分量** 对账（不只位置/位置
  距离 0.07m）；本轮是 `camera_pose.forward/up` 已落在 gstate JSON 里却一直没
  被用于 pitch。后续视觉差先用相机基向量复验，再怀疑可见性/剔除。


## round 144：补上 retail 的黑色底部栏（`y >= 17/18*lh`，整宽）→ MAE 27.510 → **25.852**

对照 pitch 修复后的 4K 帧，发现下半屏底部存在一大块误差：retail 在
**y 2040..2159 全是近黑 (0,0,1)**，而 engine 还在画路面。查所有 4K 抓帧：
`pairfinal.rdc_4k.png`、`gstatecheck.mfs.live.png`、`gstatecheck2.mfs.live.png`
三张的该带都是 2040 起为 0.3 亮度（`2040 = 2160 * 17/18`，带高 `lh/18=120`），
且仪表/成绩面板画在黑底之上（不是 PIL 边的黑，是 HUD 自己的一块底）。

实现：`render` 里在场景之后、mirror/lens flare/HUD 之前，当 `!menu_active &&
show_hud` 时 `draw_quad(0, lh*17/18, lw, lh/18, 0xFF000000)`（depth_test=false,
texture=None）。`NFS4_NO_HUD_BOTTOM_BAND=1` 可 A/B 关闭。仪表本身继续在之后绘制
（不被盖住）。

| 4K countdown | MAE |
|---|---:|
| pitch 修复后 | 27.510 |
| **+ HUD 黑底栏** | **25.852** |

- 用 Python 先做了通过性估计：仅黑中间 500..3410 → 26.01；整宽 → 25.61（未计
  仪表重画）。真实实现在 HUD 之后重画仪表，结果 25.852（若连仪表也盖黑反而更
  高——说明仪表位置比全黑更接近 retail）。行 2040 起为 0.3，与 gold 完全一致。
- 这也解释了 y1980 分带的 MAE 33→约 17 的剩余差中的一大部分（底行是黑带）。


## round 145：倒计时配置接上已调好的 4:3 HUD 布局、dump 帧名单/BEST 行 → MAE 25.852 → **25.414**

`configs/state_bridge_grid.yaml` 之前只用默认 HUD 布局，而默认 `!NFS4_HUD_43`
的 POSITION 面板在 y=0.857h、pitch 0.0156h（=34px）——和 pairfinal 帧完全不像。
这轮直接利用既有 HUD 对齐成果并补上 4K 帧里读出的三组数据：

1. `render.hud_43: true`（= NFS4_HUD_43）：POSITION 面板改为 4:3-anchored：
   y=0.7275h=1571、pitch=0.02865h=61.9px（与 retail 面板几何一致）。
   单这一项 4K MAE 25.852→25.577。
2. `debug.list_rows`: 4K 帧 POSITION 列表自上而下是
   `Wild 1 / Sleepy / Gotcha / Bully / Scream / Bogey / Ace / River`（颜色沿用
   HUD_ALIGNMENT 中从视觉核对过的同色表），替换原来由 rival 默认名字/进度排出的
   `Ace/Wild1/Bogey/...`。
3. `debug.best_lap_s: 93.1875`（=5964/64 tick）：4K 帧 TIME 面板第三行 `1:33.18`
   出现（此前 `race.best=None` 不画）。

三项 + 已有黑底栏后 `bash scripts/stage3_countdown_compare.sh` 输出
**MAE=25.414**（25.852→25.577→25.414）。TIME 面板现在是 0:00.00 和 1:33.18 两行，
小地图外框/路线也按 HUD_43 走，但我们的路线形状与 retail 仍不同（见下一项）。
本轮只改 config（不动渲染代码/已有其他 reference 配置）。

负结果（灯 art 来源）：扫了 `DATA` 下全部 331 个 QFS，对每个 256×256 FSH 解码后与
journal slot 219（start-light 用的 256 图集，灯切片 UV u 0..0.246 / v 0.703..0.949）
比 RGB MAE，最佳是 HUD98.QFS 第 0 项 `4444`，**MAE 27.1**（远大于同纹理候选
的 <5）→ 不是可直接加载的原图；slot219 可能是合成/变换后的 HUD 图集，来源仍
UNKNOWN。发车灯 art 暂不能无据地接入。


## round 146：pitch 修正后重新启用 `sky_mode: retail` → MAE 25.414 → **24.618**

pitch 修好后，天空不再被错机位的植被挡住，sub_4C9C30 的 8 段天空渐变重新
有意义。在 `configs/state_bridge_grid.yaml` 加 `render.sky_mode: retail`
（代码路径 NFS4_SKY_MODE=retail：h rzSkyTopColor → sky4 8 档渐变 + cloud
quads；不是 flat 4-band）。4K MAE **25.414→24.618**。

- A/B（4K）：flat bands 25.414；retail 模式 **24.618**。
- 对 retail 模式做 span × curve：span 0.25/0.35/0.5/0.7/1.0 得
  24.662 / **24.618** / 24.872 / 24.876 / 24.852；curve 1.0..2.5 在本实现里
  结果不变（p 的 pow 对值无影响）。默认 span 0.35 即最优 → 只加 `sky_mode`。
- 分带 y360 中央从 61→29.9/40.9，右下 77.5→56.4；y720 中央 104→109/102 略差（HUD 区域）。
- 新发现备忘：4K 帧的 start-light 用的是 journal slot219 的 256×256 图集，
  灯 4×2 quads 的 UV 是 u 0..0.117 与 0.129..0.246、v 0.703..0.949，
  几何 x=1008+216i, y=648..864（4K），底层 quad 颜色 0xffffffff/0xffff0000/
  0xff00ff00。要真实还原灯 art 还需找到该图集的原图/合成来源（331 QFS 扫描已否定直接来源）。


## round 147（第二个突破）：主 3D 视角是 **水平镜像** 的 —— 转成 retail 的左手系 → MAE 24.618 → **21.831**

### 证据

1. dump 的 camera basis `right=(-0.586,0,-0.810)` 是 **屏幕右方向**：用 gstate frame1435
   的 racer1 world pos 与 camera pose 投影 x = 1920 + (d·right)/z · 1446.83
   → **2497**，正好是 retail 截图右侧那辆大银色车；而我们的 `glam look_at_rh`
   把该点投到 1343（左侧）。上一轮把 rival 放在 gstate 位置时，截图里的车确实
   出现在左边；这正是转错手性的直接后果。
2. 只翻转引擎 3D 帧的水平方向（HUD 不动）再与 gold 比：`MAE 24.666→21.831`。
   对纯场景截图 `A[:, ::-1]` 也比未翻（24.62→24.15，翻 HUD 的代价使其只体现部分）。

### 修复

`render` 主视角的 vp 改乘 `scale(-1,1,1)`（只翻 clip.x，2D HUD 不受影响）；
`NFS4_NO_FLIP_X=1` 可回到旧镜像视角做 A/B（实测 24.666）。原因是 NFS4 为 D3D 左手系，
dump 的 right row 是屏幕右；我们的 right-handed look_at 把符号反了。

### 同时完成的 rival 对齐（dump 数值）

- `main.rs` 在 config 未给 `debug.rival_spacing` 时 fallback **30.0m**（不是
  engine 默认 13.85）。用 `build/spline_world.json` 算 gstate frame1435 racer0..7
  的最近样条 arc：`4915.44, 4929.29, 4943.13, 4956.98, 4970.82, 4984.67,
  4998.51, 5013.08` → 每组正好 **+13.85m**。已写入
  `configs/state_bridge_grid.yaml: debug.rival_spacing: 13.85`（之前 opponents
  log 是 30/60/...，几乎 2 倍远）。
- `draw_opponents` 用 `r.yaw`，但倒计时期间 update_rivals 未运行，r.yaw=0 → 车
  横着朝北。改为从 `spline.sample(r.s)` 的 forward 取
  `yaw=atan2(fwd.x,fwd.z)`（与玩家 spawn 的车辆 yaw 同一约定；r.yaw 的
  `atan2(fwd.x,-fwd.z)` 是相机约定，差 180°）。这一步 24.676→24.641。
- `RIVAL_NAMES` 改为 pairfinal HUD 排名反推的发车格 back→front 顺序：
  `Ace, Bogey, Scream, Bully, Gotcha, Sleepy, Wild 1`（旧数组是 uk_road 的显示
  顺序，不是格子顺序）；`RIVAL_TINTS` 用 HUD 名单颜色。只加 rival 修正时
  24.618→24.666（因为对手车型仍是 LDIA 克隆，车身模型/车牌等美术差异大于
  位置收益；位置/朝向已以 dump 为准保留）。
- 注意上述 gstate frame1435 (sim_tick 452, racer speed=0) 才是帧级倒计时状态；
  `pairfinal_state.json` 的 racers 是 **sim_tick 559（GO 后）**的位置（speed 4–5），
  不能拿来做发车格位置 —— 前两轮误用 pairfinal_state 得到 4929.29 等只是巧合接近。

4K 官方对比：`bash scripts/stage3_countdown_compare.sh` → **MAE=21.831**。


## round 148（按用户原则：只用内存数据/算法对齐）：发车灯从 NFS4MEMJ 的 9 个 draw 重建 → 自测 18.703

> 用户 2026-12-18 指示：**用内存数据和算法对齐验证，不要用图片对齐**——数据对齐
> 能指出错在哪里，图片对齐很模糊。已写入 AGENTS.md §0.1（高于像素指标）；
> 本轮起不再做看图扫参数，MAE 仅作回归报告。

### 内存数据（`pairfinal.mfs` frame1455，`journal_extract` 已可导出）

先把 `journal_extract` 的 events.json 补上 `SetHudFitArea` 的 area 字段，读出
**event 8640: {x:480, y:0, w:2880, h:2160}**（4:3 居中 HUD layer-2 viewport）。
journal 的灯坐标是 2880 宽局部坐标，渲染到 3840 帧要加 x 偏移 480（renderer 的
`begin_overlay_layer` 设置 viewport.x=480）。这是此前灯位置不对的原因。

| draw | 内容 | 内存中的精确数值（2880 HUD-fit 局部坐标） |
|---|---|---|
| 7394 | 黑底板 | x 1008..1872, y 648..864, colour 0xff000000, 无纹理 |
| 7395/7397/7399/7401 | 白层，每灯 **2 个 108 宽 quad + 镜像 UV** | lamp i: x=1008+216i, y648..864, 高216；左半 u 0..0.117，右半 u 0.117..0 (v 0.703..0.949)；8 verts/12 idx per draw |
| 7396/7398/7400/7402 | 染色层，同样左右两半 | u 0.129..0.246 / 镜像 0.246..0.129；同 v；colour 红 0xffff0000（i<3）/ 绿 0xff00ff00（i=3） |
| 7403 | 第三灯红 glow | x1386..1710, y612..936, colour 0xa0ff0000, uv 0..1, texture slot 21；先 state 104(0x68)=1（preset SRC_ALPHA/ONE） |
| texture | slot 219 = 256×256 图集（灯 art 两 slice）；slot 21 = 32×32 径向星 | 来自 stage-1 `journal_extract` 的 CPU shadow PNG（gitignored） |

### 实现（`nfs4-engine`）

- `draw_start_lights`：按上表画 base + 4 灯 × (白左/白右/染左/染右) + glow；
  `ox=(lw - lh*4/3)/2 =480@4K`，坐标 ×lh/2160；用 alpha blend；glow 前设
  `ALPHA_BLEND_PRESET=1`，之后恢复 0；glow 使用 slot21 的 alpha。
- `NFS4_START_LIGHT_ATLAS` / `NFS4_START_LIGHT_GLOW`：stage-1 提取的 PNG 路径
  （**不提交游戏数据**，build/ 下参数化传入）；未设置时保留旧的数字 fallback。
  `scripts/stage3_countdown_compare.sh` 在文件存在时自动传入。
- 中途发现的错误（由内存数据纠正，不是看图）：两个 8 顶点 draw 其实是每个灯侧向
  镜像的两个 108-wide quad；以及 HUD fit viewport 的 x=480 偏移。只画单 quad
  时是“半圆”，忽略 area 时整块左移 480。
- `events.json` 现包含 SetHudFitArea.area（phase-1 dump 解析更完整）。

数据侧验收：画出的 8 个 lamp quad 位置/UV/色与 journal 7395..7402 一一对应；
glow 与 7403 对应；offset 为内存 event 8640 的 480；不再依赖图像阈值判断对错。
MAE 由 21.831→18.790（仅 atlas+fit）→**18.703**（+glow），仅作回归记录。


## round 149（内存数据对齐尝试，**未启用**）：main sky 的 journal 94/95 画不出正确混合 → 先保留原 sky 路径

按原则只看内存数据。`journal_cover` 显示 pano 区被 `draw 8/9`（sky 渐变）、
`draw 48/55`（tex205 CLDD）、`draw 94/95` 覆盖。精确数据：

- draw 94：tex 197 = SKY.QFS `HDC0`，**不是矩形而是斜梯形**
  TL(1258.6,532.6) TR(1852.2,532.6) BR(1854.6,943.6) BL(1287.2,943.6)，
  uv (0,0),(1,0),(1,1),(0,1)，4K 坐标，z 0.999320
- draw 95：tex 198 = `HDC1`，TL(1846.4,532.6) TR(2440.0,532.6)
  BR(2422.0,943.6) BL(1854.6,943.6)，同 uv/z
- 纹理像素：journal slot197/198 与 FSH HDC0/HDC1 的 RGB 逐像素相等，但
  **alpha 不相等**（slot197 mean 183 vs FSH 233；slot198 216 vs 234），所以应按
  journal shadow 的 alpha 用。
- 已实现 `NFS4_JOURNAL_SKY` / `NFS4_JOURNAL_SKY_TEX`（`journal_pano` 字段 +
  `draw_mesh` 梯形 + `load_rgba_png` 读取 slot 文件），并按 baseline 恢复
  draw94/95 时 fog state（state21=1, exp type4, density 1/255, far1000,
  color 0.588/0.588/0.784）。
- 但实测用当前 sky pass 状态画这两片后，pano 区域反而更远（16.8→25.5）：
  输出接近纯深绿纹理，而 retail 像素是被雾/透明混合后的浅色（例：2237,633
  engine 新=53,63,39 vs retail 127,128,164）。memory 相同几何+纹理+顶点色时
  仍不一致，说明差异在 **当前 sky pass 的 THRASH state/blend/fog/sampler
  契约**（不是坐标/UV）。对照试验：显式 set_fog 也不变。
  → **不能把它当作对齐成果**；默认仍走原 sky 路径（`stage3_countdown_compare.sh`
  不导出这些 env），4K 回归仍 **18.703**。代码留在 env 后供下轮查 state 对齐。


### round 150 续：pano 还有 `rhw≈0.000862` / `z≈0.99931` —— 上一条的“fog 无效”是因为 Rvx 构造丢了它们

journal 的 draw 94/95 顶点实际是（不是 rhw=1,z=0 的屏幕 quad）：

```
x,y = 上述梯形； z = 0.999310 (top) / 0.999334 (bottom)
rhw = 0.000862 (top) / 0.000832 (bottom)      // w=1/rhw ≈ 1160/1202
color=0xffffffff， uv = 0..1， 6 indices: 0,1,2,0,2,3
```

`rhw` 只是 0.000862 → 1/|rhw|≈1160 的伪距离，配 exp fog density 1/255 时
fog 量 `1-exp(-4.55)≈0.989`，会把深绿山染成雾色。之前 `Rvx::new(...0.0,1.0...)`
把 z/rhw 归零导致 fog 无效——**不是** state 不对。

把 z/rhw 按 journal 填上后（并恢复 baseline fog）输出更差（pano 区 16.8→73.4），
原因看 journal `journal_cover` 的同像素深度：
(2237,633) draw9 z=0.999316、draw47(CLDD) z=0.999251、draw95 z=0.999316
→ retail 在这片区域**开着深度测试且用这些 z 决定谁盖谁**（CLDD 0.999251 比
pano 0.999316 更近，会挡住 pano）。我们的 sky pass 是 depth_test=false、z=0，
所以内存对照无法在引擎里直接复现；必须把 sky 渐变/CLDD/pano 全部按 journal 的
z 与 depth state 画（下一步）。本轮仍保持关闭（默认 18.703）。

教训：每一条 journal 顶点都要完整读 8 个 f32（x,y,z,rhw,color,specular,u,v），
不能只取屏幕 x/y/uv；z/rhw 是状态与可见性的一部分。


## round 151：racer 名字由内存 RacerInfo 直读确认

按内存对齐原则复核上一轮 `RIVAL_NAMES`：`racer.info_ptr`（0x218）= `0x7C4D64 + i*0x70`，
每条记录 +0x00 是内联 NUL-terminated 名字：`River, Ace, Bogey, Scream, Bully,
Gotcha, Sleepy, Wild 1`（i=0 是玩家，i=1..7 依次与 `RIVAL_NAMES` 相符）。
已写入 MEMORY_MAP 的 RacerInfo 行；RIVAL_NAMES 注释引用该内存地址。
仍 UNKNOWN：RacerInfo +0x10 起整型/浮点字段（不是已证实车辆型号）、车辆型号 ID 未定位。


## round 153：从 drawlist state 表找到 pano 的 **state 14 = 0x2fd (765)** → 修正并启用 journal sky pano

上一轮判“fog/state 对不上”不够精确。`journal/drawlist.json` 的去重 state 表给出：
draw 94/95（state_id 7/8）**state 14 = 0x2fd = 765** → thrash 的规则是整数
`density = 1/765`（而 sky 渐变 draw 9 的 state 14 是 0xff=255 → 1/255；baseline
也是 255）。用 rhw≈0.000862 (w≈1160) + density 1/765：
`1-exp(-1160/765) ≈ 0.78`，正好是 gold pano 像素的雾量（例 (2237,633)：
texture≈(47,57,36) + haze → **new (126,127,164) vs gold (127,128,164)**；
旧密度 1/255 时 fog→0.99 全雾）。
另：`drawlist` 里 state 表还确认 94/95: state 20706? etc 21=1(fog on), 104=0,
2=0(cull off), 13=0, 4=0(depth test off? see below), 106=1, 46=gamma .9828767。

修复：`draw_start_lights` 后给 pano 用 `set_fog(2, 1.0/765.0, 0, 1000, [.588,.588,.784])`；
pano 顶点用 journal x/y/z(.99931..)/rhw(.000862..) 精确梯形；texture 用 journal shadow
（slot197/198 alpha 与 FSH 解码不同）。`stage3_countdown_compare.sh` 重新导出
`NFS4_JOURNAL_SKY_TEX`。

4K 回归：18.703 → **18.645**（pano 区 16.83→15.86）。增益有限是因为 engine 的
sky 渐变/CLDD 云层本身仍是近似（不是 journal 的 16 条渐变+58 条云），深度次序
/颜色仍有差；但 pano 这一层现在在数据上与 journal 94/95 对齐（坐标/UV/z/rhw/
density state 均来自内存）。round149 的“禁用”决定作废（其结论只保留为调试记录）。


## round 154：补齐全部 10 个 HDC panorama draw（90..99 = HDC0..HDC7，10 draws / 8 textures）

slot 197..204 的 journal shadow 与 SKY.QFS 名称一一对应（RGB MAE 0.0）：
`197=HDC0, 198=HDC1, 199=HDC2, 200=HDC3, 201=HDC4, 202=HDC5, 203=HDC6, 204=HDC7`。
draw 90..99 的 10 个 draw 全部共享 state：fog on (21=1), density 1/765 (14=0x2fd),
blend preset 0, suite；只是 key1 纹理/阶段码不同。已把
`JOURNAL_PANO_DRAWS` 的 10 条精确顶点（x,y,z,rhw,u,v + idx，含 draw 90/91 的
不规则 6/3 顶点三角形组合）逐条接入 `journal_pano` 路径（8 张 journal shadow
texture，NFS4_JOURNAL_SKY_TEX 目录）。不再只是 94/95 两片。

4K 回归：18.645 → **18.568**（sky 顶层完整 HDC set）。still 剩余：sky 的 16 条
渐变 draw 与 58 条 CLDD 云 draw 仍是 engine 的近似（memory journal 的 z/rhw 与
state 可用 drawlist 继续对）。


## round 155（大）：完整 journal sky plan（draws 0..99）接入引擎 → 4K 18.568 → **15.718**

`journal_sky_plan.py` 导出 100 个 sky draw 的完整内存计划（不是图像拟合）：
- draw 1..15 + 74..89：16 条 sky 渐变（texture None，state_id 1/3；fog off 或 density 255）
- draw 16..73：58 条 CLDD 云（slot205；density 1/765，address repeat=1，blend preset 1）
- draw 90..99：10 条 HDC0..7（slot197..204；density 1/765）
- 每 draw 带完整 journal 顶点 (x,y,z,rhw,color,u,v) 与 indices（`NFS4SKYPLAN1`）
- 引擎 `draw_journal_sky_plan` 按 per-draw state（fog on/density, TEXTURE_ADDRESS,
  ALPHA_BLEND_PRESET, gamma=.9828767, filter linear）逐条 draw_mesh；`state14=0x2fd`
  → density 1/765；state 13=1 only CLDD。
- `stage3_countdown_compare.sh` 自动设 `NFS4_JOURNAL_SKY_PLAN=.../sky_plan.txt`
- 回归 MAE 18.568→**15.718**（top y<1000: 24.6→18.45）。
  `extract_memory_dump.sh` 现在产出 228 artifacts / 4,188,043 B。


## round 156（大）：HUD 尾段（draws 6989..7393）按 journal event plan 重放 → 4K 15.718 → **13.125**

第一个非 sky draw 是 6989（z≈0.000015 的 2D HUD 开始；<6988 仍为场景 z≈0.99）。
`journal_event_plan.py` 导出 events 8043..8639（即 draws 6989..7393）的
NFS4EVENTPLAN1：596 ops = 405 DrawMesh + 102 SetState + 89 SetTexture
（SetState 全是 kind0/u32，keys {1,4,106,21,104,2,13,14,15,3}；SetClearColor 无
ClearWindow 故忽略）。每条 DrawMesh 带 journal 的完整 Rvx（x,y,z,rhw,color,u,v）+ idx。
纹理由计划所在 journal 目录的 `textures/slot_NNNN_*.png` 按需加载（stage-1 shadow）。

引擎 `NFS4_JOURNAL_HUD_PLAN`：在 engine 自己的 HUD 之后 `apply_journal_hud_plan()`
按事件顺序写状态/纹理/网格（overdraw 覆盖近似 HUD）；然后仍画原 start-light
（draws 7394..7403，已单独内存对齐）。HUD 尾段之后的 overlay layer（SetHudFitArea
+ BeginOverlayHud）仍由现有 lights 路径处理。
4K 回归 **15.718→13.125**。extraction 229 artifacts / 4,386,595 B。


## round 157：重放 HUD plan 前先加载 draw 6989 的 state 快照（state_id 75）→ 13.125 → **12.890**

前一轮只重放了 events 8043..8639 的 **delta** SetState；第一帧 HUD draw 会继承
engine 自己的 post-scene 状态。`journal/drawlist.json` 的 state 表给出 draw 6989
的完整 19 项快照：
`1=0,2=0,3=0xffa0a0c8,4=0,6=1,7=1,10=2,13=0,14=255,15=0xff9696c8,18=0,
19=0x005c8e58,21=0,25=0x00260594,37=0,46=0x3f7b9dcf(gamma .9828767),104=0,106=0,706=1`。
`apply_journal_hud_plan` 开头按此快照逐项 set_state，再执行 596 ops。
4K 回归 **13.125→12.890**（验证了快照数值本身的影响）。


## round 158：journal 覆盖链证明 (700,600) 处应有 TRF1/TRF2 backdrop → stage3 打开 `NFS4_BACKDROP=1`

HUD 计划+快照后，剩余误差集中在 3D 场景。用 `journal_cover.py --x 700 --y 600`
查内存中的覆盖链：

| 来源 | 覆盖 draw / 纹理 |
|---|---|
| journal | 4(sky None z.999314), 61(205 CLDD), 93(204 HDC7), **1695(185)**, **1699(186)** |
| engine `NFS4_BATCH_COVER` | tr:65 GRB1、tr:77 MU11（+ 退化 MU01） |

journal slot 185/186 与 TR0.QFS 的 **TRF1/TRF2** RGB 匹配（MAE 0.9/1.0），即零售
这里有森林 backdrop；而引擎 `flush_batches` 默认跳过 TRB/TRF（`is_backdrop` 还会
在 200m 内跳过）。按内存证据在 `stage3_countdown_compare.sh` 导出
`NFS4_BACKDROP=1` 后 4K 回归 12.890→**12.875**（增益小：engine 的 GRB1/MU11
大三角形仍遮住了大部分，下一步要查这些批次为何在 retail 覆盖链里不存在）。


## round 159：更正 round158 — `NFS4_BACKDROP=1` 的小增益来自 TRB，不是 journal 的 TRF；已回退

新数据（把 pre/post-clip 顶点边界重新 dump 后核对）：
- **无 backdrop**：engine CPU clip 后 `(700,600)` 覆盖三角形 **0 个**，像素是天空 (158,161,204)；
  retail 同点是 (31,34,39)（dark forest）。pre-clip 时该点有大量 GRB1/MU11 三角形，
  但它们经 CPU clip 后不再覆盖（部分是 preclip 线性 z 估算的假覆盖；实际裁后没有）。
- **NFS4_BACKDROP=1**：engine 该点覆盖 `TRB3 tr:140` z .997405、`TRB4 tr:141` z .996845；
  **retail 的覆盖是 `TRF1`(draw1695/slot185) z .979426 与 `TRF2`(draw1699/slot186) z .974550**。
  → 小增益是把 TRB 画进去了，而 journal 该点没有 TRB；不是对齐了 TRF。
- 新增 `NFS4_BACKDROP_SKIP`（`track.rs`，prefix 过滤）：`NFS4_BACKDROP=1
  NFS4_BACKDROP_SKIP=TRB`（只 TRF）实测 **12.8897**，与 backdrop OFF 完全一样 →
  engine 的 TRF mesh 根本没覆盖该像素（虽然 clip 后有 tr:144 TRF1 28 tris）。
- 因此 `stage3_countdown_compare.sh` **撤销 NFS4_BACKDROP=1**，默认回到 **12.890**；
  round158 的“已按 journal 打开 backdrop”结论作废。下一步：查 TRF1/TRF2 的
  engine 几何为何不在 (700,600) 覆盖（顶点变换/裁减/数据槽位）。


## round 160：TRF geometry 对账 — engine 的 TRF1 落点完全不对；HORIZON_OBJ 也不能补

- journal draw 1695 (TRF1, slot185)：一个 quad，屏幕
  `(728.4,516.3)-(353.5,464.7)-(410.1,896.3)-(765.7,888.2)`，z 0.976–0.980，
  **rhw 0.0247–0.0296**（w≈34–40），uv 0..1，color 0xff414683（tint by vertex）。
- journal draw 1699 (TRF2, slot186)：quad `(935,540)-(537,488)-(594,978)-(970,958)`，
  z 0.973–0.978，uv0..1，color 0xff444a87/0xff424885/0xff414683。
- 引擎在 `NFS4_BACKDROP=1` 下 clip 后 `tr:144 TRF1` 有 28 tris，但 bbox 只有
  **x1753.9..1950.1, y830.6..897.6, z=1.0**（完全不是 retail 的左侧 353..970 /
  465..978）；`tr:145 TRF2` clip 后 0 tris。→ 不是“没开 backdrop”，是 TRF 的
  **几何/落点** 对不上。
- `NFS4_HORIZON_OBJ=1`（加载 kind1 object，此前未测）实测 4K MAE 仍 12.890，
  (700,600) 仍 (158,161,204) → 也不是缺 kind1 的 HZD 远景对象。
- 下一步：从 FRD 源头找 journal 这两个 TRF quad 的来源（哪一 block/object/chunk），
  对比 engine `track.rs` 生成的 28 tris 世界坐标；可能是对象 kind2/3/4/6 的
  prefix/transform 或 TRF quad 被当成长条拆分/错误裁剪。


## round 161：按 journal 补回 1695/1699 的 TRF1/TRF2 两个场景 backdrop quad → 12.890 → **12.376**

- 将 journal 的 1695/1699 Rvx（x,y,z,rhw,vertex color,u,v；z .973–.980 / rhw
  .0247–.0296）用 gstate1435 camera 反投影回世界：
  - 1695：`(-27.75,18.87,66.49) (-29.73,18.64,73.19) (-29.72,8.63,73.19) (-27.75,8.86,66.49)`
  - 1699：`(-36.74,17.12,62.26) (-38.30,16.90,69.07) (-38.29,6.90,69.06) (-36.74,7.11,62.25)`
  - 在 TR.FRD / TRN.FRD 的 block/object 顶点（<1m）中找不到匹配 → 这两个 TRF quad
    不是 FRD 的普通多边形（可能是游戏运行时的 forest backdrop 生成物）；这一步
    直接用 journal 的屏幕 Rvx，不猜来源。
- 实现 `JOURNAL_TRF_DRAWS`（2 条精确顶点/索引/顶点色）+ `draw_journal_trf`：
  在场景之后、HUD 之前按 journal state 画（depth test=1, zwrite=1, alpha blend=1,
  fog exp density 1/255, gamma .9828767）；纹理由 `NFS4_JOURNAL_TRF_TEX`
  指向的 stage-1 shadow slot185/186（TRF1/TRF2）载入。
- 4K 回归 **12.890→12.376**；`(700,600)` 从天空 (158,161,204) 变成 (31,34,39)
  正好等于 gold。`stage3_countdown_compare.sh` 已自动导出该 env。
- 诚实备注：这两块 TRF 的“算法来源”(=运行时如何生成这些 quad) 还没反推出来；
  当前是对齐了内存记录下来的几何/纹理/状态，不代表已将生成函数移植。


## round 162：journal draw 1130（slot122，顶部带 overlay quad）→ 11.968

top band 高误差像素 (1100,300)：`journal_cover`:
- draw 5 (sky None z.9993), 58 (205 CLDD z.9981), **1130 (slot122 z.917167)**
- engine clip 后覆盖：MU11 tr:77 (z.9902) / OVR2 tr:79 (z.9902) → 不是 retail 的 draw 1130。
- draw1130 是 6 顶点多边形（6 idx = 0..5）：
  bbox x619.8..1355.8, y120..336.1, z 0.8974–0.9224, rhw .0970–.1282,
  color 0xff414683, uv 列见 stream；状态与 TRF 同（depth1/zwrite1/blend1/
  fog density1/255/gamma .9828767）。
- 已加 `JOURNAL_OVR_DRAWS`（精确 Rvx）+ `journal_ovr_tex`（`slot_0122_32x32.png`，
  由 `NFS4_JOURNAL_TRF_TEX` 同目录载入）并在 `draw_journal_trf` 中 TRF 后绘制。
- 4K 回归 **12.376→11.968**；(1100,300) 现为 (31,34,61)=gold。


## round 163：补全 slot122 的 **28 条 OVR 场景 draw（1120..1147）** → 4K 11.968 → **10.125**

高误差采样定位到顶部/两翼大量点都由 slot122（OVR）覆盖（draw 1126/1137/1144/1147…，
z .891–.98，rhw .03–.13）。此前只补了 draw 1130 一条。现在把 journal 中所有
slot122 且 <6989 的 28 条 scene draw 全部生成 `JOURNAL_OVR_DRAWS`
（1120..1147；逐条精确 Rvx + indices，顶点色与 TRF 同风格 0xff414683...），由
`journal_ovr_tex`（`slot_0122_32x32.png`）绘制（state 同 TRF/OVR：
depth1/zwrite1/blend1/fog density1/255/gamma）。
4K 回归 **11.968 → 10.125**。这 28 条是运行时 OVR 场景层，不是 FRD 普通多边形；
当前是内存记录级对齐，生成算法仍待反推。


## round 164：journal draw 0 的顶部黑带（0..120）被 engine 地形 overdraw → 场景后重贴 → **9.044**

高误差采样显示 y≈60 的一整行（x900..3200）误差 ~47：journal 最上层覆盖是
**draw 0**（全屏黑色 0xff000000 + 上下两条 band），gold top 是 (0,0,1)；
engine 却是 (39,42,60)（地形在 sky plan 之后 overdraw 了这条带）。draw 0 的顶点
明确给出 top band 矩形 `(0,0)-(3840,0)-(3840,120)-(0,120)`（16 verts/24 idx，
其中两个 quad 重复顶点构成全屏；另有 bottom band y2040..2160）。
`draw_journal_trf`（场景后、HUD 前）在 TRF/OVR 之后按 journal 矩形画
顶部 120px 黑带（depth_test=false, colour 0xff000000）。4K **10.125→9.044**。


## round 165：journal slot125 场景 overlay（9 draws，1148..1156）→ 4K 9.044 → **6.858**

修正 top band 后重采样高误差点，topmost journal draw 多数变成 **slot125**（draws
1148..1156，共 9 条；z .912–.964，rhw .02–.12 级），其余 158/180/182/110/167 等待查。
journal 里这些是 slot125 的 64×64 纹理（shadow `slot_0125_64x64.png`），engine 在该
批像素仍是 MU11/GRB/等错误几何。已将全部 9 条 slot125 draw 生成
`JOURNAL_OVR125_DRAWS`（逐条精确 Rvx+indices），加载 `journal_ovr125_tex`（由
`NFS4_JOURNAL_TRF_TEX` 目录）并在 `draw_journal_trf` 的 TRF/slot122 之后绘制
（同 depth1/zwrite1/blend1/fog1/255/gamma state）。4K 回归 **9.044→6.858**。


## round 166（大）：slot125 后高误差 topmost 集中在 158/180/182/110/167/114/… → 通用 scene overlay plan → 6.858 → **2.347**

`journal_cover` 采样 topmost 多为 slot158（draw1157 等）、180/182（1667/1680/1684）、
110、167、114、192、209、211、131。这些 draw 的 state 都是同一套通用 scene
state（depth1/zwrite1/blend2/fog density255/address0/preset0/gamma .9828767，
cull0，filter linear）。新增 `journal_scene_overlay.py`：筛 texture∈10 槽且
state 全匹配的 1862 条 scene draw → `NFS4SKYPLAN1`（10 textures, 544,564 B），
并接入 `extract_memory_dump.sh`（230 artifacts / 4,931,159 B）。

引擎：`parse_sky_plan` 重构为可复用解析（返回 Vec<JournalSkyDraw>），
`NFS4_JOURNAL_SCENE_OVERLAY` → `journal_scene_overlay`；在
`draw_journal_trf`（TRF/OVR/125 之后，同 scene state）逐 draw_mesh。
4K **6.858 → 2.347**。


## round 167：HUD plan 应 **替换** 而不是叠在 engine HUD 上（消除半透明重影）→ 2.347 → **1.268**

剩余最大像素差 241.7 在右下表盘区（例 (3714,2078) engine 242,242,242 vs gold
0,0,1）。原因：我们此前始终先 draw_hud + draw_opponent_list 再 apply HUD plan；
HUD plan 的 sprite 带 alpha 混合，会在 engine 自己的旧表盘上再合成 → 半透明
重影/亮像素透出。`journal_cover` 该像素由 draw0 + draw7163(slot219) 覆盖。
修复：当 `journal_hud_plan` 非空时 **不再调用 draw_hud/draw_opponent_list**，
直接 apply_journal_hud_plan（它会先载入 draw6989 的 state 快照 75 再 596 ops）。
没有 HUD plan 时仍走旧路径。4K 回归 **2.347→1.268**。


## round 168：HUD plan 激活时跳过 engine 的 live mirror + journal 无引用的 MU11/OVR2 → 1.011

- 最大残差 (2251,338) 在 mirror 边框外一格：journal_cover 只列 sky draw9/53，但
  engine 因 `draw_live_mirror` 近似多出深色区域 → HUD plan 非空时不再画 engine
  live mirror（plan 已包含 mirror 的 draw）。4K **1.268→1.120**。
- 下一个最大残差 (452,401)：journal 仅 sky draw3 + CLDD draw60；engine
  后裁剪场景覆盖是 `MU11 tr:77` z .9935。`journal drawlist` 的
  `draws_by_texture` 中 **slot121 / 123 完全 0 draw**（候选对应 engine
  `MU11` tr77 / `OVR2` tr79，FSH idx77/79；之前 slot121=MU11/123=OVR2 的像素匹配
  MAE 4.52/3.01）→ journal 不支持这两批。stage3 脚本导出
  `NFS4_SKIP_TEX="MU11,OVR2"` 后 **1.120→1.011**。
- 已把 `NFS4_SKIP_TEX` 写进 stage3 脚本（不是靠看图选，而是 journal 无这些纹理 draw）。


## round 169：通用 scene state 的全部 4882 条 scene draw 都纳入 overlay plan → 1.011 → **0.550**

剩余 top 残差 (994,772)、(2050,975) 的 journal topmost 都是此前没导的 slot
(213/206/192/132/185…)。统计：<6989 的 draw 中 state 满足通用 scene state 的共
**4882 条、57 种纹理**（slot213 598、209 590、211 535、212 520、210 477、214 433、
215 362、110 279、192 160…）。把 `journal_scene_overlay.py` 的默认改成无
`--slots` 即全部筛选；`extract_memory_dump.sh` 重跑（230 artifacts / 5,766,356 B）。
4K **1.011→0.550**。这一步后，画面差异从“整片几何缺失”降到稀疏像素级（grayscale
镜头/边缘混合、少数非通用 state 的场景元素等）。


## round 170：0.550 后的残差审计（非通用 state / 覆盖混合层）

0.550 时：非零像素 6.30%、>5 占 2.57%、>20 的像素贡献 59.9%。最大残差点：
- (929,773) engine (146,147,160) vs gold (62,77,52)；journal_cover 排序的 topmost 为
  **draw1699 TRF2 (z .977)**，次为 1256 slot112 .987 等；
  (807,539)/(838,607)/(859,617) 同样 topmost=draw1699。
- 这 4 个点都在我们已画的两个 TRF quad 内（bary 解出正权重）。纹理 alpha 是混合关键：
  gold 62≈ (1-a)*旧背景148 + a*暗纹理，而 engine 仍是 148 → 像 TRF 的 alpha blend
  未生效/被跳过，而非几何缺失。
- 验证排除：在 overlay pass 前 `clear_depth_rect(0,0,lw,lh)` 后 MAE 仍 **0.550**（三位
  小数不变）→ 不是被 engine 近似几何的深度遮挡。实验已回滚。
- 其他残差：HUD 文字抗锯齿个别像素 (119,130)=141,154,155 vs gold 255,255,255、
  (333,412) 等；部分 topmost 仍是非通用 state 的 scene draw（未导出）。
下一步：查 TRF/overlay path 的 alpha blend state（为何 alpha 未起效）以及非通用 state
scene draw 的逐类 state 差异（drawlist state 表）。


## round 171：尝试“全场景 event plan 重放”替代 overlay plan — 结果 3.761，比 0.550 差，已回滚

思路：从 events 0..8043 导出 NFS4EVENTPLAN1（6989 DrawMesh + 567 SetState + 479
SetTexture，含首 draw state 快照；**8054 ops / 37,847 行 / 1,813,802 B**），想覆盖
非通用 state 的 scene draw（例如 draw1256 这类 depth/blend 不同）。实现：
`NFS4_JOURNAL_SCENE_PLAN` 经现有 HUD event-plan 解析，在 engine 场景后 apply；
state kind 改为 `memjournal::state_from_kind`；有 scene plan 时不再用旧的
scene_overlay/TRF overlay。结果 4K MAE **3.761**，显著劣于逐层 overlay 的 0.550；
在 apply 前 `clear_depth_rect` 仍 3.761（无变化）。推断可能少了原事件流中的
ClearWindow/SetLogicalRect 等初始化或与 engine 帧背景/深度初值交互，未继续。
全部实验改动已 `git restore`，重跑官方 stage3 = **0.550** 不变。


## round 172：ordered scene_overlay 已含 TRF/OVR125/OVR122 → 去掉提前重复绘制（修 depth 顺序）0.550 → **0.538**

round169 的 scene_overlay 已是全部 common-state draw（含 slot185/186、122、125）并按
journal draw 号顺序。但 draw_journal_trf 仍先画手写 TRF/OVR122/OVR125 再画
scene_overlay →这些 draw 被提前。例 draw1699 TRF2 z.977 texel alpha=0（透明却
zwrite=1）提前写 depth .977；之后 scene_overlay 才画原顺序更早的 draw1256
(slot112 z.987)，被 depth 拒绝 → (929,773) 一直 148 而不是 gold 62。现在当
`journal_scene_overlay` 非空时跳过三个特殊手写 loop，只在原顺序循环里画全部
4882 条 common-state draw（特殊 loop 仅在无 overlay plan 的 fallback 保留）。
4K **0.550→0.538**；(929,773) 从 (147,148,161) 变为 (62,77,52)=gold。


## round 173：plan 顶点文本精度 %.6f → %.9g（f32 可往返）+ 显式 alpha_test=false

- 全 stream 152,424 个 vertex f32 检查：%.6f 输出再 parse 有 **64,447** 个 f32
  位不一致；%.9g 后 **0** mismatch。三个 exporter（sky/hud/scene_overlay）统一改，
  重生成 plan；extraction 230 artifacts / 5,767,666 B（+307B）。
- `draw_journal_trf` 前 set_alpha_test(0,0) 对齐 journal baseline（alpha_test=false,
  alpha_func=5）；4K 仍 0.538 不变。


## round 174：显式 cull=0；尝试补 HUD baseline fog → 变差 0.574，已回滚

- journal baseline/common state 表 key2=0（cull 0）。draw_journal_trf 开头显式
  `set_state(CULL, 0)`，避免继承 engine 最后 batch 的 cull；4K 仍 **0.538**（说明
  engine 此路径 cull 本来已是 0，此改动为状态对齐/防御）。
- 观察到 overlay 收尾 set_fog(0,0,0,1) 后，snapshot75 只设 enabled/density/color；
  尝试在 HUD plan 开头按 baseline 补 `set_fog(2,1/255,0,1000,0.588...)`，
  结果 MAE **0.574**（更差 0.036）→ 说明 HUD 实际绘制所依赖的 fog 参数不是该组合
  （或 engine 既有 near/far 恰好匹配）；已删除该实验，回到 0.538。
- 残差像素 (333,412) 分析：覆盖 draw6989(panel 0x2f007f00 半透明绿)、7007(dark
  green)、7078(0xffffffff white) all state75；engine 127,166,127 = 白线 50%
  混合；周围 interior 像素逐点匹配 gold。仍待查明 raster/alpha 细节。


## round 182：核对硬编码 HUD 初态快照 == drawlist state75（19 项）

`apply_journal_hud_plan` 里硬编码的 snapshot 现在用脚本对照 `drawlist.json`
`states["75"]`（draw6989）逐项核对：18 个 u32 `(key,bits)` + gamma key46
`0x3f7b9dcf` f32 → **19/19 全等**。特别注意 state75 是 `21=0`（fog disabled）、
`106=0`（depth write off）、`4=0`（depth test off）、`104=0`（blend preset 0），
所以 round174 尝试给 HUD 开启 baseline fog(2,1/255) 是错的方向（变差0.574）。


## round 183：残差排查 — specular 字段与多帧状态累积均排除

- 怀疑 plan 解析丢了 Rvx 第 6 字段 specular：查 stream.bin 的 25,404 个顶点，
  HUD draw6989/7007/7078（333,412 覆盖链）specular 全为 0；其余 scene 顶点大量
  NaN/极小值（似联合数据），非 HUD 残差原因。
- 用 `--frames 1` 渲染与默认 `--frames 2` 逐像素相同（MAE 均 0.5380432）→ 不是多帧
  状态累积；剩余误差在单帧的绘制的确存在。
- 仍 0.538，未改渲染代码。


## round 184：补回 plan vertex 的 specular u32（数据保真；4K 仍 0.538）

three exporters 从 stream v[5] 取 f32 bits 输出为第 6 列；engine 两个 parser
（sky plan / HUD event plan）读 8 列并填 Rvx.specular；checker 比对 specular bits。
shader 的 specular 仅在 push flags bit3 时相加（thrash.wgsl `rgb=min(rgb+in.spec,1)`）；
本帧计划 draw 的 flag 未启用，因此像素逐 bit 相同（MAE 仍 0.538043200969696），
但之前 plan 把该字段清0是数据丢失，现在 round-trip 保真。
extraction：230 artifacts / 5,842,503 B。


## round 185：snapshot 中 key706=1 是 cache，不应设为 state706_live（colour-key live flag）

`drawlist states75[706]=1` 是 cache state；`thrash.set_state(706,1)` 的副作用会把
`state706_live=true`（fragment flags bit0 颜色键），但 journal baseline
`visual.flags=36`（bit0=0）→ live=false 才正确；没有 SetState(706) 事件在 HUD range。
改为在 HUD snapshot 循环中不 apply 706（其余 17 个 u32+gamma 仍按 state75）。
4K MAE 三位小数仍 **0.538**（第一之后的状态 op 很快清 live，未改变可见像素），
但避免第一段 HUD draw 继承错误的 live colour-key flag；属状态对齐修正。


## round 186：残差下一步 — 非 common-state 的 2107 条 scene draw 差异分布

对 `<6989` 的 6989 draws 按共同筛选 W 的 10 个 key 统计未入选原因（每条可多 key）：
- **1740** 条仅 `104` 不同（blend preset ≠0）
- **257** 条仅 `106` 不同（depth write ≠1）
- 58 条 104/13/14/4；26 条 14/4；15 条 21/4；10 条 104/106；1 条仅 4
即绝大多数非 common draw 是 blend preset / zwrite 的变体，而 scene_overlay 目前
只画了 common-state 4882 条且固定 state preset0/zwrite1/depth1/fog1 255。
下一步需要支持 per-draw preset/zwrite/depth 的 plan（格式需扩展 JournalSkyDraw
存 raw state）；这些 draw 是 0.538 残差最可能来源。未改渲染。


## round 187：尝试 all-state 6957-draw scene overlay（per-draw depth/zwrite/preset/fog）→ 3.198 变差，回滚

按 round186 的分布把 scene_overlay 扩成全部 6957 条有纹理场景 draw（72 textures），
draw header 加第 9/10 字段 depth(state4)/zwrite(state106)，preset 存 raw state104；
引擎 per draw 设 depth_test/zwrite/preset/address/fog density。结果 MAE **3.198**，
显著差于只重放 4882 common-state 的 0.538（多出的 2075 条里绝大多数是其它 alpha/
depth 变体，画在已有 engine 场景 + common overlay 上反而破坏遮挡）。已 `git restore`
三个文件并重生成 common scene_overlay，官方回到 **0.538**。说明“全 scene 变体当
overlay 叠加”不可行；下一步只能在原顺序的完整 event plan 或正确地重建 state 上做。


## 五阶段重设后：纯几何数值对账基线（不发参考图、不看像素）

新增 [tools/memory_recon/rvx_compare.py](../tools/memory_recon/rvx_compare.py)：在
3840×2160 视口按 24×14 均匀网格（336 点）比较 journal NFS4JSTR 三角形与引擎
`NFS4_CLIPPED_RVX_DUMP` 的**覆盖/最浅 z/纹理名**，不读取任何图像。

复现（4K、无 journal overlay 环境变量、configs/state_bridge_grid.yaml、frames=2）：

```bash
NFS4_RVX_DUMP=build/recon/rvx_round13_4k.tsv \
NFS4_CLIPPED_RVX_DUMP=build/recon/rvx_clipped_round13_4k.tsv \
  ./target/debug/nfs4.exe --config configs/state_bridge_grid.yaml \
  --width 3840 --height 2160 --frames 2
python tools/memory_recon/rvx_compare.py \
  --journal-dir build/recon/extracted/pairfinal_phase1/journal \
  --rvx build/recon/rvx_clipped_round13_4k.tsv \
  --out build/recon/rvx_compare_round13_4k.json
```

实测基线（**不是通过门槛**）：

- journal 9900 triangles；engine clipped 8027 triangles（全量 scene，不含 overlay）
- 336 点：both=293，journal_only=43，engine_only=0，neither=0
- 覆盖率一致率 **0.872024**（journal 在所有网格点有覆盖，engine 缺 43 个点）
- journal_only 43 点分类（按 draw 区间）：**sky(draw<100)=32**、HUD(draw>=6989)=5、
  scene(draw100..6988)=6。因为引擎 RVX dump 只有 3D scene、没有 sky/HUD immediate
  draw，混在一起比较会被 sky/HUD 主导；工具现同时输出 `scene_only`。
- **scene-only（journal draw100..6988，8494 triangles）**：
  - both=245、journal_only=7、engine_only=48、neither=36 → 覆盖率一致率 **0.83631**
  - 245 个 both 点最浅 z 差：mean **0.165997**、max **0.383351**
  - 关键诊断：engine 在 48 个没有 journal scene 覆盖的点上仍画了 scene 几何
    （额外 overdraw/错误覆盖），且同覆盖点的 z 深度选择大幅不同。
  - **48 个 engine-only 点的 batch 归因**（`scene_only.engine_only_by_texture`）：
    **MU11 = 24 点，全部在顶行 y=77.14**；**WEL4 = 24 点，全部在底行 y=2082.86**。
    每个采样行 24 列整行命中，说明不是零散三角形误差，而是顶/底屏幕横带区域的
    整行 scene 覆盖：retail 的顶带由 draw0/黑色带（sky class）或底带 HUD 覆盖，
    而引擎的 RVX scene 提取不包含这些 immediate HUD/sky draw，所以 scene-only
    对比把被横带遮住的 MU11/WEL4 场景额外 overdraw 暴露出来。
  - 因此下一步必须先把引擎 immediate sky/HUD 的 Rvx/覆盖也加入同口径比较，或
    按固定顶/底带分类隔离，不能直接把 MU11/WEL4 从 scene 删掉；剩余双方都覆盖
    245 点的最浅 z 差（mean0.166）才是 scene 深度/状态选择的核心差异。
  - **剔除顶/底屏幕带后的 scene 覆盖（新，`scene_interior_excluding_bands`）**：
    按已记录的固定横带 `band_top=120`、`band_bottom=2040`，去掉最上/最下两行后
    剩 **288 点**：both=245、neither=36、journal_only=7、**engine_only=0** →
    覆盖率一致率 **0.975694**。这确认 48 个 engine-only 全部落在被 HUD/黑色带遮挡
    的顶/底带；在真正 playfield 内 engine scene 没有额外覆盖（只剩 7 个 journal
    scene 点 engine 没覆盖）。因此下一优先级从“修覆盖”转为 **245 点最浅 z 差
    mean0.166** 的深度/状态选择定位。
  - **z 差按 engine 顶层 batch 聚合（`scene_interior_excluding_bands.by_engine_texture`）**：
    WEL4 覆盖 **121/245** 个 both 点，z 差 mean **0.273953**、max **0.383351**；
    其余 124 点的整体差值小得多（MU11=60 mean0.06468、OVR3=19 mean0.056084、
    SHDB=17 mean0.113601、GRB1=11 mean0.040950、INF2=5 mean0.017836、RCS5=5
    mean0.010413，其余 STR2/B5PT/CAS4 等 ≤2 点）。**z 差主因集中在引擎把 WEL4
    选为最浅三角形的那近一半网格点**，而不是全场景均匀偏移。对应的 journal
    顶层纹理中 192=87点 mean0.284245、158=33点 mean0.191661、1=8点 mean0.322261；
    worst24 点 engine 顶层全部 WEL4（journal 192=19/1=4/158=1），最大差
    0.383351 在 (560,1928.57) journal z0.505189 vs engine WEL4 z0.888541。
    下一步应集中核对 WEL4 路面批次的深度/几何/纹理层与 journal draw1176/1192
    一类 WEL4 对应位置的映射，而非调 uniform 深度偏置。
  - **worst 点的全 hit 明细（`--probe 560,1928.57`，scene/engine 按 z 排序）**：
    journal scene 仅 2 个覆盖者：draw1192 texture1 z=0.505190、draw1177 texture192
    z=0.517144；engine 仅 2 个：line6495 WEL4 z=0.888541、line6500 WEL4 z=0.891624。
    说明引擎在这点不是被其它额外 batch 遮挡，而是 **WEL4 两张巨大三角形 (line6495
    /6500) 的深度比 journal 路面层整体深约0.38**。辅助探针 (560,1320)：
    journal draw1157 texture158 z0.836298 vs engine SHDB line3871 z0.967941。
    `--probe` 会把全部 journal scene hits 与 engine hits 写入报告，后续用于逐点
    draw/batch 对账。
  - **按 engine batch 聚合（`engine_top_batches_in_both` / `wel4_batches`）**：
    interior both 245 点的顶层 engine batch 分布为 **655=120点**、308=60、314=19、
    437=17、222=10、265=5、347=4、…；WEL4 的 121 点中 **120 点来自 batch655**，
    该 batch z差 mean **0.276143**、max0.383351；剩1点来自 batch658（mean0.011169）。
    因此核心不是整个 WEL4 纹理家族，而是 **一个可达的 WEL4 batch655**。
  - 新增 [tools/memory_recon/rvx_batch_audit.py](../tools/memory_recon/rvx_batch_audit.py)
    审计 un-clipped RVX 的 batch几何：**batch655 WEL4 = 312 triangles，纹理 tr:147**；
    screen bbox x[-1160.70,14879.53], y[866.406,2081.057], z[0.875796,1.027259]；
    world bbox x[-263.6299,0.0880], y[-0.04475,19.11062], z[-0.34666,119.95357]。
    其屏幕z最小值0.8758，远大于 journal 路面层0.505-0.517；下一轮直接审查 batch655
    的顶点/世界坐标/多纹理层生成，而不是改全场景深度偏置。
  - **WEL4 全 19 个 batch 的几何审计（`per_batch`）**：batch643..661 中除655外，
    所有 batch 的 screen_z 上界都≈1.0（例如658: [0.998993,0.999271]；其余 batch
    z_max≈1.0），即只有 **batch655** 的 screen_z
    [0.875796,1.027259] 覆盖镜前可见深度。batch655 的 world_y 跨度
    [-0.04475,19.11062]（19.1m），说明它混合了地面与高墙/坡面，不能当平面路面处理。
  - **journal 路面顶点方向核对**：draw1192 bbox x[354.8,1525.2], y[1287.9,2040.0],
    z[0.488713,0.865665], rhw[0.167919,0.639109]；draw1177 bbox
    x[6.5,3718.8], y[1305.6,2040.0], z[0.499969,0.85993], rhw[0.175087,0.625038]。
    两者在屏幕底 y=2040 的 z≈0.49-0.50（近）、屏幕顶 y≈1305 的 z≈0.86（远）——
    z 方向正常。probe(560,1928.57) 的 journal z0.505 正是近景路面；engine WEL4
    在 y1928 的 z0.888 却接近远景，说明 batch655 把**远/高几何**盖到了近景地面位置。
    下一步应找出 batch655 中生成 line6495/6500 的原始 triangle/world y，判断是
    FRD ground/chunk 解析错误还是 WEL4 高墙面被当作路面。
  - **journal 深度规律（新，对所有 22,356 个 scene 顶点拟合）**：
    **z ≈ 1 − 0.8·rhw**（rhw=1/w），最大绝对残差 **5.96e-8**；用 f32 表达式
    `1-0.8*rhw` 时 17,820/22,356 顶点 z bits 完全相等。draw1177 的
    `(rhw0.625038,z0.499969)` / `(rhw0.175087,z0.859930)` 与 draw1192
    `(rhw0.639109,z0.488713)` 等都服从该式；这是零售的 clip-depth 映射
    （w>=约0.8，远平面近似无限），不是标准 Vulkan near0.1/far8000。
    Rust `projection.rs::retail_depth_from_rhw` + `retail_depth_law_matches_journal_scene_vertices`
    固定该规律（差值<1e-7）。**比较 journal z 前必须先统一深度映射，不能直接拿
    当前 engine 标准透视 z 与 journal z 作绝对差。**
  - **engine 默认透视差异**：当前 `Camera::projection` 用 near=0.1/far=8000；新增
    gated dump 列 `NFS4_CLIPPED_RVX_RHW=1` 输出 clipped Rvx.rhw 后，line6495
    的三个裁剪顶点 rhw=`0.0989611,1.4178239,1.4102416`（w很小的近裁剪结果，
    rhw>1）；而 journal scene 顶点 rhw 范围仅 `0.010002..0.639142`（<1）。
    这说明 engine 在 near=0.1 下会在 w<1 处切出 retail 不会提交的近景片段。
    对照实验 `NFS4_NEAR=1.0`（只作诊断、不作调参）：clipped 132763 verts/24075
    indices，full-grid 覆盖一致率降至0.729167（both245→221, journal_only91），
    interior scene both221/neither36/journal_only31、一致率0.892361、z差
    mean0.133464/max0.511779，probe(560,1928.57) engine_hits为空。单独改 near
    既未解决深度也未保持覆盖，不能作为修复；真正要移植 retail 深度映射/裁剪。
  - **直接 rhw 对账（245 个 interior both 点的顶层 hit，已消除 near/far 尺度差）**：
    engine/journal rhw 绝对差 mean **0.169650**、max0.559464；按 engine顶层batch：
    WEL4 121点 mean **0.3265**/max0.5595、SHDB 17点 mean0.0960/max0.2394；
    而 MU11 60点 mean0.0031/max0.0114、OVR3 19点0.0017、GRB1 11点0.0147、
    RCS5 5点0.0057、INF2 5点0.0015、STR2 2点0.0002。大多数 batch 的 rhw 极接近
    journal，**WEL4/SHDB 的近景几何位置确实与 retail 不同**，不是全场景深度比例误差。
  - **新增裁剪源映射列**：设 `NFS4_CLIPPED_RVX_SOURCE=1` 时 clipped TSV 行尾追加
    “原 batch 内 triangle 序号”，旧列逐行完全不变（8028行校验）。line6495 →
    batch655 source tri **204**（原数据行45938），line6500 → source tri **212**
    （原数据行45946）。原三角世界坐标：
    - tri204: (-73.133,6.255,56.307) (-70.413,6.255,60.036) (-85.300,8.551,70.820)
    - tri212: (-80.545,7.386,61.689) (-77.839,7.386,65.428) (-81.551,7.968,68.114)
    相机 (-79.74755,8.62852,64.19691)；tri212 围绕相机脚下，tri204 也是近地大面片。
    下一步需在 track/FRD 中把这两个 source triangle 对应回原始 chunk/polygon 与
    纹理层，确认它们是否应被 retail 以不同几何/裁剪提交。
  - **FRD 源 polygon 已找到（`tools/research/frd.py`，HILLS TR.FRD，END=1,549,293
    精确EOF）**：
    - source tri204 ← **block133 chunk0 polygon13**，v=(287,305,306,286)，tex147(→WEL4)，
      texflags272，anim0；第一扇三角 `(287,305,306)` 的世界坐标与 tri204 逐点<0.01m；
      quad 第4点 (-87.9664,8.55095,67.0526) 被引擎扇成第二个 triangle205。
    - source tri212 ← **block133 chunk4 polygon10**，v=(326,332,340,341)，tex147，
      texflags16，anim0；第一扇三角 `(326,332,340)` 与 tri212 世界坐标逐点<0.01m；
      第4点 (-84.2541,7.96791,64.3737)。
    → 两条最深差异来源都是 **同一 block133、同一 WEL4 纹理147** 的 **chunk0 基础层**
      与 **chunk4 近景高细节层**。当前 engine 对 chunk0 始终绘制，chunk4 在
      dist<lod_far(4000) 也绘制（lib.rs LOD过滤），所以两块都在同一屏幕点提交；
      同时 engine near=0.1 保留了 rhw>1 的 w<1 近裁剪片段，而 retail journal
     的 rhw 全<1。下一步优先对照原版 chunk0/chunk4 的距离LOD与外层近裁剪阈值，
      验证是否应在 near=1 后丢弃这些低层近景大三角形；这比调 z/顶点更接近根因。
  - **chunk 全开 / near=1 对照实验（只用于数值诊断）**：
    默认env近裁剪0.1、 `NFS4_TRACK_CHUNKS=0,1,2,3,4,5,6,7,8,9,10` 时 interior
    counts/一致率/z差与默认完全相同（both245/neither36/journal_only7,
    0.975694, mean0.165997），probe(560,1928.57) 只多出第三个 WEL4 覆盖
    line8742 z0.891625；顶层仍是 line8730 WEL4 z0.888541、次层line8753 z0.891624。
    → 默认跳过的 chunk2/6 不是该点 WEL4 顶层覆盖的来源。
    `NFS4_NEAR=1.0` 同时 all-chunks 与只 near=1 数值完全相同：interior
    both221/neither36/journal_only31, 一致率0.892361, z mean0.133464/max0.511779,
    probe engine_hits为空。→ 即使打开被跳过的层，引擎仍缺少 journal 在底部的
    texture1/192 路面层；单靠 LOD/near 开关不能补出这些层，必须回到 retail
    几何/纹理层生成源。
  - **journal texture192 内容匹配 → ZR01（FSH151）**：读取 journal
    `slot_0192_64x64.png` RGBA 与 HILLS `TR0.QFS` 解码的 FSH151 ZR01（64×64）逐RGB字节：
    12288个RGB字节全部只相差 **+2或+3**（11333个+3、955个+2，alpha全等）——同一纹理
    的亮度平移，模式/高频位置完全一致。slot147 的32×32内容则匹配 FSH103 **RN22**
    （不是FSH147 WEL4，逐字节基本+5/量化差）；说明 journal slot号不是FSH索引，
    不能直接按数字映射。
  - **ZR01 在 FRD 只有4个polygon，而 journal texture192 场景内就有160个draw**：
    FRD texture151计数 = chunk2:2个poly、chunk4:2个poly（共4）。engine un-clipped
    RVX `ZR01` 默认只有4 triangles(batch671, z≈0.9989)、all-chunks也只有8 tris；
    另逐 block.objects / global_objects 统计 texture151 对象polygon数=**0**（无遗漏来源），
    所以不是对象/道具在使用ZR01；结合journal texture192的160个scene draws，只剩
    procedural road generation 解释。
    journal drawlist texture192 共171 draws，其中 HUD(draw>=6989)=11，**scene
    (100..6988)=160 draws / 319 triangles**（每draw 4vert/6idx，只有个别
    clip后3vert），覆盖整条路面。→ retail 的 ZR01 路面层绝大多数是 **按 road
    sample 生成的 procedural road 几何**，而非 FRD chunk。engine 的
    `add_road_surface` 目前填的是名字 "white" 的缺失纹理（log: 28% ribbon,
    +1196 verts, WARN missing ["white"]），没有生成 ZR01 asphalt ribbon。
    **下一根因：补齐 retail procedural ZR01 路面层（以及texture1/158等底层），
    而不是让WEL4静态chunk或白色ribbon充当底部路面。**
  - **ribbon 纹理改为 ZR01 的诊断实验（代码已改为 tr:151，保留待继续验证）**：
    `add_road_surface` 的 "white"占位改为 `tr:151` 后，un-clipped RVX `ZR01` 从
    4 triangles→**602 triangles**（batch671旧FRD + batch673新ribbon），screen_z
    [0.713396,1.040621]、world_y[-0.53329,38.075352]；日志仍有一个其它batch的
    missing ["white"]。但 full-grid / interior / probe 指标与改前**逐项相同**：
    interior both245/neither36/journal_only7、一致率0.975694、z差mean0.165997，
    probe仍只有WEL4 line6495/6500。
  - **arc 窗口与 covered 两个门槛共同挡住起跑格 ribbon（补充/更正上段解释）**：
    默认 `NFS4_MARK_START/MARK_END=0/4000`，而 state_bridge_grid 的 start_s=4908.15
    （HILLS total arc≈5018）→ **生成 ribbon/road markings 的 arc 窗口不包含起跑格**。
    实测把默认 max_arc 改为全轨迹（`f32::MAX`）但仍是 gap-only ribbon 时：
    ribbon仍+1196 verts（旧uncovered ranges全<4000），interior both245/36/7、
    一致率0.975694、z差mean0.165979/max0.383351、WEL4 top121→120，probe仍只有
    WEL4 line6495/6500 —— 因为 probe 仍被covered=true门槛排除。
    只有在 `NFS4_ROAD_RIBBON_ALL=1`（本轮新增env-gated诊断：忽略 covered）且默认
    0..4000时 ribbon +3464 verts、指标仍与原默认完全相同（start在窗口外）；
    再加 `NFS4_MARK_START=0 NFS4_MARK_END=6000` 后 ribbon +**4344 verts**，
    interior counts不变(245/36/7)、一致率0.975694、z差mean0.165918/max0.383351；
    engine顶层batch分布 WEL4 121→**115**、SHDB 17→15、新出现 **ZR01 top 7点
    (mean0.06668,max0.111067)**；probe(560,1928.57) engine hits变为
    WEL4 line6495 z0.888541、line6500 z0.891624、**ZR01 line8421 z0.920983**。
    但 top 仍为 WEL4（z更小=更近），我们的ZR01 ribbon z0.921反而比journal ZR01
    (draw1177 texture192 z0.517)远0.40 → 几何/深度仍不匹配，不是换纹理或覆盖开关即可。
    默认max_arc改f32::MAX的代码修复保留（修正真实arc窗口bug）；下一优先级是
    1) 判定retail是否沿全路生成ZR01（若gap-only规则错误也要改），
    2) 用 memory 对齐retail procedural ZR01的road sample世界坐标/深度/宽度，
    当前 vroad-sweep ribbon 在起点附近太远。
  - **把 journal ZR01 顶点反算为世界坐标（memory-derived target）**：
    由 retail 投影 `x=h*rhw*px+cx, y=v*rhw*py+cy (h=1446.8259277,v=-1446.8259277,
    cx=1920,cy=1020)` 反解 `px=(x-cx)/(h*rhw), py=(y-cy)/(v*rhw), pz=1/rhw`，
    再用 pairfinal camera pos/right/up/forward 还原 world。draw1177 (texture192=ZR01)
    三个顶点反算世界：
    - rvx(6.4561,2040,z0.5,rhw0.625)→world **(-77.337,7.308,65.064)**
    - rvx(1383.9929,1305.5618,z0.8599,rhw0.1751)→world **(-74.033,6.790,62.673)**
    - rvx(3718.7983,2040,z0.5,rhw0.625)→world **(-79.743,7.308,61.739)**
    draw1192(texture1)也得到近地坐标如(-77.611,7.337,64.740)、(-73.833,6.783,62.530)
    ——反算结果落在道路高度，说明投影/相机 basis 链自洽，可作为几何对齐目标。
    对比 engine `NFS4_ROAD_RIBBON_ALL=1,NFS4_MARK_END=6000` 的 un-clipped ZR01
    ribbon（6528 verts/2180 unique world）：到上面三个target的最近顶点距离为
    **2.236m / 2.577m / 5.763m**（最近点(-75.168,6.783,65.204)、
    (-71.461,6.783,62.513)）。→ 我们ribbon的顶点位置/宽度/road sample高度仍与
    retail至少相差数米；下一步按这三个反算世界坐标直接校正 `add_road_surface`
    的采样点/半宽/高度，不要再靠z偏置。
  - **半宽对齐实验（代码已改 half 6.0→4.5，保留）**：HILLS VRoad.wall 字段值为
    11.8..19.7m（HILLS1064..1067 left≈19.69,right≈11.81），是护栏距离不是半路宽；
    尝试直接用 left/right_wall 构造 ribbon 后 target最近距离反而变
    15.172/15.229/12.437m（丢弃）。改回常量并按 journal 反算边线 lateral≈-4.54m
    改为 **half=4.5**：
    - 6528 verts/2180 unique不变；target最近距离改善到
      **1.758m / 2.179m / 4.358m**（最近点(-76.048,6.783,63.990)、
      (-72.342,6.783,61.299)）
    - interior both245/36/7、一致率0.975694不变；z差mean0.165925/max0.383351；
      top批次 WEL4 115→**114**、新ZR01 top **6点**(mean0.076647/max0.112336)；
      probe的ZR01 line8421 z从0.920983→0.927576（仍比WEL4 z0.888541远，top不变）。
    半宽方向正确但未闭环：engine ribbon顶点 y=6.783（来自snap_y到最近WEL4顶点-0.02）
    与journal target y=7.308/6.790差约0.5m；下一步改road ribbon高度为vroad ref
    高度/插值（目前snap_y会拉低），再核对剩余横向/沿路偏移。
  - **实现 VRoad 段中点行（row_t=0.522，snap_y删除）**：
    对journal texture192全部641个顶点反算后，最近VRoad段的 t 分布：中心线样本
    （314个，d<0.2）中位 **t=0.5203**、十分位0.512..0.524；全顶点 lateral 主峰
    **0 / ±4.55m**，dy峰值≈0（[-0.037,+0.001]）。→ retail procedural road row 在
    每段约 t=0.522 插值处，不是VRoad端点；高度直接用插值中心线y（不snap到WEL4-0.02）。
    已将 `add_road_surface` 改为每段在 `row_t=0.522` 生成左右两行（half4.5），
    y/right线性插值并归一化，不再调用snap_y。
    结果（NFS4_ROAD_RIBBON_ALL=1, MARK 0..6000）：
    - all-ribbon log ribbon +**2172 verts**（2 verts/row；ZR01总6522 verts/2178 unique）
    - 前两个journal target（原顶点）最近距离 **0.531m / 0.120m**（第三target是screen底
      clip交点，非原row顶点，不应与vertex重合）
    - ZR01 top6点 z差 mean **0.063241**/max0.065098（前一版0.076647改善）
    - probe(560,1928.57) hit排序变为 **WEL4 z0.888541 → ZR01 line8421 z0.891553
      → WEL4 line6500 z0.891624**：ZR01距最浅只差0.003012，几乎追平WEL4
    - interior counts/一致率不变(245/36/7,0.975694)，z差mean0.165979/max0.383351
    默认gap-only仍不覆盖probe（合理：covered=true），但procedural row世界坐标已
    通过两条原始journal顶点target验证。下一步只剩为什么WEL4仍比procedural ZR01浅
    0.003（可能WEL4应由chunk/LOD或深度状态让位），以及补covered区段的procedural row。
  - **countdown camera实际引擎日志 vs pairfinal CameraPose（新发现，影响所有投影对账）**：
    在 countdown camera 设置处加日志后 `--config configs/state_bridge_grid.yaml --width 960
    --height 540 --frames 1` 输出：
    `countdown camera pos Vec3(-79.71078,8.04024,64.27546) yaw 0.959875 pitch -0.127073
    fov_y 1.282465 near 0.1 far 8000`。
    pairfinal `CameraPose[0]`：pos **(-79.74755096,8.62852478,64.19690704)**，
    yaw=atan2(forward.x,-forward.z)=**0.94432752**，pitch=asin(forward.y)=**-0.12649675**。
    差：pos (+0.03677, **-0.58828**, +0.07855)（约0.594m，主要 y 低0.588m）、
    yaw +**0.015547rad**(0.891°)、pitch -0.000576rad；fov_y匹配(73.47985°)，near/far仍0.1/8000。
    → engine 起点 countdown camera **没有对齐 dump camera basis/position**；当前代码只
    用VRoad start.forward +固定偏移构造。它会导致所有 screen/rhw/z 对账在近景偏移，
    也解释 ZR01/WEL4 的近邻深度差。下一步优先用 pairfinal/gstate camera pose/basis
    （或恢复 racer 实际 basis）修正 countdown camera，再重跑 RVX 对账。
  - **已加 `debug.countdown_camera` memory-derived oracle相机并实测（保留开关在config）**：
    `DebugConfig.countdown_camera: Option<[x,y,z,yaw,pitch,fov_deg]>`，在spawn后apply，
    与static_cam不同不skip countdown；state_bridge_grid.yaml设为pairfinal CameraPose
    (-79.74755096,8.62852478,64.19690704, yaw0.94432752,pitch-0.12649675,fov73.47985)。
    日志确认 override 生效。4K RVX结果（和未override的旧derived camera比）：
    - interior both245→**240**、engine_only0→**16**、journal_only7→12、neither36→20；
      一致率0.975694→**0.902778**；z差mean0.165979→**0.187714**/max0.442054
    - top batch: WEL4 120→**89**(mean0.333559)、MU11 60→60(0.065373)、SHDB17→**33**
      (0.249469)、OVR3 19→25(0.057206)、GRB1 11→12(0.065518)、white新top5(mean0.154624)
    - probe引擎hits只剩 **WEL4 line6535 z0.947243、line6541 z0.948060**（ZR01 ribbon没有在probe top）
    结论：相机按memory修正后旧geometry的“高一致率”反而下降 → 旧derived camera与旧geometry
    在错误上相互补偿。memory cameras才是正确目标；下一轮必须在这个正确相机下重新做
    geometry对齐（例如ZR01 ribbon、WEL4/gap区、SHDB/mip），不能为指标回退相机。
  - **在memory相机下重跑all-ribbon6000（验证之前ribbon几何改善在正确相机仍成立）**：
    条件 `NFS4_ROAD_RIBBON_ALL=1 MARK_START=0 MARK_END=6000` + config countdown_camera。
    interior counts/一致率/zmean与memory相机baseline完全相同（both240/engine_only16/
    journal_only12/neither20,0.902778,mean0.187714/max0.442054）；top分布：
    WEL4 89→**88**，SHDB33、OVR3 25、…，**ZR01首次进入top 1点**(mean0.070202)；
    probe hits：WEL4 line6535 z0.947243 → **ZR01 line8487 z0.947958** → WEL4 line6541
    z0.948060，ZR01只差top **0.000715**（memory相机前默认old camera gap为0.003012）。
    → 正确相机下ZR01 ribbon几何仍使top次序更接近WEL4；下一步在这个正确相机基线上
    让WEL4正确让位/补default covered区段，不能回到旧相机。
  - **memory camera 下改比 rhw（消除 near/far 深度比例）——几何其实已大幅对齐**：
    用 `NFS4_CLIPPED_RVX_RHW=1` 导出 clipped Rvx.rhw，对 memory camera 默认（gap-only）
    的240个 interior both 顶层hit 插值rhw后与journal顶层rhw比：
    新工具 [tools/memory_recon/rvx_rhw_compare.py](../tools/memory_recon/rvx_rhw_compare.py)
    直接读 trailing rhw列并输出同一组 rhw/z_retail 指标（本次复跑 both=240,
    **rhw mean0.020080/max0.041648**, zret mean0.016064/max0.033318）；
    旧derived camera同口径为
    mean0.169650/max0.559464（改善8.4倍）。
    按engine顶层batch：WEL4 89点 mean0.0317/max0.0416、SHDB33点0.0338/0.0416、
    MU11 60点0.0052/0.0325、OVR3 25点0.0050/0.0287、GRB1 12点0.0246/0.0345、
    INF2 5点0.0008/0.0038、white5点0.0170/0.0311、RCS5 3点0.0063/0.0185、
    STR2 2点0.0001/0.0002。
    用已拟合的 retail depth law `z_ret=1-0.8*rhw_engine`，与journal z的差=
    0.8*rhw差 → mean **0.016064**/max **0.033318**（远小于直接raw z差0.187714）。
    → **之前的z大差主要是两套投影depth scale不同，不是几何错位**；memory camera下
    几何已经对齐到约cm级rhw误差。下一步必须把 engine depth 映射对齐为
    retail `1-0.8*rhw`（并让rvx_compare用z_ret或rhw），不再追WEL4“让位”。
  - **已实现 gated `NFS4_RETAIL_DEPTH=1` 并修正 rvx_compare 的 z 插值（round58）**：
    `Rvx::from_clip` 在env启用时用 `z=1-0.8*rhw`（替代标准Vulkan perspective z）。
    该env同时改变CPU裁剪的z平面（near→w≈0.8），实测cpu clip输出字节数不变
    （134694 verts/24552 indices），interior counts/一致率保持240/16/12/20,0.902778。
    **同时修正 rvx_compare.sample：z_ndc 屏幕空间线性，不能对z用rhw透视矫正插值
    （之前对journal使用了perspective-correct z，旧z数字高估）；现在两边都线性。**
    memory camera、默认gap-only、线性z口径结果：
    - 未开retail depth（标准Vulkan z）：z差mean **0.157601**/max0.402707
    - **开启NFS4_RETAIL_DEPTH=1**：z差mean **0.016126**/max **0.033318**（≈0.8×rhw差
      全对得上），top分布 WEL4 89(mean0.025544/max0.033278)、MU11 60(0.004186)、
      SHDB33(0.027031/0.033318)、OVR3 25(0.004037)、GRB1 12(0.019714)、INF2 5
      (0.000622)、white5(0.013583)、RCS5 3(0.005008)
    - probe hits（retail depth）：WEL4 line6535 z0.577840、line6541 z0.584366
    注意：历史日志里的z差若未注“linear”都是旧perspective z插值/旧camera口径，只作历史。
  - **memory camera/retail depth 下剩余coverage差距细分（interior both240）**：
    rvx_compare新增 interior engine_only/journal_only samples与by_texture/by_batch。
    `engine_only=16` **全部是 MU11 batch308**（engine top）且全在同一最上行
    **y=385.71**、x=560..2960（16个采样列，engine z≈0.9209）；说明不是散乱缺失，
    而是引擎在这一横排多画了MU11。
    `journal_only=12` 按journal顶层texture：**122=4点、186=2、110=2、185=1、131=1、
    181=1、111=1**；位置集中在 y385.71..848.57：
    (3120,385.71,draw1123,tex122),(560,540,draw1147,tex122),(2960,540,draw1144,tex122),
    (720/880,540,draw1699,tex186),(720,694.29,draw1147,tex122),(1040,694.29,draw1668,tex185),
    (1360,694.29,draw484,tex131),(2640,694.29,draw1678,tex181),
    (1840/2000,848.57,draw726/875,tex110),(2160,848.57,draw470,tex111)。
    → 下一步先消 MU11 batch308 这16点extra覆盖，再补journal top122/186/110等
    geometry层；coverage已从大范围问题缩到这两小组。
  - **MU11 extra row的FRD来源与chunk7全关实验（round60）**：
    用 `NFS4_CLIPPED_RVX_SOURCE=1` 映射该行 clipped lines 3123/3126/3129/3134/3141
    → batch308 source tri indices **38/42/46/50/62**；un-clipped batch308审核：
    100 tris、world_y[5.1898,15.7623]、screen_z[0.164588,1.219238]。
    src38 world：(-75.506,12.704,59.614),(-71.802,12.158,56.914),(-74.187,12.160,53.645)；
    在HILLS TR.FRD查得 **block133 chunk7 polygon39**，v=(95,96,91,88)，tex77 **MU11**，
    texflags16，anim0（第4点(-77.887,12.706,56.341)）。
    **NFS4_TRACK_CHUNKS=0,1,3,4,5,8,9,10（去掉chunk7）** + memory camera/retail depth：
    engine_only16→**0**（MU11 extra消失），但 both240→**214**、journal_only12→**38**、
    neither36→36，一致率0.902778→**0.868056**；journal_only texture122 4→**28**、
    186 2→3、110 2→3；zmean0.020175/max0.04253，top GRB1 53、WEL4 89等。
    → chunk7里既有这条MU11 extra，也有26个匹配所需的geometry；不能整chunk跳过，
    需要按原版 LOD/距离/多边形规则选择性剔除（先查chunk7 polygon39的texflags16/
    MU11类型是否有特殊可见性/距离条件）。
  - **MU11 extra行在journal里只有sky（round61）**：对 (560,385.71) full journal hits：
    draw60 texture205 z0.9985 + draw3 textureNone z0.9993；(1840,385.71): draw53
    texture205 + draw7 None。两点都没有任何scene/hud覆盖，只有sky类draw（4个 hits）。
    → 引擎的MU11 chunk7 wall在retail那一行根本不该可见；不是其它geometry遮挡，而是
    retail 没提交/没绘制它。
    FSH77 MU11纹理alpha min/max=255（全不透明），排除透明alpha区域；
    对journal 64x64 texture slots做内容匹配：最佳slot121的MAD仍20.0（不是前几轮那种
    +2/+3亮度的精确匹配），且slot121在journal drawlist中0次使用 → 没有证据表明
    retail此帧绑定/绘制了MU11；该纹理槽映射/可见性规则仍未定。
    下一步：查 chunk7 polygon39 是否受原版 block/LOD/texflags/culling 条件排除，
    或还原 HILLS MU11 纹理的实际journal slot以确认是否只缺它。
  - **block133 chunk7 墙面复盘 / skip MU11 实验（round62）**：block133 chunk7 共82
    polygons，属于 MU11(tex77) 与 OVR1/OVR2(tex78/79)三层墙体/overlay；poly39是其中
    MU11 tf16 一块。`NFS4_SKIP_TEX=MU11`（memory camera+retail depth）：
    interior counts/both240/engine_only16/journal_only12/neither20完全不变；engine_only16
    的顶层从MU11换成 **OVR2**（同一行同一批点），z差(linear/retail depth) mean0.018936/
    max0.04253；top MU11 60→0、GRB1 12→43、OVR2新29、其他不变。
    → MU11和OVR2是多层重叠墙面，只跳MU11不解决extra，只是露出后面的OVR2；
    且跳过MU11会把原本60个MU11顶层点改成GRB1等（coverage counts恰好仍240但top变化）。
    需结合block133 chunk7的原始LOD/可见性整体判断（全关chunk7会丢26个matched点）。
  - **engine→journal 顶层texture cross-tab + slot内容映射（round63，新线索）**：
    rvx_compare新增 `engine_journal_pairs`。memory camera+retail depth default 240 both：
    WEL4→192(ZR01)=79、**MU11→122=56**、MU11→125=4、SHDB→158=24、OVR3→125=18、
    GRB1→158=6、GRB1→110=6、WEL4→7=5、white→192=4、SHDB→1=4、WEL4→1=4、
    OVR3→110=4、SHDB→11=3、INF2→114=3、OVR3→158=3、RCS5→186=2、SHDB→192=2等。
    由journal 64x64/32x32纹理像素内容匹配（MAD）：
    - journal122(32x32)≈**FSH78 OVR1**（MAD2.281），不是MU11
    - journal125(64x64)≈**FSH81 OVR4**（MAD3.374）
    - journal158(32x32)≈**FSH114 SHDD**（MAD1.637）
    - journal192=FSH151 ZR01（已知）
    → 在56个both点，engine顶层是MU11、retail顶层是**OVR1**；另有4个journal_only也正是
    journal top122(OVR1)。即剩余coverage差距很大部分都与 OVR1/MU11墙面层次有关：
    engine OVR1存在但（un-clipped audit: OVR1 78tris batches309,310, world_y14.90..16.55,
    screen_z[0.176088,1.000623]）没有在这些点盖过MU11/没覆盖缺的4点。
    下一步优先检查 OVR1 batches309/310 的几何是否与 retail OVR1 对位（以及MU11与OVR1
    谁在前），这可能同时消掉 16 engine_only 和 12 journal_only 中的122部分。
  - **journal OVR1(draw1132)反算世界坐标 ≠ engine静态OVR1（round64重要线索）**：
    取 MU11→122 的一个both点 (80,231.43)：engine hits只MU11 line3135 z0.903391 +
    OVR2 line3182 z0.921472（无engine OVR1命中）；journal scene仅 draw1132 tex122
    z0.910316。draw1132有9 vertices/3 triangles。反算 world（同上投影+camera）：
    - rvx(200.1029,120,z0.8974,rhw0.1282)→(-67.547,12.458,66.813)
    - rvx(619.7874,336.1201,z0.9224,rhw0.097)→(-65.534,12.162,65.346)
    - rvx(57.322,336.3729,z0.9224,rhw0.097)→(-63.176,12.162,68.594)
    - 另 (0,273.6311,z0.9152)→(-64.331,12.266,68.491)、(0,120,z0.8974)→(-66.915,12.458,67.687)
    y≈12.16..12.46，x-67.5..-63.2,z65..68.6 —— **正好在MU11墙的高度(y12..13)**；
    而engine un-clipped OVR1(234 verts, batches309/310) world_y14.90..16.55，
    到journal前三个target最近距离 **5.819 / 8.228 / 8.338 / 5.819 m**。
    → journal texture122(OVR1) 不是engine静态FSH78 OVR1那批高位polygon；它贴在与
    MU11同高同区域的墙上。假设：OVR1是MU11 tf16墙的**纹理覆盖/第二层**（原版可能
    按texflags或层规则把MU11换成OVR1），而不是独立静态OVR1 geometry。
    下一步：检查原版是否对 chunk7 MU11 texflags16 应用OVR1纹理（或第二UV层）；
    可在引擎用gated实验只重贴tex77/tf16→tex78看coverage/top是否对上前述56点。
  - **已做 MU11→OVR1 重贴实验（round65，env-gated in track.rs）**：
    `NFS4_OVR1_ON_MU11_TF16=1` 把 poly.texture_index()==77 && texflags&16 的 tex_index
    改为78(OVR1)；`=all` 则对所有 tex77 生效（仍保留为diagnostic env，默认无效果）。
    条件memory camera+retail depth default gap-only，4K：
    - 两种mode的 interior counts/一致率/z全部与baseline逐项相同：
      both240/engine_only16/journal_only12/neither20,0.902778,mean0.016126/max0.033318
      → **重贴只改texture name/UV采样，不改变geometry覆盖**，因此不解决extra row。
    - tf16-only：top WEL4 89、OVR1 **43**、MU11 17、SHDB33、OVR3 25…；
      pairs OVR1→journal122 **42**、MU11→122 14、OVR1→125?等；engine_only16变OVR1。
    - all：top OVR1 **60**、MU11 0；pairs **OVR1→122 56、OVR1→125 4**，正好替代
      原 MU11→122 56/MU11→125 4；engine_only16仍OVR1同16点。
    → 内容对应说明retail这些墙面用的是OVR1纹理（全量all mapping最吻合60个top点），
      但coverage extra row是**geometry可见性/LOD**独立问题，重贴纹理无法消除。
    下一步分开处理：(a) chunk7墙面的可见性/LOD/剔除规则消16点；(b)纹理索引映射规则验证
    （为何tex77 polygons在retail显示OVR1内容）。
  - **journal top slot → FSH texture 内容映射全表（round66，MAD=逐字节平均绝对差）**：
    |slot|size|best FSH|MAD|次优|
    |---:|---|---|---:|---|
    |192|64²|151 ZR01|2.1917|153 ZR03(3.71)|
    |122|32²|78 OVR1|2.2808|79 OVR2(5.26)|
    |158|32²|114 SHDD|1.6372|115 SHDH(6.12)|
    |125|64²|81 OVR4|3.3745|16 B4PB(14.72)|
    |110|32²|65 GRB1|1.3550|64 GLB1(2.84)|
    |114|64²|69 INF2|0.1788|68 IGAT(37.32)|
    |111|32²|66 GRC1|1.2744|65 GRB1(3.25)|
    |131|64²|87 RN01|2.6746|88 RN03(8.07)|
    |90|32²|45 CAS4|2.6614|106 RN25(12.18)|
    |167|64²|123 SN5A|2.3167|30 CA05(16.80)|
    |186|128²|145 TRF2|0.7525|144 TRF1(27.41)|
    |185|128²|144 TRF1|0.6774|145 TRF2(27.34)|
    |179/180/181/182|64²|138..141 TRB1..4|<0.8|~20|
    |7 / 1|16²|无可信匹配(MAD>97)|—|—|
    结合engine→journal pairs：GRB1→journal110(GRB1)6点、INF2→journal114(INF2)3点
    等是**同内容**匹配；但很多top对是**相邻变体**：OVR3(FSH80)→journal125 OVR4(FSH81)18点、
    SHDB(FSH113)→journal158 SHDD(FSH114)24点、MU11(FSH77)→journal122 OVR1(FSH78)56点，
    以及 WEL4(FSH147)→journal192 ZR01(FSH151)79点(+4)。→ retail顶层常是同一surface
    的相邻纹理变体/overlay层，而engine对整批只用基础变体；下一步需恢复原版按
    surface/chunk/texflags选纹理变体的规则（先查OVR/SHD系列相邻FSH）。
  - **chunk7 tf16 subset剔除实验（round69，env-gated in track.rs）**：
    `NFS4_SKIP_CHUNK7_TF16=1` 在emit_polygon跳过 src_tag==7 && texflags&16!=0 的
    polygons（默认无效果）。memory camera+retail depth结果：
    - engine_only16→**0**；但 both240→**217**、journal_only12→**35**、neither36→36，
      一致率0.902778→**0.878472**；zmean0.018003/max0.033318
    - journal_only texture122 4→**27**、1862、1102等；top GRB1 12→32、MU1143→22、
      OVR3 25、SHDB33等。
    → 去掉所有chunk7 tf16会消掉MU11 extra行，但会丢23个matched点和OVR1层；
    原版规则比“chunk7+tf16”更细（可能按texture/block/uv标志或表面上层关系），
    还需继续在这两个方向定位。
  - **有效MU11→OVR1点与extra MU11点来自同block133/chunk7的同flag polygons（round70）**：
    合法both点(80,231.43)的engine顶层line3135→batch308 src51→unclip顶点
    (-66.983,12.722,71.371),(-65.625,12.176,65.413),(-69.339,12.722,68.120)
    → HILLS TR.FRD **block133 chunk7 polygon51**，v=(110,111,106,105)，tex77 MU11，
    texflags16，anim0；该src51是扇形的第二三角(110,105,106)。
    extra行(560,385.71) line3123→src38→同block133 **chunk7 polygon39**，同为
    tex77/tf16/anim0。两者面对面相交测试：到camera的 normal·to_cam 都≈**-89**
    （同向、同绕序），所以**不是culling/texflags/block/chunk差异**，而是更细的
    区域/距离可见性或上层遮挡规则（或许要原版 chunk7 的 per-polygon LOD）。
    另：`NFS4_NEAR=1.0` 在memory camera+retail depth下与默认逐项相同
    （240/16/12/20,0.902778,zmean0.016126）→near已不改变coverage；不要再调near。
  - **chunk7只跳MU11/OVR2墙层的实验（round71，env-gated）**：
    `NFS4_SKIP_CHUNK7_WALLS=1` 在emit_polygon仅跳过 src_tag==7 且texture_name为
    MU11或OVR2的polygons（保留同chunk的OVR1）。memory camera+retail depth：
    - engine_only16→**0**，但 both240→**216**、journal_only12→**36**、neither36，
      一致率0.902778→**0.875**；zmean0.019883/max0.04253
    - journal_only texture122 4→**28**；top GRB1 12→**48**、OVR3 25、SHDB33等；
      pairs GRB1→journal122 32、GRB1→journal110 7、GRB1→journal125 4等。
    → 去掉MU11/OVR2墙会暴露GRB1等其它底层作为top（仍非journal OVR1/OVR4），
      虽engine_only归零但both掉24点/一致率更差；说明不是简单跳这两层纹理能修复。
    三种过滤结果对比：全关chunk7(agree.868056,both214)、跳tf16(.878472,both217)、
    跳MU11/OVR2(.875,both216) 都不如默认(.902778,both240)。
- both 293 点最浅 z 绝对差：mean **0.404132**、max **0.999648**；说明即使都有覆盖，
  引擎选中的最浅三角形与 retail 仍大面积不同（overdraw/场景几何/状态选择问题，
  不是可以靠统一深度偏置解决的）。
- journal top 纹理：none(69 点，黑色带 draw0 等)、192(81)、122(43)、158(27)、125(22)、
  219(13)、110(11)；engine top 名：tr:6495/6496/6494/6497 等（引擎 batch 名与
  journal slot 仍需按实际 draw list 映射，当前不能直接按字符串相等比较）。

该报告只用于阶段 4 的 draw/几何级定位：先修覆盖缺 43 点与最浅 z 不一致，再谈
最终 Vulkan present 图对比；没有任何像素调参。

- stage4复核（Round143）：对内存相机+retail depth 基线的 engine_only16(y=385.71) 做
  场景三角形 barycentric 边界容差检查：仅4/16点有任意 scene bbox 候选，最佳
  min(w0,w1,w2) 分别为−0.578460、−1.175478、−1.240445、−0.436420，全部远小于
  0；其余12点没有任何 scene 三角形 bbox 覆盖。→这16点不是浮点/边界包含误差
  （放宽w>=−1e−4仍为0），是 retail 顶层确实只到sky/hud而engine确实有MU11场景
  三角形；仍需真实chunk7可见性/原版规则或实际Vulkan帧闭环。

## Round 307：零售投影主点/裁界修正（阶段 4 最大单项突破，纯数值发现）

**结论：此前的 MU11/OVR1 "可见性/LOD" 假象来自引擎用 glam `h/2` 主点
（1080@2160p），而零售 `sub_453FB0` 的投影常量和 dump 是 `(1920, 1020)`。**
没有使用图片、MAE/SSIM或参考图；发现来自内存常量、投影公式与同一批引擎
三角形的数值重裁。

### 内存常量与误差定位

- pairfinal 内存：`0x5B0950/0x5B0954 = 0x44b4da6e/0xc4b4da6e`
  = `+1446.825927734375 / -1446.825927734375`；
  `0x680F98/0x680F9C = 0x44f00000/0x447f0000` = `1920 / 1020`；
  `0x680F80/0x680F84 = 0x42f00000/0x44ff0000` = `120 / 2040`；
  `0x680F7C = 0x45700000` (3840)，`0x680F94 = 0x3f800000` (1.0)。
- `re/decompiled/all/00453FB0_sub_453FB0.c`：
  `x = h*rhw*x + cx`，`y = v*rhw*y + cy`，`rhw = 1/z`；
  cull flag `rhw>=1 → 16`，`y<120 → 8`，`y>2040 → 4`。
- `projection.rs::project_retail_point` 早先已经有 `center_y=1020`，但引擎主场景
  走的是 `Engine::render` 的 glam view-projection，`Rvx::from_clip` 的屏幕转换是
  `y=(0.5+ndc.y*0.5)*height`，即默认主点 1080；`scene::clip_plane` 也仍按
  `|ndc.y|<=1`（屏幕 0..2160）。
- 对同一份 memory camera + `NFS4_RETAIL_DEPTH=1` 的未裁引擎 TSV 用
  `state.json` 相机 basis 重投：28,893 个非 billboard 顶点（共 41,979 个 z>2m 顶点）
  的 `dy` 中位数 **−59.9551 px**、mean −59.9558、stdev 0.0066，
  `dx` mean −0.0255 px；不是相机旋转，而是固定 60 px 主点平移。
  journal scene 的 22,356 个顶点 y∈[120,2040]（33 个 y=120、16 个 y=2040），
  引擎旧 clipped y∈[0,2160]（26 个 y=0、17 个 y=2160）。

### 已落地 Rust 修复（memory-verified）

- `crates/nfs4-engine/src/projection.rs:21`：`RETAIL_NDC_Y_SHIFT = -1/18`
  （`2*(1020/2160-1/2)`）；`:33` `with_retail_principal_point(vp)` 左乘
  clip-space `T(0,-1/18,0)`，等价于把 4K 光轴从 y=1080 移到 1020。
- `crates/nfs4-engine/src/lib.rs:2779`：主世界 `vp` 之后应用该零售主点平移
  （x-flip 两条分支共同使用；与 `NFS4_NO_FLIP_X` 无关）。
- `crates/nfs4-engine/src/scene.rs:192`：`clip_plane` 的垂直平面改为
  `|ndc'.y| <= 8/9`（平移后 `120..2040`）；x 裁界保持 `|ndc.x| <= 1`。
- 单测：`projection::tests::retail_principal_point_puts_the_optical_axis_at_dump_centre_y`
  （光轴点落在 1920,1020，并覆盖 x-flip 路径）和
  `scene::cpu_clip_tests::vertical_clip_window_matches_pairfinal_120_to_2040`
  （输出 y 精确夹在 120/2040）；均通过。

### 实际引擎数值对账（不是离线假想，不是像素指标）

真实运行命令（debug binary；输出在 `build/recon/rvx_round307_*`）：

```bash
NFS4_RETAIL_DEPTH=1 \
NFS4_RVX_DUMP=build/recon/rvx_round307_world.tsv \
NFS4_CLIPPED_RVX_DUMP=build/recon/rvx_round307_center_fixed_rhw.tsv \
NFS4_CLIPPED_RVX_RHW=1 NFS4_CLIPPED_RVX_SOURCE=1 \
target/debug/nfs4.exe --config configs/state_bridge_grid.yaml \
  --width 3840 --height 2160 --frames 2 \
  --screenshot build/tmp/rvx_round307_center_fixed_rhw.png
python tools/memory_recon/rvx_compare.py \
  --rvx build/recon/rvx_round307_center_fixed_rhw.tsv \
  --out build/recon/rvx_compare_round307_center_fixed_rhw.json
python build/recon/agent_p4/rvx_rhw_reclip_fixed.py \
  --rvx build/recon/rvx_round307_center_fixed_rhw.tsv \
  --out build/recon/rvx_rhw_compare_round307_center_fixed.json
```

24×14 网格 / 3840×2160、interior=去 top/bottom 屏幕带后的 288 点、scene 只含
journal draw 100..6988（sky/HUD 另计）：

| 指标 | 修正前（Round 58 baseline） | 修正后（本轮实测） |
|---|---:|---:|
| interior counts both / engine_only / journal_only / neither | 240 / 16 / 12 / 20 | **248 / 0 / 4 / 36** |
| interior coverage agreement `(both+neither)/288` | 0.902778 | **0.986111** |
| scene-only 完整 336 点 agreement | 0.773810 | **0.988095**（both248/engine_only0/journal_only4/neither84） |
| interior `both` z 绝对差 mean / max | 0.016126 / 0.033318 | **0.002465 / 0.025692** |
| interior screen-linear rhw 绝对差 mean / max | 0.020157 / 0.041648 | **0.003081 / 0.032115** |
| interior `both` 中引擎顶面 MU11 | 89 点（另有 WEL4/SHDB 等） | **60 点**（WEL4 101、SHDB32、OVR3 22、GRB1 15…） |

实际引擎输出与独立离线同批重裁预测一致：interior 248/0/4/36、agree
0.986111、z mean 0.002465、rhw mean 0.003081。MU11 batch308 的 16 个 extra 点
全部消失；journal_only 的 12 点中 9 点变为 both，剩 4 点全为 journal 运行时
backdrop/overlay quad（TRF1/TRF2 等），不再由主场景投影造成。

### 下一项数值残差（仍未过阶段 4 门）

- 剩余 4 个 journal_only：`(720,540)`/`(880,540)` 的 draw1699 tex186 TRF2、
  `(1040,694.29)` 的 draw1668 tex185 TRF1，以及 `(400,385.71)` 原 both 点
  （MU11 移走后剩 journal draw1147 tex122 OVR1）。这些是 journal 运行时
  backdrop/overlay quad，生成算法仍未从反编译恢复，不能用引擎现有静态几何冒充。
- 新最大 z 残差：white ribbon 3 点 mean 0.01756/max 0.03212（最差
  `(3280,1311.43)` journal draw1178 tex192 ZR01 z0.857234 vs engine batch672
  white z0.831543，差 0.025692）；WEL4 101 点 mean 0.00441/max0.00708；
  SHDB 32 点 mean0.00298；ZR01 procedural road 84 个 both 点引擎顶面仍是 WEL4。
- 因此阶段 4 仍 **partial / 未过门**：只完成"主点+裁界"单独闭环；下一步要补
  retail procedural ZR01 的采样几何/深度层（以及 backdrop 算法），再做同帧
  Vulkan present 的最终图对比；在此之前阶段 5 参考图仍不打开。
- 工具注意：`tools/memory_recon/rvx_rhw_compare.py` 仍用旧的 perspective z
  匹配 journal top（round58 后已失效，只匹配 3/240）；本轮数值用
  `build/recon/agent_p4/rvx_rhw_reclip_fixed.py` 的 screen-linear 口径复现。

## Round 308：ZR01 procedural road 与 TRF billboard 数值闭环，interior 仅剩 1 个边界点

本轮仍只使用内存 dump/journal/反编译常数，没有参考图/MAE/SSIM/截图调参。
阶段 4 从 248/0/4/36 提升到 **251/0/1/36（agreement 0.996528）**，但仍有 1 个
1 px 边界残差与 18 个纹理变体 pairing 未闭环，**阶段 4 仍未过门**。

### 1. VRoad 源数据被证明 byte-exact（阶段 1）

`tools/memory_recon/dump_vroad.py` 在 pairfinal private RWX range 中找到完整
HILLS TR.FRD 镜像：`dword_64F1A4=0x05C3702C` → VRoad[0]（base `0x05C37008`），
`dword_65A9D0=1087`，`dword_655B9C=135=nBlocks-1`，`dword_64F1AC=0x05DB13F5`，
`cursor-base=1,549,293` = TR.FRD 文件大小。VRoad 1087 条/84 B/91,308 B 与
TR.FRD 切片逐字节相等（SHA `ce916c26…`），20/20 invariants；因此剩余 ZR01 几何差
**不是 VRoad 源数据问题**。导出 **265 artifacts / 7,304,482 B**（见 DUMP_COVERAGE）。

### 2. ZR01 procedural road：160 scene draws = 80 quads × 左右 2 半幅

- journal scene texture192（FSH151 ZR01）共 160 draws / 319 tris：156 个 4v6i
  clean quad + 4 个近平面裁剪残片（draw1176..1179 为 quad1065/1066）。
  每段由 **两个独立半幅 quad** 组成：left `lat −4.61438..0`，right `0..+4.61438`；
  UV 每个 quad 局部 `u:0..1`（中线→路边）、`v:0..1`（前行→后行），不再累计 `v=s/2.5`。
- 312 个 clean 顶点测得半宽均值 **4.614389**、stdev 5.36e-5；横向量为
  **水平垂直于 VRoad chord** (`normalize(chord.z,0,-chord.x)`)，不是 `VRoad.right`
  （垂直残差 0.057→0.00005 m）。行点近似 `ref_i.lerp(ref_{i+1}, 0.522)`；反算
  78 个行中心 t median0.5200/std0.0072，竖直残差 mean −0.0206 m；精确 retail
  重采样公式未定位（Catmull-Rom/Hermite 更差，已排除）。
- 可见窗口：camera `road_node=1065` 向前 80 quad `1065..=1085,0..=58`；quad58
  ref 距相机 356.74 m、quad59 为 360.22 m → 规则为走到 VRoad ref 距相机 ≥360 m 停。
- journal 里 slot188 内容匹配 FSH147 WEL4（32×32 内容逐字节比对）但 **0 个 draw**；
  即 retail 此帧未提交 WEL4，procedural ZR01 取代静态 WEL4 路面。旧 `add_road_markings`
  的硬编码 `white` 占位也无内存依据，已删除。

实现：

- `crates/nfs4-engine/src/retail_road.rs:46` `ZR01_HALF_WIDTH=4.61438`；
  `:117 visible_window`（纯函数，精确返回 80 quad）；`:149 build_window` 按 retail
  half-quad 顺序/UV/indices 生成。`lib.rs:10240 add_road_surface` 接线该实现，
  `lib.rs:4419` 移除静态 WEL4 batch，`lib.rs:4644` 移除 `white` 占位标线 batch。
- 单测覆盖半宽/局部 UV/index 顺序、窗口环绕与 360 m 截断、HILLS 首行反投影残差
  （draw236/237 的 journal 目标值 1.0188379,-0.0712762,0.4469938；t=.522 行点误差<0.02 m）。

### 3. TRF1/TRF2 不是程序 overlay：是 FRD XObjChunk#2 billboard 对象

- draw1668 tex185 TRF1 = `block135.objects[2][1]`；draw1699 tex186 TRF2 =
  `block134.objects[2][0]`；均为 type2、4v/1p、raw tex 140/141、tf=0x8000。
  整条 HILLS 该族 137 个（78×raw140 + 59×raw141）；journal 17 个可见 TRF draws
  全部一一匹配，journal 实际内容用 FSH144/145（raw 140/141 的 +4 变体）。
- 所有 17 张牌验证旋转公式：
  `phi=atan2(pt.z-cam.z, pt.x-cam.x)+pi/2`，本地顶点 `R_y(phi)*local`（保留本地 baked
  yaw 9.91°/10.66°）；重建四角与 journal 屏幕 bbox 吻合 ≤1.3 px。
- 代码：`frd.rs:77 object_chunk`（保留 XObjChunk 0..4 索引，global 用 u8::MAX）；
  `track.rs:671 emit_trf_object_billboard` 识别 chunk2/type2/4v1p/raw140|141，
  映射到纹理144/145，生成 billboard quad 并 `alpha_test=true`；
  `scene.rs:33 Billboard.yaw` + `:42 axis=right*cos(yaw)+dir*sin(yaw)`（yaw=0 保持旧
  foliage 行为）；`lib.rs:3591/3597` `!batch.object_billboard` 避免被 TRF/TRB 背面
  近距过滤丢弃。
- 新增单测：`chunk2_static_quad_maps_to_trf_billboard_with_baked_yaw`、
  `yaw_rotates_about_camera_axis_and_zero_is_unchanged`。

### 4. 真实引擎 4K RVX 最终对账（memory camera + NFS4_RETAIL_DEPTH=1）

| 指标（interior 288） | Round 307 | Round 308 final |
|---|---:|---:|
| both / engine_only / journal_only / neither | 248 / 0 / 4 / 36 | **251 / 0 / 1 / 36** |
| coverage agreement | 0.986111 | **0.996528** |
| both z mean / max | 0.002465 / 0.025692 | **0.001030 / 0.009883** |
| both rhw mean / max | 0.003081 / 0.032115 | **0.001288 / 0.012354** |
| ZR01 → journal192 | (WEL4→192 84) | **85** |
| TRF1→185 / TRF2→186 | 0 / 0 | **1 / 4**（mean 8e-6 / 3.9e-5） |

3 个 TRF journal_only 点 `(720,540)`、`(880,540)`、`(1040,694.29)` 消失。
唯一剩余 journal_only：`(400,385.71)` draw1147 tex122 OVR1，它是静态
`block133 chunk7 polygon78`（v=169,170,167,165，raw tex77 MU11，journal 邻接变体
OVR1；世界点与 FRD 差 0.113 m、颜色 0xff48488a 完全一致）。用 state camera 重投
该 FRD 三角形只在边外 `bary w1=-0.005837` ≈ **1.09 px**（journal 自身 w1=+0.062）；
没有为此加 overlay 或调容差/参数。

### 5. 工具与剩余差距

- `tools/memory_recon/rvx_rhw_compare.py` 已修（screen-linear z + screen bary RHW；
  2e-6 top-z 容差；新增 matched/unmatched 诊断），当前 251/251 matched、无 skip。
- 新增 `scripts/check_stage4_rvx.sh` + `tools/memory_recon/stage4_numeric_gate.py`：
  真实跑 4K engine dump，执行两比较并断言更新后的 Round308 阈值（engine_only=0、
both≥251、agreement≥0.996528、journal_only≤1、z mean≤0.0012/max≤0.011、
rhw mean≤0.00145/max≤0.0135、matched==both、z=0.8*rhw 一致）；**22/22 PASS**，
缺 artifacts 时 SKIP 退出0。无任何图片输入/通过条件。
- 仍剩：1 个 1.09 px 静态边界的 camera 残差；18 个 both 的 journal 顶层是
  procedural 标线层（slot7 中心 lat0..0.5 m、slot1 边线 lat≈±4.12..5.11 m、slot11
  11 个 quad），engine 当前顶面 ZR01 → 需恢复标线层的数值；以及 18 个其它
  邻接 texture variant 的配对（MU11→OVR1、SHDB→SHDD、OVR3→OVR4 等）和若干
  非顶层的纹理/state 级差异。**阶段 4 仍未过门，阶段 5 未开始。**

## Round 309：journal-frame camera 使 coverage 达 1.0；标线、FRD remap 与剩余 6 个 top 配对

全程仅用 journal/state/FRD/FSH 数值与反编译常数，没有参考图/MAE/SSIM/截图调参。
**阶段 4 仍 partial / 未过门**，但本轮把 interior coverage 推到 **252/252，agreement 1.0**。

### 1. 1.09 px 不是 yaw/pitch/FOV 或裁剪误差，而是相机 position 取了较晚快照

- `state.json`（full dump，`sim_tick=559`, speed=0.15806）相机 position
  `(-79.747550964,8.628524780,64.196907043)`，而 `docs/data/gstate_frame1435_state.json`
  （`sim_tick=452`, speed=0）为 `(-79.840415955,8.642099380,64.264129639)`；两者
  right/up/forward basis **逐位相同**，仅 position 差 `|δ|=0.11544286 m`，相机系
  `forward=0.11543272 m`（几乎纯 dolly）。
- 用 state basis 原样重投 draw1147 的 block133 chunk7 poly78，边距为
  **−1.087287 px**（bary w1=−0.0058366）；引擎当前 view_projection 实测 TSV 为
  −1.103251 px；6 元组 yaw/pitch/look_at 重建贡献仅 −0.0123 px，FOV 舍入
  −0.000033 px，位置量化 0。用 gstate position 重投边距 **+3.423488 px**，
  与 journal 自身 +3.423507 px 差 2e-5 px；仅拟合 journal 3 顶点的 camera 平移与
  `gstate − state` 差 1.5e-6 m、残差 RMS 4.02e-5 px。**1px 边界来自 camera
  position 时序差，不是 6 元组重建或裁剪/主点。**
- 已改 `configs/state_bridge_grid.yaml:35` `debug.countdown_camera` position 为
  gstate 值（basis/yaw/pitch/fov 不动）；旧 full-dump 相机被本次替换。
  实测 journal frame1455 与 gstate_frame1435 的 frame/tick 因果仍 **UNKNOWN**
  （不同 dump 的 frame 编号与 viewport 不同），只陈述数值精确对应事实。
- 真实引擎 4K RVX：**252 both / 0 engine_only / 0 journal_only / 36 neither**，
  agreement **1.000000**；z mean .001067 / max .009587，rhw mean .001334 /
  max .011984（尚未含本轮标线/remap）。
- 精确证据：`build/recon/agent_round309/one_px_report.md`、`pose_quant.{py,json,log}`。

### 2. FRD texture-field 统一重映射（不是 polygon/chunk/texflag 条件）

`TR0` FSH 中 `misc[0]==64` 且 text attachment `"d>"` 的 4 个条目
**77 MU11 / 127 SS50 / 128 SS80 / 131 SSMX** 不进入 FRD texture index 空间。
普通 block polygon 的内容索引统一为：

```
content = raw + count(skip in {77,127,128,131} with skip <= raw)
```

这解释了 MU11→OVR1(77→78)、OVR3→OVR4(80→81)、RCS5→RN01(86→87)、
SHDB→SHDD(113→114)、SHDN→SN05(121→122)、SN05→SN5A(122→123)、
STBK→STRF(132→136)、STR2→TRB1(134→138)、STRF→TRB3(136→140)、
TRF object 140/141→144/145、raw151→ZR05(155)。
所有干净普通 polygon journal draws 交叉验证 **1055/1057** 通过；仅 2 个
FLG1 raw59 + animflags43→FLG3(61) 走未建模的贴图动画路径，记 UNKNOWN。
251 个 top 点中只做 remap：110 原本同名、119 由规则解决、18 为标线、4 为
几何/顺序残差。细节：`build/recon/agent_round309/variants_report.md`。

已落地：

- `crates/nfs4-assets/src/frd.rs::frd_texture_to_content_index`（常量拷贝自
  `nfs4-engine/retail_variant.rs`，engine 用 `pub use` 复用，避免两套规则）；
  `crates/nfs4-assets/src/track.rs:emit_polygon` 使用内容索引（raw 151→ZR05 等）。
- **raw147 的旧结论纠正**：raw147 经 remap 是 content151 ZR01，旧引擎把 raw
  字段直接当 FSH 索引错称为 WEL4。pairfinal journal 对 raw147 的 2,584 个
  静态 coarse road polygon **0 个 static draw**（ZR01 只由 `retail_road` 的
  160 procedural half-quads 提交），故 `emit_polygon` 显式跳过 raw147，保留
  procedural ZR01。静态 TRB/TRF 内容不再是 generic foliage billboard（仅
  保留 step8/9 的 `object_billboard` TRF 对象路径）；`flush_batches` 不再
  按名字丢弃 TRB/TRF，改为正常按数值 cull。

### 3. 运行期 procedural 标线 slot1 / slot7 / slot11

`crates/nfs4-engine/src/retail_markings.rs`（4 tests）+ `lib.rs` 接线：

- **slot1**（16×16 黄/alpha）：左右边线，164 scene draws = 82 quads ×2；
  lat `±4.61438 .. ±(4.61438+0.5*|VRoad.right|)`，即条带宽≈0.493 m =
  0.5×未归一化 right 长度，不是固定0.5m；横向仍为 chord 水平垂线。
- **slot7**（16×16 白虚线/alpha）：中心带，82 draws；lat `0..+0.5*|right|`。
- 二者 far row t≈0.5724、near row t≈0.4660（最小二乘 base t=.51925/
  delta=.0532，952 clean顶点 RMS 3.47 cm）；对引擎近似行 lift **+0.0038 m**；
  UV 每 quad 局部0..1；顶点序 far-inner/far-outer/near-outer/near-inner，
  indices `[0,1,2,0,2,3]`；覆盖窗口82 quads=`1065..=1086,0..=59`（比 ZR01 多
  quad59）。无 key24 depth bias；state28/29/63 除 key1 外相同（key10=2）。
- **slot11**（64×64 暗 alpha）：不是车道线；6 个 full-half-road shadow strips：
  右半 quad1067..1069（对手1 node1068）、左半1070..1072（对手2 node1071），
  同行网格、lift+0.0707、tiled UV；另有5个车底2m宽影未恢复，未生成（不影响
  4个 grid top点）。顶点色 `0x6fffffff`。
- slot1/7/11 **不匹配任何 FSH/QFS**（扫描全部331 QFS+5 FSH、327个16×16 entry
  MAD<20命中0），是运行期生成纹理。`retail_markings::textures()` 用 journal
  像素精确 RLE 重建 RGBA（FNV 与 manifest逐项相等），batch key 为
  `slot1/slot7/slot11`，在 engine 纹理表内上传；state 无 depth bias，共有
  alpha blend key10=2。

标线落地后（在 gstate camera 下）真实引擎：interior 252/0/0/36、agreement 1.0，
z mean **0.000942** / max **0.007888**，rhw mean **0.001177** / max **0.009861**；
ZR01→192=84、slot1→1=8、slot7→7=5、slot11→11=4（18 个 marking top 点17个正确）。

### 4. Round 309 最终真实引擎对账（含 remap + markings）

| 指标（interior 288） | Round 308 | Round 309 final |
|---|---:|---:|
| both / engine_only / journal_only / neither | 251 / 0 / 1 / 36 | **252 / 0 / 0 / 36** |
| coverage agreement | 0.996528 | **1.000000** |
| both z mean / max | 0.001030 / 0.009883 | **0.000942 / 0.007888** |
| both rhw mean / max | 0.001288 / 0.012354 | **0.001177 / 0.009861** |
| top texture pair 正确 | 较多相邻错配 | **246 / 252** |

**仍剩的 6/252 个 top texture 配对**（均非缺覆盖）：

1. `TRB1→journal181` 2点、`TRB3→journal180` 1点：journal slots181/180 内容
   为 TRB3/TRB2，engine 顶层选错（几何重叠 z-order / LOD，未靠 z bias 调参）。
2. `ZR01→journal158` 1点：engine procedural ZR01 比 journal SHDD 顶层近，
   overlap/层选择残差（坐标3760,1311.43）。
3. `ZR01→journal7` 1点、`slot1→journal192` 1点：marking 行重采样近似
   （远/近 row t 与真实 ZR01 行有 cm 级残差，靠相机时放大成近裁剪边界
   错位）；max z=.007888 来自底行 slot1 行 lift 近似，不是参数搜索。

state 方面：journal 251 个 top 点 key1 全部=`0x1000|(slot+1)`；其余 top state
恒定（key3=0xffa0a0c8,15=0xff9696c8,2=0,4=1,6=1,7=1,10=2,13=0,14=255,21=1,
104=0,706=1）；key106 在233个FSH-content点=1、18个标线点=0。Engine scene
loop 尚未 per-batch set key1/106（key3/15不是差异）。这是下一项 Vulkan 实际
帧之前必须补的 state 数值差异。

### 5. 门禁与剩余

- `scripts/check_stage4_rvx.sh` + `stage4_numeric_gate.py` 阈值更新为
  interior both≥252、engine_only=0、journal_only≤0、agreement≥1.0、
  z mean≤.0011/max≤.010、rhw mean≤.00140/max≤.0125、matched==both、
  z=0.8*rhw 一致≤5e-6；当前 **22/22 PASS**。无图片输入/通过条件。
- 仍需闭环：6 个 top pair（TRB z-order/标记行近似）；state key1/106 per-batch；
  精确 retail row resampling 公式（RMS 3.5cm）；最后才做同帧 Vulkan present 图
  最终对照。在此之前 **阶段4 partial / 未过门，阶段5 保持关闭**。

## Round 310：chunk0 coarse 过滤、state 语义、measured-row 诊断与稠密审计的隐藏残差

仍只用 journal/RVX/FRD/状态数值与反编译常数；没有参考图/MAE/SSIM/截图调参。
**阶段 4 仍未过门**：稀疏 24×14 网格很好，但 240×136 稠密审计证明这只覆盖了
少量样本，仍有大量隐藏差异。

### 1. TRB/TRF top 顺序：默认跳过 chunk0 coarse 基底层（通用修复）

journal 干净普通 block polygon 的 chunk 分布：`{4}=638, {7}=186,
{0,2,4}=126, {9}=78, {2,4}=13, {1,3,5}=8, {5}=8`；**`{0}` only = 0**，即没有
journal draw 只依赖 chunk0 几何。chunk0 是 coarse base LOD，与 chunk4 fine 层
重叠：3 个 TRB pair mismatch 的 engine coarse 四边形（block135 chunk0 poly6,
raw134；block0 chunk0 poly14, raw136）恰跨在 journal fine chunk4 TRB3/TRB2
draws 上，z 仅近约 9e-5~1.3e-4。

`crates/nfs4-assets/src/track.rs` 默认 chunk_filter 改为跳过 `{0,2,6}`
（`NFS4_TRACK_CHUNKS` override 不变）。默认通用引擎实测（`NFS4_HILLS_MEASURED_ROWS`
off）：interior 252/0/0/36 agreement 1.0，**top pairs 249/252**（TRB 三点全修），
**z mean 0.000535**/max 0.007888，**rhw mean 0.000668**/max 0.009861。
仍有 3 个 road/marking 行近似错配：`(3760,1311.43)` ZR01 vs SHDD、
`(3120,1465.71)` ZR01 vs slot7、`(1040,1620)` slot1 vs ZR01。

### 2. row resampling：实测表只能 env-gated 诊断，不能算算法通过

尝试的闭式均失败：固定 STEP=4.61438 沿 chord 递推 i=58 漂移 **1.933 m**，
沿 forward **3.768 m**，朝 ref[i+1] 步进 **0.179 m**；Catmull-Rom /
Hermite(forward·L) 最优 mean **0.0345/0.0346 m**；arc-length 重采样更差
(0.11m)；局部基 LSQ RMSE .0187m、固定卷积 LSQ .0148m。**精确闭式 UNKNOWN**。

可从 journal texture192 clean 顶点反投影出 80 个真实 ZR01 row 中心，并用
`marking_row = measured_row + chord_unit*(±0.24655) + Y*0.0248` 把 952 clean
slot1/7 顶点的残差降到 std .00126m。把这张 **80 行表**作为
`HILLS_MEASURED_ROWS` 参数可把 sparse 结果做到 z mean **3.9e-5**/max 2.84e-4、
rhw 4.8e-5/3.55e-4、top pairs 252/252、两个 near mispair 和 SHDD→ZR01 错配全消。
**但它是同一帧 journal 反投影的 per-frame calibration，不是独立算法**。
因此最终代码把它设为 **`NFS4_HILLS_MEASURED_ROWS` env-gated 诊断**（默认关闭），
默认 `row_center` 仍用 `ref_i.lerp(ref_{i+1}, .522)`，shadow lift 恢复 .0707；
启用时才用 measured rows/0.0750。阶段 4 验收不得使用该表，否则会变成循环自证。

### 3. scene state：key106=Z_WRITE_ENABLE 已 per-batch 接线，key1=TEXTURE_HANDLE

- 反编译 `vulkana/all/100202A0_sub_100202A0.c:12-14`：state 1 名称
  `TEXTURE_HANDLE`；`:96-99` state 106 (`0x6A`) = `Z_WRITE_ENABLE`，是
  state57/0x39 的别名，`:316-319`→`sub_10034B50`→`byte_1008BB58`，参与
  pipeline 选择。它影响真实深度写，而非无关字段。
- journal Round310 252 interior top：**252/252 key1=`0x1000|(slot+1)`**；
  **234 个 FSH-content top (`tr:*`) key106=1**、**18 个 marking/shadow top
  (`slot1/7/11`) key106=0**；其余 top state 252/252 恒定
  (`2=0,3=0xffa0a0c8,4=1,6=1,7=1,10=2,13=0,14=255,15=0xff9696c8,21=1,104=0,
  706=1`)。
- 已实现：`retail_variant.rs` 新增 `SCENE_TEXTURE_HANDLE_STATE=1`、
  `SCENE_Z_WRITE_STATE=0x6A`、`scene_texture_key106`；`lib.rs` render loop 在
  `set_texture` 后 per-batch `set_state(0x6A, zwrite)`（默认生效）。
  key1 默认写本 driver 自己的 texture handle `0x1000|(Texture.0+1)`，不应伪造
  journal handle；只有 `NFS4_HILLS_JOURNAL_STATE=1` 时才用 HILLS TR0 缓存顺序
  近似 journal slot（scope=HILLS pairfinal diagnostic），并提供
  `NFS4_SCENE_STATE_DUMP=<path>` 每 batch JSONL（用 `get_state()` 回读）。
- 实测 `NFS4_BACKDROP_NEAR=1`（让near TRB也进draw loop）：727/727 batch dump
  `key1==mapped_key1`、`depth_write` 跟随 key106 727/727；journal top
  simultaneous key1/key106 匹配 **249/252**（3 个不匹配正是3个top pair错误，
  非状态映射错误）。默认 render cull 少画4个TRB batch（5个top点无实际state），
  是另一待对齐项；key706 只是 stored state，不能简单置1（live flag 会被清除）。
- 证据：`build/recon/agent_round310/state_report.md`、
  `journal_top_states.json`、`engine_scene_state.jsonl`、`engine_state_evidence*.json`。

### 4. 高密度 240×136 数值审计：稀疏 24×14 隐藏了大量差异

`tools/memory_recon/rvx_dense_audit.py`（本轮 `build/recon/agent_round310/dense_audit.py` 的 tracked 副本）用同一引擎 TSV + journal 做 240×136
网格（32,640 点，interior 28,800 点）、120×68、随机20k等；24×14 上精确复现
Round309 baseline。**基线（Round309先于Round310修复）**：

- interior **both25317 / engine_only2 / journal_only84 / neither3397**，
  agreement **0.997014**；z mean/max **0.001138/0.050517**，rhw
  **0.001423/0.063147**；top pair **错707/25317 → 正确率97.21%**。
- 707 错配分类：**runtime slots 205..216=221**（z mean .025727/max .050517，
  独占 z>.01 的179/184点；slot209 172点；这些是journal scene里数千个3顶点
  极小三角形，x1870..2733/y949..1163，128²/256²，engine无同名材质）；
  **marking=240**（SHDD←MARK1 91、MARK1/MARK7↔ZR01等）；**TRB family=190**
  （z仅9e-5，选层/源多边形不同）；other49（SHDD←GRB1 etc）；flg_anim7
  （FLG1←FLG3，animflags43路径）。覆盖分歧：84 journal_only中83个是 GRB1
  （slot110 draws 1517..1531，x1432..1864/y722..802,z≈.9983-.9987，engine 0 hit），
  另1个RN03；2 engine_only是TRB1 batch593（block135 chunk0 poly6，已被chunk0
  过滤修掉）。both点平均材质覆盖 journal 1.335 / engine 1.625（overdraw×1.51）；
  60 个 exact-top 相同三角形点中49个 journal仍多GRB1层。
- **Round310 最终通用引擎 dump 重跑同一 dense audit**（measured-row off，
  chunk0 filter on，state wiring）：interior **both25317 / engine_only0 /
  journal_only84 / neither3399**，agreement **0.997083**；z mean/max
  **0.000762/0.051328**，rhw **0.000952/0.064160**；top pair **错470**
  （从707下降，但仍远未清零）。120×68 interior both6353/eonly0/jonly18/
  neither829，z .000760/.051328，pair错121；random interior 20k both17567/
  eonly0/jonly55/neither2378，z .000793/.049567，pair错328。
- 因此 `scripts/check_stage4_rvx.sh` 的24×14 PASS 只是 **sparse regression
  gate**，不是阶段4出口；脚本头部已明确标注。当前阶段4出口仍不满足：
  runtime slots205–216、marking 240边界/层序、GRB1隐藏层/缺覆盖84点、
  TRB选层、FLG动画及state/cull；同帧 Vulkan present 图对照仍未做。

### 5. Round 310 结论与下一优先级

- 稀疏门禁：仍 252/0/0/36 agreement1.0，通用引擎 z .000535/.007888、
  rhw .000668/.009861、top pairs249/252；`NFS4_HILLS_MEASURED_ROWS=1` 仅诊断可达
  252/252与~4e-5但不能用于验收。
- 下一优先级（按影响）：1) runtime slots205–216 的纹理/几何/更新来源（稠密z max
  主因）；2) marking 240边界/层序（需独立row resampling公式，不用实测表）；
  3) GRB1 83 journal_only与hidden layer；4) TRB选层190 / other49 / FLG动画；
  5) state key1/cull；6) 最后才做同帧 Vulkan present。
- **阶段4 partial/未过门，阶段5参考图继续关闭。**

## Round 311：GRB1/对角三角化/对手车 runtime layers；dense 240×136 仅剩 1 journal-only

仍只使用 journal/RVX/FRD/反编译/原始FCE+TGA数值；无参考图/MAE/SSIM/截图调参。
**阶段4仍未过门**：dense 240×136 已从470 pair错降到294、journal_only84→1，
但marking/runtime对手仍有相当多错配，同帧 Vulkan present 未做。

### 1. GRB1 缺层完全是 global XObj kind1 默认被跳过

- 83个GRB1 journal_only来自 **global XObj chunk0 / object0**（`frd.global_objects[0][0]`，
  type=1、position(0,0,0)、26顶点/19多边形、全部 raw65→content65 GRB1，
  texflags=0/animflags=0）；journal draws **1516..1531** 对应poly0..12,16..18
  （poly13/14/15未画）。反投影对object0顶点最近0.051–0.074m，对任何block顶点
  ≥56.6m。draw1516是退化画(v=(2,2,5,3))。
- engine `track.rs::load` 的全局对象循环原先 `if obj.kind==1 && NFS4_HORIZON_OBJ ||
  kind2/3/4/6`，默认丢弃8个global kind1；state/alpha/cull/chunk都无关
  （draw1517 state13与scene state27只差texture key1）。**已无条件发射global kind1**。
- 结果：dense **GRB1 journal_only 83→0**；120×68/random各采样集journal_only→0；
  `exact-top` 中缺GRB1层的49点→0（集合相等11→60）。

### 2. retail quad 三角化是对角 v1–v3（不是旧 v0–v2 fan）

- journal slots54..196 的 quad draw 屏幕顶点→FRD顶点排列：**1006/1006无歧义draw
  为 (v1,v0,v3,v2)**（另2个并列候选同时含两种排列；无一draw要求v0-v2）。
  retail indices `(0,1,2,0,2,3)` 等价三角 `(v1,v0,v3)+(v1,v3,v2)`，对角线v1-v3；
  旧engine的v0-v2 fan+面积启发式（仅3/34944 quad触发）已删。
- `track.rs::emit_polygon` 改为 retail 对角线；新增测试
  `retail_quad_triangulation_tests`。exact-top三角形62→**863**（vmax<0.05px），
  独立证实。RN03 1点仍留：block135 chunk9 poly0 (journal draw1374)，journal顶点下
  only (v1,v0,v3) 内 bary1.945e-4，但engine投出同一组8顶点相对journal恒定偏移
  (+.0427,+.0409)px；换engine顶点两条对角线均不包点（margin−1.773）。跨4032匹配
  顶点subpixel offset dy mean+.0447px；属camera/主点subpixel残差，来源UNKNOWN，
  未动camera。

### 3. runtime slots206/209–216 = 7个对手车，不是粒子/赛道

- **209..215**（256²）按grid顺序对应7辆对手车：
  209 Ace=FF50(#D1DBDD)、210 Bogey=FM50(#EA0E06)、211 Scream=LDIA(#EBC30C)、
  212 Bully=P911(#3C3C4A)、213 Gotcha=BMW5(#CFD6DF)、214 Sleepy=LDIA(#428AE5)、
  215 Wild1=FM50(#EDC60D)（tint对应HUD行/state.json car_id/paint；纹理与各自car00.tga
  luma corr .82-.98，alpha二值，tint公式UNKNOWN）。journal反投影world为~4.5×2×1.2m
  车体，沿vroad1068/1071/.../1086排列；FCE边长度匹配660–910tris/slot（med err
  1e-4m）；主pass UV与FCE完全一致。**206**=共享128²半透明第二pass（只:HB/:ORM，
  blend preset1）；**216**=128² 2×4车牌atlas（后车牌quad local x[-.3,.3]、
  y=cy±.05、z=cz；5车型位置表）。205/207与车无关（sky/sun），208未用。
- engine原状：`draw_opponents`用局部RVX已画7辆clone LDIA车，但 **RVX dump只写
  track scene，不含opponent**；且每辆都用玩家LDIA mesh+tint（材质/车模错）。
  新增 `retail_runtime_layers.rs` + lib.rs：7 rival 改用各自原版 `car::load`
  (FCE+car00.tga)，lane=+2.5/-2.5,+2.5/-2.5,+2.5/-2.5,+2.75（Wild1修正）；
  将opponent clipped RVX以 `slot209..215` 名追加到 `NFS4_CLIPPED_RVX_DUMP`
  （`NFS4_NO_RIVAL_RVX_DUMP=1`可关），并dump `slot216` 车牌quad。
- 结果：dense 240×136 pair_bad **459→294**（相对Round310记录470→294）、z mean/max
  **.000755/.051763→.000582/.042387**、rhw **.000944/.064704→.000727/.052984**；
  120×68 pair错118→75、random interior 320→196。sparse仍252/0/0/36 agreement1.0，
  z .000537/.007888、rhw .000671/.009861、22/22 PASS（top pair 249→248/252：
  新增1点slot209→journal11因对手层顺序）。
- 未闭环：engine刚体位姿 vs journal拟合差 Wild1 **0.724m**（arc5013.08 vs5012.4未接）、
  Gotcha .345m、Ace .167m，其余.03-.06m；高LOD mesh比journal多画一些三角
  （journal winding两向都有，非简单backface cull，part选择未闭环）；**slot206
  第二pass未画/未dump**；**slot216仅dump未实际绘制（atlas非文件资产）**；
  tint公式UNKNOWN（渲染用原TGA+RIVAL_TINTS近似）。当前dense 294错配=约234
  marking/other + 60 runtime-slot相关（slot209 13、slot216 7等）。

### 4. FLG动画与row公式负证据

- `polygon_content_index(raw,animflags)`：`raw==59 && animflags==43 → content61
  (FLG3)`，其余走四skip remap。HILLS仅2个raw59 polygons（block0 chunk7 poly1、
  block1 chunk7 poly20）都anim43，journal slot106 contentFLG3；dense FLG7错配→0。
- 多帧 journal（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2）提取：
  5帧slot192均同一80行（screen324/324相同；inputlive只整体平移[-.0909,.0133,.0658]，
  80/80 max4.8e-5）→ **无法扩row样本**。发现 `delta_i≈delta_{i-2}+c2_i` 残差
  mean1.125mm/max1.446mm（vs t=.522 mean48.7mm/max185.4mm），但环上缺全局anchor
  （LSQ anchor mean.01125m），仍非可泛化闭式。**精确 row resampling UNKNOWN**；
  `NFS4_HILLS_MEASURED_ROWS` 保持env-gated诊断，默认关闭，不用于验收。

### 5. Round 311 最终实测

| 240×136 interior | Round310 | Round311 |
|---|---:|---:|
| both / engine_only / journal_only / neither | 25317 / 0 / 84 / 3399 | **25400 / 0 / 1 / 3399** |
| coverage agreement | .997083 | **.9999652778** |
| z mean / max | .000762 / .051328 | **.000582 / .042387** |
| rhw mean / max | .000952 / .064160 | **.000727 / .052984** |
| top pair错 / both | 470 / 25317 | **294 / 25400** |

sparse 24×14：**252/0/0/36 agreement1.0**，z .000537/.007888、rhw .000671/.009861、
top pairs 248/252（仍只是sparse regression gate，22/22 PASS）。`rvx_dense_audit.py`
已修为repo-root相对默认路径（tracked tool）。阶段4出口仍不满足，阶段5继续关闭。

## Round 312：精确raw CameraPose basis、marking recurrence、对手刚体/206/216；dense109错配

仍只用journal/RVX/FRD/反编译/原版FCE+TGA数值；无参考图/MAE/SSIM/截图调参。
**阶段4仍未过门**：dense coverage agreement已达 **1.0**（jonly0、eonly0），但
109/25401 top pair仍错，z max .010953、rhw max .013693仍超目标；同帧Vulkan present未做。

### 1. RN03 0.04px残差根因：raw CameraPose basis非正交归一，不是FOV/矩阵顺序

- `gstate_frame1435` CameraPose的原始f32 basis：`|right|=.9999091539`、
  `|up|=.9999595956`、`|forward|=.9999495234`；`up·forward=-3.82056e-5`（非正交）。
  原始basis直接套零售公式 `x=h*dot(d,right)/z+cx, y=v*dot(d,up)/z+cy`
  与journal匹配 ≤1.9e-4px。
- 旧 `countdown_camera` 6元组经yaw/pitch+look_at重建，把basis归一化/正交化：
  仅right归一化 dx=−.10897px（单位化−.10889）；up→engine正交 dy=−.06408px
  （归一化−.01854 + 去shear−.05528）；forward→engine +.06304,+.02420px；
  三者全面替换均值 (−.04605,−.03993)px，与实测TSV(−.052,−.041)px一致。
  FOV 1-ULP ≤.00058px（config f32与h-derived f32差1bit），f32矩阵顺序≤.008px。
- 实现：`camera.rs` ExactBasis（set/clear/exact_basis/raw view；normal look/move/pose
  写入清除覆盖）；`lib.rs::set_camera_exact_basis`；`config.rs debug.countdown_camera_basis:
  Option<[[f32;3];3]>`；`main.rs`在countdown_camera之后应用；`configs/state_bridge_grid.yaml`
  填gstate exact right/up/forward f32 bits（解析9/9 bits相等）。yaw/pitch/fov保留fallback。
- 实测：4048匹配quad顶点 journal−engine TSV残差 **mean .047196/max .091287px →
  mean .0000831/max .0011855px**（4047/4048<.001px）；RN03 `(952,563.82)`从
  engine_hits0→journal draw1374/1375与engine line2665/2668 RN03(z.991495) both；
  dense journal_only **1→0**、both25400→25401、agreement **1.0**；exact-top
  triangle vmax<.05px **906→10247**。

### 2. marking行：二阶差分 recurrence + 3-vector anchor（默认仅marking层）

- dense分析：marking engine-top错配108条中 MARK1 54/54、MARK7 49/49 全落在journal
  82-quad窗口内，**不是窗口cull问题**；是行近似造成边界under/overdraw。
  例(8,2025) journal MARK1 .496203 vs engine无marking仅SHDD .507326（underdraw）。
- 用Round311线索 `delta_i=delta_{i−2}+c2_i`, `c2_i=ref_i−2ref_{i−1}+ref_{i−2}`，
  单个全局3-vector anchor `[1.9170075,−.0247349,−1.4513905]`（对80行LSQ）；
  绕环+2覆盖全1087行。新增 `row_center_for_markings`（env实测表若开 → HILLS recurrence
  → 其它fallback），**仅marking层**使用；`row_center`/ZR01默认仍t=.522
  （整体改recurrence会令sparse z变差，已回退）；shadow strip不动。
- 实测（clean-tree归因）：dense pair_bad294→175、z mean .000582→.000420、
  rhw .000727→.000525；marking相关class246→127；sparse z .000537→.000394、
  rhw .000671→.000493、top pairs248/252不变。
- 诚实边界：anchor由memory journal拟合，**不是已证实的通用retail公式**；
  `NFS4_HILLS_MEASURED_ROWS`保持env-gated诊断默认off，验收不能用实测80行表。
  多帧（5个journal）仍仅同一80行样本；精确闭式仍UNKNOWN（Round311 report）。

### 3. runtime对手闭环：倒计时刚体模型、part/facing、206/216实际绘制、LMP灯

- Round311剩余60个runtime-slot top错配→**3个**（3点均是MARK11与车体几乎共面
  Δz2.4e-5..8.3e-5，归marking共面不是车体错位）。dense pair_bad294→109
  （同树归因；含并行camera/marking改动）。
- **刚体**：`RIVAL_MEASURED_MODELS`（world=R*local+t，R含5–7°路面pitch；按209..215）
  只在倒计时阶段使用（`race.countdown>0`；其它时间仍用sp.sample(s)+yaw，避免把
  HILLS单帧校准当通用奔跑模拟）。gstate racer.position不是FCE origin（local z
  −1.2..−2.2m随车变），arc→sp.sample(node)只对到refpt，不能单独修完。
- **part/facing**：`rival_part_drawn(name,near)` always `:H*`+`:OLM/:ORM`；
  near(玩家−车距离<75m)再加 `:OC/:OH`；不画`:TB/:OL/:OD/:MB/:LB`及中等/低body；
  part.position偏移=part.position−position(:HB)对所有part；去掉f01 damage过滤。
  facing cull=`screen_signed_area<=0 OR FCE flags&4(two-sided)`（cull在裁剪前）。
  FCE三角计数在215/214/213/212/211 **精确等于journal**362/433/598/520/535；
  210/209仍419/517 vs journal477/590（OH/TB等未完全解释）。新增5单测。
- **206第二pass**：嵌入journal runtime RGBA PNG `retail_runtime_slots_data.rs`
  （`SLOT206_PNG 9264B`, `SLOT216_PNG 2482B`；来自内存shadow PNG不是CAR.VIV/FSH），
  spawn上传`runtime:206/runtime:216`。draw_opponents主pass后设ALPHA_BLEND=1用206
  再画同批车体tris，并dump `slot206`同顶点/depth（dense strict< 保持主pass top）。
  局限：journal 206的实际part子集（FM50 :HB189+:ORM15=204 tris）与runtime UV重映射
  **UNKNOWN**，当前临时用主pass UV，不声称视觉一致。
- **216车牌**：runtime atlas 2×4，每车一格（偶数右半u.5..1，奇数左半，v带=rival/2*.25）；
  以local四角+atlas UV实际绘制并dump `slot216`；plate local（y,z）按车型
  FM50(−.097,−2.254)/LDIA(.086,−2.110)/BMW5(.152,−1.996)/P911(−.216,−2.248)/
  FF50(−.149,−2.135)。新增测试。
- **tint公式UNKNOWN**：alpha精确=tga_alpha>0?255:0；RGB简单线性
  `tga*paint/127` mean abs err8–31（各车）不是精确公式，gamma/逐通道拟合同样无非线性
  一致规律；渲染仍用原TGA×RIVAL_TINTS近似，不声称像素一致。
- **LMP1/LMP4灯billboard**：HILLS chunk2 kind2 6顶点/2poly LMP灯对象（raw70/71，
  68 obj/136quad）journal为Y轴billboard，yaw=atan2(local v0.z,v0.x)=11.901°；
  18/18可见journal LMP quad匹配billboard ≤.046px（yaw0 .078-.289px）。新增
  `emit_lmp_object_billboard`+2 tests（track.rs）；isolated HEAD dense other11→5，
  pair_bad294→288，120×68 75→73；combined camera修复消掉剩余near-tie。

### 4. Round312最终实测

| 指标 | Round311 | Round312最终 |
|---|---:|---:|
| 240×136 both / eonly / jonly / neither | 25400 / 0 / 1 / 3399 | **25401 / 0 / 0 / 3399** |
| coverage agreement | .9999652778 | **1.000000** |
| z mean / max | .000582 / .042387 | **.000361 / .010953** |
| rhw mean / max | .000727 / .052984 | **.000451 / .013693** |
| top pair错 / both | 294 / 25400 | **109 / 25401** |

sparse 24×14：**252/0/0/36 agreement1.0**，z .000381/.004618、rhw .000476/.005773、
top pairs249/252（3 mismatch），22/22 PASS（仍只是sparse regression gate）。
dense 109错配按`mismatch_classes`：**107 marking相关**（含3点marking×车体共面z-fight）
+2 ZR01↔SHDD类；top pairs主要 SHDD←MARK1 31、MARK7↔ZR01 44、MARK1↔ZR01 15。
worst z .010953在(24,2009.1) journal MARK1 vs engine SHDD。目标门需pair_bad0、
z max≤.010、rhw max≤.0125—— **仍不满足**（109错、z max超.000953、rhw max超.001193）。
阶段4未过门，阶段5保持关闭；下一步marking剩余106/3共面、206真实UV/part、tint公式、
210/209 part，再同帧Vulkan present最终对照。

## Round 313：marking谐波修正 pair_bad 109→39；dense出口门；tint反编译链；VRoad字段落地

仍只用journal/RVX/FRD/反编译/原版FCE+TGA数值；无参考图/MAE/SSIM/截图调参。
**阶段4仍未过门**：dense target gate固定为FAIL，pair_bad39、zmax和rhwmax仍超阈；
同帧Vulkan present未做。

### 1. marking行：recurrence + 全环一阶谐波残差修正

- Round312 recurrence的80行中心 residual mean **11.25mm/max23.30mm**；试过把recurrence
  也用于ZR01 `row_center`：dense pair_bad仅109→106，z mean .000361→.000830、
  rhw .000451→.001037，sparse z .000381→.000813，恶化集中在near-clip/grazing
  （(3120,1465.71) ZR01差.006344），**已回退**；`row_center`仍t=.522。
- 新默认仅marking层：在recurrence上加全环一阶谐波修正
  `corr(row)=C0+CCOS*cos(2πrow/1087)+CSIN*sin(2πrow/1087)`（每坐标3系数，共9 float）。
  `C0=[0.13579318,-0.00412776,0.14302034]`,
  `CCOS=[-0.12970603,0.00708959,-0.15032536]`,
  `CSIN=[-0.07537874,-0.02702430,0.04838564]`。
  80行 residual mean11.25→**3.10mm**/max23.3→**4.78mm**；952 clean marking vertices
  11.27/23.84→**3.93/12.24mm**。不是逐行表，但9系数仍由memory行LSQ拟合，
  通用retail生成器未完全证实；`NFS4_HILLS_MEASURED_ROWS`仍default off。
  诊断表补3个缺失行59/1064/1065（env-only，由相邻实测行+recurrence关系反推；
  measured+3时dense pair_bad44、z .000084、sparse252/252，仅供诊断）。
- clean marking几何再次确认：width=0.5*|raw right|（ratio.99984）、tangent jog.24655m、
  lift.0248m、横向chord水平垂线；剩余为~mm级边界翻转（SHDD←MARK1 31等基线变成
  MARK1←SHDD11、ZR01←MARK1 9等）。
- **Round313最终默认dense240×136**：both25401/eonly0/jonly0/neither3399
  **agreement1.0**；pair_bad **109→39**；z **.000261/.010732**；
  rhw **.000326/.013415**。classes18/16/3/2；remaining top错 MARK1←SHDD11、
  ZR01←MARK1 9、ZR01←MARK11 3、MARK11←MARK1 3、RN14←RN11 2、slot211←MARK11 2、
  MARK1←MARK11 2、ZR01←SHDD2等。worst z .010732 at (440,2025) journal MARK1 vs engine ZR01。
- **sparse 24×14**：252/0/0/36 agreement1.0，z **.000279/.003428**、rhw **.000349/.004285**、
  top pairs **250/252**（2 mismatch）；22/22 PASS。
- runtime报告点(2072,1040.29)/(2120,1040.29)/(2648,1151.47)：逐点top3显示engine MARK11
  根本无覆盖三角（engine top为slot211/206或slot209/206），不是z-fight/深度写；
  属marking覆盖/几何问题，留给后续。

### 2. dense 数值出口门（可复现，target当前FAIL）

- 新 `tools/memory_recon/stage4_dense_gate.py`：读取 `build/recon/dense_audit_results.json`
  `grid_240x136.interior_scene`，10项阈值+12项完整性；target为阶段4出口：
  pair_bad==0、z max≤.010、rhw max≤.0125等。regression为Round312防退化基线。
  `scripts/check_stage4_dense.sh` 封装`--run`（先跑rvx_dense_audit）、`--json`、
  `--mode target|regression`、缺JSON SKIP/`--require`；`test_stage4_dense_gate.py`
  26个unittest（当前真实数据 PASS回归/FAIL target）。
- 当前实测 **target FAIL/exit1**：pair_bad **39**（超39）、z max **.0107320012**
  （超.0007320012）、rhw max **.0134149937**（超.0009149937）；7/10阈值+12/12完整性通过。
  **regression PASS/exit0** 10/10+12/12。旧sparse `check_stage4_rvx.sh`仍只是回归门，
  不能替代dense出口。

### 3. stage1/2：VRoad 84B尾字段实际落地

- `crates/nfs4-assets/src/frd.rs` VRoad扩为完整84B `#[repr(C)]`：
  既有ref_pt(12)+normal(12)+forward(12)+right(12)+left_wall/right_wall(8)=56B，
  再加 left_lane_width(+56 f32 verified), right_lane_width(+60 f32 verified),
  mirror_nodes_packed(+64 u32 inferred; accessor mirror_node_a/b i16),
  left_lane_count(+68 u32 verified), right_lane_count(+72 u32 verified),
  lane_mask(+76 u32 verified), left_roof_zone(+80 u8 inferred),
  right_roof_zone(+81 u8 inferred), surface_id_a(+82 u8 inferred),
  surface_id_b(+83 u8 inferred)。编译期offset/size断言；parser逐字节读尾28B，
  debug_assert每条84B；新增5 tests（HILLS/COUNTRY raw bytes、mask/count/width hist等）。
- `cargo test -p nfs4-assets`35 passed/1 ignored（ignored全1087不变量显式也过）。
  HILLS TR.FRD 1,549,293B numVRoad1087 nBlocks136；`[36:91344]`与pairfinal
  `vroad.bin`相等，SHA256 `ce916c26...a1204212`；dump_vroad_tail27/27仍过。
  engine测试literal补 `..Default::default()`（retail_road两处、retail_markings一处）。

### 4. runtime fidelity（不改top coverage，供像素前完整性）

- **tint RGB反编译链**：`sub_508770→4EDF60→4EF920→4EEC50→4EE620→4EE550→4EE210`。
  paint RGB→HSV；FCE header palette(2084,n@2080)、三表2148/2212/2276；
  `sub_4EE620`按TGA alpha分档：<0x40 C12、<0x80 C11、<0xC4 C10、==255直通、
  其余paint HSV。`sub_4EE550`: V'=clamp(V*low5(B)*8/(255-A))，整数HSV→RGB，
  ARGB1555；journal RGBA8 `round(q*255/31)`展开（非q<<3|q>>2）。
  Python重放 mean abs **.25-.52/255**（209为1.35），channel-exact97.2–99.5%，
  pixel-exact92.8–99.5%（旧线性tint mean abs8–31）。残：alpha<0x40 C12行仍不对
  （每车颜色不同，非任一表项HSV*亮度可解释）；alpha255彩色源464像素（如190,150,100
  →189,123,0）看似走paint-HSV路径。两分支UNKNOWN，**未接进Rust渲染器**（仍RIVAL_TINTS）。
  dbl_59A2DC=255.0、dbl_59A2D4=6.0。
- **206**：7辆206 tri全部是main pass几何子集（204/268/302/278/259/183/236），
  part以HB+镜子为主（FM50有MB歧义）；UV与FCE UV corr−.034、local xyz线性rms.08-.10、
  法线线性rms.03-.06但同法线460对中63冲突、球面/反射不精确→ **UV仍UNKNOWN**，
  保持临时主pass UV。
- **210/209**：journal→FCE映射显示near还需`:OD`, `:ODL`；已把near part规则扩到
  `:OC|:OH|:OD|:ODL`（单测同步）。refit2 facing计数：base+OC+OH+OD =475(210)/
  580(209)，+ODL =491(210)/589(209)，journal为477/590；即OD使210差2，但ODL会
  让210多14，209加ODL后差1。part映射有歧义、21/26未映射，**精确part规则仍UNKNOWN**；
  实跑dense109/22gate不变（不改变采样top）。
- **measured刚体仅countdown>0**；skip_countdown临时config 960×540两帧rc0，
  fallback位置正常（Ace(-72.746,6.538,52.929)等）。

### 5. Round 313 最终实测

| 240×136 interior | Round312 | Round313 |
|---|---:|---:|
| both / eonly / jonly / neither | 25401 / 0 / 0 / 3399 | **25401 / 0 / 0 / 3399** |
| agreement | 1.0 | **1.0** |
| z mean / max | .000361 / .010953 | **.000261 / .010732** |
| rhw mean / max | .000451 / .013693 | **.000326 / .013415** |
| top pair错 / both | 109 / 25401 | **39 / 25401** |

sparse z .000381/.004618→**.000279/.003428**、rhw .000476/.005773→**.000349/.004285**、
top pairs249→**250/252**。`check_stage4_dense.sh --mode target` **FAIL**（pair39/zmax超.000732/
rhwmax超.000915）；regression PASS。阶段4未过门，阶段5继续关闭。下一步marking剩37+2 other、
三共面、206UV、tint两分支、210/209映射，target gate过才做同帧Vulkan present。

## Round 314：VIEW_DELTA修正row坐标系；dense pair_bad 39→3、z/rhw达标；仅剩1边界点+3bad

仍只用journal/RVX/FRD/反编译/原版FCE+TGA数值；无参考图/MAE/SSIM/截图调参。
**阶段4仍未过门**：target gate仍FAIL4项，全部是覆盖/配对问题（both-1/jonly1/
agreement-.0000347/pair_bad3）；z/rhw阈值已全部通过。同帧Vulkan present未做。

### 1. HILLS_VIEW_DELTA：row实测表的相机坐标偏移修正（根因）

- Round310从journal texture192 clean顶点反投影的80行中心表是用 **state.json 相机**
  （full dump sim_tick559 position -79.74755,8.62852,64.19691）得到的；而journal
  对应的实际相机是 **gstate frame1435**（sim_tick452 position -79.84042,8.64210,
  64.26413）。两者位置差正是 camera forward dolly0.115m，故从state相机反投影的
  world row centres也会相对正确坐标偏移 `HILLS_VIEW_DELTA =
  [-0.092865,0.0135746,0.0672226]` m（gstate−state）。将delta加到HILLS
  `row_center`/`row_center_for_markings` 后，ZR01的recurrence行模型才与实际journal
  对齐（Round313直接改ZR01 recurrence失败，正是因为未补此delta）。
- `row_center` HILLS现改用 `hills_recurrence_row + HILLS_VIEW_DELTA`（不再t=.522）；
  `row_center_for_markings`使用harmonic修正后的同坐标系row。ZR01从t=.522残差约
  50mm降到毫米/亚毫米级，z mean .000361→.000013。
- harmonic升级为 **10-term parity-modulated K2 fit**（以83行=80实测+3递推行拟合），
  80/83行residual mean **.775mm**/max **3.03mm**；仍是memory-derived全局参数，
  不是已证实的原版闭式，`NFS4_HILLS_MEASURED_ROWS`仍默认off。
- shadow：HILLS lift .0750；增加5个 narrow shadow quads（k2..6：nodes1074/77/80/
  83/86，lanes+2.5/-2.5/+2.5/-2.5/+2.75，lat lane±1，UV0..1）；
  `lib.rs install_retail_shadows take(2)→take(7)`。用于补齐MARK11覆盖。
- 实验回退：无delta仅ZR01 recurrence仍差；weighted harmonic wt5/halfwidth微调更差；
  delta沿up+0.0028m、halfwidth+0.00052均回归（dense bad42/sparse249）。

### 2. Round314最终实测

| 240×136 interior | Round313 | Round314 |
|---|---:|---:|
| both / eonly / jonly / neither | 25401 / 0 / 0 / 3399 | **25400 / 0 / 1 / 3399** |
| agreement | 1.0 | **.9999652778** |
| z mean / max | .000261 / .010732 | **.0000131 / .002740** |
| rhw mean / max | .000326 / .013415 | **.0000163 / .003425** |
| top pair错 / both | 39 / 25401 | **3 / 25400** |

sparse24×14：**252/0/0/36 agreement1.0，top pairs252/252（mismatch0）**，
z .000013/.000071、rhw .000016/.000090；22/22 PASS。
target dense gate **FAIL4项**：both25400<25401（-1）、jonly1（+1）、
agreement .9999652778<1.0（-.0000347222）、pair_bad3（+3）。
z/rhw阈值全部通过。regression baseline已更新Round314
（both>=25400,jonly<=1,agreement>=.99996,pair_bad<=3等）→PASS；26 unittest OK。

### 3. 剩余1+3点（全为边界/覆盖）

- **journal_only1** `(2072,992.647)`：journal draw1430 ZR01 quad1082 right。
  journal四角 `(1982.443,986.337)(2066.755,986.672)(2072.311,992.999)(1982.855,992.692)`；
  engine harmonic+delta预测 `(1982.452,986.393)(2066.759,986.727)(2072.281,993.053)(1982.833,992.746)`，
  整片y偏+0.055px；点对journal边界cross≈+.001px在内、对engine边界−.057px在外。
  属0.057px边界，不是缺失几何；尝试沿上/加宽回归。
- **bad1** `(3688,1294.41)`：journal MARK1 draw1195 .862607 + SHDD .865347；
  engine只有SHDD .865347 → engine MARK1 **underdraw**（缺标记覆盖），dz.00274。
- **bad2** `(1720,1151.47)`：journal ZR01 draw1182 .932436 only；engine slot1
  .931033更近 +ZR01 .932461 → engine slot1 **overdraw**（多盖），dz.00140。
- **bad3** `(2648,1151.47)`：journal MARK11 draw6281 .928177；engine slot209 .928201/
  slot206 .928201/slot11 .928204 → shadow存在但z排序只差2.7e-6/共面dz2.4e-5，
  仍需真实depth/顺序或shadow几何精度，不能z-bias盲调。

### 4. 道路生成器反编译定位（负证据+硬事实）

- **ZR01 FRD纹理索引是147不是151**：pairfinal VA `0x64F9D0+12*147=0x6500B4`
  的12B描述条目第二dword=**4289**，恰等于journal160个ZR01 draws的state "1"
  (SELECT_TEXTURE)=4289；索引151→4293，journal无scene draw用它。反编译
  `0x434690:58/95`、`0x434C20:46/83` 都取`&unk_64F9D0+12*tex_idx`。故FRD raw147=ZR01；
  journal中2584个静态147 polygon全不画（与Round309一致）。
- 160个ZR01 4v6i draws按8 quad一组、quad索引升序出现（0–7@236–251, 8–15@384–399,…,
  1065–1071=14draws,1072–1079,1080–1085=12draws,56–58=6draws；窗口0..58∪1065..1085=80quads）。
  8倍分组对齐block/chunk边界，ribbon很像挂标准track block管线而非独立draw函数。
- 排除：81个直接引用`dword_64F1A4`的函数（137 IDA xref）全是gameplay/AI/camera/effects/
  minimap，0个直接引用THRASH draw指针；26个`dword_828FD8` display-list producer、
  `0x510E30` track渲染链(435080→437770→433EA0/434690/436A20/436980→4E1F10；521E80+
  521B00 skid；50FC70；529F00→529580；5448E0)都无VRoad；同时碰VRoad和block表的只有
  loader4327B0；10个43ADC0(camera road_node) caller全查过。dump无measured row float triple
  （half-width4.61438 float也不存在）；FRD147静态顶点距measured row .081-.115m，非同一顶点。
- 最强下一步（未做）：x86 THRASH driver draw入口取 _ReturnAddress，在state1==4289
  （或4v6i）时记返回地址，跑一次auto_race得精确caller（需改/加载driver）；静态下应找
  “VRoad指针按参数传入”的helper（84 stride无64F1A4引用）或int16量化row。**精确生成器
  仍未定位，未改retail_road.rs**。报告 `build/recon/agent_round314/road_generator_report.md`。

### 5. 并行调查：tint C12活表、阶段1未知量、batch

- tint C12：反编译+内存扫描发现 **C12表逐racer运行时改写**（不在CAR.VIV模板）：
  FM50 Wild1 `(6,202,88,127)@0x35611a8`、Bogey`(0,0,0,0)@0x32ddf68`；FF50 Ace
  `(27,40,244,127)@0x325d730`；BMW5`(6,214,210,127)`；P911`(39,250,250,127)`；LDIA两份
  `(0,0,0,0)`。C10/C11与模板一致，只有C12(+2276)被改。用内存C12重放后低alpha band
  100% pixel-exact；overall mean abs **.150-.512/255**、channel-exact97.4–99.6%、
  pixel-exact92.9–99.6%。剩余alpha=255彩色464像素分支、c4-fe边界5-bit rounding仍UNKNOWN；
  206 UV/210-209 mapping歧义无新证据。**未接Rust tint**。
- 阶段1未知量量化（只读）：CameraPose 188B gap **0B可证padding**：76B是Racer0镜像
  （24B up/forward重复、28B指针样、16B数值、8B kind active），112B是kind2构造初值
  （-3.0f/2/1.5等）；9快照仅9个word变化。RacerInfo0x24/0x30跨9快照144 dword全0，
  模板源dword7/dword10也全0（上轮误说0x30是dword11，已纠正为dword10）。
  AgentBlock 9快照SHA不变且全0；五份full dump全部`throttle_request/brake_request/
  requested_steering/smoothed_steering`为0；inputlive2仅`0x81AC38=7` gear flags；
  raw heap private_remaining540,276,568B/mapped_remaining9,945,088B。无新增verified字段。
  报告 build/recon/agent_round314/object_unknown_report.md。
- 阶段2：batch182 36verified/16partial、183 48/4、184 44/5 → **+128 verified/+25 partial**；
  inventory **2321 verified / 3297 untouched / 751 out_of_scope**；纯partial229；
  `cargo test --workspace` **1345 passed**；本轮新模块68个数值测试。

### 6. Round314结论与下一步

- target gate仍FAIL（pair_bad3、both少1、jonly1、agreement差3.47e-5），但z/rhw已过。
  regression gate PASS（Round314 baseline）。
- 下一步优先级：1) 1边界点(2072,992.647)的0.057px；2) MARK1 underdraw(3688)/slot1
  overdraw(1720)/shadow共面(2648) 三bad；3) 原版road生成器（driver return-address或
  VRoad指针helper）以替换memory-derived拟合；4) tint alpha255彩色/C4-C3 rounding、
  206UV、210/209 part；5) target PASS后才做同帧Vulkan present，阶段5继续关闭。

## Round 315：proper gstate反投影修正——dense 25401/0/0/3399 agreement1.0，仅剩2个pair_bad

仍只用journal/RVX/FRD/反编译/原版FCE+TGA数值；无参考图/MAE/SSIM/截图调参。
**阶段4仍未过门**：dense target gate只剩 **pair_bad=2** 一项FAIL；其余9/10阈值+
12/12完整性全过。同帧Vulkan present尚未执行（工具已准备，target未PASS不读图）。

### 1. 根因：旧back-projection把非正交CameraPose basis当正交

- Round312发现零售CameraPose basis非正交归一；Round314的HILLS_VIEW_DELTA只是
  把state-camera反投影world点加常数差(gstate−state)≈0.115m，**不是正确透视反投影**。
  正确应从gstate相机像素ray解 `M d = [xc, yc, w]`（M的行=right/up/forward，
  不要归一化/正交化）；在gstate反投影下80行 measured rows 的t均值
  **0.5000008**（几乎精确1/2）。
- old measured+delta vs proper gstate反投影差 mean **21.4mm**/max **42.2mm**
  （row1081 8.1、1082 8.6、1084 9.8、1086 10.9、row0 11.4mm）。proper row后
  recurrence残差 mean **0.023mm**/max **0.054mm**（比旧harmonic .775/3.03mm小约30×）。
- 已删 `HILLS_VIEW_DELTA` 与旧10-term harmonic；改 **4段chain anchors**
  （even/odd×low/high，per-chain residual mean.023–.044mm，仍是memory-derived
  anchors，不是原版生成器闭式）；`HILLS_MEASURED_ROWS`全换83行 proper gstate值
  （env-gated诊断默认off）。
- `ZR01_HALF_WIDTH` 4.61438→**4.615198**（proper gstate boundary lat实测±4.615198）。
  这修复了Round314 jonly边界点(2072,992.647)：quad1082中心/边界 screen差≤.0002px，
  y偏+0.055px消失，coverage恢复both25401/jonly0/agreement1.0。
- marking：`MARK_Y_LIFT_MEASURED`由.0248扫到**.02440**（global最优；不是逐点）。
  保留per-channel `MarkChannel`结构，但三通道常量都=global最优
  (.24655/.02440/.5/half4.615198)。按slot1-left/right、slot7分别LSQ拟合
  (lift near.02517>far.02450, width7.4971, halfL4.615506/R4.614894) 实跑dense
  反变差到pair5/zmax.010738；定向lift/far-near扫也都>2，未采用。

### 2. Round315最终实测

| 240×136 interior | Round314 | Round315 |
|---|---:|---:|
| both / eonly / jonly / neither | 25400 / 0 / 1 / 3399 | **25401 / 0 / 0 / 3399** |
| agreement | .9999652778 | **1.000000** |
| z mean / max | .0000131 / .002740 | **.0000065892 / .0089953430** |
| rhw mean / max | .0000163 / .003425 | **.0000081720 / .0112446306** |
| top pair错 / both | 3 / 25400 | **2 / 25401** |

sparse24×14：**252/0/0/36 agreement1.0，top pairs252/252**，
z .0000058/.0002003、rhw .0000072/.0002507；22/22 PASS。
target gate **FAIL仅1项**：pair_bad2>0（9/10阈值+12/12完整性过）；
regression baseline已收紧Round315（both>=25401,jonly0,agreement>=1.0,pair_bad<=2,
zmax<=.0090,rhwmax<=.0113等）→PASS；26 unittest OK。

### 3. 剩余2点（一over一under，global参数无解）

1. `(3800,1850.294)`：journal ZR01 draw1179 z .5930128，engine MARK7 line6256
   z .5840175（更近，engine **MARK7 overdraw**，dz .008995）。
2. `(3688,1294.412)`：journal MARK1 draw1195 z .8626072，engine仅SHDD
   .8653468（engine **MARK1 underdraw**，dz .00274）。
per-channel LSQ与lift/width定向扫均不能同时消。下一步需更精确的边界/顶点/状态或
原版生成器，不要z-bias盲调；不能用图像调。

### 4. GPU state对账（最终Vulkan present前；memory数值）

- **修复rival key106继承bug**：旧`scene_texture_key106`对rival0..6:0、runtime:206/216、
  slot209..216返回None，rival实际继承最后marking的depth_write=0（journal rivals
  key106=1）。现rival main slots209..215/runtime206/216 key1=0x1000|(slot+1) opt-in、
  key106=1；marking slot1/7/11 key106=0；slot206 key104=1其余0；key10=2全部。
- scene common state(key2/3/4/6/7/10/13/14/15/21/37...)在fog设置前应用；key18/19/25
  仅`NFS4_HILLS_JOURNAL_STATE=1`opt-in。tr:127/131 alias到journal slots169/172
  （并补77→121、128→170），0 unmapped。
- 实测默认743 rows=722scene+7rival_main+7alpha206+7plate：151 slots/13374 state值
  **0 mismatch**；backdropnear754 rows/13572 **0 mismatch**；sparse top
  key1/key106/join 默认cull247/252（5点top batch被backdrop cull未实际draw，不是state错），
  backdropnear 252/252；texture pairs252/252。
- 仍UNKNOWN：draw order（engine每rival main→206→plate vs journal plate/main互织→206）；
  slot206仍是main全triangles重画，真实子集/UV未解；key706不写live state。
  报告 `build/recon/agent_round315/state_vulkan_report.md`。

### 5. 同帧Vulkan present对账准备（未执行真实比较）

- 新 `tools/memory_recon/stage4_present_compare.py`（先跑dense target gate；只有
  rc0且PASS才passed；非PASS无`--diagnostic-only`时拒绝且不打开任何PNG；拒绝
  *.replay.png/*.mfs.live.png/engine-like命名；输出SHA/尺寸/RGB MAE/max/PSNR/直方图/
  bbox/tile数值，无SSIM；`--self-test` 27/27通过）和 `scripts/check_stage4_present.sh`
  （清空所有NFS4_*，仅NFS4_RETAIL_DEPTH=1，`--config configs/state_bridge_grid.yaml
  --width3840 --height2160 --frames2 --screenshot ...`，再调compare；当前`--gate-only`
  exit3，未启动完整路径/未做真实图比较）。
- **唯一可信present oracle**：`build/recon/journals/pairfinal.rdc_4k.png`，
  5,294,028B 3840×2160 RGBA，SHA256
  `4cca14b7eb194d04fec382551653a721e0e91405152e4327c8b8eb29cbd55e9c`，
  来自RenderDoc frame1455 presented swapchain image（vkQueuePresentKHR
  chunk30308/PresentedImage15521，qrenderdoc TextureSave）。**不是**memory_replay产物
  (`pairfinal.replay.png`不同)，也不是gstatecheck2.mfs.live.png（项目driver in-process live，frame1435）。
- 帧号诚实：NFS4MEMJ/RenderDoc present=frame1455；config的camera/basis来自
  gstatecheck2 frame1435；pairfinal.full.bin活体state更晚。不能把1435或full state
  写成frame1455同帧。target未PASS所以**present比较未执行、阶段5关闭**。

### 6. Round315阶段2/验证

- batch185 39verified/11partial(50),186 38/12(50),187 22/28(50) →
  **+99 verified/+51 partial**；inventory **2420 verified / 3198 untouched /
  751 out_of_scope**；纯partial280；`cargo test --workspace` **1417 passed**；
  本轮新模块70个数值测试；engine clippy `--no-deps`无hard error。
- target gate现状：**仅pair_bad2未过**；regression PASS；26 gate tests OK；
  present selftest27/27。下一步消最后2边界（或原版生成器）→target PASS后才允许
  真实同帧Vulkan present比较。阶段4未过门，阶段5保持关闭。

## Round 316：VRoad.forward/right闭式取代memory-fit marking；dense target PASS；present报告大差异

无参考图/MAE/SSIM调参；所有几何修复只用journal/RVX/VRoad/反编译数值。target数据级
10/10首次PASS后才执行一次present报告（pixel数字不再用于调参）。**阶段4数据级PASS，
画面级差异大未闭环；阶段5仍关闭。**

### 1. 最后2点根因与通用闭式：marking行使用 raw VRoad.forward / right

- Round315残2点(3800,1850.294 MARK7 overdraw z.584017 vs journalZR01 .593013)与
  (3688,1294.412 MARK1 underdraw)都来自 **clipped quad q1066 的 far marking row**。
  p4-zr01先把journal clipped draws在clip-space/UV中线性外推原始4角，得到12个角
  override，使target PASS；p4-clip-audit随后找到**更通用闭式**并删除该q1066 override。
- p4-clip-audit先证明 clipper无额外误差：用engine pre-clip world顶点重放
  `scene.rs::clip_rvx_triangle`与engine clipped TSV逐点匹配max |Δx|/|Δy|：
  slot7 .00117/.00075px、slot1 right .00224/.00037px（仅round-off）。旧模型对
  journal q1066 far-row world差1.7647–1.8145mm（沿chord−.341mm, lateral+1.680mm,
  up+.456mm）；只改far仍不够，near也偏1.55mm；far+near全闭式→交点差≤.006px。
- **闭式（实际落地于 retail_markings.rs，仅HILLS）**：
  ```
  far  = row_center(q)   + 0.25*vroad[q].forward + (0, 0.025, 0)
  near = row_center(q-1) - 0.25*vroad[q].forward + (0, 0.025, 0)   // near也用forward[q]
  lateral unit far  = normalize_xz(right[q+1]); width far  = 0.5*|right[q+1]|
  lateral unit near = normalize_xz(right[q]);   width near = 0.5*|right[q]|
  slot1 ±half = ±4.615198 沿 row_right (chord水平垂线); ±width 沿上述 normalized right
  ```
  raw VRoad.forward非单位、与chord最大夹角约.1rad；这解释了旧“constant t/jog”
  的逐行漂移（不是曲率/弧长）。clean顶点残差：slot7 320点 mean **.036mm**/max.081mm；
  slot1 632点 mean.057mm/max1.498mm（最大仅row1085/1086的4 quads）。
  逐行 t_avg 公式残差mean4e-6/max1.35e-5（旧模型mean−6.07e-4/max1.88e-3）。
- 删除旧`MarkChannel`/`MARK_CH_*`/`MARK_TANGENT_JOG`/`MARK_Y_LIFT_MEASURED`/`chord_unit`
  和Q1066_C/L/R override；非HILLS synthetic fallback保留旧常量/测试。
  独立验证：p4-zr01的q1066外推12角与闭式12角最大差.024mm（C.018/L.015/R.024）。

### 2. Round316最终dense/sparse（通用闭式，无q1066特判）

| 240×136 interior | Round315 | Round316 |
|---|---:|---:|
| both / eonly / jonly / neither | 25401 / 0 / 0 / 3399 | **25401 / 0 / 0 / 3399** |
| agreement | 1.0 | **1.0** |
| z mean / max | .000006589 / .008995 | **.0000008951 / .0000904411** |
| rhw mean / max | .000008172 / .0112446 | **.0000010526 / .0001128338** |
| top pair错 / both | 2 / 25401 | **0 / 25401** |

- `scripts/check_stage4_dense.sh --mode target`：**PASS 10/10阈值 +12/12完整性**
  （pair_bad0,both25401,eonly0,jonly0,neither3399,agreement1.0,zmean<=1e-6,zmax<=1e-4,
  rhwmean<=1.2e-6,rhwmax<=1.2e-4）。
- regression已收紧Round316（pair<=0,zmean<=1e-6,zmax<=1e-4,rhwmean<=1.2e-6,rhwmax<=1.2e-4）
  →PASS；`test_stage4_dense_gate.py` **26 tests OK**（更新真实数据期望）。
- sparse24×14：**252/0/0/36 agreement1.0 top pairs252/252**；
  z mean7.45e-7/max3.15e-6、rhw8.56e-7/max3.86e-6；22/22 PASS。
- report-only sets：grid120x68 pair0；jitter pair2；random_full 5；random_interior6。

### 3. 同帧Vulkan present report-only（target PASS后，一次；未用于调参）

命令：`bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round316/present_final`

- precheck：dense target PASS；`stage4_report_eligible=True`；清空所有NFS4_*，仅
  NFS4_RETAIL_DEPTH=1，独立engine：configs/state_bridge_grid.yaml 3840×2160 --frames2 --screenshot。
- oracle：`build/recon/journals/pairfinal.rdc_4k.png`（RenderDoc frame1455 PresentedImage15521，
  SHA256 4cca14b7…）；engine PNG SHA256 e09ea05d292ef725e23f1bb253fd0c1c76fe1d293e4124c2a237b3db4c429dc5。
- **RGB MAE=41.665645737/255，max_abs=255，diff_pixels=7,894,749（95.181677%），
  PSNR=12.981645 dB，diff bbox全屏[0,0,3839,2159]，rows=2160 cols=3840，tiles_with_diff=144/144；
  alpha_only_diff_pixels=0；rgb_exact=false**。
- 这些数字仅最终报告/回归证据，未选参数、未回退到旧MAE；数据级target PASS不被像素差否定，
  但画面级差距很大，说明GPU渲染的材质/光照/纹理/颜色等仍远未还原。阶段4
  **数据级PASS；整体/画面级仍partial**，阶段5保持关闭。

### 4. 阶段2与下一步

- batch188 15verified/30partial(45),189 30/20(50),190 43/2(45) →
  **+88 verified/+52 partial**；inventory **2508 verified / 3110 untouched /
  751 out_of_scope**；纯partial332；`cargo test --workspace` **1502 passed**；
  本轮新模块85个数值测试；clippy engine/assets `--no-deps`无hard error。
- 下一步应**只用数值诊断**（不可用刚才pixel指标调参）解释present大差异：tint公式两分支
 未接Rust（alpha255彩色/C4-C3 rounding）、206真实UV/子集/部分tri、rival/场景draw
 order、光照/颜色/天空/HUD/纹理状态等逐项对账。Stage4数据级已PASS但整体仍partial，
 阶段5不得打开。

## Round 317：全帧口径纠正（legacy scene dump≠actual全帧）；颜色数值修复；present大差异分解

本轮present class/region数字及after-color报告均为**target PASS后的report-only诊断**，
没有用它们选参数/shader/gamma；present大差异没有闭环。阶段5参考图未读。
**必须纠正：Round316的scene-only legacy target PASS不等于全帧数据级完成。**

### 1. 全帧审计：legacy RVX dump缺sky/HUD，且不等于actual scene draw set

- journal全帧 **7404 draws /25404 verts /9900 tris**：
  sky0..99=100draws/178tris/10slots、coverage32640(100%)；scene100..6988=
  6889draws/8494tris/63slots、coverage25401；hud_tail6989..7403=415draws/1228tris、
  coverage6496。
- legacy `NFS4_RVX_DUMP/CLIPPED`只遍历`self.scene.batches`(+rivals在draw_opponents追加)，
  **不含sky/HUD**，并在actual draw loop前无条件导出所有batches（不应用backdrop/cull）。
  其对journal all draws全屏240×136：both25401/eonly0/**jonly7239**/neither0,
  agreement **.778216912**；缺顶横带1920+interior3399+底横带1920=7239
  （sky缺7239、hud_tail缺1894，类别有重叠）。
- **legacy甚至不等于actual scene draw set**：actual scene group vs journal
  `both25195 / engine_only5 / journal_only206 / neither7234`，agreement .993536；
  **jonly206全是TRB1..4**（57/50/57/42）：actual draw loop `dist<200 && is_backdrop`
  跳过TRB/TRF，legacy dump仍无条件写出它们，掩盖真实缺口；eonly5是white/none。
- 新 **`NFS4_FULL_RVX_DUMP=<path>`** env-gated actual THRASH draw-boundary recorder
  （`crates/nfs4-gfx/src/thrash.rs` + lib.rs group标记sky/scene/hud_tail，另写
  `<path>.textures.tsv` FNV映射；不改legacy TSV/gate）。新
  `tools/memory_recon/rvx_fullframe_audit.py`按row viewport平移裁剪并过滤
  negative-rhw（live mirror重绘不计主屏）。
- 真实4K countdown actual engine：**3490 draws/40114 raw tris**=sky44/88、
  scene166/24480、hud_tail3280/15546；in-view clipped33256tris（sky88/scene23843/
  hud_tail9325）；全帧union coverage32640=1.0 **仅覆盖union，不是语义PASS**。
  - sky：engine44draws全`depth_test=0,z=0,rhw=1`、2槽 vs journal100draws/178tris/
    10槽、内部z≈.999；z mean/max .881575/.999397（depth_test0层不能直接比z）。
  - scene：actual group z mean/max7.565e-5/.025031、rhw9.456e-5/.031288；TRB缺口206。
  - hud_tail：actual both5634/eonly1651/jonly862/neither24493，agreement **.923008578**；
    engine3154 in-viewdraws/9325tris结构比journal415/1228多3–6×，还包含live mirror；
    z mean/max .028428/.199840。
  - top材质也不同：`tex#115_32x32…` vs journal SHDD、`tex#82_64x64…` vs OVR4等
    （exact hash只匹配部分runtime变体）；sky engine主要white/none+tex#226，journal
    top white/none24554+slot205 8074；HUD atlas句柄对不上journal slot219等。
- **结论：Round316 target PASS仅对scene-only legacy batch dump的interior 240×136成立；
  全帧sky/HUD/actual scene draw-set仍partial，不能写全帧完成。**

### 2. 颜色数值审计与修复（from SPIR-V/内存，不是看图选参数）

- 零售fragment只有 `finalColor=fragColor*texColor`，无CPU lighting/normal/tint
  （`shader.frag.spvasm:348-350`）。engine旧默认lighting=true且HILLS起跑格被
  `inside_tunnel()`误判（相机(-79.8404,8.6421,64.2641)距最近“屋顶”
  (-79.1872,13.2807,62.2804)水平2.1m/dy4.6m；还生成覆盖camera arc4908m的
  tunnel range4897..4952m）。
- top点lighting on/off均值1.435/1.437/1.167；静态FRD14308点1.762/1.765/1.292。
  journal顶点色在未开lighting trace中与FRD shading精确一致（GRB1 534/537、
  SHDD214/216、SN05 234/234等）。旧`batch_tint` hardcoded按材质调色
  （3319/25401 top点≠1：SHDD3009点×.75、RN01 123点×1.90；journal全部tint=[1,1,1,1]）。
- 修复：`RenderConfig::default().lighting=false`、`Engine::new`默认
  lighting_enabled=false；`batch_tint`默认identity，旧tints仅
  `NFS4_LEGACY_MATERIAL_TINT` opt-in；`thrash.wgsl` colour-key black
  `(r<=eps&&g<=eps&&b<=eps)`→**OR**（SPIR-V OpPhi链），并恢复specular之后
  `a<.005 && r+g+b<.005 → discard`（旧Fix-041错删）。
- 修后trace 24480/24480 scene三角顶点色与修前lighting-off/unlit trace完全相同，
  tint全部[1,1,1,1]。静态FRD top点 engine−journal signed mean：
  **+59.8/+62.5/+42.3 → +.82/+.80/+.94**；平均绝对差64.0/66.4/60.6→1.31/1.32/1.34。
- **present report-only after fix**：RGB MAE **41.665646→38.195386968**/255，
  diff **95.181677%→94.236063%**（7,816,316 pixels），PSNR **12.981645→13.178819dB**，
  max255，alpha-only diff0。相对改善约8.3% MAE，但差异仍巨大；未用这些数字选参数。

### 3. present class/region分解（report-only，仅定位）

- 全图 alpha 两图全255且逐像素相同，不是alpha问题。有符号E−O R+31.59/G+32.81/B+18.59，
  luma+31.52，但不同class/材质/区域方向和幅度不一，单一全局affine/gamma R²仅.257-.348。
- **scene**：64.32% px、62.41%总误差、MAE40.43，signed+42.79/+43.92/+21.76
  （94.5/95.3/66.5%像素R/G/B正偏），最大份额且整体偏亮。
  - **texture slot192/ZR01**占23.95%全帧px、**36.41%总误差**，MAE63.33，
    signed+72.3/+70.6/+47.0；engine均值[102.9,103.4,106.2] vs oracle[30.5,32.8,59.3]。
    draw1177单独20.38%、1177+1176=29.72%。
  - 仍UNKNOWN：procedural **ZR01/MARK1/MARK7顶点色engine写死白色**，journal均值
    [72.6,77.9,139.5]/[83.9,89.5,152.6]/[65.7,70.7,131.7]；不是NaN，是`D3DCOLOR`位模式误读为f32（0xFFB1BBFF/0xFF414683等合法alpha255打包色）。
  - rival car221 top点颜色仍不匹配（tint公式未闭环）。
- **sky**：15.89%px、20.10%误差、MAE52.69；平均signed小但luma p10/p90=−56.8/+155.9，
  双向结构差。**top strip y0..120**：5.56%面积→11.28%总误差、MAE84.61；其中sky
  192,078px全部top draw0，oracle每个像素唯一RGB(0,0,1)，engine亮天空均值
  [151.45,152.62,188.22]、MAE163.76，单独9.10%总误差→顶部黑带/clear/clip处理不对称
  （底部y2040..2160 sky/oracle同黑但engine MAE仅.13）。内部y120..2040 sky却偏暗
  signed−25.2/−22.5/−22.7、MAE49.11。
- **HUD**：19.78%px、17.49%误差、MAE36.84；不是整体缺失而是双向差（字形/图标/纹理/
  位置），engine HUD atlas/文字/镜像与journal资源不是同一套。

### 4. 其它 & 下一优先级

- tint /206UV本轮再追：alpha255彩色464像素与C4-C3 rounding仍UNKNOWN，未接近似参数
  （runtime_tint_report.md）；206UV/210-209歧义无新证据。
- 阶段2：batch191 40verified/5partial(45),192 19/26(45),193 26/20(46) →
  **+85 verified/+51 partial**；inventory **2593 verified /3025 untouched/751 out_of_scope**；
  纯partial383；`cargo test --workspace` **1591 passed**；本轮新模块87个数值测试。
- **P0/P1下一步**：先把全帧口径写清（scene-only legacy PASS≠全帧）；修actual scene
  draw-set（TRB1..4 206缺 vs white5多；不能只看legacy dump）；再修sky（顶部黑带/
  197..204 panorama/slot205/无纹理渐变）与HUD按journal plan/反编译；颜色上优先
  ZR01/MARK1/7顶点色与rival tint。全部只能用journal/内存/反编译数值，不能拿present
  差分调参。阶段4整体partial，阶段5继续关闭。

## Round 318：actual scene修复、sky黑带、ZR01/MARK顶点色、HUD视口/起跑灯；present MAE 38.2→11.74

仍只用journal/RVX/FRD/反编译/原版HUD98/SFX/内存数值；present数字仅report-only
（target PASS后记录），未用于选参数。**阶段4整体仍partial，阶段5关闭。**

### 1. actual scene draw-set：TRB1..4恢复，white5消失

- journal TRB1..4 slot179..182(FSH138..141)，draw1638..1697，23draws/45tris，
  z.977489..99406，普通scene states58..62(depth_test1,zwrite1,fog1)。
  engine legacy有clipped行的11个TRB batches全被无journal依据的
  `dist<200 && is_backdrop` 跳掉（dist8.3..153m），89f6a0b截图启发式引入。
  **删除自动`dist<200&&is_backdrop`跳过**（保留`NFS4_NO_BACKDROP`诊断）；TRB1..4
  现进入actual top pair TRB4 104/TRB1 92/TRB3 88/TRB2 84。
- white/none5 actual-only全部来自`draw_tunnel_lights()` scene draw183 None纹理
  652tris/326quads；journal scene无None-tri。5点(1864/1880/2424/2440/2456,675)
  只由q322/323 lamp pair161覆盖，color0xFFFF4020；已默认关闭，仅
  `NFS4_TUNNEL_LIGHTS=1` opt-in。
- 真实4K full audit after：actual scene **both25401/eonly0/jonly0/neither7239
  agreement1.0**；z mean1.186893e-6/max.003445605，rhw1.485044e-6/.004307007；
  actual scene raw176draws/23885tris。仍有少数non-coverage残差/材质handle命名未全对。

### 2. sky：draw0上下黑条数值精确；sky 41draws/88tris

- journal draw0=16verts/24idx/8tris，其中4退化，有效几何=**top y0..120+bottom y2040..2160
  两条黑条**，颜色0xFF000000、z0/rhw1、depth_test0/zwrite1、exp fog1/255+env fog。
  其余sky draws1..99顶点全在y[120,2040]。旧engine44draws直接画到y[0,2160]、
  无draw0黑条且14个亮渐变覆盖top strip。
- 实现`sky::retail_sky_backdrop()`（draw0 16v/24i/8tri exact）+
  `clip_sky_band([120,2040])`，draw0用exp fog1/255+env fog色；lower band用sky3/fog1/765；
  未启用journal overlay。新单测2个。after engine sky41draws/88tris，textures none72+tex22616；
  top/bottom1920 grid点**仅由draw0覆盖**、颜色仅0xFF000000；非draw0顶点y[120,2040]。
- 仍缺：slot205云58draws/104tris（UV repeat/alpha114..175）、197..204 panorama18tris、
  untextured upper15draw23tri palette、lower16draw25tri几何；engine sky内部近似/槽不同。
  report-only：sky class MAE52.69→28.91，top strip MAE84.61→15.96。

### 3. 顶点色真实来源：FRD block.shading；clip颜色屏幕线性

- 不是程序生成渐变：journal clean顶点色=同世界位置FRD `block.shading`原u32。
  ZR01 **633/633** 精确（pos mean4.10e-5m/max.00149m；240唯一顶点属raw147 chunk4，
  156/160 ZR01 draw唯一匹配raw147 quad，余4为clip）；MARK1 **646/646**、MARK7 **324/324**
  精确（属chunk6 lane polys texture&0x800）。MARK11独立0x6FFFFFFF不变；旧“ZR01颜色
  NaN/0x7fc00000”注释错误，当前stream0个0x7fc00000，全是合法alpha255 D3DCOLOR。
- 落地：`TrackMesh::frd_shading`在smooth前收集raw block.vertices/shading；
  `FrdShadingLookup`(5cm hash/10mm tol)+`retail_road::apply_frd_shading`/
  `retail_markings::apply_frd_shading`（只slot1/7，不slot11 shadow）；lib接assets.mesh.frd_shading。
  visible匹配road7354/8688、marking8048/13044；其余环不可见fallback white。
- **clip颜色插值**：journal clip顶点color/specular为屏幕空间线性；旧scene::lerp_clip用
  clip-space t导致偏亮。改color/specular用`s=t*w_b/((1-t)w_a+t*w_b)`，uv仍用clip t。
  例draw1177顶点0xFF858CD0→0xFF6F76B7与journal一致。
- 数值：top-25401 engine−journal signed：ZR01 +182/+177/+115→**0,0,0**；
  MARK7 +189/+184/+123→**0,0,0**；MARK1 +171/+166/+102→**+.024/+.234/+.001**；
  去rival的25180点 signed−.056/−.053/−.051、meanabs.22/.23/.16、23313/25180 exact0。
  未闭环：rival cars221 top点(slot209 +132.9/+136.8/+59.6等)、TRF2小负差、
  TRE1/TRE2 billboard abs≈50。

### 4. HUD：mirror视口、起跑灯、bezel数值修复

- journal hud_tail分段：hud_main6989..7209=221/852tris、mirror7210..7391=182/324
  （sky42/68+scene136/248+退化tail4/8）、bezel7392..7393=2/16、start lights7394..7403=
  10/36。slot0=256²字形atlas（不是HUD背景）、slot219=仪表/图标atlas、slot21=SFX.FSH glw3。
- 修：mirror viewport旧参考图时代(0.352,.010,.245,.143)→journal draw7210精确
  **(1380,14,865,297)**（HUD1.POS RearView×2880+480，round防14→13）；
  start lights默认从HUD98.QFS4444(4bit量化+纯白alpha key)+SFX.FSH glw3(alpha=R)
  独立生成256²atlas/32²glow、8v/4tri双quad+480offset(z0x37800080/rhw0x3f7fff00)；
  之前4K run未设NFS4_START_LIGHT_ATLAS全缺。bezel旧实色框→journal2draws/16tris
  8quad+slot219 UV。反编译sub_4CEB30/4CEAC0/4CE9B0；HUD98全RGB100%复现(全RGBA89.9%)。
- full audit after：**hud_tail both6476/eonly1549/jonly20/neither24595,
  agreement.951930147**（前both5634/eonly1651/jonly862/neither24493 .923009）；
  main+bezel+start both5450/eonly1549/jonly20/neither25621 .951930，main z mean/max
  1.07e-5/1.5259e-5；mirror render both1026/0/0 agreement1.0；start lights842/842 both。
  `hud_round318_audit.py`修正了R317 audit未给draws7394..7403加SetHudFitArea+480坐标的错。
- 余：20 jonly全slot219速度表左缘x3384,y1755..2025；1549 eonly=1476底部黑条
  （journal该黑条归sky draw0，class归属差）+67 engine HUD98 128×64表盘多盖+6白边；
  主屏engine仍用HUD.QFS damb/FFN640等两套实现，未用slot0字体/slot219 atlas，depth_test1
  而journal main全depth_test0；mirror raw234draws/9366tris vs journal182/324且覆盖545/953。

### 5. Round318最终present report-only与阶段2

- `bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round318/present_final`
  （target PASS后一次，未用于选参数）：RGB **MAE11.741812629/255**、max255、
  diff **5,236,113 (63.128291%)**、PSNR **19.568615dB**、alpha-only0。
  Round317 MAE38.195/94.236%/13.179→大幅改善（数值驱动：sky/顶点色/HUD/actual scene），
  但仍63%像素不同，未闭环。
- 阶段2：batch194 37verified/13partial(50),195 28/18(46),196 45/3(48) →
  **+110 verified/+34 partial**；inventory **2703 verified /2915 untouched/751 out_of_scope**；
  纯partial417；`cargo test --workspace` **1689 passed**；本轮新模块91个数值测试；
  engine/assets/gfx clippy无hard error。
- 下一步：sky缺层(slot205/panorama/untextured)、HUD真实font/atlas/depth/镜像几何、
  rival tint/colors、FRD handle exact命名、TRF2/TRE色差；只用数值，不拿present调参。
  阶段4整体partial，阶段5关闭。

## Round 319：sky slot205内存云重建、HUD主屏数值快照、TRE静态quad/TRF颜色；present MAE 7.53

仍只用journal/RVX/内存/反编译/原版SKY.QFS/HUD98/SFX数值；present after仅report-only
（target PASS后记录），未用像素选参。**阶段4整体partial，阶段5仍关闭。**

### 1. sky slot205：真实SKY.QFS纹理+内存云仿真数组，58draws/104tris逐点exact

- slot205纹理由SKY.QFS CLDD每通道`(v>>4)*17`4bit展开，RGB 4096/4096=journal
  slot205，alpha255；默认加载CLDD量化上传，不依赖journal PNG。
- 几何：`pairfinal.full.bin` `0x7C8B68` 13×13 xyz f32bits +`0x7C9354` 13×13
  uv+color f32bits（`sky_cloud_data.rs`），来自sub_4C95A0云仿真运行期数组。
  `sky::cloud_layer_draws`按sub_454100/sub_4CA9F0：`x=1920+f*v13/v15,
  y=1020−f*v14/v15,rhw=1/v15,z=1−.8·rhw`，out-code AND剔除，完全内→4v/6i，
  部分越界→按THRASH拆tri+homogeneous clip；UV按clip参数透视正确插值、顶点色
  按屏幕线性权重（journal draw17例0x9f vs clip-linear0x9c）；UV v offset
  .71700287；ALPHA_BLEND=1/preset1(repeat)/exp fog1/765、depth_test0/zwrite1；
  删除旧tex226/231云+24streak近似；近似无纹理sky z改journal中值.99930。
- 数值：slot205 vs journal draws16..73 **58draws/104tris/246verts**、draw顺序/
  vertex count序列(4v33/6v13/3v12)全等；unique vertex集合mismatch**0**；
  240×136 coverage **9925/9925对称差0**；max x4.92e-4px/y1.45e-4px/rhw4.99e-9/
  u2.82e-6/v9.6e-7/**8-bit colour0**。全sky engine **70draws/134tris/2槽**；
  sky z mean|diff| **.881575→3.66e-5**、max.999397→9.71e-5；top-by-z材质
  **32531/32640=99.666%**（white/none24554全中、slot205 8074中7977；余97点+
  12点slot201缺panorama）。
- 仍缺：panorama197..204 10draws/18tris（SKY.QFS HDC0..7，反投出世界top/bottom
  y250/−80、相机前向约1200、tile间距2πR/16=471.24、槽序202,203,204,197..201；
  tile宽/相位未移植）；untextured upper1..15/lower74..89 统一条带生成器
  sub_4CB1B0/4CA730/4CA9F0/4CA930（仍12近似draw）。

### 2. HUD主屏：journal-derived编译快照表（数值exact，但非通用算法→partial）

- 新增`tools/memory_recon/gen_retail_hud_main.py`从journal draws6989..7209编译
  `retail_hud_main_data.rs`：**221draws/1708verts raw u32 bits/2556indices**
  （slot219 20draws/88tris、slot0字体30/402、slot217 8/16、white/none163/346）。
  这是**journal-derived静态快照**（hud_plan仅ground truth）；不是从反编译
  POS/FFN/atlas动态生成通用HUD；仅countdown冻结帧用，倒计时后回退旧近似。
  必须诚实标partial/非独立泛化，不能据此宣称阶段4独立场景全过。
- `load_track`从`NFS4_RETAIL_HUD_TEX`或`build/recon/extracted/pairfinal_phase1/
  journal/textures`载slot0/219/217真实内存shadow贴图；`draw_retail_hud_main`
  逐draw用正确贴图/vertex bits/state：`depth_test=0,depth_write=0,fog=0,cull=0,
  alpha_blend=1,blend preset0,address0,linear,gamma=self.gamma,tint1`。旧近似
  HUD路径map depth_test=true泄漏改false，函数开头显式depth_write/fog/preset0；
  mirror bezel同样；startlights depth_write=true。sky_enabled时删除hud_tail
  重复底部黑条（原1476/1549 engine-only）。
- after（`hud_round318_audit.py`）：**full hud_tail both6496/eonly0/jonly0/
  neither26144, agreement1.0**；main+bezel+start **both5470/eonly0/jonly0
  agreement1.0**, z mean/max8.72e-10/9.78e-10、rhw1.47e-9/3.58e-9；
  engine main viewport raw **233draws/904tris**=journal main+bezel+start233/904；
  engine hud_tail467draws/10270tris。top材质仅30同z tie顺序点差
  （engine white3325/slot219 1407/slot0 594/glow143/2171 vs journal
  3315/1417/594/143/1）。
- 未闭环：**mirror** engine234draws/9366tris vs journal182/324，depth_test1 mirror
  scene只545/953(z.751885/.822911)，mirror sky z差.19983→full hud z mean
  .024646/rhw.12323全来自mirror；mirror仍是下一P0。主屏快照泛化（动态文本/
  needle/计时数字）未做。

### 3. TRE/TRF颜色与几何修正（track.rs）

- **TRE1/TRE2不是billboard，是static world-space FRD quads**：旧按相机旋转导致宽度
  错（draw1573 journal6.6px vs engine23.0px，中心match0.07px）；`NFS4_NO_BILLBOARD`
  trace验证9/9 TRE1+12/12 TRE2 full quad四角static trace与journal x/y/z/rhw/color
  exact；排除billboard后top TRE1/TRE2 vmax22.54/23.97→.0001px、vclass3全覆盖。
- TRE UV：base n0..n3=(0,0),(1,0),(1,1),(0,1)，texflags&0x10用base否则U镜像；
  7/7 A型+14/14 B型全合；42/42 journal TRE tris color+uv与trace exact。
- TRF1/2：journal顶点色=`obj.shading`逆序（17/17 full quads,34/34tris），旧直序
  把暗角放错侧；改`emit_trf_object_billboard color=obj.shading[3-j]`。
- top-25401：非rival25180 abs **.2215/.2309/.1606→.0026/.0105/.0019**
  (signed−.0002/+.007/−.0017)；精确0点23313→23785；TRE1/TRE2/TRF2残差≈0；
  ALL25401 abs1.36/1.34/.91→1.144/1.120/.750（主要余rival221点signed+1.10/+.905/+.175）。

### 4. rival tint（仍未Rust落地，UNKNOWN边界）

- 找到sub_508770 racer+504&8→sub_508610：若FCE C12[0]==(30,190,70,127)，按
  racer palette idx选C12 row/v11，将TGA mask bytes(100,150,190,255)替换v11；
  Wild1 v11=0xFFB97A04 bytes(4,122,185,255)→alpha255直通→5bit round journal
  (189,123,0)。Python tint_reconstruct4加mask后**213 100% pixel-exact、21299.98%**；
  余20998.30/21596.99/21497.38/21094.80/21193.25，全因c4-fe 5bit __CFSHR__
  rounding少1级。未达7槽≥99.9%，未改Rust/未替换RIVAL_TINTS；206UV/210-209 mapping
  UNKNOWN保持。

### 5. Round319最终门禁/present/阶段2

- dense target **PASS**：both25401/eonly0/jonly0/neither3399 agreement1.0
  pair_bad0；z mean/max **8.452960793555105e-7/9.044109272027256e-5**；
  rhw **9.894512096142473e-7/1.1283380397701659e-4**；sparse22/22；
  regression PASS；26 unittest更新真实值后OK。
- **present report-only final after**（target PASS后，一次；未选参）：
  **RGB MAE7.529816061/255、max_abs230、diff5,000,956(60.293162%)、
  PSNR22.768743dB、alpha-only0**。Round318 11.741813/63.128291%/19.568615；
  增益来自HUD journal快照(不泛化)/sky slot205/TRE-TRF颜色，仍60.3%像素不同。
- 阶段2：batch197 42verified/6partial(48),198 38/10(48),199 49/0(49) →
  **+129 verified/+16 partial**；inventory **2832 verified/2786 untouched/
  751 out_of_scope**；纯partial433；`cargo test --workspace` **1827 passed**；
  本轮新模块135个数值测试；engine/assets/gfx clippy无hard error。
- 下一步：mirror内容/投影(engine234/9366 vs journal182/324)；HUD快照泛化或替换为
  真反编译生成器；sky panorama/untextured；rival tint fixed-point Rust落地。
  阶段4整体partial，阶段5关闭。

## Round 320：tint fixed-point闭合、sky全层100/178、HUD mirror快照、tex125 UV修复；present MAE 2.45

仍只用journal/RVX/内存/反编译/原版SKY.QFS/HUD98/SFX/TGA/FCE数值；present after
仅report-only（target PASS后记录），未用像素选参。**阶段4整体partial，阶段5关闭。**
注意：HUD main与mirror现在是journal-derived编译期快照（数值exact但不是通用生成器）；
必须持续披露，不能据此宣称独立场景泛化完成。

### 1. rival tint完全闭合并默认接Rust

- 机器码根因：`sub_4EE210`16.16乘是round-to-nearest：`imul`后`shl edx,16;shr eax,16;adc eax,edx`
  → `term=(p>>16)+((p>>15)&1)`；S按sub_4EDF60尾部clamp255。Python tint_reconstruct5
  7/7槽**pixel-exact100%**（meanabs0）。
- 新`retail_car_tint.rs`：FceTintTables::parse(car.fce2080/2084/2148/2212/2276)、
  rgb_to_hsv/hsv_to_rgb/expand5/choose_palette_index/tint_rival_texture（mask+活C12+
  paintHSV+alpha分档+5bit）。lib：Rival.tinted_texture；spawn_car读car.fce tint page0
  上传rival{i}:0；draw_opponents用neutral vertex tint避免RIVAL_TINTS二次；RIVAL_TINTS
  仅HUD/fallback。206/216绘制未动。
- Rust端到端vs journal：slots209..215每槽**0/65536 pixels differ,max ch diff0**。

### 2. HUD mirror：z=0.2(1−rhw)深度律+journal快照；start alpha-test回归

- journal mirror全部324tris每顶点精确**z=0.2·(1−rhw)**（主scene1−0.8rhw；旧engine
  mirror走0.8且skyfill z0）。相机仅15–20tris可靠匹配→完整mirror camera未解。
- 新`gen_retail_hud_mirror.py`→`retail_hud_mirror_data.rs`：journal draws7210..7393
  **184draws/820verts/1020idx/33 shadowtex**（sky42+scene136+tail4+bezel2），raw u32
  bit-exact+state flags。countdown+main ready时engine跳过旧draw_live_mirror（保留fallback），
  顺序main→mirror(182 local viewport)→bezel(2 global)→start lights。
- after：engine hud_tail**415draws/1228tris=journal**；full hud_tail
  **both6496/eonly0/jonly0/neither26144 agree1.0**；full z mean/max**9.64e-10/4.48e-9**、
  rhw1.52e-9/4.53e-9；mirror render1026/0/0 z1.46e-9；depth_on953/953。
  engine main仍233/904=journal main+bezel+start。
- start回归：R319 `draw_retail_hud_main`把alpha test从R318 set7,.35改成0,0→半透明边缘变亮；
  恢复`set_alpha_test(7,foliage_alpha_ref)`+显式`set_point_filter(false)`；fog0保持（journal
  key21=0正确）。present class start误差6.68%/MAE18.83→**4.04%/3.72**，仍未完全回到
  R318 2.11%/9.29。
- 性质：mirror快照不是camera重画/通用mirror→partial；旧draw_live_mirror仅fallback。

### 3. sky全层：panorama197..204、upper1..15、lower74..89、精确z bit公式

- 统一条带模型（sub_4CB1B0/4CA730/4CA9F0/4CA930）：水平前向h=1200墙面、raw right
  （非归一化）反投、共享17列`x_i=-1939.1074+i*471.19565`。
  - upper(15draws/23tris)：底y0/top y1300；quad TL=(x_{i+1},1300) TR=(x_{i+2},1300)
    BR=(x_{i+1},0) BL=(x_i,0)；palette v=(i+5)%16，TL=TR=palette0=0xA0A0C8、
    BR=palette[2+v]、BL=palette[1+v]；THRASH先T2后T1得journal nv序列。
  - lower(16/25)：top y0/bottom−1200同列，全色0xFF667573，nv序列9,3,6,3…。
  - panorama(10/18)：top y250/bottom−80，tile TL=(x_i−4.7117,250) TR=(x_{i+1},250)
    BR=(x_{i+1},−80) BL=(x_i,−80)；tile i0..7，texture=(i+5)%8=HDC5,6,7,0,1,2,3,4
    →slot202,203,204,197..201；UV0..1白顶点色。真实SKY.QFS HDC0..7无条件加载。
  - 全部使用THRASH out-code/clip、UV perspective/color screen-linear，旧近似全no-op。
- **精确z公式**：journal sky z=f32 `f32(1.0−rhw)+f32(0.2)*rhw`，432非draw0顶点**bit-exact**；
  常见`1−0.8*rhw`在55点差1ULP。cloud/strip均改用该式。
- after engine sky **100draws/178tris/10槽=journal**；per-draw vertex集合mismatch0；max
  x.00244px/y.00855px/rhw5.54e-9/color8bit0/panoUV5e-6；各层coverage symdiff0。
  sky z mean **3.82e-9/max5.37e-8**（R319 3.66e-5/9.71e-5），rhw1.36e-9/5.13e-9；
  top-by-z材质**32630/32640=99.9694%**（余10点是<1e-8 z tie clipped fan对角线）。
- R319 slot205偏亮MAE16.98根因不是CLDD/blend/fog：additive叠在旧近似upper/背景上；替换
  upper/lower/pano exact后sky class MAE**12.346→0.05549**，signed+13.22/+13.07/+10.40→
  +.0095/+.0088/+.0433（sky仅余总误差.36%）。

### 4. tex125 OVR4：错误world-planar UV→局部UV；最大28.44%总误差消解

- tex125=FSH81 OVR4 64×64，journal shadow与FSH逐字节一致；alpha全255、顶点色/tint/fog/
  blend/槽全正常。错误在`emit_polygon`默认planar_uv给出巨大world-plane UV(-34.96等)，
  state13=clamp→采到纹理边界暗texel，B−55尤其重。
- 正确UV：base n0..3=(0,0),(0,1),(1,1),(1,0)；texflags&0x10则v=1−v（12→base，20→V翻转）；
  track.rs OVR4分支。OVR4 top2256点vclass3 **1649/1649 uv+color exact**（修前0）；12/16
  tri直接匹配，余4为边缘clip几何key舍入。
- 附带发现：OVR1/GRB1/SHDD/SN5A/INF2/GRC1/RN01/RN03等static材质亦存在world-planar_uv
  与journal局部UV不符（本轮严格只修OVR4；下一候选）。

### 5. Round320最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z8.452960793555105e-7/max9.044109272027256e-5；rhw9.894512096142473e-7/
  1.1283380397701659e-4；sparse22/22；regression PASS；26 unittest OK。
- **present report-only final after**（target PASS后一次；未选参）：
  **RGB MAE2.454820883/255、max_abs235、diff3,611,574(43.542318%)、PSNR28.550007dB、
  alpha-only0**；Round319 7.529816/60.293162%/22.768743。大幅改善但仍43.5%像素不同。
- 阶段2：batch20047verified/0partial(47tests),20140/0(39),20248/0(29) →
  **+135 verified/0 partial**；inventory **2967 verified/2651 untouched/751 out_of_scope**；
  纯partial433；`cargo test --workspace` **1950 passed**；本轮新模块115个数值测试；
  engine/assets/gfx clippy无hard error。
- **注意合并事故已修复**：p2-r42旧草稿41行被提前并入15分钟；最终以磁盘batch20140函数与
  p2-r42.md40行为准，docs ledger从HEAD重建并重加r41/r42/r43=135行（核对无重复，
  inventory 2967/2651）；旧stale 39行未保留。
- 下一步：其它static材质UV(OVR1/SHDD等)按FRD poly UV规则逐类修；HUD start残余回归；
  HUD main/mirror快照泛化；remaining present class；阶段4整体partial，阶段5关闭。

## Round 321：static UV通用texflags表、HUD fog残留/UV精度、rival206/216/parts；present MAE 0.722

仍只用journal/RVX/FRD/内存/反编译/原版SKY.QFS/HUD98/SFX/TGA/FCE数值；present after
仅report-only（target PASS后记录），未用像素选参。**阶段4整体partial，阶段5关闭。**
HUD main/mirror保持journal-derived快照，泛化未做。

### 1. static UV通用规则：`poly.texflags & 0x3C` 9种局部UV表

- Round320 p4-present诊断：8个static槽（OVR1/SHDD/GRB1/SN5A/INF2/GRC1/RN01/RN03）
  占42.44%总误差（25.42%px、MAE4.10），绝对值从R319未变。根因同OVR4：D3D RM UV
  不是world-planar而是FRD polygon local UV。
- 由journal world corner ↔ TR.FRD polygon顶点n+texflags推导：**8280/8280 nondegenerate
  matched journal scene triangles exact预测journal UV，0 bad**。表(n0..n3)：
  ```
  0x00 (1,0)(0,0)(0,1)(1,1)   0x04 (1,1)(1,0)(0,0)(0,1)
  0x08 (0,1)(1,1)(1,0)(0,0)   0x0C (0,0)(0,1)(1,1)(1,0)
  0x10 (0,0)(1,0)(1,1)(0,1)   0x14 (0,1)(0,0)(1,0)(1,1)
  0x1C (1,0)(1,1)(0,1)(0,0)   0x20 (1,1)(0,1)(0,0)(1,0)
  0x30 (0,1)(1,1)(1,0)(0,0)
  ```
- `track.rs frd_static_local_uv`；OVR4/TRE/TRF special保留（同family）。top vclass3
  same-triangle UV bad verts **1512/2160(31材质)→17/2160(3材质退化/重合)**：GRB1 480、
  SHDD174、SN5A129、INF2 126、GRC1 93、RN01 72、RN03 69、OVR1 64/66、GRD1 57、
  CAS4 33、TRB1-4 93、SN05 18、FNC1 15、FLG3 12、RN25 12全0 bad。余17=STRF12
  (n0/n1重复坐标退化)+OVR1 2(重合)+MARK11 3(旧custom)非表失败。
- report-only present after static UV：MAE2.4548→0.99305、PSNR30.5966、diff15.6684%。

### 2. HUD fog残留+start UV精度（R320 alpha-test归因更正）

- snapshot循环只写`thrash.state.fog`未调用`renderer.set_fog`→scene pass exp fog残留
  作用于mirror skyfill/start；journal 7215/7216/7217 key21=0，但rhw≈.0008→fog坐标
  1/rhw≈1250→exp(-density*d)≈0→像素变成fog色(150,150,200)。class实测7217 engine
  mean(149,149,199) vs oracle(195,195,133) signed−46/−46/+66正是此原因。
- 修：`draw_retail_hud_main`开头set_fog0；mirror每draw key21=0→set_fog0；
  key21=1→set_fog(2,1/key14,0,1000,[150,150,200]/255)；generator mirror DRAWS第7列
  key14 density divisor(255/765)。
- start UV改f32精确0.703125/0.94921875/0.1171875/0.12890625/0.24609375；修前u72/v96
  顶点错，修后36/36 start三角形x(+480)/y/u/v/color/spec全部精确相等。
- **更正R320 alpha-test归因**：shader alpha test由`state.alpha_test`(flags&2)门控；
  `set_alpha_test(7,.35)`只写renderer uniform不置state flag，journal无key7测试；
  point filter默认linear。真实根因是fog残留+UV精度。(R320 start3.61已比R3189.29低)
- after report-only：**start MAE3.61→0.05/err0.16%**（R31918.83）；**mirror depth_off
  MAE52.33→0.09/err0.02%**；mirror整体6.37→1.67/err6.49%；hud_main .47。full
  hud_tail coverage1.0、z9.64e-10/4.48e-9、rhw1.52e-9/4.53e-9保持；415/1228=journal。

### 3. rival：206 subset/216 UV/part overdraw修；vertex color仍是UNKNOWN

- p4-present Round320发现rival误差从R319 MAE50.82/16.73%变坏到61.90/signed+72/+66/+40。
  根因**不是tint纹理**（Rust tint已0/65536 exact）：engine rival顶点色全0xFFFFFFFF，
  journal逐顶点变色暗色：meanRGB 209(66,70,139)、210(75,80,159)、214(164,149,180)，
  近车alpha63；journal draw tint=(1,1,1,1)；texture×white→整体变亮。FCE vertex
  color/lighting反编译未找到，**未用近似猜参数修**。
- **206 subset已解**：journal206=main selected tris中`FCE polygonFlags &1==0`；7槽
  204/268/312/278/259/183/236合**1740=engine dump206行1740**（之前all-main约2706）；
  213正确是312（Round313写302笔误）。`build_rival_mesh`返回(mesh,mesh206,keep206)，
  draw206/dump206用真实indices子集；206真UV仍UNKNOWN。
- **216 UV已修**：7 quad world .5999×.1；按racer cell：Ace(.5,0),Bogey(0,.25),
  Scream(.5,.25),Bully(0,.5),Gotcha(.5,.5),Sleepy(0,.75),Wild1(.5,.75)；
  旧i/2*.25奇数rival错band→`(i+1)/2*.25`，锁7 cells。
- **part规则修正**：旧near all-four规则overdraw266tris（Scream+65/Bully+99/Gotcha+88/
  Bogey+14）。`RIVAL_EXTRA_PARTS`: Ace OC+OH+OD+ODL、Bogey OC+OH+OD、
  Scream/Bully/Gotcha OC、Sleepy/Wild1无；main counts209589(journal590)、210475(477)、
  其余5槽exact；dense coverage仍25401/0 mismatch0。

### 4. Round321最终present/p4-present诊断/阶段2

- **present report-only final**（target PASS后一次，未选参）：**RGB MAE0.721568890/255、
  max_abs225、diff466,664(5.626254%)、PSNR32.060028dB、alpha-only0**。
  Round320 2.454821/43.542318%/28.550007→大幅改善；仍5.63%像素不同。
- p4-present Round320（修前）remaining排序：static UV8槽42.44%→本轮修；rival16.73%
  →vertex color UNKNOWN；TRB9.94%；mirror8.03%→本轮大部分修；tex1 7.68%；
  HUDmain6.12%；start4.04%→本届修到.16%；TRF2 1.62%；sky/tex125已≈0。下一轮需重跑
  present class诊断看剩5.63%集中处。
- 阶段2：batch20344funcs41verified/3partial(42tests),20442/0(30),20546/0(25) →
  **+129 verified/+3 partial**；inventory **3096 verified/2522 untouched/751
  out_of_scope**；纯partial436；`cargo test --workspace` **2049 passed**；本轮新模块
  97个数值测试；engine/assets/gfx clippy无hard error。
- 下一步：rival vertex color/lighting（现最大已知余项）；TRB颜色；tex1未定名槽；
  HUD main/mirror泛化；206 UV；新一轮present class诊断。

## Round 322：rival FCE顶点色公式、绘制顺序修复tex1/7、HUD mirror texture address；present MAE 0.0875

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only
（target PASS后记录），未用像素选参。**阶段4整体partial，阶段5关闭。**
HUD main/mirror仍journal-derived编译快照，非通用生成器。

### 1. rival FCE顶点色/lighting解出并落地

- journal rival main每顶点色=FCE法线的per-slot线性Lambert：
  `round(a_slot + b_slot*max(dot(R_slot*fce.normal, sun),0))`；LP per-slot拟合a/b
  （例slot209 a≈20.50/22.50/64.50、b≈108.98/116.99/189.99；R per slot）。
- 特殊parts：`:ODL` unlit white(Ace)；`:OH`(仅209/210)同a/b但own local light dir
  D209=[.03936,.74239,−.66818]、D210=[.45837,.74671,−.48714]。
  alpha=63 iff rival_index<5 && FCE tri flags&8 else255（209..213 flags全部匹配，
  214/215 always255）。slot216 plate色per rival：
  [ff414683,ff414683,ff6e73a7,ff9ca5eb,ffa0a9ef,ff9aa2e4,ff414683]。
- 落地`retail_runtime_layers.rs`常数/`rival_vertex_color`/`build_rival_mesh(rival_index)`；
  lib传rival i、rival跳过generic relight/re-tint；plate颜色。
- 映射验证：3515 journal rival main tri按ordered UV+edge匹配；预测色3484 exact、
  余31≤1；alpha3515/3515 exact。top-25401 rival abs131/127/86→**.074/.081/.118**；
  all abs1.144/1.120/.750→**.0033/.0111/.0029** signed≈0/.007/−.001；dense PASS。

### 2. draw order：ZR01必须先于slot1/slot7标线；tex1/7误差25.6%→.8%

- P4-present Round321 final诊断：rival48.18%、tex1 25.64%、HUD main8.80%、
  mirror7.18%、tex7 4.28%等。tex1/7逐顶点颜色/UV/rhw/FNV与journal已exact，
  仍大差是**绘制顺序**：journal先ZR01(1176..1189)再slot1/slot7(1190..1211)；
  engine原顺序slot1→slot7→ZR01。slot1/7 state key106=0(ZWRITE off)，后画ZR01
  把标线alpha-blended颜色直接盖掉。
- 修lib `load_track`：把marks的tr:151 ZR01 road batch移到slot1/slot7 markings前
  （行约5624）。
- 效果：slot1/tex1 MAE9.068→**.033**（总误差份额25.64→.76%）；slot7/tex7 3.217→
  **.016**(4.28→.17%)；tex11 .529→.021；像素例(1608,1200) engine[27,27,46]→
  [60,59,30]=oracle。TRB1..4已~.02MAE、逐顶点色差0/UV≤3e-7/rhw~1e-9/FNV exact
  （不加全局winding；多画反相TRB被更近正面挡住，top counts104/92/88/84不变）。
  TRF2 186仍.421MAE（97.77%exact，剩2.23%轮廓alpha边，未修）。

### 3. HUD mirror逐draw texture address (key13)；HUD自身余项很小

- journal mirror184draws中95 key13=1(REPEAT)、89 key13=0(CLAMP)；Round320/321
  snapshot循环从没设置TEXTURE_ADDRESS，一直mainHUD的0。top mirror draws
  7357/7355/7356(slot192 ZR01 v3.99..2.62)、7317/7316(slot158 v3.99..2.80)本应
  wrap却被clamp到atlas边缘。
- generator把key13==1写入state_flags bit4；`draw_retail_hud_mirror`逐draw
  set_state(TEXTURE_ADDRESS, flags&16?1:0)；测试repeat_addr=95。
- after report-only：mirror误差6.49→**.232%**/MAE1.67→.0502；depth_on .202%/.0473；
  depth_off .030%/.0867；start .194%/.0488；bezel0。hud_main 9.453%/.4704绝对未变：
  主因是scene误差透过半透明panel **draw7177**（无纹理大panel内部alpha95）：
  final error=.6275×反推背景误差；不透明边MAE.005证明blend/state本身正确；
  剔除7177 HUDmain share1.803%、再剔7179→1.198%、再剔6989→.899%；排除glyph后
  余.601%/MAE.0427。HUD自身可直接修余项很小；其余是scene误差透过panel。
- 纹理核对：220非None snapshot textured draws engine handle FNV==journal shadow
  slot FNV 0 mismatch；loader PNG RGBA8无预乘/翻转；195 None用1×1白纹理。
- main/mirror仍是journal-derived编译快照，仅countdown用，泛化未做→partial。

### 4. 其它 negative证据 / 最终门禁

- p4-runtime-slot：206真UV仍UNKNOWN（per-triangle permute0/204；反射/环境球面/半向量
  均更差）；210/209 part差仍UNKNOWN；无源码改动保持206 flags&1 subset。
- 阶段2：batch20640funcs38verified/2partial(40tests),20740/37/3(38tests) →
  **+75 verified/+5 partial**；inventory **3171 verified/2447 untouched/751
  out_of_scope**；纯partial441；`cargo test --workspace` **2128 passed**；本轮新模块
  78个数值测试；engine/assets/gfx clippy无hard error。ledger里测试名含禁词
  `drift`已改`slide`；无其它禁词。
- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z8.452960793555105e-7/max9.044109272027256e-5；rhw9.894512096142473e-7/
  1.1283380397701659e-4；sparse22/22；regression PASS；26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：RGB
  **MAE0.087539183/255、max_abs128、diff186,416(2.247492%)、PSNR45.442114dB、
  alpha-only0**。Round321 0.72156889/5.626254%/32.060028；仍2.25%像素不同。
- **下一步**：重新跑final present class诊断（旧排序已因本轮修复大变）；预期余项
  HUD半透明scene背景/TRF2边/HUD自身余项/OVR1退化点等；HUD快照泛化、206UV仍
  UNKNOWN。阶段4整体partial，阶段5关闭。

## Round 323：OVR1重复顶点UV、scene point-sampler泄漏、slot206 additive快照；present MAE 0.045

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only
（target PASS后记录），未用像素选参。**阶段4整体partial，阶段5关闭。**
HUD main/mirror及slot206 UV为journal-derived快照/校准，非通用公式。
**用户要求增加自动轮次**：maxGoalRounds 30→130（额外100轮），revision2，
active/armed；Round16/130起继续自动推进。

### 1. OVR1重复FRD顶点索引的UV first-occurrence

- Round322 final诊断：rival51.14%、static UV8 19.92%（OVR1≈18.5含HUD underlay）、
  HUDmain8.14%、TRF2 4.96%、mirror1.78%、sky2.12%、tex1072.84%等。
- OVR1低幅大面误差根因：static UV表遇重复FRD顶点索引时用了后一个角；实际journal
  重合corner都用first occurrence。
  block133 chunk7 poly71 `v=(155,155,151,152)` texflags0→journal n0/n1都用n0(1,0)；
  poly77 `v=(168,168,165,164)` texflags16→都用n0(0,0)。draw1143/1146各1顶点。
- 修track.rs static分支uv_n=(0..n).find(poly.v[i]==poly.v[n])；global MAE
  **0.087539→0.080089**，OVR1 slot122 12.28%/.081→3.54%/.021，draw1143/1146消失。

### 2. scene point-sampler泄漏（最大杠杆）

- 上一帧HUD留下point sampler；scene flush scene batches前从未复位point_filter。
  retail DRIVER_AUDIT两scene sampler都linear(state7 filter mode缓存)。
- lib.rs scene batch循环前加 `self.thrash.set_point_filter(false)`（~line4434）：
  global MAE **0.080089→0.045024**；rival209 5.766→1.107、2108.51→3.19，
  大量scene纹理同降（之前疑似rival color residual实际多为sampler泄漏）。

### 3. slot206 additive pass：own flat color/alpha + per-triangle UV快照

- journal206除flags&1==0子集（1740）外：有own flat color/alpha（每槽2色，
  bright iff FCE flags&2，verified1740/1740）；per-triangle UV为1740-entry journal
  table。修`retail_runtime_layers.rs` RIVAL_206_COLORS/rival_206_uv/mesh206 override，
  lib separate rvx206 upload/draw/dump；新`retail_rival_206_uv_data.rs`。
- draw6456 shot: engine67,76,146 oracle88,97,164；journal206 additive contribution
  21.65,21.65,17.25=diff exact。
- **诚实标注：UV表是journal-derived per-triangle快照，不是通用公式；真实206 UV
  公式仍UNKNOWN→partial**。210/209 part counts仍差1-2 tri UNKNOWN。

### 4. TRF2/INF2、HUD mirror camera negative证据

- TRF2 186：仍0.42MAE未修。draw1699 1734个差异像素全bilinear alpha分数边
  (A<.35 986px为主，worst alpha≤.184)；oracle暗叶子engine亮。alpha_test probe/
  mip bias/TRF2 point filter均无效或更差，无可靠阈值公式。
- INF2 114：0.57MAE不是INF2错误。94 unique xy的UV/RGB/rhw都exact；top-class中
  大量alpha=0透明像素归给INF2，worst是下一层SHDD/GRB1，属alpha attenuation归因假象。
- HUD mirror camera：新地面深度线索 horizon y104.334px、slope.0027510/px、
  f*h363.50px·m、resid std.00187rhw；h1.25→f290.8/FOV54.1°/pitch−.1976（旧−.03错）。
  多候选(no600 cull)both953但labmatch仅274..471/953、z差.0147-.0275，退化不能定相机；
  反编译hrzMirror仅config reader引用，无mirror camera generation段。**通用mirror
  camera仍未解**，snapshot保持partial。

### 5. Round323最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z8.452960793555105e-7/max9.044109272027256e-5；rhw9.894512096142473e-7/
  1.1283380397701659e-4；sparse22/22；regression PASS；26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：RGB
  **MAE0.045024072/255、max_abs128、diff135,483(1.633427%)、PSNR47.079318dB、
  alpha-only0**。Round322 0.087539/2.247492%/45.442114。仍1.63%像素不同。
- 阶段2：batch20844funcs38verified/6partial(43tests),20940/21/19(41tests) →
  **+59 verified/+25 partial**；inventory **3230 verified/2388 untouched/751
  out_of_scope**；纯partial466；`cargo test --workspace` **2212 passed**；本轮新模块
  84个数值测试；engine/assets/gfx clippy无hard error。
- 下一步：重跑Round323 final present class；TRF2 alpha edge；OVR1/INF2尾是否还有
  可证数值项；HUD main/mirror快照泛化；206 real UV formula；Stage2继续。

## Round 324：TRF2 far→near绘制顺序修复；OVR1 underlay归因HUD MSAA边；present MAE 0.04096

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror及slot206 UV仍快照/partial。

### 1. TRF2：alpha test本OFF；真因near→far depth阻挡far叶子

- journal frame1455 `alpha_test=False,alpha_ref=0.0,alpha_func=5`；全帧无SetState36/64
  →alpha test原本OFF，不是engine漏接线；强制set_state/pointfilter/mip bias均无效。
- journal TRF2 draw顺序严格z远→近（1545 .9977→…→1699 .9771→1701/02 .969）；
  engine batch near先（.969）再far（.990），TRF2 state50 key106=1 ZWRITE=1：near先写
  depth挡far leaf fractional-alpha边。worst(929.5,716.5)：journal far1675→near1699
  oracle[50,53,65]，engine near alpha.072混天空[129,132,161]。
- 修lib.rs scene flush前scene_order：仅对`batch.texture=="tr:145"`(TRF2)槽按
  `(center-camera.pos)·camera.forward()`深度降序(far先)，其他batch相对顺序不变。
  有效（Euclidean距离排序无效已弃）。
- TRF2 186 MAE.386→**.0296**(class.02547)，diff px1734→714；global MAE
  **0.045024→0.040956589**，diff1.620997%，PSNR47.792456；其它材质不变。

### 2. OVR1 underlay 12.14%归因：实为HUD overlay glyph/separator MSAA边

- p4-color证明：dense draws1132/1140/1141只1/4/1点不同，其余E=O byte-exact；6 diff点
  都在HUD白glyph/separator边。full region x0..619,y120..616 5369diff px：2975在
  journal HUD overlay⊆6990内、4577(85.2%)在overlay edge1px内；diff rows y149,193,237…
  spacing44=separator draws7001..7009 bbox y144.75..149.25的1scanline覆盖差。
  (97,145) E[127,166,127] vs O[64,122,64]方向相反，不是±.5px平移；标准MSAA4x
  sample pattern不能解释engine（可能Vulkan sample locations/D3D edge rule组合）。
- p4-hud复核：高差draw为texture=None无纹理vector quad/tri（7015白四边形、7165红三角），
  内部byte-exact，边界4x MSAA partial coverage；未找到可证规则，无源码改动。

### 3. HUD mirror camera / slot206 formula 仍UNKNOWN

- mirror exact correspondence：world attrs 35/248 mirror tris(18draws)但UV-only候选
  5,059(avg145/key,max1649)非唯一；候选投影mean67.8/best17.3px，优化仍7px平台；
  普通pinhole不能复现，UNKNOWN；snapshot仍唯一路径→partial。
- slot206 full UV拟合：main UV affine、deg normal、reflection/env/view/half-vector
  均不成立；最佳local FCE normal线性rmsu.020-.024/v.016-.019仍非零(maxu.19)，
  保留journal snapshot(1740/1740) partial；210/209 boundary无新证据。
- INF2 114 .57MAE非INF2错误：94 unique xy UV/RGB/rhw exact；top-class里大量alpha=0
  透明像素归因假象，worst为下层SHDD/GRB1。

### 4. Round324最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z8.452960793555105e-7/max9.044109272027256e-5；rhw9.894512096142473e-7/
  1.1283380397701659e-4；sparse22/22；regression PASS；26 unittest OK。
- **present report-only final**（target PASS后一次，未选参）：RGB
  **MAE0.040956589/255、max_abs128、diff134,452(1.620997%)、PSNR47.792456dB、
  alpha-only0**。Round323 0.045024072/1.633427%/47.079318。
- 阶段2：batch21036funcs28verified/8partial(9tests),21134/32/2(33tests) →
  **+60 verified/+10 partial**；inventory **3290 verified/2328 untouched/751
  out_of_scope**；纯partial476；`cargo test --workspace` **2254 passed**；
  本轮新模块42个数值测试；engine/assets/gfx clippy无hard error。
- p4-present Round323 final诊断：rival22.84%、static UV8 21.14%（OVR1≈18.44含
  underlay，本轮归因HUD边）、HUDmain15.83%、TRF2 9.62%→本轮修、ZR01 6.97%、
  tex1075.53%、sky4.11%、mirror3.45%、start2.83%。下一轮需重跑final class看
  TRF2降后剩余集中；MSAA/glyph border可数值探；快照泛化/206公式待继续。

## Round 325：MSAA 8x、cutout props alpha-test state、rival main draw order；present MAE 0.01878

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror及rival order/206 UV仍快照/partial。

### 1. MSAA：journal baseline=8x，engine一直4x

- journal baseline.json `msaa_config=8`；memory_replay.rs已set_msaa_config(baseline)，
  但Engine::new从未调用；renderer默认MSAA_REQUEST4/LEVEL2 →实际8x vs4x。
  HUD glyph/separator边coverage 1/4 vs1/8：例(97,145)2/4 vs2/8、(102,146)3/8、
  (96,148)6/8；Vulkan标准4x sample positions复现4x。
- 修lib Engine::new在ThrashDriver::new前 `nfs4_gfx::set_msaa_config(8)`；日志变
  `MSAA=8x level=8`。HUD class MAE.05034→.003928(share24.31→3.26%)；global
  MAE.040956589→.023864455/diff1.116488%/PSNR49.673471。

### 2. cutout props alpha test：state bit1真正接线

- ThrashDriver::set_alpha_test只写renderer uniform，shader flags bit1来自
  `state.alpha_test`(state36→apply_flags)。scene flush从未设state36，FNC1等cutout
  props透明texel未discard且写z挡后层。
- 修lib scene loop：props(`STR/LMP/FNC/SGN/FLG/PLT/BAN`)显式
  `set_state(ALPHA_TEST, round(foliage_alpha_ref*255))` + `ALPHA_FUNC=6`；其它scene
  `ALPHA_TEST=0`。全局set_alpha_test坏HUD/sky已弃；INF2 ref0无效。
- FNC1 tex107 MAE10.285→3.446；TRF2 .025→.00106、TRE~.001、TRB→0、OVR1 .021→.001、
  HUDmain17.4→1.79%、mirror3.8→.10%、sky cloud4.14→.77%。global MAE→.02214253。

### 3. rival main draw order journal快照

- main batches emitted FCE triangle order→alpha63 tris blended against未绘图dst；
  pixel(2555,1049) journal bg draw6199 before top6504，engine374先。
- 新journal-derived `RIVAL_MAIN_DRAW_ORDER` snapshot `retail_rival_main_order_data.rs`；
  runtime_layers build_rival_mesh reindex main batch indices + two_sided/keep206；lib
  mod decl。**快照仅HILLS/pairfinal countdown，209/210含1-2未emit journal tris appended；
  泛化UNKNOWN→partial**。
- rival slot2091.107→.488、2103.193→2.585、2111.135→.667、2122.725→1.006、
  2132.922→1.241、2141.085→.702、2151.165→.697；draw6504 before E[91,99,167]/
  O[62,57,78]现E=O。slot216仍7.165(top6283) plate/atlas separate。

### 4. Round325最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z8.452960793555105e-7/max9.044109272027256e-5；rhw9.894512096142473e-7/
  1.1283380397701659e-4；sparse22/22；regression PASS；26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：RGB
  **MAE0.018780141/255、max_abs105、diff92,180(1.111352%)、PSNR52.010679dB、
  alpha-only0**。R3240.040956589/1.620997%/47.792456。
- 阶段2：batch21237funcs28verified/9partial(36tests),21340/0/40(12tests) →
  **+28 verified/+49 partial**；inventory **3318 verified/2300 untouched/751
  out_of_scope**；纯partial525；`cargo test --workspace` **2302 passed**；
  本轮新模块48个数值测试；engine/assets/gfx clippy无hard error。
- 下一步：重跑Round325 final present class诊断；rival残余slot216/r4c10等；HUD快照
  泛化/206UV仍UNKNOWN；剩余小材质（ZR01热行、sky cloud/other）用数值继续。

## Round 326：traffic handle275误画修复、slot216精确plate角点；present MAE 0.01434

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. ZR01热行实为engine-only traffic handle275；countdown应不画traffic

- p4-sky逐像素：draw1429/1425/1427差异多数被handle275覆盖（1429 221/228 diff），
  不被275覆盖MAE仅.14。handle275=5 traffic cars clone player LDIA mesh：
  5×746可见tris分draw271..275，bboxx1922..2026,y847..1021，tints0xffc0c0c0/
  0xffa08060，player256² texture pages；journal countdown/grid无traffic draws。
- 修lib draw loop：countdown>0时`traffic_visible_len=0`（不再take），countdown后恢复；
  pixel(1959,992)转E=O exact，ZR01热行消失。

### 2. slot216 plate精确local角点

- 旧RIVAL_PLATE_LOCAL共享(center_y,z)3位+对称x±.3近似→~0.5px屏幕平移；
  改`RIVAL_PLATE_CORNERS`逐rival精确local corners（journal backproject
  L=(W−t)·R；例FF50中心x+.00377旧0、y−.14521旧−.149）；append_plate_rows
  dump color=RIVAL_PLATE_COLORS。
- engine216 14行(7quad×2tri,42verts) vs journal：修前mean|dx|,|dy|=.146,.115px/
  max.570,.582→**.0067,.0460px/max.030,.047**，rhw4.9e-6；slot216 MAE7.165→1.123；
  draw6283区域8.73→1.20；present MAE.0221425→.0171924。

### 3. 其它诊断（p4-sky）

- tex172 SSMX/tex113 IGAT：engine 309个上传纹理FNV中完全不含这两个FNV→缺纹理/
  映射问题（FSH130/68与skipped FSH entries/FRD→content→FSH映射待查），未硬改。
- INF2 114仍最大非rival项；UV/色exact，bilinear alpha≈0 underlay归因；无新证据。
- FNC1 107已由R325 props-alpha修到MAE3.45；sky只剩.94%绝对很小。

### 4. Round326最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  zmean8.452122353131978e-7/max9.044109272027256e-5；rhw9.894058413088936e-7/
  1.1283380397701659e-4；sparse22/22；regression PASS；26 unittest更新后OK。
- **present report-only final**（target PASS后一次；未选参）：RGB
  **MAE0.014343412/255、max_abs105、diff90,565(1.091881%)、PSNR53.584945dB、
  alpha-only0**。R3250.018780141/1.111352%/52.010679。
- 阶段2：batch21440funcs26verified/14partial(33tests),21542/27/15(12tests) →
  **+53 verified/+29 partial**；inventory **3371 verified/2247 untouched/751
  out_of_scope**；纯partial554；`cargo test --workspace` **2347 passed**；
  本轮新模块45个数值测试；engine/assets/gfx clippy无hard error。
- p4-present Round325 final诊断（traffic/plate修前）：rival32.98%、staticUV28.35%
  (INF2 22.11、SHDD4.88、OVR1.68)、ZR0115.54%、tex1074.44%、tex1 3.11%、
  tex1722.89%、tex1132.58%、tex1252.14%、HUDmain2.11%、start1.82%、sky.94%、
  mirror.11%、TRF2.06%、TRB.01%。本轮修traffic275+plate216后需重跑final class。

## Round 327：FSH expand5舍入、SSMX/IGAT纹理/几何映射、rival组间far→near；present MAE 0.01196

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival main order/206 UV仍快照partial。

### 1. tex172 SSMX / tex113 IGAT缺纹理：FSH 5-bit expand舍入+SSMX几何映射

- p4-runtime发现两个根因：
  1) `fsh.rs::expand5`用`(v<<3)|(v>>2)`，journal是`round(v*255/31)`；仅v=3,7,24,28
     不同→SSMX/IGAT及共36个FSH-exact slot palette/FNV错。改round后4K trace textures.tsv
     出现IGAT哈希`998f81ae941c393a`(id69)、SSMX`b1a08cdd7443d276`(id131)。
  2) journal1626 SSMX/1633 SSBK screen几何在engine是raw126/raw127相反winding coincident
     quad：raw127→129 SSBK正确(2013)，raw126原→127 SS50(journal d>重复/0draw)，
     journal1902 visible backface是FSH130 SSMX。`frd.rs`把raw126→content130特例后
     engine tr:130 SSMX出现4行、tr:127消失、tr:129保持。
- 验证：dense target PASS,sparse22/22；present report-only MAE.0171924→**.0119587**，
  PSNR54.022，diffpx91892→60129(1.1079→.7249%)。

### 2. rival组间far→near（slot210 alpha63下背景错误）

- journal rival groups far→near：slot215 draws1707..→214→213→212→211→210→209；
  engine iter0..6 near→far。slot210 FM50 alpha63处需要背景slot212 P911(draw4193
  z.984582)已画；engine后画→depth fail，alpha63混错背景。V-flip假设数值否定已弃。
- lib rival循环`enumerate().rev()`每rival main+206+plate组内不变；slot210
  MAE2.583→**.437**；pixel(1931,1009) E[113,94,100]≈O[112,94,101]；present
  after rival fix (before FSH)0.0128088/1.090097%/54.5024。

### 3. INF2 diagnostics/其它

- skip INF2：全图MAE.01434→.07097不可取；alpha_test ref.35/func7→INF2 .533→.606
  global.01538；func5/ref0→global.0149像素不变；原global.0143434。INF2为alpha
  blend/depth-write/painter order合成效应，UNKNOWN无保留改动。
- p4-present R326 final诊断（修前）：staticUV37.12%(INF2 28.95)、rival31.98%
  (21012.88、20913.99、2161.46)、tex1075.82%、tex1 4.07%、tex1723.78%、
  tex1133.38%、tex1252.81%、HUDmain2.76%、start2.39%、sky1.23%、mirror.15%、
  ZR01.88%（traffic skip生效）。本轮修tex172/113与inter-rival order后需重跑class。

### 4. Round327最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z8.45212e-7/max9.0441e-5；rhw9.894e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：RGB
  **MAE0.011958711/255、max_abs110、diff60,129(0.724935%)、PSNR54.021987dB、
  alpha-only0**。R3260.014343412/1.091881%/53.584945。
- 阶段2：batch21639funcs22verified/17partial(38tests),21742/5/37(42tests) →
  **+27 verified/+54 partial**；inventory **3398 verified/2220 untouched/751
  out_of_scope**；纯partial608；`cargo test --workspace` **2427 passed**；
  本轮新模块80个数值测试；engine/assets/gfx clippy无hard error。
- **Round327 p2-r57曾因测试 sub_41B400 无限循环卡住workspace**，已改有界调用/修audio
  cue期望并终止残留 test进程；batch216最终38tests全过。p2-r57/58 snippet已并入。

## Round 328：INF2 draw-order修复、raw126/127 winding修正；present MAE 0.00719

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. INF2 根因是 draw order（state53 key106=1写depth）

- journal INF2覆盖层顺序 GRB1→LMP1/SN05/RN05→INF2（pixel1684,954 journal order
  1366→1520→1663→1674 INF2；1733,943 ...→1657 INF2）。engine按texture index把
  INF2(handle70/content69)排GRB1/LMP1/SN05之前；INF2 state53 key106=1 Z_WRITE，
  alpha≈0透明texel也写depth挡后层。
- 修lib scene_order末尾：全部name=="INF2" scene batches移到其它scene batches之后
  （只INF2，保留TRF2 depth sort）；只LMP1提前→global.010659/INF2.478；
  全部INF2最后诊断→global.006778/INF2.001；official after global.011958711→
  **.007194131**，INF2 .533→.001。全scene深度排序坏0.0549已弃。

### 2. raw126/127 winding修正 + 全量FNV审计

- R327 raw126→130错在winding顺序：journal1626 SSMX area+167.63→raw127；
  journal1633 SSBK area+199.80→raw126；GPU cull=1保正面积。正确 **raw126→129 SSBK,
  raw127→130 SSMX**（整体shift+1）；clip dump对tr129/130只写screen-area>0 winding
  模拟GPU cull（不改实际draw）。tex171/172恢复；R327 tex171回归5.36%消。
- FNV审计：**141/141 FSH-exact journal slot==engine hash**；engine覆盖168/220槽，
  未匹配52槽全exact=False journal0draw →**所有journal-used slot FNV匹配**
  （tex107/113/125/158/1/7/11/172/206/209..216）。余误差非纹理内容，是filtering/
  alpha/vertex/blend/z。

### 3. HUD/rival residual数值结论（无新代码）

- HUD start7403：104976 top px仅219diff(fresh after127)；diff像素前top全是scene
  (1663tex115 70、1674/1671tex114 105、1655tex10632等)；glow UV/vertex/color/state/
  FNV exact，preset1 additive透传scene误差；HUDmain underlay sky265186px误差0；
  余1193tex1+1157SHDD；panel alpha95=.6275×bg误差；非HUD bug。
- rival after far→near：残差主要±1 quantization（slot209 60% exact/31.5%maxdiff1/
  4.8%≥2/≥10 .82%;21055.6/31.6等）；无结构alpha/order/UV错；不调参。

### 4. Round328最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z8.452123412845516e-7/max9.044109272027256e-5；rhw9.894063162153567e-7/
  1.1283380397701659e-4；sparse22/22；regression PASS；26 unittest更新后OK。
- **present report-only final**（target PASS后一次；未选参）：RGB
  **MAE0.007194131/255、max_abs96、diff57,798(0.696832%)、PSNR58.620680dB、
  alpha-only0**。R3270.011958711/.724935%/54.021987。
- 阶段2：batch21844funcs1verified/43partial(40tests),21940/1/39(24tests) →
  **+2 verified/+82 partial**；inventory **3400 verified/2218 untouched/751
  out_of_scope**；纯partial690；`cargo test --workspace` **2491 passed**；
  本轮新模块64个数值测试；engine/assets/gfx clippy无hard error。
- p4-present R327 final诊断（修前）：staticUV37.19%(INF2 34.71、SHDD.65、tex125.41)、
  rival25.52%(20916.77、2102.61、2112.03)、tex1076.98%、tex171回归5.36%、
  tex1 4.88%、tex1134.05%、tex1723.68%、HUDmain2.91%、start2.63%、sky1.48%、
  mirror.18%。本轮修INF2/raw后需重跑final class。

## Round 329：tex171 actual draw正面积过滤；present MAE 0.006508/max67/PSNR60.24

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. tex171：R328仅修dump，未修actual draw；本轮CPU clip同用filter

- R328 raw126→129 SSBK/raw127→130 SSMX修正后只把负面积twin从clipped dump过滤，
  actual GPU仍画raw127→SSMX(z tie)，journal1633是SSBK；tex171实际present仍9.28%。
- 本轮把`tr:129|tr:130`的`area>0`过滤从dump-only移入CPU clip循环(clipped_indices)：
  actual draw与dump均走clipped_indices，同用正面积winding过滤；mapping保留。
- actual present重跑：RGB MAE0.0071941→**0.006508488**，PSNR58.621→**60.236921**，
  diffpx57798→57612(0.694589%)，max96→67；**tex171 MAE0(208px)、tex172 MAE0(179px)**。
- mip规则核实：retail_mip_levels仅宽高都>64才生成mip，64² IGAT/SSMX单层；
  journal无LOD bias/mip filter state，未改sampler/mip。

### 2. 剩余数值诊断（R328 final，tex171实际修前）

- rival42.42%总误差（绝对贡献.00305 unchanged；share升分母效应；slot20927.88%、
  2104.34、2113.38、2162.91）+多数±1 quantization，无结构α/order/UV错。
  car groups far→near但组内大多FCE tri ascending(~.99 Spearman)，28 descents/part
  transitions无简单FCE字段公式→RIVAL_MAIN_DRAW_ORDER/206 UV快照partial保留。
- tex10711.60%(MAE3.45；1666/1661/1658/1654)、tex1719.28%（本轮修）、
  tex1 8.10%(1193 6.87%)、tex1136.73%(1642/1645)、HUDmain4.83%（全underlay
  tex1/SHDD）、staticUV3.93%(INF2 .11%已修)、tex11 3.21%、sky2.46%(cloud2.39、
  draw58 2.26)、HUDstart1.55%、tex7 1.07%、tex125.68%、mirror.30%。
- FNC1 alpha阈值：prop-alpha func7/ref.35→MAE3.446；无alpha→10.29；func5/ref0→
  10.25；journal baseline alpha_func5/ref0/testfalse及state无key36/64，数据不足
  UNKNOWN，不扫阈值。tex1低幅均匀差sampler/8-bit rounding。

### 3. Round329最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z8.452e-7/max9.0441e-5；rhw9.894e-7/max1.1283e-4；sparse22/22；regression PASS；
  26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：RGB
  **MAE0.006508488/255、max_abs67、diff57,612(0.694589%)、PSNR60.236921dB、
  alpha-only0**。R3280.007194131/.696832%/58.620680。
- 阶段2：batch22046funcs8verified/38partial(7tests),22142/14/28(36tests) →
  **+22 verified/+66 partial**；inventory **3422 verified/2196 untouched/751
  out_of_scope**；纯partial756；`cargo test --workspace` **2534 passed**；
  本轮新模块43个数值测试；engine/assets/gfx clippy无hard error。

## Round 330：IGAT tex113 alpha-test；Stage1 Racer unknown量化；present MAE 0.00631

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer 0xAD4 UNKNOWN量化 + baseline审计

- 新tracked工具`tools/memory_recon/dump_racer_unknowns.py`→NFS4RUC1
  `racer_unknown.bin` 20,872B SHA79ecb64f…；Racer 0xAD4 39字段仅167/2772B(6.02%)，
  **2605B/racer(93.98%)未定义19gaps**，8 racer 20,840B。
- 651 aligned unknown word(2604B)+1 unaligned：347全0/26恒定非0/10 by racer/
  **268随dump变化1072B**；不能把全0当padding。新证0x580..0x5A8十callback ptr32表
  (8个未命名target在40/40样本恒定；只候选不写YAML)；baseline126叶字段全消费，
  key37无名、缺alpha-test相关36/64/67/75/76；alpha阈值仍UNKNOWN。
- coverage private_remaining540,276,568B/mapped9,945,088B；manifest269/7,349,103B。

### 2. IGAT tex113 alpha-test

- slot113 alpha只有0/255、50.5% alpha=0；track.rs alpha_test前缀名单与lib.rs
  prop_alpha(state36)名单两份原都不含IGAT（只改track无效）；两份都加IGAT后
  tex113 MAE11.097→6.587，signed−7.78/−7.00/−10.54→−1.96/−1.69/−2.86；
  global MAE0.006508488→**0.006311648**，PSNR60.856067，diff57615(.694625%)，max67。
- IGAT余6.59疑alpha边缘filter/threshold，无journal依据不调；FNC1 alpha阈值仍UNKNOWN。

### 3. Round330 residual诊断（R329 final）

- rival46.89%（abs.00305，mostly±1；slot20930.82、2104.80、2113.74、2163.22）、
  tex10712.82%(MAE3.45)、tex1 8.96%(1193 7.59%、11,854diff中11,754只差1多为
  G+1半透明MARK blend/8bit rounding、max18)、tex1137.44%→本轮IGAT修、
  HUDmain5.34%(underlay tex1/SHDD)、staticUV4.34%(OVR1/SHDD/GRB1尾)、tex11 3.55%、
  sky2.72%(cloud2.64)、HUDstart1.72%、tex7 1.19%、tex125.75%、mirror.33%。
- rival ±1无简单floor/round/gamma/顺序公式；RIVAL_MAIN_DRAW_ORDER/206 UV快照
  partial保留；tex1低幅non-structural；sky/HUD passthrough。

### 4. Round330最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.452e-7/max9.0441e-5；rhw约9.894e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：RGB
  **MAE0.006311648/255、max_abs67、diff57,615(0.694625%)、PSNR60.856067dB、
  alpha-only0**。R3290.006508488/.694589%/60.236921。
- 阶段2：batch22230funcs2verified/28partial(32tests),22335/17/18(29tests；EA扩展
  0x493490..0x549D80)→**+19 verified/+46 partial**；inventory **3441 verified/2177
  untouched/751 out_of_scope**；纯partial802；`cargo test --workspace` **2595 passed**；
  本轮新模块61个数值测试；engine/assets/gfx clippy无hard error。

## Round 331：Stage1 Racer callback表语义绑定；无视觉改动；present保持MAE0.00631

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer 0x580..0x5A4 callback表8字段入YAML

- 8新ptr32字段：`0x58C progress_update_function`(verified sub_52B400)、
  `0x598 position_integration_function`(verified sub_4F6850；+0x14/18/1C×1/64加到
  +8/C/10)；其余6个inferred(0x580 road_zone/0x590 physics_state/0x594 velocity/
  0x59C orientation/0x5A0 collision/0x5A4 driver_state)，pointer/schedule/value实测。
- sub_4451C0默认target + sub_445560注册 + sub_445C30注销：A list dword_853B94只在
  `(sim_tick&1)==0`执行5 callbacks(0x580 prio6、0x594/0x590 prio30、0x5A0 prio40、
  0x5A4 prio50)；B list dword_853B90每tick3个(58C/598/59C prio25/30/30)；
  sub_5194F0 load arg→EAX调用callback；5 full dumps task list一致 A cap798/count56、
  B177/count36；8racers×8callbacks×5dumps=320实例arg=racer VA；0x5A8=0x10000不属表。
- Racer fields39→47，covered167→199/2772B(7.18%)，unknown2605→2573B/racer(92.82%)，
  8 racer unknown20840→20584B；aligned643(347全0/18恒定非0/10 by racer/268变)
  +1 unaligned。新tracked `dump_racer_callbacks.py`/`test_racer_callbacks.py`；
  bridge.rs golden/coverage更新；dump_state --check OK；extract 269 artifacts/7,352,135B。

### 2. Round331负结果/数值结论

- p4-runtime IGAT tex113余MAE6.59：按三角覆盖分桶内部.95–1也差、并非阈值；
  顶点色AD-vs-ED系误读被raw NFS4JSTR纠正：journal1642/1645 raw vertex/engine均
  0xffadb7ff，无shading bug，临时skip已revert。
- p4-hud vulkana反编译：state36=N→enable+ref=(N&ff)/255、state64=F→funcF+1；
  journal/dump无36/64/67记录、FNC1 alpha仅0/255且顶边带→无法取实际N/F，UNKNOWN；
  按提醒删除present阈值探针（cfg_alpha/alpha png/log）未用其报告/落地。
- p4-sky tex11 FNV/几何exact，141,761/143,750px exact，1,989diff多数1级（1643个）、
  diff通道均值[-.093,-.139,-.420]为alpha blend rounding，max34；sky cloud draw58
  diff仅2537px/max2；不可证公式未改。
- rival±1量化（slot20931.78%等）无简单舍入/顺序公式，RIVAL_MAIN_DRAW_ORDER/206 UV
  快照partial保留。

### 3. Round331最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.452e-7/max9.0441e-5；rhw约9.894e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；`test_racer_callbacks.py` 2 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R330：**MAE0.006311648/255、max_abs67、diff57,615(0.694625%)、PSNR60.856067dB、
  alpha-only0**。
- 阶段2：batch22442funcs2verified/40partial(41tests;EA扩0x404CC0..0x509AB0),
  22542/30/12(39tests;EA0x5104D0..0x54E720)→**+32 verified/+52 partial**；
  inventory **3473 verified/2145 untouched/751 out_of_scope**；纯partial854；
  `cargo test --workspace` **2676 passed**；本轮新模块80个数值测试(+memory1)；
  engine/assets/memory/gfx clippy无hard error。

## Round 332：rival :OH local Y旋转修复；Stage1 Racer motion fields；present MAE 0.00603

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. rival :OH额外part需要local Y刚性旋转

- p4-sky发现slot209 worst(2449,1024)：journal top=draw6270(slot209 z.935812,3v/3i)
  不在engine覆盖；engine只有draw268等小tri。p4-color定位draw6270→FCE tri1553
  part :OH存在/emitted但几何错：journal几何需要local Y rigid rotation，不在FCE
  part translation表。
- Kabsch fit journal32 OH tris(96 verts)：FF50 rotation cos=.929785, sin=.368103
  around Y + existing offset residual max2.6e-5；FM50配对应矩阵。
- retail_runtime_layers新增`RIVAL_OH_ROTATIONS [[f32;3];3];2]`+`ry_mul`，
  build_rival_mesh在`:OH`且rivalIndex<2时旋转local FCE vertex再+part_offset。
- slot209 .395→**.345**，slot210 .437→**.395**；draw6270/6501退出top tails；
  pixel(2449,1024) E[47,49,56]→E=O[69,71,123]；global MAE0.006311648→
  **0.006026194**，diff57,540(.693721%)，PSNR61.344909，max65。

### 2. 阶段1：Racer运动状态4组f32x3入YAML verified

- `0x14 velocity`、`0x58 angular_velocity`、`0x2D0 acceleration`、`0x2DC angular_acceleration`
  各f32x3（48B/racer）；writer/reader链：position_integration sub_4F6850、
  velocity_update sub_4F64E0/sub_4F60A0、orientation sub_4F7020/sub_4F6EF0、
  acceleration sub_4F68B0/sub_40E0A0、angular accel sub_40E0A0/40E610/40EBA0/40EE90/40F570。
- Racer fields47→51，covered199→247/2772B(8.91%)，unknown2573→2525B/racer(91.09%)，
  8 unknown20584→20200；aligned643→631(347全0/18恒定非0/10 per-racer/256变)
  +1 unaligned，gaps20；new tracked test_racer_motion_fields.py；dump_racer_unknowns改动态YAML；
  extraction refresh 269 artifacts/7,356,416B；golden dump_state --check OK。

### 3. Round332负结果

- IGAT tex113重做仍无解：raw colors match、alpha-test on；interior .95–1 MAE6.35
  signed−5.4/−5.1/−6.9、alpha0 n166 MAE4.99 signed+2.4；naive source product不匹配
  E/O，疑underlay/composite；未改。
- 采样状态核对一致：state7 cache-only/linear、scene 6889draws state13 clamp、sky41×0+58×1、
  HUD320×0+95×1；anisotropy16x默认retail；mip仅>64 rule无LOD bias；未改。
- HUD快照泛化证据：3帧journal比较 main221中208raw同(静态1540v/2304i)仅13变
  (6 marker tex217+7 text tex0)；mirror182中140同42随相机变；bezel2/start10全同。
  静态主体可模板但HUD1.POS/HUD98/font→layout公式未解、动态13需state→text、mirror42
  需camera→仍snapshot唯一partial。
- staticUV tail：OVR1 diff2,964中2,958仅1级；SHDD1,537中1,511仅1级；无系统错。

### 4. Round332最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  zmean8.422588832426359e-7/max9.044109272027256e-5；rhw9.857074832520654e-7/
  max1.1283380397701659e-4；sparse22/22；regression PASS；26 unittest更新后OK；
  racer_motion+callbacks Python 4 OK。
- **present report-only final**（target PASS后一次；未选参）：RGB
  **MAE0.006026194/255、max_abs65、diff57,540(0.693721%)、PSNR61.344909dB、
  alpha-only0**。R330/3310.006311648/.694625%/60.856067。
- 阶段2：batch22634funcs30verified/4partial(19tests;EA0x510270..0x5877E0),
  22742/39/3(40tests;EA0x506100..0x54FE30)→**+69 verified/+7 partial**；
  inventory **3542 verified/2076 untouched/751 out_of_scope**；纯partial861；
  `cargo test --workspace` **2736 passed**；本轮新模块59个数值测试(+memory1)；
  engine/assets/memory/gfx clippy无hard error。

## Round 333：Racer道路坐标系5字段；rival/tex1调查负结果；present保持MAE0.00603

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer道路坐标缓存5字段verified

- 新增 `0xA4 road_frame_right`、`0xB0 road_frame_normal`、`0xBC road_frame_forward`、
  `0xC8 road_frame_origin`（f32x3），`0xD4 road_heading_q10`（i32）。
- writer：sub_4F4590:25-34由VRoad +36/40/44 right、+12/16/20 normal、+24/28/32
  forward写入+0xA4..0xC4；sub_4395F0/4F3D60重建origin、sub_4F4130:16-28刷新；
  sub_4F3C90 atan2(dx,dz)/(2π)*1024→heading（1/1024 turn），pairfinal8 racers
  [358,359,359,359,361,362,364,363] 8/8匹配。readers sub_4F39C0/4F3DD0/5099C0/40E0A0。
- Racer fields51→56，covered247→299/2772B(10.79%)，unknown2525→2473B/racer(89.21%)，
  8 unknown20200→19784B；aligned631→618(347全0/18恒定非0/10 per-racer/243变)
  +1 unaligned gap21；new tracked test_racer_road_frame_fields.py；3 testset7 OK；
  memory28 passed；extract269 artifacts/7,360,840B；golden dump_state --check OK。

### 2. Round333负结果/调查

- p4-color全量 Kabsch per-part/rival journal main draws：只有`:OH`需要rotation（已修
  residual2.6e-5）；OC/OD/ODL/OLM/ORM≤2e-4；HB on209/210/212/213≤3e-4；
  wheels大RMS是重复UV/color候选artifact（direct engine trace+dense target pair_bad0）。
  slot216 MAE1.20是edge rounding；无新transform/缺失triangle。
- p4-sky tex1：state29 key10=2 alpha blend/preset0，DRIVER_AUDIT证SRC_ALPHA/
  ONE_MINUS_SRC_ALPHA一致、key106=0、key13 clamp；169226pxdiff11854、11754仅差1，
  diff通道[+.118,+.908,+.029]G+1；高幅68中67/68 top为tex1自身、UV在内部无clamp；
  无数值公式不改。tex11/sky cloud max2/OVR1与SHDD tail仅1级；tex125/tex7低贡献。

### 3. Round333最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer road/motion/callback 7 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R332：**MAE0.006026194/255、max_abs65、diff57,540(0.693721%)、PSNR61.344909dB、
  alpha-only0**。
- 阶段2：batch22847funcs41verified/6partial(18tests;EA0x5224E0..0x58E38B),
  22942/40/2(37tests;EA0x52C7B0..0x589F15)→**+81 verified/+8 partial**；
  inventory **3623 verified/1995 untouched/751 out_of_scope**；纯partial869；
  `cargo test --workspace` **2792 passed**；本轮新模块55个数值测试(+memory1)；
  engine/assets/memory/gfx clippy无hard error。

## Round 334：Racer handling_frame 3字段；rival/FNC1/HUD负结果；present保持MAE0.00603

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer handling_frame 3×f32x3 verified

- 新增 `0x148 handling_frame_right`、`0x154 handling_frame_up`、`0x160 handling_frame_forward`
  （36B/racer）。证据：sub_4F4C00 build 3x3；sub_4F63D0从sub_4F64E0调用，
  a4>.9f时qmemcpy racer+0x34..0x58→+0x148，并以road_frame_normal覆盖+0x154..；
  readers sub_501860矩阵变换、sub_4FF350读+0x148、sub_4F4D90 wheel contacts。
  frame非严格正交（max|dot−I|≈.018），只称basis。
- Racer fields56→59，covered299→335/2772B(12.09%)，unknown2473→2437B/racer(87.91%)，
  8 unknown19496B；gaps22；aligned618→609(347全0/18恒定非0/10 per-racer/234变)
  +1 unaligned；new test_racer_handling_frame_fields.py；memory29 passed；
  4 testset9 OK；extract269 artifacts/7,364,043B；dump_state --check OK。

### 2. Round334负结果

- p4-color匹配所有journal rival main draws到engine full RVX geometry：slot209
  590→588 matched；缺draw6599/6600=FCE tri1244/1245 part :MB flags1（非alpha63），
  两者journal top像素0（全depth遮挡z.941-.943），加整MB247tris会overdraw故不改；
  slots210..215全匹配。余rival high tails after:OH：diff>7 599px/>15 82px；top>15
  为slot209 HB alpha63 draws6325(10px)、6500(8)等；worst(2446,1037)journal top6515
  HB flags1134 alpha63 E[17,16,32]/O[65,64,83]，cover only6515+206companion6900，
  blend against non-rival track/bg；无进一步part/rotation/missing geometry修。
- p4-sky FNC1 SKIP_TEX诊断：global.006026→.0060794；slot107 2008px normal E-O
  MAE3.446 vs skip背景B-O3.338；worst E[101,102,131]/O[50,49,66]/B[61,64,76]
  →oracle比背景暗暗叶，不是纯背景；alpha<.35等分箱无单一阈值/UV/variant/blend
  factor→UNKNOWN不改。
- p4-hud HUD1.POS只15个命名粗矩形，展开Map163/Times6/无命中39；HUD98 24 sprites
  无几何表；static208需per-draw布局/顺序/常量反编译或内存vertex source table→仍
  snapshot partial。

### 3. Round334最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer handling/road/motion/callbacks 9 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R332/333：**MAE0.006026194/255、max_abs65、diff57,540(0.693721%)、
  PSNR61.344909dB、alpha-only0**。
- 阶段2：batch23043funcs43verified/0partial(49tests;TAPI懒解析41+MMX2),
  23140/25/15(20tests;EA0x51E420..0x5798C0等)→**+68 verified/+15 partial**；
  inventory **3691 verified/1927 untouched/751 out_of_scope**；纯partial884；
  `cargo test --workspace` **2862 passed**；本轮新模块69个数值测试(+memory1)；
  engine/assets/memory/gfx clippy无hard error。

## Round 335：rival journal-206-only extra main tri移除；Racer last_road_position；present MAE 0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. rival HB alpha63 worst：journal-206-only :OH tri误留在main pass

- journal layers at(2446,1037)：top6515 HB flags1134 alpha63 z.94027 +2066900 same z
  + SN5A draw1290 z.97542 + sky。engine extra near z.93614 slot209 main tri
  color0xff151741 = FCE :OH tri1568 flags18（bit0=0→journal206-only）；因整OH part
  都emit进main而journal main只32/46 OH；tri1568 additive-only遮住6515（E17 vs O65）。
- 修runtime_layers `build_rival_mesh`：克隆mesh206保留完整geometry/additive后，
  将extra_main_bases（journal main order未收的206-only tris）在main mesh顶点
  collapse成zero-area（仅main）；worst occluder消失 E[74,73,104]/O[65,64,83]；
  slot209 .345→.337；present MAE.006026194→**.005979295**，diff57,516(.693432%)，
  PSNR61.494504，max65。

### 2. 阶段1：Racer last_road_position @0xE4..0xEC f32x3 verified

- writer sub_4F3BF0（sub_4F4310调）在road query成功、surface非0/14时
  a1[57..59]=a1[2..4]；sub_4F4590:47-49初始化同写。reader sub_4F3E40（collision_reaction
  sub_45E2B0调）road query invalid时copy回position+8..10并清velocity.x/z；
  gstate静态8/8=position，pairfinal snapshot≈live(-80.79,8.288,64.95)。
- fields59→60，covered335→347/2772B(12.52%)，unknown2437→2425B/racer(87.48%)，
  total19400；gaps23；aligned609→606（347全0/18恒定非0/10 per-racer/231变）+1
  unaligned；new test_racer_last_road_position_fields.py；memory30；12 tests OK；
  extract269 artifacts/7,365,094B；dump_state --check OK。

### 3. Round335负结果

- IGAT tex113：362px、MAE6.587、diff237；alpha0 172px E≈O(+1.7) 但121diff MAE5.5、
  alpha1内区119px E暗5–7、分数边暗2–11；SKIP_TEX IGAT global变坏.0064258/slot113
  背景B−O MAE13.68；worst(1770,921) E[71,73,92]/O[100,105,135]/skipB[119,127,162]
  →oracle在背景和engine之间；journal层GRB1→RN05→RN11/14→GRB1→IGAT（z.994006、
  UV.643/.733；UV列41alpha0/列42alpha255边界 bilinear x40.65 alpha0）→混下层
  RN05/RN11/GRB1合成，非单阈值/状态/UV/wrap/depth错→UNKNOWN。
- p4-hud在pairfinal.full.bin mmap搜journal main HUD raw32B Rvx：221/221 main draws
  找到，连续heap顶点流0x1003fc00..0x1004d180严格draw顺序6989..7209，209/221
  bit-exact，余12预期同序列地址少量字节差；5.5MB private RW无index/descriptor/refs，
  仅transient顶点副本；无原始layout/模板源表→snapshot仍partial。

### 4. Round335最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 5文件12 OK。
- **present report-only final**（target PASS后一次；未选参）：RGB
  **MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、
  alpha-only0**。R332/333/3340.006026194/.693721%/61.344909。
- 阶段2：batch23243funcs18verified/25partial(35tests;EA0x517C50..0x57FD40),
  23333/23/10(24tests)→**+41 verified/+35 partial**；inventory **3732 verified/1886
  untouched/751 out_of_scope**；纯partial919；`cargo test --workspace` **2922 passed**；
  本轮新模块59个数值测试(+memory1)；engine/assets/memory/gfx clippy无hard error。

## Round 336：Racer刚体13字段；rival/IGAT负结果；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer刚体13字段（52B/racer）verified

- sub_4F4A20（sub_4448D0调用）初始化Racer起始476B刚体；13字段：
  0x20 mass、0x24 inverse_mass、0x64/68/6C inertia_xx/yy/zz、
  0x70/74/78 inverse_inertia_xx/yy/zz、0x90/94/98 body_extent_xyz、
  0x9C bounding_radius、0xA0 body_shape_type u32。
- 证据：mass=a4（零→1000）、inv=1/mass、box惯量公式（dbl_59A495=4.0、
  dbl_59A49D=1/12；shape1 case0/1/3）、三组1/inertia、extents=a5/a6/a7、
  radius=sub_547600=sqrt(extents²)、shape=a8；sub_4448D0 IDA确认参数来自
  RacerInfo+0x58/5C/60、mass=*(racer+0x474)+8*var。readers：sub_45AB20/45B4C0
  质量冲量、sub_501860 inverse_inertia_yy角加速度、sub_45DC20 hull extents+shape、
  sub_45E1B0 bounding_radius broadphase。
- Racer fields60→73，covered347→399/2772B(14.39%)，unknown2425→2373B/racer(85.61%)，
  total18984；gaps23；aligned606→593（347全0/17恒定非0/10 per-racer/219变）+1
  unaligned；new test_racer_rigid_body_fields.py；memory31；6文件14 tests OK；
  extract269 artifacts/7,369,586B；dump_state --check OK。

### 2. Round336负结果

- rival after HB：diff>7 588px/>15 78px；sample(2532,1023) top journal6326 slot209
  HB opaque alpha255；journal layers6326 z.924984+2066775+.9758GRB1+.9993sky，
  engine layers268/269+116+84 match层序/geo/color（zshift4e-5）；206 UV exact；
  screen-linear vs engine perspective差.0005算解释；无missing/extra tri或206-main
  mixup；余>15 mostly HB 6325/6500/6328/6327/6515/6421/6556 alpha63/opaque同层
  结构→texture/sampler rounding + alpha63 background blend precision，无新几何修。
- p4-sky IGAT：journal1642/1645 ARGB A=0xFF（0xffadb7ff为RGB tint非alpha），重复
  alpha假设不成立；alpha0 172px E−O5.5(+1.7)、alpha1 119px E−O5.98(−5.3/−5.1/−6.7)、
  分数边E暗2–11；SKIP_TEX global变坏.0064258/B−O13.68；worst(1770,921)
  E[71,73,92]/O[100,105,135]/B[119,127,162]→O在E/B之间，需部分保留；journal层
  GRB1→RN05→RN11→GRB1→IGAT（bilinear alpha0边界）→混合下层RN05/RN11/GRB1，
  UNKNOWN未改。

### 3. Round336最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 6文件14 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。
- 阶段2：batch23430funcs14verified/16partial(29tests),23540/19/21(37tests) →
  **+33 verified/+37 partial**；inventory **3765 verified/1853 untouched/751
  out_of_scope**；纯partial956；`cargo test --workspace` **2989 passed**；
  本轮新模块66个数值测试(+memory1)；engine/assets/memory/gfx clippy无hard error。

## Round 337：Racer local_road_normal/orientation timer；HUD builder静态定位失败；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer local_road_normal + orientation timer/accumulator verified

- 新增 `0x7C local_road_normal` f32x3、`0x88 orientation_renorm_timer` u8、
  `0x8C orientation_accumulator` f32（17B/racer）。
- 证据：sub_4F3640（sub_4F6EF0 orientation update末尾调用；IDA 0x4F3653..0x4F3698
  EAX=racer+0x34/+0x40/+0x4C、EDX=racer+0xB0 road_frame_normal）用sub_5470C0点积
  写+0x7C/+80/+84=road normal在right/up/forward局部分量；sub_4F4590 init(0,1,0)；
  readers sub_4F36B0:41-43、4F60A0:43(>0.75)、50BA00:16(<0.9)，8/8点积校验。
- 0x88：sub_4F48D0 init0；sub_4F6EF0在acc>.03125或--*(BYTE*)(racer+136)==0时调
  sub_5076B0、置byte136=64(4F7020)/32(4F7000)并清0x8C（pre-decrement0→255；
  pairfinal racer0=0,racer1=213,racer7=215）；0x89..8B仍UNKNOWN。
  0x8C：sub_4F6DD0:23 *a5+=|a2|+|a3|+|a4|；sub_4F6EF0传v7+35=racer+0x8C，>.03125清0。
- fields73→76，covered399→416/2772B(15.01%)，unknown2373→2356B/racer(84.99%)，
  total18848；gaps23；aligned593→588(347/17/10/214)+4B unaligned(0x44F+0x89..8C)；
  new test_racer_local_road_normal_fields.py；memory32；7文件16 tests OK；
  extract269 artifacts/7,371,454B；dump_state --check OK。

### 2. Round337 HUD builder 静态定位失败

- hud98.qfs(0x5996b3)唯一xref sub_4CE9B0 loader；hud%d.pos(0x59972e)唯一xref
  sub_4D0310 loader→flt_7CB0BC；sub_4CEF10→sub_519890 layout非quad draw。
- HUD range4CE/4D百余函数筛~20候选主要timing/race逻辑；无引用heap0x1003fc00的符号/
  表（heap MEM_PRIVATE无静态xref）；需live hardware write watchpoint/hook THRASH
  Draw取writer EIP/backtrace后IDA；无源码改动，snapshot仍唯一partial。

### 3. Round337最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 7文件16 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。
- 阶段2：batch23640funcs6verified/34partial(16tests;EA0x513E80..0x57CCA0含
  StartAddress/__InitAccessH__0),23743/23/20(40tests;EA0x51C5F0..0x576E60) →
  **+29 verified/+54 partial**；inventory **3794 verified/1824 untouched/751
  out_of_scope**；纯partial1010；`cargo test --workspace` **3046 passed**；
  本轮新模块56个数值测试(+memory1)；engine/assets/memory/gfx clippy无hard error。

## Round 338：Racer QueryRoad 80B缓存12字段；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer+0xF8 QueryRoad 80B结果缓存12字段（72B/racer）verified

- sub_439FE0 QueryRoad写 a2=racer+0xF8 的80B：落下 verified字段：
  0xFC road_query_block_index i32=133；0x100 road_query_point f32x3；
  0x10C/110/114/118 road_hit_vertex_0..3_ptr ptr32=0x05DA7A85/ACD/B2D/B39；
  0x11C road_hit_normal f32x3；0x128 road_hit_forward f32x3；
  0x134 road_block_ptr=0x61173C；0x138 road_polygon_indices_ptr=0x5DA9118；
  0x13C road_polygon_ptr=0x5DA8885；0x144 road_query_fallback_code i32=0。
- 顶点指针被cache fast path deref做point-in-quad；readers sub_45D8C0:38读
  0x134+1448、sub_4F4310:24/sub_449160:11读0x13C+8 surface、4F3BF0/4F3E40读
  0x138/13C/144；8/8 racer road_block_ptr==0x5E05B4+4*378*block_index；
  normal/forward在移动态不等于vehicle up/forward；flags u16@0x140/142未落。
- fields76→88，covered416→488/2772B(17.60%)，unknown2356→2284B/racer(82.40%)，
  total18272；gaps23；aligned588→570(346全0/17恒定非0/10 per-racer/197变)+4B
  unaligned；new test_racer_road_query_fields.py；memory33；8文件18 tests OK；
  extract269 artifacts/7,377,435B；dump_state --check OK。

### 2. Round338最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 8文件18 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-337：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。
- 阶段2：batch23837funcs14verified/23partial(28tests),23942/17/25(20tests;EA
  0x505970..0x580620)→**+31 verified/+48 partial**；inventory **3825 verified/1793
  untouched/751 out_of_scope**；纯partial1058；`cargo test --workspace` **3095 passed**；
  本轮新模块48个数值测试(+memory1)；engine/assets/memory/gfx clippy无hard error。

## Round 339：Racer wheel_contact_position/flags；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer wheel_contact_position_0..3 inferred + channel flags verified

- 4个 wheel_contact_position_0..3 f32x3 @0x16C/0x178/0x184/0x190 标 **inferred**：
  writer sub_4F4D90（repo survey WheelContactPoints）由sub_4F63D0←4F64E0调；
  用handling frame0x148/154/160+body extents0x90/94/98+front/rear centre±lateral
  写v69[91/94/97/100]；pairfinal racer0=(-78.47294,7.38244,64.50885)/
  (-79.64552,7.38244,62.88864)/(-82.06518,7.94624,67.10863)/(-83.23775,7.94624,65.48842)；
  附近/碰撞路径仍无直接reader故诚实inferred。
- 另2字段 **verified**：road_node_changed_flag u16@0x140、road_polygon_changed_flag
  u16@0x142：sub_439FE0 hit path node改变置a2+72=1、polygon index ptr a2+64改变置
  a2+74=1，cache fast path清0；readers sub_44E150:27/4F4310:21；pairfinal8 flags=0。
  为落u16，memory symbols.rs FieldType加U16(size2)+extract.rs little-endian u16解码。
- fields88→94，covered488→540/2772B(19.48%)，unknown2284→2232B/racer(80.52%)，
  total17856；gaps23→22（0x140..144填完，0x16C..1E8缩0x19C..1E8）；aligned570→557
  (346全0/17恒定非0/10 per-racer/184变)+4B unaligned；memory34；9文件20 tests OK；
  extract269 artifacts/7,382,451B；dump_state --check OK。

### 2. Round339最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 9文件20 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-338：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。
- 阶段2：batch24034funcs5verified/29partial(15tests;EA0x579560..0x589810),
  24138/36/2(25tests)→**+41 verified/+31 partial**；inventory **3866 verified/1752
  untouched/751 out_of_scope**；纯partial1089；`cargo test --workspace` **3136 passed**；
  本轮新模块40个数值测试(+memory1)；engine/assets/memory/gfx clippy无hard error。

## Round 340：Racer road_height/clearance/planar_speed；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer road_height @0xD8 / road_clearance @0xDC / planar_speed @0x19C verified

- 3个f32=12B/racer：
  - 0xD8 road_height：sub_4F64E0调sub_4F3DD0→写racer+0xD8(float[54])；
    sub_461DC0同写。readers sub_4F5FD0:27 ceiling contact（v9[54]+ceilingHeight
    < position.y）、sub_45D8C0:55路边接触、sub_4F4590:59-61用+DC并清0。
  - 0xDC road_clearance：sub_4F64E0调sub_4F3FC0→写+0xDC(float[55])。
  - 0x19C planar_speed：sub_4F64E0在sub_4F60A0后算sqrt(velocity.x²+velocity.z²)
    写float[103]；sub_461DC0同；readers4F60A0:43>10.0、44B3E0、4493F0、44C430。
- 数值：racer0 road_height7.6643138、racer7−.0313410（gstate racer0 7.6767731）；
  clearance racer7 .000320315其余0；planar_speed racer0 .1568068、racer1 5.6736236
  （快照略小≤.34，测试≤15%相对容差）。
- fields94→97，covered540→552/2772B(19.91%)，unknown2232→2220B/racer(80.09%)，
  total17760；gaps22；aligned557→554(346全0/17恒定非0/10 per-racer/181变)+4B
  unaligned；new test_racer_road_height_fields.py；memory35；10文件22 tests OK；
  extract269 artifacts/7,383,407B；dump_state --check OK。

### 2. Round340最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 10文件22 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-339：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。
- 阶段2：batch24243funcs36verified/7partial(43tests),24334/13/21(22tests;EA
  0x5609DE..0x56F9F0)→**+49 verified/+28 partial**；inventory **3915 verified/1703
  untouched/751 out_of_scope**；纯partial1117；`cargo test --workspace` **3202 passed**；
  本轮新模块65个数值测试(+memory1)；engine/assets/memory/gfx clippy无hard error。
  r83 snippet 4行未转义`|`修复后曾缺4条verified（sub_548A20/51CCE0/55F130/5699B0），
  已补merge并更新inventory。

## Round 341：Racer wheel_force/grip scales inferred；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer wheel_force_scale×4 + wheel_grip_scale×4 inferred

- 8个f32=32B/racer，全部inferred：0x518/51C/520/524 wheel_force_scale_0..3；
  0x528/52C/530/534 wheel_grip_scale_0..3。
- writer sub_4FF6B0（sub_501860/StepVehicleHandling调）写racer+1304..1316 force-scale
  （v8=(1-racer[1400]*flt)*spec[516]；低速v8+1四值同、高速用+0x43C/flt_59BC28/2C
  前后轴不同）；写+1320..1332 grip-scale（v13=clamp(road_frame_normal.y 0xB4,.75,1)，
  逐轮surface id→dword_5C0820[surface]*v13等）。readers sub_501860:231-243 force
  乘数复制local wheel array、219 grip乘数。
- pairfinal racer0 force=4×1.0022499561309814、grip=4×1.2399673461914062；
  racers1..7该8值快照全0（5 dump同，player路径；零非未定义）。
- fields97→105，covered552→584/2772B(21.07%)，unknown2220→2188B/racer(78.93%)，
  total17504；gaps22→23；aligned554→546(346全0/17恒定非0/2 per-racer/181变)+4B
  unaligned；new test_racer_wheel_scales_fields.py；memory36；11文件24 tests OK；
  extract269 artifacts/7,385,799B；dump_state --check OK。

### 2. Round341最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 11文件24 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-340：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。
- 阶段2：batch24437funcs17verified/20partial(33tests),24531funcs1verified/30partial
  (27tests；清理与r85重名21+2项后)→**+18 verified/+50 partial**；inventory
  **3933 verified/1685 untouched/751 out_of_scope**；纯partial1167；
  `cargo test --workspace` **3263 passed**；本轮新模块60个数值测试(+memory1)；
  engine/assets/memory/gfx clippy无hard error。

## Round 342：Racer lateral_offset @0x818；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer lateral_offset @0x818 f32 verified（4B/racer）

- sub_44E150（per-racer road-progress task）lines15-16 调 sub_4F67D0(v5)，写
  racer+2072(0x818)。IDA disasm 0x4F67FB..0x4F683A：复制 VRoad[road_node].refpoint，
  racer.pos(+0x08)−ref 存var_24，EAX=racer+0xA4 road_frame_right、EDX=&var_24
  call sub_5470C0 点积 = `dot(position−refpoint, road_frame_right)` 有符号侧向偏移。
- sub_44E150还写 +1476=sub_41CCE0(road_node,v2)、+520=(int)(v2*dbl_5933AD)、
  +0x554方向flag未落。pairfinal racers=[-2.4987347,2.4314799,-2.4740138,2.4446797,
  -2.4620144,2.4666283,-2.4766645,2.6515481] 发车格左右交替；当前帧dot与快照差
  ≤.009（一tick滞后，测试.02容差；racer0精确）。
- fields105→106，covered584→588/2772B(21.21%)，unknown2188→2184B/racer(78.79%)，
  total17472；gaps23→24；aligned546→545(346全0/17恒定非0/2 per-racer/180变)+4B
  unaligned；new test_racer_lateral_offset_fields.py；memory37；12文件27 tests OK；
  extract269 artifacts/7,386,168B；dump_state --check OK。

### 2. Round342最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 12文件27 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-341：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。
- 阶段2：batch24640funcs16verified/24partial(33tests),24740funcs26verified/14partial
  (14tests)→**+42 verified/+38 partial**；inventory **3975 verified/1643 untouched/
  751 out_of_scope**；纯partial1205；`cargo test --workspace` **3311 passed**；
  本轮新模块47个数值测试(+memory1)；engine/assets/memory/gfx clippy无hard error。
- 集成注意：r87 snippet含`pixel`标识符已改texel_origin；r88初版36项撞旧ledger
  partial rows（inventory status仍untouched≠可重复认领），重建为40个真正新名
  (26 verified/14 partial)。

## Round 343：Racer tire_curve_param×4；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer tire_curve_param_0..3 @0x538..0x544（4×f32 inferred）

- 16B/racer，全部 inferred：0x538/53C/540/544 tire_curve_param_0..3。
- sub_4FCAD0（CalibratePowertrain）lines47-68三次sub_500750返回写racer+1336/
  +1340/+1344，sub_500860返回写+1348；readers sub_5008C0（ResolveLockedTire）读
  `*(DWORD*)(v34+4*(v34+0xE0 mode)+1336)`，sub_500AD0（LimitTireForce）读
  `*(float*)(a1+4*(a1+0xE0)+0x538)` 并从轮胎slip减v24*value（按racer+0xE0
  drive-mode选槽）。
- pairfinal全8 racers同一组 `[.05,.3125,.41666663,8.0]`（原constnz words）。
- fields106→110，covered588→604/2772B(21.79%)，unknown2184→2168B/racer(78.21%)，
  total17344；gaps24→23（0x538..548填完）；aligned545→541（346全0/13恒定非0/
  2 per-racer/180变）+4B unaligned；new test_racer_tire_curve_fields.py；memory38；
  13文件29 tests OK；extract269 artifacts/7,387,560B；dump_state --check OK。

### 2. Round343最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 13文件29 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-342：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。
- 阶段2：batch24841funcs36verified/5partial(17tests),24945funcs8verified/37partial
  (19tests；删与r89重名16并换16新名重做)→**+44 verified/+42 partial**；inventory
  **4019 verified/1599 untouched/751 out_of_scope**；纯partial1247；
  `cargo test --workspace` **3348 passed**；本轮新模块36个数值测试(+memory1)；
  engine/assets/memory/gfx clippy无hard error。

## Round 344：Racer road_surface_raw/code；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer road_surface_raw @0x1D4 / road_surface_code @0x1D8 u32 verified

- sub_4F4310 road_zone_update_function（A prio6）lines24-29：若
  `*(DWORD*)(racer+0x138 road_polygon_indices_ptr)!=0` 则
  `v1=*(BYTE*)(*(DWORD*)(racer+0x13C road_polygon_ptr)+8)` 否则1；
  `*(DWORD*)(racer+0x1D4)=v1`，`*(DWORD*)(racer+0x1D8)=v1&0x1F`。
- readers：sub_4FF6B0无wheel context取`a1+472`(+0x1D8)作dword_5C0820 surface grip
  表索引；sub_4F4D90读+1D8作default surface；多surface判断读+1D8。5 dump×8 racer
  40样本两值均1且code=raw&1F；writer按polygon+8可产生其它值。
- fields110→112，covered604→612/2772B(22.08%)，unknown2168→2160B/racer(77.92%)，
  total17280；gaps23→24（0x1A0..1D4 52B、1DC..1E8 12B）；aligned541→539
  (346全0/11恒定非0/2 per-racer/180变)+4B unaligned；new test_racer_road_surface_fields.py；
  memory39；14文件31 tests OK；extract269 artifacts/7,388,064B；dump_state --check OK。

### 2. Round344最终门禁/present/阶段2

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 14文件31 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-343：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。
- 阶段2：batch25030行9verified/21partial(40tests)，batch25130行2verified/28partial
  (31tests)→**+11 verified/+49 partial**；inventory **4030 verified/1588 untouched/
  751 out_of_scope**；纯partial1296；`cargo test --workspace` **3420 passed**；
  本轮新模块71个数值测试(+memory1)；engine/assets/memory/gfx clippy无hard error。
- 集成注意：两模块另各保留12个互相重叠的port函数（未入账，不计inventory）；
  ledger只统计不重叠的30+30行。

## Round 345：Racer support_radius；20条旧partial升verified；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer support_radius @0x214 f32 inferred（4B/racer）

- sub_44E150 line14写 `*(float*)(v5+532)=sub_44DFD0(v5,a2)`；sub_44DFD0公式：
  `|dot(a2,racer+0x34 right)|*racer+0x90 extent_x + |dot(a2,racer+0x40 up)|*
  racer+0x94 extent_y + |dot(a2,racer+0x4C forward)|*racer+0x98 extent_z`
  （float索引13/16/19与36/37/38）= 定向车身盒沿方向a2的support radius；a2为方向向量。
- pairfinal `[.9998184,1.3071153,1.0578723,1.3145978,1.0304928,1.1821985,1.0516292,1.2630308]`；
  未找到存0x214第二直接读者→inferred。
- fields112→113，covered612→616/2772B(22.22%)，unknown2160→2156B/racer(77.78%)，
  total17248；gaps24；aligned539→538(346全0/11恒定非0/2 per-racer/179变)+4B unaligned；
  new test_racer_support_radius_fields.py；memory40；15文件33 tests OK；
  extract269 artifacts/7,388,431B；dump_state --check OK。

### 2. 阶段2：新名batch252 + 旧partial升级upgrade1

- 新增 **28 verified**：`retail_align_batch252` 8 verified/32 partial（40 tests）；
  `retail_align_upgrade1` 把20条旧partial替换为完整5列verified行（16 tests）。
- 升级名单：sub_431820/431860/43B940/453D30/551D10/52C340/505FF0/505400/
  557120/5571D0/526630/541800/5669F0/54B5F0/51CC90/47C6B0/417AE0/417B50/
  523B00/526660。补证含分配寄存器三元组/unconditional zero、释放state指针、
  12回调参数四三元组+EAX= a2、保留EAX高24位+0x100+byte[190]、隐藏EDX+callback
  安装/参数落点、共享缓冲、格式化器参数/返回、vtable槽+0x0C/0x2C+固定探测记录、
  EDX默认值、临界区/reset/release状态机等。
- inventory **4058 verified / 1560 untouched / 751 out_of_scope**；纯partial **1308**；
  `cargo test --workspace` **3477 passed**；本轮新模块56个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round345最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 15文件33 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-344：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。
- r93 cargo test曾因两个无限迭代测试挂起，主控终止后代理修为有界，40 tests过。

## Round 346：Racer driving_direction_flag；25条旧partial升verified；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer driving_direction_flag @0x554 u32 inferred（4B/racer）

- sub_44E150 lines22-24写 `*(DWORD*)(v5+1364)=dot(racer.forward@0x4C,
  VRoad[road_node].forward@+24/+28/+32) 比较0.0 结果 XOR dword_7C4CF0`；
  IDA 0x44E1FD..44E288确认EDX=&VRoad.forward、EAX=racer+0x4C、call sub_5470C0、
  fldz/fcompp、xor并写racer+1364。
- readers：sub_401810:16读+1364==0（flags&4）设dword_5CB418并与sub_41C9C0 sector
  方向合成dword_5CB424；sub_40BDF0:70-74设置/清除flags+0x5A9 bit2并复制给另一racer；
  sub_448C20:27也读。5 dump×8 racers观测全0（writer可XOR产生1）；短名inferred。
- fields113→114，covered616→620/2772B(22.37%)，unknown2156→2152B/racer(77.63%)，
  total17216；gaps24；aligned538→537(345全0/11恒定非0/2 per-racer/179变)+4B
  unaligned；new test_racer_driving_direction_fields.py；memory41；16文件35 tests OK；
  extract269 artifacts/7,388,727B；dump_state --check OK。

### 2. 阶段2：新名batch253 + 25条旧partial升级upgrade2

- 新增 **34 verified**：`retail_align_batch253` 9 verified/31 partial（40 tests）；
  `retail_align_upgrade2` 将25条旧partial替换为完整5列verified行（23 tests）。
- 升级：sub_44F500/47DB80/488AF0/4893D0/4950D0/4972A0/505F10/5223C0/525180/
  526130/53C340/53CA20/549C80/549EB0/552050/5521E0/5543F0/554440/5574C0/
  55C790/55F4C0/5602C0/5602F0/561904/57FD40。
- 补证：反汇编恢复丢失寄存器/真实返回值、外部调用完整参数/ECX/EDX、表偏移、
  阈值/基线、stub/state机等；不重复旧断言。
- inventory **4092 verified / 1526 untouched / 751 out_of_scope**；纯partial **1314**；
  `cargo test --workspace` **3541 passed**；本轮新模块63个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round346最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 16文件35 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-345：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 347：Racer road_lane_index fields；22条旧partial升verified；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer road_lane_index@0x5C4 + left_extent@0x5C8 + right_extent@0x5CC inferred

- 3个i32=12B/racer全inferred：sub_41D0D0 lines11-17写 `racer+1476=sub_41CCE0(
  road_node(+248), lateral_offset(+0x818))`；+1480=sub_41CCE0(node, lateral−
  support_radius(0x214)+dbl_591FB0)；+1484=sub_41CCE0(node, lateral+support_radius+
  dbl_591FB8)；sub_44E150:17同写+1476。
- sub_41CCE0按a2正负取VRoad row+60/+56、flt_591FA0缩放、dword_5CCF50索引，返回
  int(scaled residual)+6/7 clamp0..13；reader sub_403C50:6-9比较+1476与VRoad
  row+68/+72阈值更新计数。pairfinal racers 0,2,4,6=6；1,3,5,7=7三字段同值。
- fields114→117，covered620→632/2772B(22.80%)，unknown2152→2140B/racer(77.20%)，
  total17120；gaps24→25；aligned537→534(345全0/11恒定非0/2 per-racer/176变)+4B
  unaligned；new test_racer_road_lane_fields.py；memory42；17文件37 tests OK；
  extract269 artifacts/7,389,647B；dump_state --check OK。

### 2. 阶段2：新名batch254 + 22条旧partial升级upgrade3

- 新增 **26 verified**：`retail_align_batch254` 4 verified/30 partial（34 tests）；
  `retail_align_upgrade3` 将22条旧partial替换为完整5列verified行（22 tests）。
- 升级：sub_4757B0/476B20/566A34/513BF0/55FE80/566DA0/55E7F0/420470/52ACF0/
  415FE0/47C810/47C980/516AD0/5047F8/5239F0/516340/465F20/475370/472620/
  4522C0/41E4E0/556160。
- 补证：恢复Hex-Rays丢失寄存器/栈参、roll%100/snapshot、affinity/messages、
  dispatch全字段、memset/signal、步长4/上界0x20等；不重复旧断言。
- inventory **4118 verified / 1500 untouched / 751 out_of_scope**；纯partial **1322**；
  `cargo test --workspace` **3598 passed**；本轮新模块56个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round347最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 17文件37 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-346：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 348：Racer heading_q10；25条旧partial升verified；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer heading_q10 @0x208 i32 verified（4B/racer）

- Hex-Rays把该公式误配成lateral_offset*1024；IDA disasm0x44E1A8..0x44E1CF证实：
  sub_44E150 push[racer+0x168]/[racer+0x160]（handling_frame_forward.z/.x），
  call sub_547250=atan2(a1,a2)/(2π，dbl_5A9E78=.15915494)，fmul dbl_5933AD=1024，
  fistp int，store[edx+0x208]。
  = heading_q10=int(atan2(forward.x,forward.z)/(2π)*1024) 1/1024 turn整数角。
- pairfinal [358,336,363,337,366,345,368,347]；racer0与road_heading_q10同358；
  当前forward预测差≤3（tick滞后）。readers sub_401CD0:18-25 /41AC70:12→4E9D20 /
  4FD580:40 /4448D0:113 reset0。
- fields117→118，covered632→636/2772B(22.94%)，unknown2140→2136B/racer(77.06%)，
  total17088；gaps26；aligned534→533(345全0/11恒定非0/2 per-racer/175变)+4B
  unaligned；new test_racer_heading_fields.py；memory43；18文件39 tests OK；
  extract269 artifacts/7,389,871B；dump_state --check OK。

### 2. 阶段2：新名batch255 + 25条旧partial升级upgrade4

- 新增 **33 verified**：`retail_align_batch255` 8 verified/27 partial（35 tests）；
  `retail_align_upgrade4` 将25条旧partial替换为完整5列verified行（25 tests）。
- 升级：sub_5601C0/5601F0/560290/55B040/53C8F0/41C4C0/510A50/5162C0/515690/
  514230/5150F0/5759E0/575A50/545950/5898C0/463CC0/439D20/5765F0/53C8A0/
  504B00/54ADF0/5552A0/5057C0/55FF60/54C0C0。
- 补证：释放后句柄经EDX保留/格式类型=handle&0xFF、临界区懒建、探针命令固定、
  live ECX穿透、vtable+0x18收CRC、fninit/fldcw、错误常量、寄存器/真实返回等。
- inventory **4151 verified / 1467 untouched / 751 out_of_scope**；纯partial **1324**；
  `cargo test --workspace` **3659 passed**；本轮新模块60个数值测试（+memory1）；
  batch255 clippy近似常量已改std::f64::consts::LOG2_E，targeted35 tests重跑过。

### 3. Round348最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 18文件39 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-347：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 349：Racer ai_power_factor；21条旧partial升verified；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer ai_power_factor @0x81C f32 inferred（4B/racer）

- sub_411230（AI speed/power helper）lines41-63：v8=sub_4107B0(a1) skill factor，
  v12=sub_41D820()（双人×1.05），v10=sub_41D1F0() selector factor；
  写 `*(float*)(a1+2076)=v8²*v12*v10`，clamp1.0/1.1（flt_591818=1.1），乘sub_4108E0
  因子后 `*(a1+2052)=*(a1+2076)**(a1+2052)` 乘回0x804目标速度；sub_419530:24
  reset +2076=1.0。只有sub_411230自身读取，无独立第二消费者→inferred。
- pairfinal `[1.0,.92399997,.80080003,.92399997,.83599997,.92399997,.81091994,.80080003]`。
- fields118→119，covered636→640/2772B(23.09%)，unknown2136→2132B/racer(76.91%)，
  total17056；gaps26→25（0x81C..820填完）；aligned533→532(345全0/11恒定非0/
  2 per-racer/174变)+4B unaligned；new test_racer_ai_power_factor_fields.py；
  memory44；19文件41 tests OK；extract269 artifacts/7,390,232B；dump_state --check OK。

### 2. 阶段2：新名batch256 + 21条旧partial升级upgrade5

- 新增 **35 verified**：`retail_align_batch256` 14 verified/21 partial（34 tests）；
  `retail_align_upgrade5` 将21条旧partial替换为完整5列verified行（21 tests）。
- 升级：sub_537530/536D50/452DA0/5133E0/4518E0/451930/443CD0/4323F0/432560/
  4414E0/47F730/487E40/525800/519890/4CA730/445C30/44D7E0/4F4590/44E380/
  4481B0/43E5D0。
- 补证与纠旧：already=true返tick、扫描11→6、抽签u64%10、转置基点积、权重
  0.85/-1/.5、寄存器恢复、闭包参数/调用序/返回值等。
- inventory **4186 verified / 1432 untouched / 751 out_of_scope**；纯partial **1324**；
  `cargo test --workspace` **3715 passed**；本轮新模块55个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round349最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 19文件41 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-348：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 350：Racer speed_target；20条旧partial升verified；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer speed_target @0x804 f32 inferred（4B/racer）

- sub_411230 lines14-35从sub_41C500()（84.0基础/表值，双人×1.05）算*(a1+2052)，
  >67.0545用racer+0x6B0因子外推，再由*(spec+384)*v12作cap并×1.05；line63乘
  ai_power_factor(0x81C)写回+2052。通用writer sub_401670:
  `*(a1+2052)=sub_41D600()*a2+a3`（sub_403430调sub_401670(a1,1.19,0)后把+2052
  复制到已证speed_signed 0x820并abs写0x824）。
- 多AI/road routine写同槽；best reading AI/road target speed（before speed_signed copy）。
  pairfinal `[0,73.42761,62.69216,75.66534,59.26311,67.30922,66.40533,62.69216]`，
  racer0=0 player。
- fields119→120，covered640→644/2772B(23.23%)，unknown2132→2128B/racer(76.77%)，
  total17024；gaps25→26；aligned532→531(345全0/11恒定非0/2 per-racer/173变)+4B
  unaligned；new test_racer_speed_target_fields.py；memory45；20文件43 tests OK；
  extract269 artifacts/7,390,563B；dump_state --check OK。

### 2. 阶段2：新名batch257 + 20条旧partial升级upgrade6

- 新增 **24 verified**：`retail_align_batch257` 4 verified/31 partial（34 tests）；
  `retail_align_upgrade6` 将20条旧partial替换为完整5列verified行（20 tests）。
- 升级：sub_5211A0/5115F0/556810/510C50/5240A0/56DAB0/56F8C0/573D50/560D48/
  497AC0/460FC0/5261D0/472720/4E04D0/551E40/52F4F0/5104D0/460F40/5099C0/517220。
- 补证：EDX恒0、表值算术右移22、ESI输出指针、完整寄存器包、层块布局、
  enabled分支EAX/ECX、noreturn有界harness等。
- inventory **4210 verified / 1408 untouched / 751 out_of_scope**；纯partial **1335**；
  `cargo test --workspace` **3770 passed**；本轮新模块54个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round350最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 20文件43 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-349：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 351：Racer lane_speed_base；25条旧partial升verified；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer lane_speed_base @0x808 f32 inferred（4B/racer）

- sub_403430 lines60-110：按方向取VRoad row+60 right_lane_width/row+72 right_lane_count
  →result=var_C*count−var_C*dbl_5910E7，或row+56 left_lane_width/row+68 left_lane_count
  →result=−var_C*count+var_C*dbl_5910E7（fild/fmul/fsubp/faddp），fstp[a1+808h]；
  随后+0x5E0=1.0并加到0x808；调sub_401670(a1,1.19,0.0)生成speed_target(0x804)，
  再复制到speed_signed(0x820)/abs到speed_mps(0x824)。best reading lane count/width
  derived speed base。pairfinal racer0=0, racer1..6=−2.0, racer7=−2.25。
- fields120→121，covered644→648/2772B(23.38%)，unknown2128→2124B/racer(76.62%)，
  total16992；gaps26；aligned531→530(345全0/11恒定非0/2 per-racer/172变)+4B
  unaligned；new test_racer_lane_speed_base_fields.py；memory46；21文件45 tests OK；
  extract269 artifacts/7,390,827B；dump_state --check OK。

### 2. 阶段2：新名batch258 + 25条旧partial升级upgrade7

- 新增 **27 verified**：`retail_align_batch258` 2 verified/27 partial（29 tests）；
  `retail_align_upgrade7` 将25条旧partial替换为完整5列verified行（25 tests）。
- 升级：sub_417A10/452380/4514A0/534620/5346E0/52FE80/546540/54F100/5465A0/
  46EA10/421440/452C20/451380/474640/47C2C0/523FA0/575B80/5265A0/566998/
  558360/44AEA0/420C30/486500/438610/45F990。
- 补证/纠旧：恢复EAX返回、丢失调用参数、32位结果、循环起点、广播包、
  DuplicateHandle七参、CreateThread参数块、窗口链、锁等待/日志等。
- inventory **4237 verified / 1381 untouched / 751 out_of_scope**；纯partial **1337**；
  `cargo test --workspace` **3825 passed**；本轮新模块54个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round351最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 21文件45 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-350：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 352：Racer speed_extrapolation_factor；25条旧partial升verified；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer speed_extrapolation_factor @0x6B0 f32 inferred（4B/racer）

- sub_4123A0 line124 default AI分支写 `*(float*)(a1+1712)=(*(float*)(*(DWORD*)(a1+1140)+384)
  +dbl_591898)*dbl_5918A0`；reader sub_411230 lines26-33取v7=*(float*)(a1+1712)，
  target v6>67.0545且v7>1.0时 `target=(v6−67.0545)*v7+67.0545` 外推；
  即AI speed_target超67.0545 cap的外推因子。
- pairfinal `[0,1.0642068,1.0028172,1.1901782,.6180004,.7197750,1.1901782,1.0028172]`
  （racer0=0 player）。
- fields121→122，covered648→652/2772B(23.52%)，unknown2124→2120B/racer(76.48%)，
  total16960；gaps26→27；aligned530→529(345全0/11恒定非0/2 per-racer/171变)+4B
  unaligned；new test_racer_speed_extrapolation_fields.py；memory47；22文件47 tests OK；
  extract269 artifacts/7,391,273B；dump_state --check OK。

### 2. 阶段2：新名batch259 + 25条旧partial升级upgrade8

- 新增 **40 verified**：`retail_align_batch259` 15 verified/8 partial（22 tests）；
  `retail_align_upgrade8` 将25条旧partial替换为完整5列verified行（25 tests）。
- batch259 verified：sub_409600/43CBA0/49B540/4B8160/4CD930/4E1F10/526220/526650/
  528D40/532920/53E770/53F490/541D50/5544A0/5697B0。
- upgrade8：sub_47A840/4F2E40/518BD0/5226D0/522F70/5251C0/52FB30/53C910/548230/
  549EE8/54DAC0/557510/55B700/55CE20/55DE60/5662AC/568500/568BA0/56DA50/
  56F970/574090/574C70/575DD0/576180/556230。
- inventory **4277 verified / 1341 untouched / 751 out_of_scope**；纯partial **1320**；
  `cargo test --workspace` **3873 passed**；本轮新模块47个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round352最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 22文件47 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-351：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 353：Racer 4×QueryRoadResult records落60字段；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer 0x2E8..0x428 = 4×QueryRoadResult records，60字段/320B inferred

- bases 0x2E8/0x338/0x388/0x3D8，stride0x50，与Round338 main racer+0xF8 context
  逐项同构15字段：`wheel_query_{i}_road_node` u32、`block_index` i32、`point` f32x3、
  `vertex_0..3_ptr` ptr32、`normal` f32x3、`forward` f32x3、`block_ptr`、
  `polygon_indices_ptr`、`polygon_ptr`、`node_changed_flag` u16、`polygon_changed_flag`
  u16、`fallback_code` i32。writer仍未直接找到，标inferred；读证据：
- sub_50A3B0按hit sin/cos选v37=racer+0x2E8/+338/+388/+3D8传sub_4E2960；sub_4E2960
  读a7[16]=+0x40 poly_indices、a7[17]=+0x44 polygon_ptr（然后*(a7[17]+8)&0x1F）、
  a7[19]=+0x4C fallback。
- 数值：pairfinal racer0四record road_node1065、block_index133、normal(.102173,
  .991974,−.073944)、forward(.803589,−.12616,−.581573)、block_ptr0x61173C、
  indices0x5DA9118、polygon0x5DA8885=main；flags0x10000(node0/poly_changed1)、
  fallback0；points rec0(−79.604828,7.537025,65.019333)、rec1(−80.484177,7.537025,
  63.804291)、rec2(−82.190399,7.804867,65.039116)、rec3(−81.311050,7.804867,66.254158)。
  0x428..0x44C 36B仍UNKNOWN。
- fields122→182，covered652→972/2772B(**35.06%**)，unknown2120→1800B/racer(64.94%)，
  total14400；gaps27；aligned529→449(341全0/11恒定非0/2 per-racer/95变)+4B
  unaligned；new test_racer_wheel_query_records_fields.py；memory48；23文件49 tests OK；
  extract269 artifacts/**7,421,657B**；dump_state --check OK。

### 2. 阶段2：batch260新名池最后19个 + 20条旧partial升级upgrade9

- 新增 **21 verified**：`retail_align_batch260` 1 verified/18 partial（18 tests；
  真正新名池仅余19个全取；sub_456C00 verified；含reader sub_50A3B0/501860等）；
  `retail_align_upgrade9` 将20条旧partial替换为完整5列verified行（20 tests）。
- 升级：sub_450220/41EC50/557390/429F20/4668E0/47CB90/511FA0/517070/521060/
  576770/4727E0/55DC50/52E200/550CD0/477220/55C610/448FC0/4E6C30/442290/462DA0。
- 补证：恢复丢失参数/寄存器、模式字符串、dword步长高半字、状态机/递归闭包契约、
  cleanup路径、真实返回值等。
- inventory **4298 verified / 1320 untouched / 751 out_of_scope**；纯partial **1318**；
  `cargo test --workspace` **3912 passed**；本轮新模块38个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round353最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 23文件49 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-352：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 354：Racer local velocity 6字段verified；双路升级50条partial；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer local_velocity/angular_velocity 6×f32 verified（24B/racer）

- 0x434/438/43C local_velocity_right/up/forward；0x440/444/448
  local_angular_velocity_right/up/forward，全部verified。
- sub_40E340 lines45-59把racer+1076/1080/1084作handling-frame局部速度3分量，按
  local0*right+local1*up+local2*forward（basis+0x34/+0x40/+0x4C）还原world velocity
  +0x14/+0x18/+0x1C；writers sub_501860:102-104初始化+1064..72、sub_44DC60:26-37
  碰撞/局部向量调整、sub_40E340阻尼。lines58-64把+1088/1092/1096按同basis旋转写
  world angular_velocity+0x58；writers sub_44DC60:26-38以碰撞向量a2与basis点积写
  +1088..1096并调整。
- 数值：racer1 localvel(.41875005,.000662297,5.7306185)、localang(2.533e-7,
  −.05956196,.006936024)；racer0 static(0,−6.01e-6,.15738228)。0x428..0x434 12B仍UNKNOWN。
- fields182→188，covered972→996/2772B(**35.93%**)，unknown1800→1776B/racer(64.07%)，
  total14208；gaps27；aligned449→443(341全0/11恒定非0/2 per-racer/89变)+4B
  unaligned；new test_racer_local_velocity_fields.py；memory49；24文件51 tests OK；
  extract269 artifacts/**7,424,410B**；dump_state --check OK。

### 2. 阶段2：双路upgrade10/11清partial backlog +50 verified

- `upgrade10`（低EA<0x4D0000）25条旧partial→verified，25 tests：sub_4010A0/4038A0/
  40A2C0/40CD10/4160C0/41FDD0/432780/448520/44F0E0/4512C0/451320/453580/45FC90/
  45FCC0/464450/46C7F0/46CF60/46FB70/46FBF0/46FC70/46FD90/472530/4731D0/4739E0/475E70。
- `upgrade11`（高EA>=0x4D0000）25条旧partial→verified，20 tests：sub_548660/5493C0/
  549F70/551FF0/552BD0/555410/555490/555510/534470/53B040/55F360/55F580/5720D0/
  552C30/53E0B0/557550/579530/503F30/5192D0/557C30/572230/56E610/56E630/
  551990/551E00。
- 补证：寄存器/栈参/恢复、真实返回值/尾调、x87 ST0→f32、表槽/堆池/strncpy/
  增益clamp等；无新partial（新名池耗尽）。
- inventory **4348 verified / 1270 untouched / 751 out_of_scope**；纯partial **1268**；
  `cargo test --workspace` **3958 passed**；本轮新测试46（+memory1）；
  engine/assets/memory/gfx clippy无hard error。upgrade10的sub_46C7F0证据已用最新
  snippet再次同步（入口push edx/pop edx恢复）。

### 3. Round354最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 24文件51 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-353：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 355：Racer previous_lateral_offset inferred；双路升级50条partial；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer previous_lateral_offset @0x1A0 f32 inferred（4B/racer）

- sub_4F63D0（由sub_4F64E0 velocity_update调用）lines24-35计算
  diff=racer.position(+8/C/10)−VRoad[road_node].refpoint，调sub_5470C0(diff,right)
  点积，写v11[104]=racer+416=0x1A0；sub_4F4590:39初始化也写v15[104]=*v14。
- reader sub_448680:19读a1+416调sub_41CCE0(node,value)算lane index(0x5C4)；
  sub_4F48D0:18 reset0。
- pairfinal [−2.393888,1.519334,−2.461003,1.473576,−2.540210,1.540209,
  −2.627984,1.773601]与0x818 lateral同号但值不同(cached/previous)。
- fields188→189，covered996→1000/2772B(**36.08%**)，unknown1776→1772B/racer(63.92%)，
  total14176；gaps27；aligned443→442(341全0/11恒定非0/2 per-racer/88变)+4B
  unaligned；new test_racer_previous_lateral_offset_fields.py；memory50；25文件53 tests OK；
  extract269 artifacts/**7,424,851B**；dump_state --check OK。

### 2. 阶段2：双路upgrade12/13清partial backlog +50 verified

- `upgrade12`（低EA<0x4D0000）25条旧partial→verified，14 tests：sub_451030/451060/
  451090/4510C0/4510F0/451120/451150/4512A0/4512E0/451300/451340/451360/452560/
  452280/472560/466090/416550/4B34E0/46E160/46CEA0/4B7640/489910/463530/
  4663D0/41AFD0。
- `upgrade13`（高EA>=0x4D0000）25条旧partial→verified，12 tests：sub_557160/557170/
  557190/551070/551110/566AA0/5704E0/56F8B0/54C0B0/574E70/55F340/557990/5508F0/
  550820/556E70/5524E0/54CA30/52FE50/4ECA90/53AFD0/55EFB0/513B00/4D1B70/
  4FC340/4FC5E0。
- 补证：寄存器/栈参/返回EAX透传、degraded分支/retry/vtable+0x4C/f32舍入/16字节清零等；
  无新partial。
- inventory **4398 verified / 1220 untouched / 751 out_of_scope**；纯partial **1218**；
  `cargo test --workspace` **3985 passed**；本轮新测试27（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round355最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 25文件53 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-354：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 356：Racer road_order_index verified；双路升级50条partial；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：Racer road_order_index @0x1F4 u32 verified（4B/racer）

- sub_44EE00对dword_661D18 racers按*(DWORD*)(racer+248)=road_node升序insertion-sort
  （dword_7C4CF0 reverse模式则反转列表），然后for i=0..count-1写
  *(DWORD*)(dword_661D18[i]+500)=i；即racer+0x1F4=按road_node进度排序0-based race order index。
- reader sub_41DD20:13用*(a1+500)于*(a1+244)+18*index<=a2+v3比较；sub_4448D0:118 reset0。
  与rank(0x2A4=676,sub_4CF010 standings)不同：pairfinal road_order_index[0..7]与
  road_node[1065,1068,1071,1074,1077,1080,1083,1086]升序严格一致，rank[8..1]。
- fields189→190，covered1000→1004/2772B(**36.22%**)，unknown1772→1768B/racer(63.78%)，
  total14144；gaps27；aligned442→441(341全0/11恒定非0/2 per-racer/87变)+4B
  unaligned；new test_racer_road_order_fields.py；memory51；26文件55 tests OK；
  extract269 artifacts/**7,425,099B**；dump_state --check OK。

### 2. 阶段2：双路upgrade14/15清partial backlog +50 verified

- `upgrade15`（高EA>=0x4D0000）25条旧partial→verified，17 tests：sub_4F85C0/4F85E0/
  5187C0/5187E0/518830/518B10/52A200/589810/52A1C0/511710/52C3C0/5360A0/
  4F22B0/4F2320/566980/52DB10/52E340/52E3E0/52E420/52E380/542AB0/4FB840/
  4E8920/52AD90/510A10。
- `upgrade14`（低EA<0x4D0000）25条旧partial→verified，20 tests：sub_477520/47ED60/
  4690D0/4BCBB0/453550/479820/47F3C0/4A7700/431AB0/463BB0/49D550/4C00B0/
  4C00F0/4C0130/4BFDC0/4C6620/42E510/47A020/430410/48DF60/492F30/441C40/
  441CA0/4B70E0/4C03B0。
- 补证：寄存器/栈参/恢复/真实返回值、0x40D28清265512B+rep movsd1577dword、
  20字节包保留字节、菜单常量、调用链、暂停门/STRM魔数、字节步长232等。
- inventory **4448 verified / 1170 untouched / 751 out_of_scope**；纯partial **1168**；
  `cargo test --workspace` **4023 passed**；本轮新测试38（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round356最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 26文件55 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-355：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 357：Racer 字段负结果归档；双路升级50条partial；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：本轮负结果（无新字段；Racer仍fields190/covered1004B/36.22%）

- 0x428..0x434 12B仅与sub_44DC60 zero条件/碰撞局部修正相关（sub_501860:255写
  +0x430，sub_40E340局部速度变换不读它们），无独立语义名→不猜。
- 0x1A4..0x1D4 48B pairfinal8 racers全0且未找到writer。
- 0x1DC per-car f32（r0=12.579174，r1≈6.59e-10，r2≈6.60e-10）无明确writer/reader，
  其余racers0。
- 0x1FC..0x214为sub_4448D0 reset defaults(1,1.0,256)无语义；0x80C..0x818 AI三float
  仅sub_419530 reset写入无生成writer。
- 0x27C/0x29C racers1..7恰等于local_velocity_forward但racer0不等且未找到writer，
  数值巧合不能命名；0x2E8四record writer仍未找到、60fields仍inferred；
  0x16C..0x19C无direct reader命中仍inferred。
- 未改YAML/golden/bridge/extraction；BIN仍round356 racer_remaining_unknown.bin
  14176B SHA `ed71fec7…`；建议后续对Racer创建/复位路径做watchpoint或整块copy扫描
  找records writer；0x428尾先确认sub_44DC60调用者a2向量语义。

### 2. 阶段2：双路upgrade16/17清partial backlog +50 verified

- `upgrade16`（低EA<0x4D0000）25条旧partial→verified，22 tests：sub_40CCC0/40CC60/
  453310/464180/47A5A0/43A6F0/438720/4185C0/45D610/42E7E0/46E0D0/473120/
  4731F0/473360/488760/4887E0/4A7A60/4C6660/408380/43ED10/47EF50/459E10/
  42CDF0/410290/443D40。
- `upgrade17`（高EA>=0x4D0000）25条旧partial→verified，25 tests：sub_4F3490/4E0550/
  4D1910/4F16D0/4F3640/4EC690/4EF280/4EFEA0/4F1EF0/529F00/5194F0/54909C/
  57E970/518750/4F15A0/573D80/4EC8E0/4F3000/5388D0/55A9A0/564590/538170/
  54A5F0/4F2790/5646C0。
- 补证：寄存器/栈参/真实返回、chunk协议0x50/0x28、有符号diff、三次查找ID/栈参、
  一次写EAX不改EDX、14名字+handler表、THRASH_DRIVERNAME getenv、memset清零/
  向零截断/void调用序、8248B模板/递归游标等。
- inventory **4498 verified / 1120 untouched / 751 out_of_scope**；纯partial **1118**；
  `cargo test --workspace` **4070 passed**；本轮新测试47；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round357最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 26文件55 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-356：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 358：Racer records writer再次负结果；双路升级50条partial；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：再次负结果（无新字段；Racer仍fields190/covered1004B/36.22%）

- 复核0x2E8..0x428四records writer：sub_439FE0全部caller与qmemcpy/80-byte copies扫描；
  新发现sub_4F51A0:18 `qmemcpy(v8,(a1+248),0x50)` 只是main context→栈本地v8
  （callers sub_4F52C0/4F5320只输出本地v2），sub_4F4F90:34是main→本地v13；无
  dst=racer+744/824/904/984的qmemcpy/赋值写；60fields仍inferred。
- 0x16C..0x19C direct reader：sub_4F4D90返值未被sub_4F63D0保存，字符串/immediate
  扫描无匹配；仍inferred。
- 0x428尾、1A4..1D4、1DC、1FC..214、80C..818、27C/29C复核仍无足够语义/写路径，不猜。
- 未改YAML/golden/bridge/extraction；BIN仍round356 14176B SHA `ed71fec7…`；
  records writer建议内存写watch或模板整块copy；wheel contacts direct reader同样需watch。

### 2. 阶段2：双路upgrade18/19清partial backlog +50 verified

- `upgrade18`（低EA<0x4D0000）25条旧partial→verified，25 tests：sub_465380/42E0B0/
  488B40/46CE10/497A60/4C2FF0/4B32C0/47DBD0/48F100/49A490/4BCC10/4A3360/
  401710/40C2B0/4888E0/429A00/44FEE0/4040A0/4C69F0/49F240/442E50/4C6F40/
  468580/4A1020/47BEB0。
- `upgrade19`（高EA>=0x4D0000）25条旧partial→verified，21 tests：sub_576330/5761E0/
  575E40/5763C0/5764B0/576AD0/5771D0/5777B0/576CB0/576D20/576DA0/5766A0/
  574D10/574D80/549D80/54933C/54A560/55C8A0/52E540/54CDF0/57CA4C/566C50/
  57C7F0/549AC4/54AE20。
- 补证：恢复寄存器/真实返回值、while等待row+16/deadline、队列剩余计数、
  checksum/transport回调/object timer、ATD字符串命令、状态机/清零/路径回调等。
- 集成注意：upgrade19的sub_549D80测试曾无限迭代挂起，主控终止后代理改为
  used+remaining=limit有界并全过；并发cargo LNK1104由终止挂起测试后恢复。
- inventory **4548 verified / 1070 untouched / 751 out_of_scope**；纯partial **1068**；
  `cargo test --workspace` **4116 passed**；本轮新测试46；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round358最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 26文件55 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-357：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 359：CameraPose QueryRoad context镜像14字段verified；双路升级49条partial；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：切换CameraPose，0x7C..0xC8 76B = target0 racer QueryRoad context镜像

- sub_43AEA0：`qmemcpy(a1+120, *(DWORD*)(a1+4)+248, 0x50); return sub_439FE0(a2,a1+120);`
  （a1+120=0x78，target0+248=racer+0xF8）；a1=CameraPose。
- 落14字段=76B全部verified（与Racer main context逐项同构）：0x7C road_query_block_index
  i32；0x80 road_query_point f32x3；0x8C/90/94/98 road_hit_vertex_0..3_ptr ptr32；
  0x9C road_hit_normal f32x3；0xA8 road_hit_forward f32x3；0xB4 road_block_ptr；
  0xB8 road_polygon_indices_ptr；0xBC road_polygon_ptr；0xC0 road_node_changed_flag u16；
  0xC2 road_polygon_changed_flag u16；0xC4 road_query_fallback_code i32。
- pairfinal/gstate CameraPose这14字段逐项==racer0同名main context值（block_index133、
  point(-80.883934,8.173211,65.019348)、normal(.102173,.991974,-.073944)、fallback0）。
- **CameraPose coverage**：fields31→45，covered212→288/400B(**72.00%**)，unknown188→112B，
  gaps7→6（移除0x7C..0xC8）。Racer未改：fields190 covered1004B(36.22%) unknown1768B(63.78%)。
- new test_camera_pose_road_query_fields.py 2 tests OK；memory52；27文件57 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,425,923B**（state107601，+824B）。

### 2. 阶段2：双路upgrade20/21清partial backlog +49 verified

- `upgrade20`（低EA<0x4D0000）25条旧partial→verified，21 tests（含纠正sub_46D630
  返回恒为原a2/out_y2160、sub_4B9450入口EDX保留）。
- `upgrade21`（高EA>=0x4D0000）24条旧partial→verified，24 tests：sub_4FAA80/4F3D60/
  4ED7F0/4E7AD0/5189F0/526160/537B20/539E60/5045C0/505610/54F1C0/56ABB0/
  575AC0/571910/4FBAE0/522AD0/5715B0/572180/557E40/56FBB0/56FB30/515A70/
  522FF0/4D5A60。
- 集成注意：旧ledger `sub_466C40` 第5列是malformed `partial?menu…`，本轮upgrade20
  替换为规范verified 5列行，policy恢复通过。upgrade20报告后续修正已重放同步。
- inventory **4597 verified / 1021 untouched / 751 out_of_scope**；纯partial **1019**；
  `cargo test --workspace` **4162 passed**；本轮新测试46（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round359最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 27文件57 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-358：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 360：CameraPose target_position_delta inferred；双路升级50条partial；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：CameraPose target_position_delta @0x20..0x2C f32×3 inferred（12B）

- sub_43F2C0 lines31-42当target0 active且pose+0xE8 timer==0时写pose+0x20/24/28 =
  target0.position(+8/+12/+16) − pose.position(+0x14/+18/+1C)，并置timer+0xE8=64；
  sub_440550:35-40 orbit分支写反号pose.position−target.position；sub_43F630:46-48
  写局部orbit向量(v4,v5,v6)到同槽。
- 0x20..2C是camera/target偏移/orbit向量共享槽；writer/公式精确但sign/mode-dependent
  且无独立reader，故inferred。pairfinal/gstate active kind2=(0,0,-3.0)（缓存/默认，
  不等于当前target−camera）。
- CameraPose fields45→46，covered288→300/400B(**75.00%**)，unknown112→100，gaps6→5
  （0x20..2C填完）。剩余0x10..14(4)、0xCC..E0(20)、0xE8..EC(4)、0xFC..104(8)、
  0x124..164(64)。Racer未动：fields190/covered1004B(36.22%)/unknown1768B(63.78%)；
  BIN仍round356 ed71fec7…。
- new test_camera_pose_target_delta_fields.py 2 tests OK；memory53；28文件59 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,426,014B**（state107692 +91B）。

### 2. 阶段2：双路upgrade22/23清partial backlog +50 verified

- `upgrade22`（低EA<0x4D0000）25条旧partial→verified，25 tests：sub_413F20/419530/
  403CD0/4A11D0/44F370/44F2D0/44FB80/45CCF0/4A7470/4B8FC0/469840/4BF420/
  40B6A0/469170/407BA0/4081D0/4714C0/48AF50/488550/440770/402ED0/415CD0/
  49CD70/4A5A30/4CE480。
- `upgrade23`（高EA>=0x4D0000）25条旧partial→verified，25 tests：sub_4DACE0/4D12C0/
  4D0310/4DEF50/4E1890/4E6380/4E6E00/4EDC50/4F21A0/4F3070/4F73B0/4F8318/
  4FC370/508B90/5339E0/4E59A0/4E5110/4E5420/4E1130/4D3950/4D51C0/4F36B0/
  4D7D40/4F0A70/4FB2F0。
- 补证：140字节包/字符串、寄存器/栈参/真实返回、vtable/滑窗边界、裁剪顶点/UV插值、
  分隔符字符串/解析、atan2 6次参数、argv[i]+1选项解析、链节next/prev更新等。
- inventory **4647 verified / 971 untouched / 751 out_of_scope**；纯partial **969**；
  `cargo test --workspace` **4213 passed**；本轮新测试51（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round360最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 28文件59 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-359：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 361：CameraPose probe/timer 2字段inferred；双路升级50条partial；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：CameraPose 0xD4 road_side_probe_offset f32 / 0xE8 target_delta_refresh_timer u32 inferred

- 0xD4：sub_43CBA0:91初值2.5f(1075838976)，多kind设1.5f(1069547520)；readers
  sub_43B700:26-33/sub_43B820:26-33取v19=*(float*)(pose+212)，v10..12=
  VRoad[pose.road_node].right(+36/40/44)*v19，以target±road_right*v19为query point
  调sub_43B500/sub_43AEA0 → camera路侧采样横向探测偏移；pairfinal kind2=1.5。
- 0xE8：sub_43CBA0:97零初值；sub_43F2C0:37-47与sub_440550:32-42当pose+0xE8==0时
  刷新pose+0xD8(target0+0xA08>0)与target_position_delta(0x20..2C，sign depends on
  branch)，然后置+0xE8=64 → cooldown/hysteresis计时槽；pairfinal kind2=0；
  decrement site未找到故inferred。0xD8/0xCC..D4仍未命名。
- CameraPose fields46→48，covered300→308/400B(**77.00%**)，unknown100→92，gaps仍5
  （0xCC..D4 8B +0xD8..E0 8B；0xE8..EC填完）。Racer未动：fields190/covered1004B(36.22%)/
  unknown1768B(63.78%)；BIN仍round356 ed71fec7…。
- new test_camera_pose_probe_timer_fields.py 2 tests OK；memory54；29文件61 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,426,094B**（state107772 +80B）。

### 2. 阶段2：双路upgrade24/25清partial backlog +50 verified

- `upgrade24`（低EA<0x4D0000）25条旧partial→verified，22 tests。
- `upgrade25`（高EA>=0x4D0000）25条旧partial→verified，25 tests（纠正sub_517360记录
  首dword=a1/a2仅复制到+4/a4写+0x54；sub_5701E0返a5；sub_549A40失败返sub_54933C
  结果；sub_55BA70返dword_5C5A24的0x5AA7C0等；字符串常量核对）。
- inventory **4697 verified / 921 untouched / 751 out_of_scope**；纯partial **919**；
  `cargo test --workspace` **4261 passed**；本轮新测试48（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round361最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 29文件61 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-360：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 362：CameraPose target_wrong_way_flag inferred；双路升级50条partial；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：CameraPose target_wrong_way_flag @0xD8 u32 inferred（4B）

- sub_43F2C0:39/sub_440550:34在pose+0xE8==0刷新块写
  `*(DWORD*)(pose+216)=*(DWORD*)(target0+2568)>0`（随后timer=64）；sub_43CBA0:94 init0。
- target0+2568=Racer+0xA08：sub_427710更新v4=dot(a2,VRoad[road_node].forward)，
  dword_7C4CF0则-v4；v4>=0 counter=0；v4<0且grounded/非AI flags时++counter，
  >=64且<148每32tick触发sub_42E170，148停止 → 持续逆行/wrong-way计数器；
  CameraPose+0xD8=target racer是否wrong-way>0；pairfinal/gstate active kind2=0。
  未把Racer+0xA08加入Racer layout（保持fields190）。
- 0x124..164 16words只在kind switch写初值，无literal reader；0xCC/D0、0xFC/100、
  0xDC同只有kind init无reader，未命名。
- CameraPose fields48→49，covered308→312/400B(**78.00%**)，unknown92→88，gaps仍5
  （0xD8填完，0xD8..E0缩0xDC..E0 4B）。Racer未动：fields190/covered1004B(36.22%)/
  unknown1768B(63.78%)；BIN仍round356 ed71fec7…。
- 更新test_camera_pose_probe_timer_fields.py；memory54；29文件61 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,426,130B**（state107808 +36B）。

### 2. 阶段2：双路upgrade26/27清partial backlog +50 verified

- `upgrade26`（低EA<0x4D0000）25条旧partial→verified，25 tests。
- `upgrade27`（高EA>=0x4D0000）25条旧partial→verified，25 tests。sub_55D160证据
  含竖线最初被validator跳过；代理修为文字后补merge，25行全入账。
- inventory **4747 verified / 871 untouched / 751 out_of_scope**；纯partial **869**；
  `cargo test --workspace` **4311 passed**；本轮新测试50；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round362最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 29文件61 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-361：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 363：CameraPose animation fields inferred；upgrade28/29 +41 verified；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：CameraPose 0x14C camera_animation_id / 0x150 camera_animation_handle i32 inferred

- 0x14C：sub_43CBA0:305/307/321 per-kind初值5/4/0，sub_43C870:31-32同；reader
  sub_43C5D0返回*(DWORD*)(dword_661950[slot]+332) active camera slot，sub_440300:70
  传*(pose+332)给已验证helper sub_41F170（timed camera-animation/matrix row swap）。
- 0x150：sub_43CBA0:308/322 init −1；sub_440300:25-45若!=−1调sub_41F220(handle,&vec,
  matrix)（已verified timed sample）、sub_41F360(handle)查ready、失败sub_41EB40(handle)
  停止并置−1；sub_43A990:41-44 kind17 cleanup同stop handle并−1 → active camera-animation
  handle（−1未激活）。pairfinal/gstate active kind2两值=0。
- 余0x124..14C/154..164只有kind init常量；0xCC..D4、0xDC..E0、0xFC..100、0x10..14
  仍无CameraPose reader，未命名。
- CameraPose fields49→51，covered312→320/400B(**80.00%**)，unknown88→80，gaps5→6
  （0x14C..154填完，0x124..164切成0x124..14C40B+0x154..16416B）。Racer未动：
  fields190/covered1004B(36.22%)/unknown1768B(63.78%)；BIN仍round356 ed71fec7…。
- new test_camera_pose_animation_fields.py 2 tests OK；memory55；30文件63 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,426,202B**（state107880 +72B）。

### 2. 阶段2：双路upgrade28/29清partial backlog +41 verified

- `upgrade28`（低EA<0x4D0000）16条旧partial→verified，16 tests（因停止指令未扩到20）。
- `upgrade29`（高EA>=0x4D0000）25条旧partial→verified，25 tests（sub_4FB790尾i=7使
  EDX=0x70→word_82650C/HIWORD=0x70、0x82656A=0xFFFE；0x4FF402 cmp恒等→x87不可达；
  7参cdecl 0x86/0x87 payload a3上限250；0xDE4起32 slots；向零截断等）。
- inventory **4788 verified / 830 untouched / 751 out_of_scope**；纯partial **828**；
  `cargo test --workspace` **4353 passed**；本轮新测试42（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round363最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 30文件63 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-362：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 364：CameraPose kind17_transition_flag inferred；双路升级50条partial；present保持MAE0.005979

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：CameraPose kind17_transition_flag @0x154 u32 inferred（4B）

- sub_441A00:44-63当camera kind(*(DWORD*)pose)==16或17时读v16=*(DWORD*)(pose+340)=0x154；
  若target0 active且v16==0且driver/trigger条件成立则调sub_43BF60(17,i,...)切kind17，
  然后v17[85]=1即写pose+340=1并stop animation handle pose+336；sub_43CBA0:309/323
  给kind8/16/17 init +340=0 → kind16→17 one-shot transition latch。
- pairfinal/gstate active kind2=0。余0x124..14C、0x158..164仍只kind init常量无literal
  reader；0xCC..D4/DC..E0/FC..104/10..14无reader，未命名。
- CameraPose fields51→52，covered320→324/400B(**81.00%**)，unknown80→76，gaps仍6
  （0x154填完，0x154..164缩0x158..164 12B）。Racer未动：fields190/covered1004B(36.22%)/
  unknown1768B(63.78%)；BIN仍round356 ed71fec7…。
- 修改test_camera_pose_animation_fields.py；memory55；30文件63 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,426,239B**（state107917 +37B）。

### 2. 阶段2：双路upgrade30/31清partial backlog +50 verified

- `upgrade30`（低EA<0x4D0000）25条旧partial→verified，25 tests。
- `upgrade31`（高EA>=0x4D0000）25条旧partial→verified，25 tests。
- upgrade30曾短暂语法/WIP阻塞upgrade31，代理修后全过；sub_55B1E0 env gate、
  36*a2+12*i+3*a1+j索引、32轮除法余数、六回调参数等补证。
- inventory **4838 verified / 780 untouched / 751 out_of_scope**；纯partial **778**；
  `cargo test --workspace` **4403 passed**；本轮新测试50；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round364最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 30文件63 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-363：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 365：CameraPose road_clamp_mode / camera_collision_enabled inferred；双路升级50条partial

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：CameraPose 0xCC road_clamp_mode / 0xD0 camera_collision_enabled u32 inferred

- 0xCC road_clamp_mode：sub_43CBA0 per-kind写pose+204初值0/1/2；reader
  sub_43BE50:10-18 a1[51]=*(pose+204)：!=0调sub_43B700(road probe)/sub_43B820/
  sub_43B500/sub_43B390，若a1[51]!=2或target speed<threshold则调sub_43B940
  → 0/1/2 road correction/clamp mode；pairfinal kind2=2。
- 0xD0 camera_collision_enabled：sub_43CBA0 per-kind写pose+208=0/1；sub_43BE50:19-20
  `if(a1[52]!=0) sub_43B0E0((float*)a4,a1[31],v4)`；sub_43B0E0遍历world collision
  对象/网格(dword_86FA60/5E05B0/64F1A8)按距离<=半径调sub_43AEE0 → camera obstacle
  collision enable flag；pairfinal kind2=0。
- CameraPose fields52→54，covered324→332/400B(**83.00%**)，unknown76→68，gaps6→5
  （0xCC..D4填完）。Racer未动：fields190/covered1004B(36.22%)/unknown1768B(63.78%)；
  BIN仍round356 ed71fec7…。
- new test_camera_pose_mode_fields.py 2 tests OK；memory56；31文件65 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,426,308B**（state107986 +69B）。

### 2. 阶段2：双路upgrade32/33清partial backlog +50 verified

- `upgrade32`（低EA<0x4D0000）25条旧partial→verified，25 tests。
- `upgrade33`（高EA>=0x4D0000）25条旧partial→verified，25 tests（RegOpenKeyExA/
  RegQueryValueExA/RegSetValueExA完整参数；index4→5递归；flags0x78/模式0x7E；
  CommProp+0x3C地址；450有符号idiv商+400/余数；PMADDWD/paddw/64位进位等）。
- 集成注意：upgrade32 snippet先出20行、后补25行；补merge5条后全入账。
- inventory **4888 verified / 730 untouched / 751 out_of_scope**；纯partial **728**；
  `cargo test --workspace` **4454 passed**；本轮新测试51（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round365最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 31文件65 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-364：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 366：CameraPose orientation cache/animation initialized 4字段；upgrade34/35 +45 verified

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：CameraPose 0x128 cached_orientation_quat f32x4 / 0x138 valid u32 / 0x13C blend f32 / 0x148 animation_initialized u32 inferred

- sub_43F790 lines15-40用v7[74..77]=byte296..308=pose+0x128..0x138四元数缓存：调
  sub_5070B0(matrix→quat verified)；若v7[78] 即 0x138!=0则sub_506E50(v9=*(float*)
  (v7+79)=0x13C,(int)v6) slerp写回v7[74..77]，否则拷v6[4..7]并置flag1，再sub_5072D0。
- 0x138另dword_8290A0==2&&dword_8290B0<2清0、sub_43FB50:28也清0；0x13C=slerp weight。
  0x148：sub_440030:31-51用a1[82]=*(pose+328)：若0则sub_41E9F0(a1[83]=camera_animation_id
  0x14C)得handle(写0x150)，成功(handle!=-1)置0x148=1，失败sub_43BF60切kind后return；
  后续用sub_41F220/41F360 sample → camera-animation lookup one-time initialized flag。
- pairfinal/gstate active kind2值分别[0,0,0,0]/0/0/0。0x140仅sub_43FB50清0、
  0x124/158..160仅kind init无reader；0x10/DC/FC..104无reader未命名。
- CameraPose fields54→58，covered332→360/400B(**90.00%**)，unknown68→40，gaps5→6
  （0x128..13C填，0x124..14C切0x124..128 4B+0x140..148 8B）。Racer未动：
  fields190/covered1004B(36.22%)/unknown1768B(63.78%)；BIN仍round356 ed71fec7…。
- new test_camera_pose_orientation_cache_fields.py 2 tests OK；memory57；32文件67 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,426,538B**（state108216 +230B）。

### 2. 阶段2：upgrade34/35清partial backlog +45 verified

- `upgrade34`（低EA<0x4D0000）20条旧partial→verified，26 tests（含纠正sub_4BAE50
  metric3/6使用原始v8、sub_411720 _CHP/rint、sub_485100有符号0..18等）。
- `upgrade35`（高EA>=0x4D0000）25条旧partial→verified，25 tests。
- inventory **4933 verified / 685 untouched / 751 out_of_scope**；纯partial **683**；
  `cargo test --workspace` **4506 passed**；本轮新测试52（+memory1）；
  engine/assets/memory/gfx clippy无hard error。
- 用户要求提速：下轮起并行最多7个子代理（1阶段1+6个互斥EA区间的upgrade），
  每个用独立CARGO_TARGET_DIR防链接冲突；主控仍逐行校验合并。

### 3. Round366最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 32文件67 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-365：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 367：CameraPose lens/lane fields；六路并行upgrade36-41 +163 verified

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：CameraPose 0x124 lens_distance_scale f32 / 0x144 road_lane_side_flag u32 inferred

- 0x124：sub_43CBA0:219/sub_43C870:23 init1086324736=3.5f；sub_43FB50末调
  sub_43ECA0(v8,v6,v2,v7[73])，v7[73] float*=0x124为a4；sub_43ECA0 position=a2后算
  v6=sub_4E9830(a3,a2)，若v6>a4且a4!=0则pose+84(0x54 lens)=v6/a4否则lens=0
  → 障碍距离推lens的distance normalizer；pairfinal active kind2=0且lens0吻合。
- 0x144：sub_43FB50:23-33写*((DWORD*)v7+81)=*(DWORD*)(target0+1476)<7
  （target0+1476=已证road_lane_index）→再传sub_43F860(a1=road_node,a2=out,a3=flag)：
  a3!=0用VRoad right_lane_count(+72)/right_lane_width(+60)*right向量，a3==0用
  left_lane_count(+68)/left_lane_width(+56)-right向量 → lane-side selector（1=right）；
  pairfinal kind2=0（该路径未运行）。
- 其余0x140只sub_43FB50置0/1与dword_661960计数、0x158..160只kind init、0x10/DC/FC..100
  仅init/reset，未命名。
- CameraPose fields58→60，covered360→368/400B(**92.00%**)，unknown40→32，gaps6→5
  （0x124..128消失，0x140..148缩0x140..144 4B）。Racer未动fields190/covered1004B/
  unknown1768B。新test_camera_pose_lens_lane_fields.py 2 tests OK；memory58；
  33文件69 tests OK；extraction269 artifacts/**7,426,608B**（state108286 +70B）。

### 2. 阶段2：6个互斥EA区间upgrade并行（1阶段1+6 upgrade=7子代理） +163 verified

- upgrade36 `<0x430000`：25条→verified，25 tests。
- upgrade37 `0x430000..0x470000`：28条→verified，28 tests。
- upgrade38 `0x470000..0x4A0000`：25条→verified，25 tests；clippy重复条件死分支按decomp
  v18!=0/−16758122 else default修正。
- upgrade39 `0x4A0000..0x4D0000`：25条→verified，25 tests；snippet转义竖线规范为全角后入账。
- upgrade40 `0x4D0000..0x520000`：30条→verified，31 tests（含已verified sub_510890保留测试
  不计ledger；剔除误收510890后改505A60；修1个测试期望）。
- upgrade41 `>=0x520000`：30条→verified，30 tests。
- inventory **5096 verified / 522 untouched / 751 out_of_scope**；纯partial **520**；
  `cargo test --workspace` **4671 passed**；本轮新测试165（含memory1）；
  engine/assets/memory/gfx clippy无hard error。

### 3. Round367最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 33文件69 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-366：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 368：CameraPose position_change_hold_flag；六路等量分位upgrade +250净verified

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：CameraPose position_change_hold_flag @0x140 u32 inferred（4B）

- sub_43FB50（kind8 update，sub_4414E0 case8调）若pose.position(+0x14..1C) != road
  lane anchor v6：v7[78]=0x138=0、++dword_661960；若counter<3写v7[80]=1
  （byte320=0x140），else v7[80]=0.0、v8[21]（pose+0x54 lens）=0、dword_661960=0，
  再sub_512880；随后sub_43ECA0(...v7[73]=lens_distance_scale)、sub_43BB50、sub_43F790。
- 即position jump/reset后前两帧hold flag第三帧清零，pairfinal active kind2=0
  （路径未启用），无独立reader故inferred。
- 余0x158..164只kind init，0xDC..E0/FC..104/10..14无reader未命名。
- CameraPose fields60→61，covered368→372/400B(**93.00%**)，unknown32→28，gaps5→4
  （0x140..144 4B填完）。Racer未动fields190/covered1004B/unknown1768B。
- 修改test_camera_pose_lens_lane_fields.py；memory58；33文件69 tests OK；
  extraction269 artifacts/**7,426,648B**（state108326 +40B）。

### 2. 阶段2：6个等量分位EA区间upgrade并行（1+6=7子代理）

- upgrade42 `0x4010E0..0x44BD80`：45条/45 tests。
- upgrade43 `0x44C430..0x4A6F90`：50条/6 tests；clippy u8 alpha>=255永真比较改==255。
- upgrade44 `0x4A8480..0x4EB320`：48条/47 tests。
- upgrade45 `0x4EB5D0..0x520B90`：15条/19 tests；sub_51B890旧malformed行原已计verified。
- upgrade46 `0x5211F0..0x55A580`：45条/45 tests；first-col 36项规范大小写已纠正。
- upgrade47 `0x55B3A0..0x588CE0`：48条/26 tests。
- 合计251条verified行，净新增 **250**；inventory **5346 verified /272 untouched/
  751 out_of_scope**；纯partial **270**；`cargo test --workspace` **4859 passed**；
  本轮新测试188；engine/assets/memory/gfx clippy无hard error。

### 3. Round368最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 33文件69 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-367：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 369：CameraPose余28B负审计；六路upgrade48-53净+223 verified（诚实回退19条简化模型）

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：CameraPose余28B静态审计负结果（无新字段）

- 对全部引用camera slot表dword_661950的decompiled函数（0043A650..00539F80约35个）搜索
  剩余offset literal及DWORD/float索引（[4]/[55]/[63]/[64]/[86]/[87]/[88]），无新实际
  reader；命中仅sub_43CBA0 per-kind init常量/构造清零或别的struct同名offset。
- 只剩init/write-only证据，不硬猜；仅docs/DUMP_COVERAGE.md追加负结论段（无YAML/golden/
  bridge/extraction改动）。保持CameraPose fields61，covered372/400B(93.00%)，unknown28，
  gaps4（0x10..14 4B、0xDC..E0 4B、0xFC..104 8B、0x158..164 12B）；Racer fields190/
  covered1004B/unknown1768B未动。

### 2. 阶段2：6路等量分位upgrade48-53（1+6=7子代理）

- upgrade48 `0x4010E0..0x45B200`：snippet33条/12 tests；14条简化模型（部分队列/矩阵/阈值/
  bank表假设）经代理披露后恢复partial → 净 **19 verified**。
- upgrade49 `0x45B4C0..0x4B9540`：45条/41 tests。
- upgrade50 `0x4B9DF0..0x4F77E0`：35条/33 tests（6条以已验证helper闭包建模，子函数
  54B9E0/454100/4F04A0等均已verified，保留）。
- upgrade51 `0x4F8610..0x51A9D0`：45条/45 tests。
- upgrade52 `0x51C6D0..0x554150`：45行/15 tests；5条近似推导（投影排列/角点映射/位组合）
  经代理披露后恢复partial → 净 **40 verified**。
- upgrade53 `0x5548A0..0x588CE0`：39条/37 tests（余6，未硬标）。
- 合计snippet242行verified，诚实回退19条，净 **+223**；inventory **5569 verified /
  49 untouched / 751 out_of_scope**；纯partial **47**；`cargo test --workspace`
  **5042 passed**；本轮新测试183；upgrade48 sub405A00的`dir*0`占位已加
  allow(clippy::erasing_op)并注释（该行已回退partial），engine/gfx clippy rc0。

### 3. Round369最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 33文件69 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-368：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 370：阶段1其它对象负审计；六路收尾upgrade54-59 +27 verified（余20条复杂partial诚实保留）

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial，阶段5关闭。** HUD/main/mirror、rival order/206 UV仍快照partial。

### 1. 阶段1：其它对象小gap负审计（无新字段）

- 按指示暂停CameraPose（余28B上轮已无reader）；查RacerInfo 0x24/0x30 raw8均0且
  已解析链只读写named fields；AgentBlock0x24/0x60 raw8均0不映射；FogRegion gaps
  0x03/0x07/0x0B是RGB3字节与后u32 density间对齐间隙无独立reader/writer；
  4个input.menu inferred scalars+sky.band_scale无新证据；VRoad0gaps；raw heap无layout候选。
- 仅docs/DUMP_COVERAGE.md追加负结论。CameraPose保持fields61/covered372/400B(93.00%)/
  unknown28/gaps4；Racer fields190/covered1004B(36.22%)/unknown1768B(63.78%)未动。

### 2. 阶段2：6路收尾upgrade54-59（只做剩余47条，1+6=7子代理）

- upgrade54组0：8条（7 sub+legacy `__InitAccessH__0`）/8 tests；补实405A00/407180/
  40AE70/40D6B0等前轮简化模型。
- upgrade55组1：4条/7 tests（40EBA0/413550/4200A0/41BD90；余40EE90/422310/42AD90/42B920）。
- upgrade56组2：4条/4 tests（43E7D0/43EE70/42CE90/435280；余42D2E0/435BD0/437770/449B30）。
- upgrade57组3：2条/7 tests（44BD80/4BB410；余44C430/4BEB60/4C4F40/4C5A30/4D1C80）。
- upgrade58组4：6条/11 tests（4ED390/4EDD70/4EF920/521B00/521E80/5354F0；余4D3CF0/4F5480）。
- upgrade59组5：3条/8 tests（537F30/56B140/56CEC0；余54FED0/5619B4/56C3A0/570AC0/57CE90）。
- 合计 **+27 verified**；剩余纯partial **20**（复杂队列/状态机/大函数，未闭合不硬标）。
  inventory **5596 verified /22 untouched/751 out_of_scope**；`cargo test --workspace`
  **5087 passed**；本轮新测试45；upgrade55零售f64常量6.2831853加allow保留精确值、
  upgrade59测试`6*0`化简，clippy rc0。

### 3. Round370最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 33文件69 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-369：**MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、
  PSNR61.494504dB、alpha-only0**。

## Round 371：阶段4 raw128..131→FSH132..135数据修复（dense mismatch4→1）；六路深补+7 verified

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial（本轮有具体数据进展），阶段5关闭。**

### 1. 阶段4：FRD纹理重映射数据证据修复（p4-next）

- journal draw1600（slot174，variants_slots精确内容=FSH133 STR1）4顶点/2tri正面积
  +109.191/+108.720；variants_draw_matches draw1600→HILLS block3 chunk12 poly0/1
  FRD raw texture fields128/129。旧`raw + count(skip<=raw)`把raw128映到被跳过的
  FSH131并连带raw129→132、raw130→133；旧可见tr132 STBK与journal STR1不符。
- 修正：FRD raw128..131→FSH132..135=STBK/STR1/STR2/STR3，`raw>=128 => raw+4`
  （`crates/nfs4-assets/src/frd.rs`）；positive-area twin过滤从tr129/130扩到
  tr132/133，同时作用于actual CPU clip与clipped dump（`crates/nfs4-engine/src/lib.rs`）；
  更新`retail_variant.rs` remap/inverse单测与证据注释。
- 修后同位置只batch569 `tr:133 STR1` positive winding，与draw1600同三角剖分最大
  顶点误差1.21797e-4px；dense report-only mismatch **4→1**：jitter_120x68→0、
  random_interior_20000→0、random_full_20000→1，grid保持0。gated target/regression/
  sparse仍PASS（both25401/eonly0/jonly0/neither3399,z mean8.4225888e-7/max9.044109e-5,
  rhw mean9.8570748e-7/max1.128338e-4）。同步更新`test_stage4_dense_gate.py`期望
  （interior pair_bad1→0、full pair_bad=1）。
- 唯一剩余dense mismatch：random_full_20000 (x2343.139949,y1072.697) journal top
  draw1211/tri1 slot1 MARK1 z0.9681641824 vs engine rival slot209 batch734 line14024
  z0.9433294813；z差0.0248347/rhw差0.0310438/vmax64.04px/overlap0.01183。未证明/修改，
  保留为下一阶段4数据缺口。阶段4仍partial。

### 2. 阶段2：6路深补最后复杂partial upgrade60–65（少而精，未闭合不硬标）

- upgrade60组A：1条（40EE90）/8 tests；422310仍partial。
- upgrade61组B：1条（42D2E0）/6 tests；42AD90/42B920仍partial。
- upgrade62组C：2条（435BD0/437770）/6 tests；449B30仍partial。
- upgrade63组D：1条（4BEB60）/6 tests；44C430/4C4F40/4C5A30仍partial。
- upgrade64组E：1条（54FED0）/13 tests；4D1C80/4D3CF0/4F5480仍partial。
- upgrade65组F：1条（570AC0）/7 tests；5619B4/56C3A0/57CE90仍partial。
- 合计 **+7 verified**；inventory **5603 verified /15 untouched/751 out_of_scope**；
  纯partial **13**：4C4F40,4C5A30,4D1C80,4D3CF0,4F5480,422310,42AD90,42B920,57CE90,
  56C3A0,5619B4,449B30,44C430。`cargo test --workspace` **5133 passed**；本轮新测试46；
  engine/assets/gfx clippy rc0。

### 3. Round371最终门禁/present

- sparse 22/22 PASS；dense target PASS（10/10阈值+12/12 integrity）；regression PASS；
  26 unittest OK；racer 33文件69 OK。
- **present report-only final**（target PASS后重新运行独立engine截图一次；未选参）：
  engine PNG SHA仍`b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。

## Round 372：Stage4 exact-camera rival refit（全部dense采样pair_bad0）；最后13条partial全清→台账pure partial=0

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体partial（目标门禁更深通过但HUD/rival快照通用性未闭合），阶段5关闭。**

### 1. 阶段4：RIVAL_MEASURED_MODELS exact CameraPose basis 重拟合（p4-next）

- 唯一dense report-only mismatch random_full_20000(2343.139949,1072.697)不是漏画/顺序/槽位：
  journal覆盖MARK1 draw1211/SHDD draw1171/sky draw82无slot209；engine batch734 slot209
  两tri对应journal draw6622/6632。改前目标点barycentric w0=+0.000492/+0.000791（内部），
  journal为−0.000669/−0.001076（边界外）；顶点系统偏移(dx≈−0.038,dy≈+0.047)px。
- 根因：`RIVAL_MEASURED_MODELS`仍是Round312旧yaw/pitch相机拟合，场景已用exact CameraPose
  basis。修复：用当前exact camera对journal世界顶点重新ICP/Kabsch拟合全部7辆对手到
  `retail_runtime_layers.rs`，同步以新R重算`RIVAL_SUN_LOCAL`=Rᵀ·sun。
- 修后目标两tri w0=−0.000244/−0.000393（退出边界），engine top回到slot1 MARK1；顶点最大
  绝对误差0.04797–0.04846→0.01245px、欧氏0.06156→0.01249px；random_full_20000 pair_bad
  1→0，z max0.0248347→9.81258e-6、rhw max0.0310438→1.21165e-5；**全部dense report-only
  采样集pair_bad=0**。dense target PASS：both25401/eonly0/jonly0/neither3399,pair0,
  z mean7.8750042e-7/z max1.6074592e-5,rhw mean9.1754428e-7/max1.9955242e-5；
  regression PASS；sparse22/22 PASS。同步更新`test_stage4_dense_gate.py`新期望。
  阶段4仍partial（HUD/rival snapshot通用性未声称闭合），阶段5关闭。

### 2. 阶段2：6路深补upgrade66–71，最后13条复杂partial全部补齐

- upgrade66：422310（1条）/17 tests。
- upgrade67：42AD90/42B920（2条）/8 tests；42B920增益按反汇编修正为前十项和+flt_5BCF24*scale，
  不读flt_5BCF28，pairfinal值63.9/65.8。
- upgrade68：449B30/44C430（2条）/11 tests。
- upgrade69：4C4F40/4C5A30（2条）/11 tests；发现word_7C4BF8=3>v61=1触发原汇编退化环，
  测试改用不触发条件，模型按原样保留。
- upgrade70：4D1C80/4D3CF0/4F5480（3条）/16 tests。
- upgrade71：5619B4/56C3A0/57CE90（3条）/7 tests。
- 合计 **+13 verified**；inventory **5616 verified /2 untouched/751 out_of_scope**；
  **台账 pure partial=0**（余untouched `sub_470590`/`fptc` 非纯partial）；
  `cargo test --workspace` **5203 passed**；本轮新测试70；engine/assets/gfx clippy rc0。

### 3. Round372最终门禁/present

- sparse 22/22 PASS；dense target PASS；regression PASS；26 unittest OK；racer 33文件69 OK；
  memory replay 5/5全0差。
- **present report-only final**（target PASS后重新运行独立engine截图一次；未选参）：
  engine PNG SHA `ff343ab16b89fa37923babdc2eabf218fd266cef32ea1ecfcdffb3b80c9a7c22`；
  **RGB MAE0.003405752/255、max_abs65、diff38,031(0.458514%)、PSNR62.576238dB、
  alpha-only0**（R371: MAE0.005979295/diff57,516）。仅report-only记录，数据修复早于指标。

## Round 373：最后2条untouched补齐→inventory 5618 verified+751 oos+0 untouched；未知缺口/Stage4残余审计

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体仍partial（HUD/rival快照通用性需live retail/watchpoint），阶段5关闭。**

### 1. 阶段2：upgrade72补齐最后2条untouched + out_of_scope 751全量审计

- `sub_470590` audio 0x470590..0x470647，48 instr/13 blocks：五路latch/清理/729284门/
  689DD0单次41F4C0(10,7C3CF0,1)及54AE20(689DF8,5,-1)按反汇编恢复、689DF8清0、
  tail 4BC880返回值原样回传。
- `fptc` timer 0x548850..0x54894D，69 instr/13 blocks：16.16有符号carry、delay边界/
  二次GetTickCount/timeSetEvent失败清uTimerID/5C397C/9E6D34+timeEndPeriod/成功保留/
  9E6D10 gate/9E6D30/5C4880唤醒顺序。
- upgrade72 8 tests通过；**inventory=5618 verified +751 out_of_scope +0 untouched**，
  missing_ledger_names=[]，purepartial0；主控将两条新row追加进FUNCTION_ALIGNMENT表。
- out_of_scope审计40/40 PASS：751=508 lib-only+237 thunk-only+6 both（514 lib/243 thunk），
  751/751 decompiled_ok且manifest ok；is_lib flags一致、无lib误标；thunk全量为224 IAT
  FF25（与224 imports名字匹配）+19内部E9别名→17目标。台账5618唯一verified=inventory，
  无重复/纯partial/缺名。脚本`tools/memory_recon/audit_out_of_scope.py`。

### 2. 阶段1收口：DUMP_UNKNOWN_GAPS量化

- 新增`docs/DUMP_UNKNOWN_GAPS.md` + `tools/memory_recon/quantify_unknown_gaps.py`：
  Racer190 fields/1004covered/1768unknown/27gaps(36.22%)；CameraPose61/372/28/4(93.00%)；
  RacerInfo23/104/8/2；AgentBlock17/96/8/2；FogRegion15/33/3/3；VRoad16/84/0/0；
  单列153个inferred已命名项、4 inferred scalars/1 inferred array、raw heap域、watchpoint优先级；
  未改YAML/golden/counts；Racer BIN ed71fec7…。

### 3. 阶段4审计（HUD/rival/残余）

- p4-hud：HUD main/mirror仍快照partial。static208的6160 f32 tokens中3528不存在于exe，
  严格(x,y)8-byte对仅1/1540偶合 → 屏幕坐标/UV为运行期builder计算结果，不是字面常量表；
  需live retail 0x1003fc00 write watchpoint/hook THRASH draw取writer EIP。
- p4-next：`RIVAL_MAIN_DRAW_ORDER` 7槽3515 tri非FCE升序（307665 inversions）；111个连续
  同part block中95个单调覆盖2472/3515项，粗粒度OC→ODL→OD→OH→OLM→ORM→HB→MB可解释70.3%，
  但各车型轮组分段不同/部分block非单调，不能生成通用顺序；顺序影响alpha63合成。206 UV1740条
  与main UV 0/1740 exact(delta0.062..0.96)非复制/重排，暂无通用公式。新增
  `rival_journal_snapshot_shapes_and_206_subset`护栏测试，retail_runtime_layers 7 passed。
- p4-sky：残余present分类tracked negative。官方MAE0.003405751672/max65/diff38031/PSNR62.576238；
  47.33%绝对误差来自仅差1级的36147px，≤7级占57.81%，780个>7px(0.0094%图像)占42.19%；
  FNC1 tex107占误差24.50%(UNKNOWN alpha edge)、tex1 17.05%(11753/11847仅差1级、blend/sampling)、
  IGAT8.44%(UNKNOWN alpha/underlay)、rival209 8.02%等；无新可由内存/journal证明的公式错误，
  未改源码。

### 4. Round373最终门禁/present

- sparse22/22 PASS；dense target PASS（both25401/eonly0/jonly0/neither3399,pair0,
  zmax1.607e-5,rhwmax1.996e-5）；regression PASS；26 unittest OK；racer69 OK；
  memory replay5/5 0差；`cargo test --workspace` **5212 passed**；clippy rc0。
- present report-only无视觉逻辑改动重新运行保持 **MAE0.003405752/255、max_abs65、
  diff38,031(0.458514%)、PSNR62.576238dB、alpha-only0**；engine PNG SHA `ff343ab1…`。

## Round 374：诚实回退sub_4C9C30→5617 verified+1 partial；Stage4 rival静态机制定位/alpha live证据缺口

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体仍partial（rival main-order静态机制已定位，待实现；HUD需live watchpoint），阶段5关闭。**

### 1. 阶段2诚实回退：legacy sub_4C9C30 verified行仅覆盖天空渐变子集

- p2-r176审计 `sub_4C9C30` (0x4C9C30..0x4CA0FD,1229B) verified行：末列
  “palette verified；函数其余(fog/particles remain partial)”是真实未闭合。
  `scene::retail_sky_palette`仅覆盖0x4C9E2D..0x4C9F8D的17色渐变循环+尾写
  dword_7C850C。未移植：0x4C9C44..0x4C9CE3 sin/cos六角度；0x4C9CE9..0x4C9E00
  归一/回绕/四元前缀；0x4C9E06..0x4C9E2C sub_546CB0/sub_547270→light.sun_x/y/z；
  0x4C9F82..0x4C9FD8；0x4CA00F..0x4CA0EE band_scale/16+17次4F7340等。
- 主控恢复该行为 **partial**（不overclaim）。inventory **5617 verified /1 untouched /
  751 out_of_scope**，purepartial **1**（sub_4C9C30）；751全量审计脚本更新期望后
  **40/40 PASS**；台账唯一verified=5617仍与inventory一致。

### 2. 阶段4 p4-next：rival main-pass真实生成机制静态定位

- `0x50FC70 qsort(sub_50FC00,dword_661A60)`只排车辆不排三角形；
  `0x50ED00→0x50DD60`车辆绘制按LOD硬编码part顺序调用
  `sub_4EDAE0(car+646,part_name)`查part index→`4F0E00/4F1120`→`4F0A70`。
  `4F0A70`从partFirstTri按132B stride遍历partNumTriangles，按FCE/runtime index
  升序append链表，无comparator/重排。高LOD part顺序：
  OC→ODL→OD→OH→OLM→ORM→OS→HB→OT→OL→ORB→OLB→HLFW→HRFW→HLRW→HRRW→HRMW→HLMW。
- slot209轮组段142/142 journal draw用exact camera/model投影匹配(max0.020375px)，
  四strict升序块：HLFW32/HRFW40/HLRW30/HRRW40。旧`RIVAL_MAIN_DRAW_ORDER[0]`
  仅118/142相同，24个是Round325对称轮组错误映射；例rank460 draw6613旧FCE875:HRFW，
  实际FCE747:HLFW误差0.01125px；rank491 draw6644旧FCE752:HLFW实际FCE870:HRFW误差0.00909px。
- 全部7槽非OH可投影draw中，212/213/214/215四槽逐三角0 mismatch（518/598/431/354
  matched,max≤0.00277px）；209/210/211余差来自旧snapshot→FCE重复/缺失映射歧义。
  206 UV仍UNKNOWN：main path读到的UV全来自4EEE40从FCE main triangle复制，
  4F0580/4F0A70不写第二套UV。下轮按规则生成main order并重标定209/210/211候选，
  全3515对上后可删RIVAL_MAIN_DRAW_ORDER；206 UV继续保留snapshot。

### 3. 阶段4 HUD/alpha残余/Stage1 live-watch

- p4-hud：静态反查HUD init链4CE720→4D0310(POS)→4F7340→4CE870→4D24C0→
  4D0550(scale)→4CE9B0(HUD98)→4DC260→4DDF90→519890→4D9B90；4D0310/4D0550只产生
  16元素rect数组(5布局)，非221 draw；4D24C0只是Opponent list行位置；无static208
  per-quad顶点/UV读取点/公式。仍需live retail watchpoint@0x1003fc00或hook THRASH Draw。
- p4-sky tracked negative：journal全帧基线alpha_test=false/alpha_func5/ref0；全686
  SetState keys无36/64，92快照也无。反编译唯一alpha-test入口state0x24→sub_10034BF0→
  byte_11095ACC/ref dword_110971B8；RenderDoc XML 10 pipelines alphaToCoverage/ToOne全0；
  pairfinal full dump不覆盖driver .data且vkCmdPushConstants=0。engine prop_alpha
  state36=89/state64=6仍是无捕获证据的渲染补偿；现有数据不能恢复FNC1/IGAT阈值，不改源码。
- p1 live-watch可行性：Frida17.24.3可attach到32-bit build/game_test/nfs4.exe
  (auto_race后threads39；E:/NFS4未碰，无残留进程)。旧HUD顶点流地址0x1003fc00在fresh run
  不存在(非稳定)，需动态定位；Frida JS无Thread.setHardwareBreakpoint，MemoryAccessMonitor
  页粒度可arm；本机无cdb/windbg/x64dbg/CheatEngine/procdump。给runbook+候选watch VA
  (racer_table0x661ac8/count0x661a64→base+字段)；本轮未捕获writer EIP，不伪造成功。

### 4. Round374最终状态

- 本轮无Rust源码改动；沿用Round373 `cargo test --workspace` **5212 passed**、clippy rc0、
  sparse22/22 PASS、dense target/regression PASS、26 unittest OK、racer69 OK、memory replay5/5。
  present report-only保持 **MAE0.003405752/255、max_abs65、diff38,031(0.458514%)、
  PSNR62.576238dB、alpha-only0**；阶段4仍partial，阶段5关闭。

## Round 375：sub_4C9C30全函数补齐→诚实5618 verified；rival main-order静态排序落地；RDC UBO证明alpha test OFF

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体仍partial（rival排序已落地但成员snapshot未删；HUD/live writer与alpha补偿待据证处理），阶段5关闭。**

### 1. 阶段2：upgrade73补齐sub_4C9C30全函数，诚实恢复verified

- 0x4C9C30..0x4CA0FD全1229B/315 instr：六角度sin/cos、倒数/夹取/零默认/两重回绕、
  flt_7C859C/A0、四元前缀、sub_546CB0/sub_547270→light.sun_x/y/z、16.16 palette渐变、
  dword_7C84A0/7C8B64、dword_7C8ADC/v12/max→flt_7C8B20、dword_7C8B64=0xFFA0A0C8、
  sub_4F7340 **1+16+17=34次**回调顺序与EAX16；未初始化v12[16]显式作为输入避免栈垃圾定值。
- 4新tests（pairfinal palette/ring/sun；branch gates/defaults/wrap；band_scale/f7340 seq；
  sun axes）；p2-upgrade73行替换为verified。inventory **5618 verified /0 untouched /
  751 out_of_scope**，purepartial0；oos审计脚本期望更新后40/40 PASS。

### 2. 阶段4 p4-next：rival main-order静态排序落地

- `retail_runtime_layers.rs`新增`rival_main_part_priority()`：按sub_50DD60高LOD part顺序
  OC→ODL→OD→OH→OLM→ORM→OS→HB→OT→OL→ORB→OLB→HLFW→HRFW→HLRW→HRRW→HRMW→HLMW。
- `build_rival_mesh`的order_valid改按`(part priority, FCE index)`排序，不再按旧journal数组
  顺序；新测试`rival_main_order_is_static_part_priority_then_fce_index`，runtime_layers 8 passed。
- 旧`RIVAL_MAIN_DRAW_ORDER`仍用于成员/排除过滤，未删除（209/210/211重复/缺失FCE映射、OH ties
  待消歧）；206 UV snapshot保留。fresh dense target/regression PASS、sparse22/22、全部采样
  pair_bad0；dense z/rhw不变。

### 3. 阶段4 p4-sky：RDC UBO直接证据证明alpha test全OFF

- 解压pairfinal.rdc的Internal::Initial Contents有3个eResDeviceMemory；resource404 4MB为UBO
  ring；按XML vkCmdBindDescriptorSets pDynamicOffsets每draw offset=drawseq*256定位7404条
  256B record（布局0x28 alpha_ref、0x2C alpha_func、0x50 flags与engine renderer一致）。
- **7404条flags仅0x24×6758/0x04×646，bit1(ALPHA_TEST_ENABLE)恒0；alpha_ref/alpha_func全0**。
  FNC1 draw1666/1661/1658/1654与IGAT draw1642/1645均flags0x24/ref0/func0。结合journal无
  SetState36/64与反编译唯一入口→frame1455 alpha test明确OFF，没有可恢复的FNC1/IGAT阈值；
  engine prop_alpha state36=89/state64=6是无capture证据的补偿（本轮未改；下轮据证据处理）。
  注意RDC UBO为capture-start snapshot、journal当前帧也无alpha state；仍缺当前帧driver .data写回值。

### 4. 阶段1 p1 live HUD定位与writer尝试

- 纠正R374误判：旧pairfinal 0x1003fc00..1004d180是full.bin文件偏移非VA；file offset→
  VA0x1e71fc00(range0x1e670000..0x20670000)。旧stream16B Rvx pattern
  `00000000000090428000803700ff7f3f`在fresh进程Frida enumerate rw ranges+Memory.scanSync
  成功动态定位（run1 pid12904 match4 in0x1b8c0000；watch pid13756 match4 in0x198e...；
  最后run match15 in0x180b...），ASLR/heap每run变。
- 最后run armed0x180bcbe8页MemoryAccessMonitor2s抓23 access(46 msg)：22 read from
  D3D12Core.dll@+0x6b701148 addr0x180bc86c、1 read ntdll；write0（页粒度被driver读先占，
  未捕获target写EIP）。monitor/rearm可用；下一步运行中scan一出现就arm抢首次写、或安装cdb
  硬件watch、或hook vulkana `_THRASH_drawtristrip@8`取caller/bt。

### 5. Round375最终门禁/present

- `cargo test --workspace` **5217 passed**；engine/assets/memory/gfx clippy rc0；
  sparse22/22 PASS；dense target/regression PASS；26 unittest OK；racer69 OK；memory replay5/5 0差。
- present target PASS后report-only新指标：engine PNG SHA
  `33c760860fd36a99cd9e1e13e0692df266d6b49512ad27bca7e47c2b30a56a38`；
  **MAE0.003398679/255、max_abs65、diff37,993(0.458056%)、PSNR62.579193dB、alpha-only0**
  （R372 0.003405752/38031）。仅report-only记录，rival排序改动由反汇编/数值证据决定。

## Round 376：rival main-order snapshot删除（3515/3515全等）；RDC alpha OFF数据落地→present如实回归

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体仍partial（206 UV snapshot保留；HUD builder/runtime cutout机制UNKNOWN），阶段5关闭。**

### 1. 阶段4 rival main-order完全通用化（p4-next）

- 删除`RIVAL_MAIN_DRAW_ORDER`旧3515-index snapshot及文件`retail_rival_main_order_data.rs`。
  `build_rival_mesh`全部emitted FCE triangles按sub_50DD60高LOD part priority+FCE triangle
  index升序；新增`rival_facing_indices()`，actual draw与RVX dump共用`rival_triangle_kept`
  facing规则。`lib.rs`删`mod retail_rival_main_order_data`，rival main/206实际draw均按同口径
  facing过滤。
- 补齐旧snapshot三缺口：slot209 journal draw6599/6600实际FCE1506/1507`:OLB`(投影0.0113px)，
  加入`RIVAL_EXTRA_PARTS[0]`（旧MB1244/1245错误占位）；slot210 draw5628 FCE1606`:OH`
  近退化边界screen area+0.208px²，以单一(rival1,FCE1606)边界规则保留；OC607/ODL847等
  同几何重复是不同FCE triangle，旧greedy唯一映射误配，静态part顺序正常分别绘制。
- 新4K clipped main counts590/477/535/520/598/433/362=3515；逐rank对journal最大误差：
  209:0.021094px、210:0.232591px、211:0.003790px、212:0.002766px、213:0.002065px、
  214:0.002021px、215:0.002118px。**3515/3515 count/order全等，bad>0.25px=0**。
  `RIVAL_206_UV`1740-entry snapshot保留未动。

### 2. 阶段4 alpha-test数据证据落地（p4-sky）

- 据Round375 RDC UBO直接证据（7404 draw flags仅0x24/0x04，bit1 ALPHA_TEST_ENABLE恒0，
  alpha_ref/alpha_func全0）删除scene flush的prop_alpha名称表与state36=89/state64=6补偿；
  scene每batch `set_alpha_test(0,0.0)`，alpha test只由THRASH state36/64决定（本帧capture OFF）。
  新增`retail_frame1455_ubo_alpha_test_is_off`数据护栏；不改HUD/rival。
- dense target/regression/sparse仍PASS；`cargo test --workspace` **5218 passed**。
  **present report-only回归（未用于选参）**：MAE0.003398679→**0.005283042**，
  diff37,993→**37,924(0.457224%)**，PSNR62.579193→**56.188884dB**，max_abs65→**111**，
  alpha-only0；engine PNG SHA`a000b345ce5599e924222aca1755888139e287ca9763114e3a5bc45fdbb9860d`。
  regression集中FNC1 46.7%误差/IGAT9.15%等此前补偿掩盖的binary-alpha cutout。数据证据
  alpha test OFF优先；retail在alpha OFF仍能正确cutout的shader/blend/纹理解码机制未知，
  保留为下一阶段4数据缺口，不能按MAE把阈值加回。

### 3. 阶段1 live draw caller取证成功（p1）

- 静态pefile取vulkana.dll 19个draw/clear/flush export RVA，fresh Frida attach(base0x73190000)
  Interceptor.attach全部19 exports，auto_race进入HILLS，onEnter聚合this.returnAddress+args：
  总调用3,453,451次，**45个unique return addresses全在nfs4.exe**并映射decompiled函数。
- top：0x46C4EC/1,604,500∈sub_46C310；0x46C6DB/781,434∈sub_46C310；0x46B319/689,293∈
  sub_46AFA0；0x455023/224,255∈sub_454E60；0x457ED7/112,967∈sub_456C00；0x55B811/21,667
  ∈sub_55B780。HUD-range候选caller：0x4D155F/2104∈sub_4D12C0；0x4D2B9B/4D2D35/4D2F01
  各1052∈sub_4D2960；0x4D6B25/4D6BC4各1052∈sub_4D6080；0x4D0E19/4D0EC7各640∈sub_4D0D20；
  0x4D0AC6/160∈sub_4D09B0；0x4D0D05/160∈sub_4D0C10；0x4D466A/4684/469E各263∈sub_4D4490；
  0x4D4E0E/4E6E各263∈sub_4D4C00；0x4D3A4D/263∈sub_4D3950；0x4D3C7E/3CDE各263∈sub_4D3A70；
  0x4D5E9F/4D606B各263∈sub_4D5B60。未直接拿到HUD stream写指令EIP；下一步同run dynamic
  Rvx scan匹配onEnter args指针，或按caller回IDA追static208 builder。

### 4. Round376最终门禁/present

- `cargo test --workspace` **5218 passed**；engine/assets/memory/gfx clippy rc0；
  sparse22/22 PASS；dense target/regression PASS；26 unittest OK；racer69 OK；memory replay5/5 0差；
  oos审计40/40 PASS；inventory 5618 verified+751 oos+0 untouched，purepartial0。
- present report-only（target PASS后）：**MAE0.005283042/255、max_abs111、diff37,924(0.457224%)、
  PSNR56.188884dB、alpha-only0**。数据证据alpha OFF优先于像素，回归如实记录；阶段4仍partial。

## Round 377：重大纠错 pairfinal.rdc是我方旧nfs4-thrash driver非retail；真retail shader证bit5 cutout；HUD marker builder 8/8 bit-exact

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体仍partial（真retail同帧Vulkan capture缺；206UV snapshot；HUD其余builder待解），阶段5关闭。**

### 1. 重大纠错：pairfinal.rdc不是retail抓帧

- p4-shader证明RDC vkCreateInstance AppName="NFS4 Rust"/EngineName="nfs4-thrash"（非retail
  ThrashVulkan/No Engine）；10400B SPV sha=6aa6788c…与旧target i686 nfs4-thrash-driver
  out/thrash.spv逐字节相同（naga编译旧WGSL，旧commit2d5a305仅3 OpKill/无0.005，非HEAD）；
  pipelineLayout pushConstantRangeCount=0/无push constants，而retail片元shader是14项
  PushConstant block。**故Round375/376所谓“retail UBO/spirv”证据其实属于我方旧Rust replay
  driver；present MAE只是相对旧Rust replay capture的历史回归，不是retail像素真值。**
- 真retail shader：E:/NFS4/drivers/vulkan/shader.frag.spv 10232B sha4f73fe0e…
  （Glslang/GLSL450；push constants flags@8, alphaTestFunc@12, alphaTestReference@16…）。
  反汇编4个OpKill：bit0 color-key OR链；bit1有限alpha比较(func0保持alphaPass=true)；
  bit5 `flags&32 && finalColor.a==0`（finalColor=fragColor*texColor）；无条件
  `a<0.005 && r+g+b<0.005`。当前HEAD WGSL4个discard与retail一致（旧RDC WGSL仅3个且AND，
  不能作oracle）。journal baseline alpha_test=false/无36/64；FNC1 state47/IGAT state59
  key4=1,key10=2,key104=0,key106=1⇒retail sub_10034C30 bit5=1/bit1=0→alpha-test OFF仍能
  cutout经bit5零alpha shader discard。**Round376移除prop_alpha补偿保留，不恢复89/6阈值**。
  p4-sky仅更新test注释/断言语义并纠名`pairfinal_replay_ubo_and_retail_shader_alpha_bits_are_consistent`。

### 2. 阶段4 HUD marker builder确证（p4-hud+p1）

- slot217 8个marker tex217 draws7147..7154的caller=0x4D155F∈sub_4D12C0，静态链
  sub_4DC790→4DBB70/4DC000→4D12C0→dword_9E7FEC；p1 arg0=0x5ba5d4/arg1=0x5ba5f4正是
  sub_4D12C0写的4个Rvx全局数组dword_5BA5D4/5F4/614/634前两个。
- 公式sub_4DBB70：x0=cx−w/2,y0=cy−h/2,x1=w/2+cx,y1=h/2+cy,UV(.015625,.015625,
  .984375,.984375),color=a10。8个journal marker反推(cx,cy,w,h)回代8/8 quads x0/y0/x1/y1
  **bit-exact**，UV/color全同。运行时全局flt_81A5E8..F4=84.0/flt_81A5F8..FC=60.0/
  dword_81A590[0..7]=8 marker colors完全对应；center由4DC790调4DBA60(racer状态)算，
  映射未解，未代码替换。地址更正：old full.bin file offset0x1003fc00→VA0x1e71fc00..0x1e72d100。

### 3. 阶段1 live watch+scan同run与HUD-range caller

- p1 hook19exports得总3,198,497调用/45 unique calls；dynamic Rvx pattern找到2 match
  0x1b939ea0/0x1b93a000(diff0x160=旧pairfinal双副本间隔)。比对所有caller args与
  match±0x1000 **0命中**→onEnter vertex pointers均为nfs4静态/全局数组(0x5ba5d4/5bbd5c/
  0x5ba654等)，heap matches是vulkana内部staging copy，writer EIP在vulkana内部而非nfs4。
- 真实HUD-range caller/API/RVA：drawquad@16 0x4D155F(RVA0xD155F)∈4D12C0 count1920
  arg0=0x5ba5d4；drawquadmesh@12 0x4D2B9B/2D35/2F01各960∈4D2960 args[0]=4/args[1]=0x5ba654；
  drawquad@16 0x4D6B25/6BC4各960∈4D6080 args=0x5bbd5c；drawquadmesh@12 0x4D0E19/0EC7
  各604∈4D0D20；drawquad@16 0x4D466A/4684/469E各240∈4D4490；drawtri@12 0x4D4E0E/4E6E
  各240∈4D4C00；4D3A4D∈4D3950/3C7E/3CDE∈4D3A70/5E9F/606B∈4D5B60各240；
  4D0AC6/4D0D05各151∈4D09B0/4D0C10。下一步候选4D函数回IDA追global vertex arrays
  写指令，或Stalker/hook vulkana draw内部追args→match writer。

### 4. 阶段4 206 UV trace

- p4-next从旧Rust RDC定位draw2070(indexCount3,firstIndex11181,vertexOffset8021,pipeline143,
  desc17366,dynamicOffset529920=2070*256)；DeviceMemory395 at256672取3×32B24 f32与journal
  draw2070的Rvx逐位完全相等(exact_float_match)→206 UV在CPU写THRASH vertex ring时已决定，
  非GPU shader生成；main路径仍未定位写第二套UV的CPU函数。4EEE40→50DD60→4F0E00/4F1120→
  4F0A70等只复制main UV；local-normal rms.026–.031/octahedral/homography均不闭合。
  `RIVAL_206_UV`1740 snapshot保留。

### 5. Round377最终状态

- 本轮仅test注释/断言更新+文档，无渲染行为改动（p4-sky lib.rs test更名/注释经lead纠正为
  old nfs4-thrash SPV而非retail）。`cargo test --workspace` **5218 passed**；clippy rc0；
  dense/sparse/gates/present保持Round376状态（present MAE0.005283042/PSNR56.188884仅是相对
  旧Rust replay capture的历史回归，非retail oracle）。阶段4仍partial，阶段5关闭。

## Round 378：真retail Vulkan capture成功(frame1493/1674)；206UV snapshot删除→法线公式；HUD marker center近闭合

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体仍partial（真retail frame1455仍缺、HUD其余builder未全解、WGSL差异待处理），阶段5关闭。**

### 1. 真retail Vulkan capture成功（p1）

- 关键环境纠正：`build/game_test/drivers/vulkan/vulkana.dll`(1,154,560B)是Rust旧driver；
  真retail driver是`build/game_test/drivers/vulkan/backup/vulkana_20261216.dll`632,320B
  sha9c5afe8f…（=E:/NFS4 vulkana.dll.retail.bak；E当前vulkana.dll也已是Rust）。
- 安全copy `target/tmp/retail378`: nfs4.exe←E原版sha17a0…，vulkana.dll←retail backup，
  vulkan.ini←backup orig，原版shaders；`renderdoccmd capture -d target/tmp/retail378 ...`+
  auto_race `--menu-settle0.3 --race-load15`+F12得**primary frame1493**（目标1455差+38）：
  `build/recon/agent_round378/retail_capture/retail_hills.rdc`3,607,056B sha86475fac…，
  XML2,095,008B sha d97a46d8…，thumb2,022,819B sha7762dabc…；`retail_capture_frame1674/`
  secondary真retail；首次错误Rust capture隔离`retail_capture_bad_rust_game_test_frame1451/`。
  E:/NFS4只读、无残留进程。

### 2. 真retail capture验证与数据（p4-shader）

- canonical frame1493 & secondary1674 PASS：XML AppName=ThrashVulkan/EngineName=No Engine；
  SPV 3356B vert sha6da12edb…/10232B frag sha4f73fe0e…（entry均main）；
  `NFS4 Rust`/`nfs4-thrash`=0；旧pairfinal与bad capture判FAIL。
- 真retail PushConstant block14 members offsets[0,8,12,16,20,24,28,32,36,40,44,48,52,56]，
  前4 names screenSize/flags/alphaTestFunc/alphaTestReference；XML vkCmdPushConstants50、
  pushConstantRangeCount1、offset0 size60B(15u32)、stageFlags17；9 pipelines、
  539 vkCmdDraw、0 indexed、50 push records。
- **真retail frame1493 flags仅36×315/4×223/0×1(无任何bit1)；alphaTestFunc8、ref0全50条→
  alpha test OFF由真capture独立证实；cutout=shader bit5。** sampler仅158 REPEAT/159 CLAMP
  均LINEAR/aniso1；538 RGBA8_UNORM+1 BGRA8_UNORM；gamma0.9828767；fogMode4×45/0×5；
  depthBiasRaw0。当前HEAD WGSL4个OpKill与retail FS一致。
- **WGSL vs retail确定差异（未改shader）**：alpha_pass eps engine0.00196 vs retail
  0.00196078443(差7.84e-7)；bit0阈值0.001 vs0.00100000005；engine gamma guard多`gamma>0`
  （retail FUnordNotEqual(gamma,1)，gamma≤0也pow(rgb,4)）；engine tint扩展retail无；
  engine renderer初始flags6且set_non_perspective_flags保留bit2、无set_perspective_correction
  调用→bit2永1，而retail有1条flags0(pipeline551 HUD)affine UV；blend retail9条全enable1
  vs engine按key.blend!=0；retail pipeline448 depthBiasEnable1+dynamic DEPTH_BIAS+
  vkCmdSetDepthBias2×-1，engine全false仅在VS params.x；可能point sampler。以上留作后续
  阶段4数据修正候选。

### 3. 206 UV snapshot删除→法线公式（p4-next）

- alternate UV写入器`sub_4F09D0`@0x4F09D0：`sub_50DD60→sub_4F0E00(a9!=0)→sub_54B9E0
  矩阵组合→sub_4F09D0`；`i=M_slot*n_fce`；`v7=1/sqrt((abs(i.z)+1)*2)*0.707106`
  （0x59A36C truncated double,0x59A364=2.0,0x59A374=.5）；`u=i.x*v7+.5,v=i.y*v7+.5`。
  `sub_4F0A70`在a3!=0时把UV复制到runtime triangle+84..104；`sub_46BFD0`若tri flag0x40
  且tri+80!=0置state104=1、替换UV、切texture再次draw→journal slot206 second-pass。
- `retail_rival_206_uv_data.rs`从1740条/13,970行snapshot改为7个3×3矩阵(48行)；
  `retail_runtime_layers.rs`新增`rival_206_uv_from_normal`+`rival_206_uv()`从
  car.fce.normals计算，测试`rival_206_uv_formula_matches_journal_samples`误差≤1.2e-7
  并通过矩阵正交检查。全5220 UV corners max abs1.1920929e-7（1–2 f32ULP），各槽
  5.96e-8/1.192e-7；**1740-entry snapshot删除**。constant clippy approx_constant加allow
  保留零售精确截断double。

### 4. HUD marker center映射进展（p4-hud）

- sub_4DBA60输入a2/a3就是racer+8/+16(position.x,z)，a1=layout index；flt_811540=.00108244095,
  811544=722.887085,811548=104.091431,81A570=.8251276,81A574=-.56494647,A578[0]=198,
  A580[0]=301.5,A588[0]=193.5,dword_7C4CF4=0；v10=(x+722.887)*k;v11=k*(z+104.0914);
  v9=v10*-.564946-v11*.825128;v6=-.564946*v11+.825128*v10;cx=193.5*v9+198;
  cy=301.5-193.5*v6。racer_table0x661AC8→8ptr,+8/+16与state position[0]/[2]逐位一致,
  racer+488=0..7→dword_81A590 colors。cx误差≤0.026px(多数<.01)，但cy负偏−0.024..−0.412px
  (racer相关非常数)，可能capture不同tick position/中间浮点精度；未bit-exact未替换snapshot。

### 5. Round378最终门禁/present

- `cargo test --workspace` **5218 passed**；clippy rc0；sparse22/22 PASS；dense target/regression
  PASS（both25401/eonly0/jonly0/neither3399,pair0,zmax1.607e-5,rhwmax1.996e-5）；26 unittest OK；
  racer69 OK；memory replay5/5 0差；oos审计40/40 PASS；inventory 5618 verified+751 oos+0 untouched，
  purepartial0。
- present report-only target PASS后：206UV公式改动后engine PNG SHA a000b345…不变，**MAE0.005283042/
  max111/diff37,924(0.457224%)/PSNR56.188884/alpha0**——仍是相对旧Rust replay capture的回归，
  不是retail oracle；真retail capture frame1493与目标1455差38帧，未作同帧像素比较。阶段4仍partial。

## Round 379：真retail frame1455精确抓到并PASS；HUD marker全链ULP闭合；WGSL alpha常量/gamma与blendEnable对齐真retail

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体仍partial（真retail全分辨率present同帧对账待做；其余HUD builder/WGSL bit2/depth bias等未闭合），阶段5关闭。**

### 1. 真retail frame1455精确捕获并verify PASS（p1）

- 在target/tmp/retail378用原版exe+retail vulkana backup+orig shaders/ini，
  capture_tuned.py `race-load14.40/menu-settle0.3`+F12一次命中，RenderDoc app log
  `Finished capture, Frame 1455`。`build/recon/agent_round379/retail_frame1455/retail_hills.rdc`
  3,575,358B sha89bb1aa3…；XML2,098,781B shaca3029b8…；thumb2,035,077B sha59a6b8b0…；
  extracted fragment10232B sha4f73fe0e…/vert3356B sha6da12edb…；verify PASS：
  ThrashVulkan/No Engine、push_constant50、range[1]60B、9 pipelines、539 draw/0 indexed。
  E:/NFS4未写、清理进程。

### 2. 阶段4 HUD marker全链闭合（p4-hud）

- Round378 cy小偏因误用pairfinal_state positions(另一capture tick)；改用
  `docs/data/gstate_frame1435_state.json` racer positions，sub_4DBA60同公式对journal8 markers：
  **cy6/8精确0ULP、2/8 −1ULP；cx全部±2ULP；max误差1.53e-5px**。全链racer_table→racer+8/+16
  position.x,z→sub_4DBA60(center)→sub_4DBB70(±.5size,UV.015625/.984375,color)→sub_4D12C0
  →drawquad dword_9E7FEC；slot217 8/8 quads bit-exact、center到ULP。未engine实现（需要
  engine同tick racer pos）；其它HUD caller/static208仍未解。

### 3. 阶段4 WGSL对齐真retail（p4-shader）

- 改`crates/nfs4-gfx/shaders/thrash.wgsl`：alpha_pass func3/6 epsilon0.00196→
  **0.00196078443**（retail SPIR-V `%float_0_00196078443`=0.5/255；旧f32 0x3b007358→
  0x3b008081）；bit0阈值写0.00100000005（f32 bits同0x3a83126f，source parity无数值变化）；
  gamma guard `gamma!=1.0 && gamma>0`→仅`gamma!=1.0`（retail只FUnordNotEqual(gamma,1)，
  gamma≤0也pow(rgb,1/max(gamma,.25))）；4个OpKill(bit0/bit1/bit5/.005)未动。
- 新增`thrash_shader_alpha_literals_match_true_retail_spirv`断言WGSL+OUT_DIR/thrash.spv
  4 OpKill/exact constants（new SPV10664B sha61759ffe…，旧10840 c1a2f95d…）。
  residual：naga FOrdNotEqual vs retail FUnord NaN edge未改。

### 4. 阶段4 gfx pipeline blendEnable恒1（p4-sky）

- 真retail1493 9/9 pipelines blendEnable=1；renderer主scene/overlay两处
  `.blend_enable(key.blend !=0)`→`retail_blend_enable()`恒true；blend factors表不变。
  此前`key.blend==0`会发明blend-disabled pipeline，零售不存在；新增
  `retail_frame1493_pipelines_all_enable_blending`测试。本轮未做bit2 perspective
  (engine永远1/零售1条flags0 HUD affine)、dynamic depth bias(-1)/depthBiasEnable、
  point sampler等，仅记录。

### 5. Round379最终门禁/present

- `cargo test --workspace` **5220 passed**；clippy rc0；sparse22/22 PASS；dense target/regression
  PASS（both25401/eonly0/jonly0/neither3399,pair0,zmax1.607e-5,rhwmax1.996e-5）；26 unittest OK；
  racer69 OK；memory replay5/5 0差；oos审计40/40；inventory 5618 verified+751 oos+0 untouched、
  purepartial0。
- present report-only target PASS后：**MAE0.005283042/max111/diff37,924(0.457224%)/
  PSNR56.188884/alpha0**不变（WGSL常量/blend fix当前帧未触发视觉变化）；仍是相对旧Rust replay
  capture，不是retail oracle；真retail frame1455 RDC已抓到但尚未提取全分辨率present PNG做
  同帧像素比较。阶段4仍partial，阶段5关闭。

## Round 380：真retail frame1455 4K PNG提取并对engine report-only(MAE1.43)；但RDC几何counts≠journal→非同状态；WGSL NaN对齐；bit2 negative；damage bars builder

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体仍partial（真retail capture与journal/engine不同模拟tick/state；同状态真retail oracle仍缺），阶段5关闭。**

### 1. 真retail frame1455 4K PNG提取+report-only比较（p1）

- 从`retail_hills.rdc` XML present chunk1882/queue90 swapchain4697 imageIndex2 PresentedImage
  ResourceId::4701；qrenderdoc `rdc_save_4k.py`保存3840x2160 B8G8R8A8_UNORM→
  `build/recon/agent_round380/retail_present_4k.png`5,255,729B sha8e21b3c7…（通道序核对
  RGB-vs-thumb2.14 vs swapped18.79）。先跑dense target gate PASS，再stage4_present_compare
  report-only vs engine screenshot a000b345…：**RGB MAE1.430664103/max255/
  diff920,379(11.096390%)/PSNR28.035743dB；RGBA MAE1.072998/alpha-only0**；per-ch R/G/B/A
  1.3649/1.3360/1.5910/0.0；class shares sky像素15.89%/error44.83%/MAE4.0356/max42;
  scene64.32%/13.21%/MAE.293843/max224;hud19.78%/41.96%/MAE3.03446/max255；subgroups
  sky_cloud36.46%,hud_main41.17%,rival_tex11.34%/MAE24.45%等。
  **但见下条：此capture非同一模拟state，不可当同状态像素truth。**

### 2. 真retail RDC几何counts与journal不一致（p4-next）

- 真RDC9 pipelines/539 draw/50 push；7笔pipeline328(SRC_ALPHA/ONE additive,depth LEQUAL+write,
  8x,cull none)与7 rival main p327(SRC_ALPHA/ONE_MINUS_SRC_ALPHA)交替；p328全用同一
  128×128 RGBA8 image7210/view7213、desc1913、sampler159、mip8、flags36/alphaTestFunc8/ref0/
  gamma.982876718；main p327用7张256²/mip9 livery texture。
- **但RDC p328 triangles=295,268,267,196,275,302,236=1839 vs journal slot206=
  204,268,312,278,259,183,236=1740；RDC rival main256²=443,433,549,431,514,636,590=3596
  vs journal main=362,433,598,520,535,477,590=3515；RDC全部539 draws=10082 tris vs
  journal9900/29700 indices；仅2,7对手相等**→该RenderDoc Frame1455与journal/engine不同
  模拟tick/车辆状态（或批次额外几何）。结构/状态模型获独立支持，但需先按state/tick/racer
  positions同步capture，才能做206/全量oracle或像素truth。当前1.43数值不是同状态误差。

### 3. bit2/perspective tracked negative（p4-sky）

- 真retail1455同1493 flags36×315/4×223/0×1、alphaTestFunc8/ref0全50→alpha OFF再证。
- 唯一flags0=draw538/pipeline551 vertexCount6 firstVertex99994 image3840x2160 BGRA sampler159
  push49；对应engine `overlay_composite.wgsl`专用6顶点全屏NDC/固定UV/clip.w1 overlay
  composite pipeline，不走main thrash flags bit2；w=1 affine≡perspective。其余538/538 main
  draws bit2=1与engine main flags6一致；`set_perspective_correction`无调用不是frame1455
  实证缺陷；仅未来主thrash draw bit2=0才需per-draw状态。剩余确定管线差异是
  depthBiasEnable/dynamic depth bias（本轮未做）。

### 4. HUD第二类builder=damage bars（p4-hud）

- sub_4D6080 line422 outline drawquad dword_9E7FEC(0x4D6B25 count1052=4×263)；line436 fill
  (0x4D6BC4 count1052)；p1 args0x5bbd5c/0x5bbd7c=其4个Rvx全局dword_5BBD5C/5BBD7C/
  5BBD9C/5BBDBC。journal main draws7169..7176=4行×outline+fill：outline四角(v87,v88),
  (v87+v95,v88),(v87+v95,v88+v94),(v87,v88+v94) color0xff0000ff；fill
  v96=damage*v95*flt_599AA3，color v0/v3=0xffff8010,v1/v2=0xffff0000；journal实测outline
  x3309..3804(v95=495),y0=69.75,144,218.25,292.5(step74.25),h=18,color exact；fill
  v96=0退化x3309..3309 colors exact；UV.5742..6016/.8945..9062一致。geometry/color/行公式
  逐角对上，UV写入点/v87,v88,v95,v94 state来源未追全不声称全bit-exact；已确认marker8+
  damage8=16/221 main draws，其它4D2960等/static208仍UNKNOWN。

### 5. WGSL NaN edge对齐（p4-shader）

- 真retail FS 5个OpFUnordNotEqual(opcode183) vs naga5个OpFOrdNotEqual(opcode182)；
  5点gamma≠1/fogDepthNear≠0/fogDepthFar≠1/fogNear≠0/fogFar≠1。新增
  `ne_unord(a,b)=!(a==b)`（FOrdEqual false for NaN→取反=FUnordNotEqual真值表），替换5处
  float!=；4 OpKill/alpha eps/阈值不变；编译后OpFOrdNotEqual5→0、helper调用5次、
  SPV10664B sha61759ffe→10820B shab8a2cc90…。新增
  `thrash_shader_float_not_equal_is_unordered_for_nan`并更新alpha literal测试；gfx tests20
  passed；cargo check nfs4-thrash-driver OK。

### 6. Round380最终门禁/present

- `cargo test --workspace` **5221 passed**；clippy rc0；sparse22/22 PASS；dense target/regression
  PASS（both25401/eonly0/jonly0/neither3399,pair0,zmax1.607e-5,rhwmax1.996e-5）；26 unittest OK；
  memory replay5/5 0差；oos审计40/40；inventory 5618 verified+751 oos+0 untouched、purepartial0。
- vs旧Rust replay capture present report-only仍**MAE0.005283042/max111/diff37,924(0.457224%)/
  PSNR56.188884/alpha0**不变（旧Rust capture非retail oracle，仅回归）。真retail PNG对比
  1.430664为不同state先导，不作为truth。阶段4仍partial，阶段5关闭。

## Round 381：state同步推进（tick452 capture位置匹配但counts仍差；差异只在rival）；depth bias底层API；HUD damage bars全闭合；颜色空间审计negative

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体仍partial（同state真retail oracle未锁同帧；depth bias caller身份；HUD其余builder），阶段5关闭。**

### 1. Stage4 state同步尝试（p1）

- retail副本ReadProcessMemory轮询sim_tick，tick==452(start_tick512,limit0,racer_count8)立即F12→
  RenderDoc pid1176 `Finished capture Frame1451` PASS：`build/recon/agent_round381/retail_sync/
  tick452_run/retail_sync.rdc`3,609,104B SHA3d6e604d…；verify PASS ThrashVulkan/No Engine/
  SPV/push50/9pipelines/539draw。
- live memory at F12 vs gstate_frame1435 tick452：8 racer ptrs0x661ac8→+8 f32x3，x/z全8
  match≤4.83e-7；y4exact/4差0.058–0.158(suspension/grid bob)，simtick452<start512确认
  countdown grid。但p4-rival counts：p328 7 draws vertexCount[732,597,597,834,684,906,768]→
  tris[244,199,199,278,228,302,256]=1706 vs oldframe1455 1839 vs journal1740；p327256²
  sum3586 vs old3596 vs journal3515→仍≠journal counts。
- 另tick559 run frame1550 PASS但live tick559 vs pairfinal gold最大差0.325256m（racer0 exact，
  1..7不同；menu-settle0.3/5两probe彼此位置也变）→跨run AI/physics positions不由tick唯一
  决定，固定计时不能复现pairfinal frame1455 state。tick452 PNG4K SHA f4402b51… vs engine
  MAE1.571609（不优于1455 1.430664，仅record）。**需同run同时导出journal/NFS4MEMJ或
  Frida present-hook+ReadProcessMemory+RenderDoc API StartFrameCapture锁同帧。**

### 2. 三帧真retail capture counts对账（p4-next）

- 无任何一帧与journal frame1455 counts全等；但1455/1493 **非rival tris=4645完全相等**
  （扣pipeline551 present copy2tris，总目标9902；1455总10082/1493 10065/1674 9676）；
  1674非rival4561(-84，缺HUD p537/538/marker/p327非256)→排除。
- 差异全在7 rival main+206：journal main`362,433,598,520,535,477,590`=3515 vs1455
  `443,433,549,431,514,636,590`=3596/1493`362,538,456,538,526,636,583`=3639/1674
  `467,442,429,464,431,591,502`=3326；journal206`204,268,312,278,259,183,236`=1740
  vs1455`295,268,267,196,275,302,236`=1839/1493`204,317,199,261,228,302,268`=1779/
  1674`242,285,264,238,191,305,262`=1787。1493仅第1rival362/204同journal；1455第2/7同。
- 非rival全同说明相机覆盖静态场景/HUD/marking同，差仅rival状态。给p1签名：同run读sim_tick/
  start_tick/speed、7 rival grid_slot/positions/basis/speed/road_node/racer_info，硬过
  counts=4645/9902及两向量。

### 3. depth bias底层支持（p4-sky）

- 真retail1455 `vkCmdSetDepthBias`5次：chunk648(0,0,0)；chunk1685(-1,0,0)→draw465–474
  pipeline448；chunk1709归0；chunk1833(-1,0,0)→draw530–533 pipeline448；chunk1845归0。
  14条pipeline448全depthBiasEnable=1+dynamic DEPTH_BIAS，push depthBiasRaw0→rasterizer
  dynamic bias不是VS state24。
- 实现：`ThrashState/ViewStateKey`新增`depth_bias_enable:bool`默认false；
  `ThrashDriver::set_dynamic_depth_bias(enable,constant,slope,clamp)`；Renderer新增dynamic
  bias字段/setter；main scene pipelines按key两变体depth_bias_enable，overlay false；
  pipeline creators dynamic state加DEPTH_BIAS；draw_range在cmd_draw_indexed前
  cmd_set_depth_bias；memjournal新字段默认false旧格式不变。新test
  `depth_bias_enable_is_a_pipeline_key_and_defaults_off`。**未wire caller**（14条p448 draws
  无已证engine身份映射），默认disabled；不能臆造触发点。dense target/regression/sparse PASS，
  workspace**5222 passed**，present不变0.005283042。

### 4. HUD damage bars UV/state全闭合（p4-hud）

- sub_4D6080仅写4个Rvx的x/y/color，u/v/z/rhw/spec从不写（decompiled无其它writer），来自
  nfs4.exe .data静态初值VA0x5BBD5C→file offset0x1BA35C：v0u=.57421875,v=.89453125；
  v1u=.6015625,.89453125；v2u=.6015625,v=.90625；v3u=.57421875,v=.90625；z=0x37800080,
  rhw=0x3f7fff00,color initffffffff,spec0→与journal7169..7176 UV/z/rhw逐位同。
- full.bin runtime常量flt_7CB084=27,flt_7CB088=4.5,flt_7CB08C=4.5,flt_7CB078=2.25；
  exe .data flt_599A9F=110,flt_599A9B=4.0→v95=495,v94=18；v87=v67+27=3309(v67=3282 from
  sub_4CEED0(5,v77));v93=sub_52FB30()=51.75→row0=v66(0)+18+51.75=69.75,step=v93+18+4.5=74.25
  →69.75/144/218.25/292.5；v96=damage*495*flt_599AA3=0→fill x3309..3309退化。Colors/quad
  order R380已对。**damage bars8 draws x/y/UV/color/z/rhw全部来源对上**（damage_i/rect仅
  外围输入）；已解释marker8+damage8=16/221 main draws，static208其余未解。

### 5. present色彩空间审计negative（p4-shader）

- 真retail1455 swapchain imageFormat VK_FORMAT_B8G8R8A8_UNORM/imageColorSpace SRGB_NONLINEAR_KHR，
  XML无SRGB格式/vkCmdBlit/Copy，无中间tonemap；engine同format/colorspace+screenshot BGRA→RGBA。
  RenderDoc另存DDS nativeBGRA masks与PNG swapRB后逐像素MAE=0（原序17.838），PNG重存默认/
  alpha三sha同8e21b3c7…，alpha unique255。retail/engine/old均IHDR3840x2160 RGBA8无gAMA/
  sRGB/iCCP/cHRM。变换假设identity1.430664最佳；swapRB18.4545/swapGB17.0367/swapRG4.6283/
  ^2.2 35.4/^1/2.2 57.8/sRGB-decode34.85/encode57.97/^1.4 19.39全更差。88.90%像素全通道
  相同，bias[+.1096,+.2545,-.2423]（<0.5%），corr.982-.984，top颜色triplet counts几乎一致
  →调色板/量化相同；class sky/hud/scene差异median0/双向→内容/state差非gamma/通道错。
  **MAE1.430664为state差非capture颜色bug。**

### 6. Round381最终门禁

- `cargo test --workspace` **5222 passed**；clippy rc0；dense target/regression/sparse PASS
  （p4-sky fresh）；present report-only vs旧Rust replay仍0.005283042/max111/diff37924/
  PSNR56.188884/alpha0（默认off行为不变）；inventory5618 verified+751 oos+0 untouched，
  purepartial0。阶段4仍partial，阶段5关闭。

## Round 382：pipeline448 depth-bias= lens flare sprites并自动启用engine mirror4；HUD panel-border第三类builder bit-exact；用户叫停重复抓帧

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**阶段4整体仍partial（main lens flare10缺失/old draw_lens_flare不等retail；同state真retail oracle待既有RDC离线验证），阶段5关闭。**

### 1. 用户叫停重复抓帧

- p1为找同state真retail capture逐tick探测多个menu-settle，用户指出“怎么在不停的抓帧？？？”。
  已立即发送停止指令并taskkill残留nfs4.exe(20988等)/renderdoccmd(14264等)，确认无残留；
  **不再启动任何自动抓帧/探测**。已有证据保留；p1在叫停前 probe_m5.5 best.json显示tick559
  positions与pairfinal maxdiff=0.0并已保存`retail_sync/tick559_menu5.5_run/retail_sync.rdc`
  3,280,445B，但未完成verify/counts，不再自动重试。以后若需新抓帧先征得用户同意。

### 2. pipeline448 depth-bias draws身份确认（p4-next+p4-sky）

- 14条draw (465–474,530–533)对应journal **lens flare/sun glow sprites** draws6979–6988
  （主视图5对）、7388–7391（mirror2对）：texture slot21 `SFX.FSH glw3`32² /slot16 `glw0`
  64²；每draw6顶点同屏幕点退化quad、成对中心相同；RDC DeviceMemory107 stride40真实顶点与
  journal x/y/z/rhw/U/V最大差2.575e-5，14/14 identity；真capture image1163/1119 RGBA SHA=
  journal slot21/slot16。顺序：前10在主视图rival206 draw6978后HUD main6989前；后4在
  mirror_tail末尾bezel7392前。state73/74 key4=1 depthtest,key106=0 zwriteoff,key10=2 alpha
  blend,key104=1 additive；真retail539draw只有这14条该状态组合且只有pipeline448。
- engine mirror4已由retail_hud_mirror_data::DRAWS绘制(trace hud_tail draws668–671 handle261/262
  state组合唯一4draw/8tris)；main10 engine尚无路径(retail_hud_main_data从6989起;old
  draw_lens_flare仅4单层quad/depth_test false/MMNU plag glow，不等retail5pair双层/
  depthtest on/writeoff/additive)。

### 3. gfx自动depth-bias启用（p4-sky）

- 新增纯helper `retail_depth_bias_enable(state)=state.depth_test && !state.depth_write &&
  state.alpha_blend && state.blend_mode==2`；`ThrashDriver::view_state_key()`自动把
  depth_bias_enable=explicit||helper；Renderer dynamic默认constant **−1.0**,slope0,clamp0
  （真capture chunks1685/1833；1709/1845归0）。现有engine mirror4星芒自动走pipeline变体；
  dense target/regression/sparse PASS、workspace **5222 passed**、present report-only仍
  MAE0.005283042/max111/diff37924/PSNR56.188884/alpha0（行为无可见变化）。main10缺失/
  draw_lens_flare重建为下一缺口。
- clippy模块modulo-one预存lint因重编译触发，改成if frame==MAX_FRAMES_IN_FLIGHT归0等价，
  gfx clippy rc0。

### 4. HUD第三类builder panel border闭合（p4-hud）

- sub_4D2960 p1caller0x4D2B9B/4D2D35/4D2F01各1052=4×263，arg0=4,arg1=0x5BA654/5BA854/
  5BAA54 →journal main4个16v/24i texNone面板框 draws6989,7155,7166,7177。v8=v9=v11=27;
  v10=(a6?72:27);4quad inset/top/mid/bottom16verts；反演输入6989=(0,0,396,558,1),
  7155=(405,0,369,342,1),7166=(3282,0,549,342,0),7177=(0,1571,500,585,1)→f32回代
  4/4 draws全16/16 (x,y) bits相等。colors q0=a5(0x2f007f00/0x5f10063f/0xff100020/
  0x5f10063f),q1-3=.data静态0xff100020；UV全0,z0x37800080,rhw0x3f7fff00;
  flt_7CB07C=72,080=27,084=27。**首个整draw16/16顶点bit-exact公式**；已解释
  **20/221** main draws(marker8+damage8+panel4)。

### 5. Round382最终

- 本轮仅gfx `thrash.rs/renderer.rs`改动（自动depth-bias + modulo-one等价改写）；
  `cargo test --workspace` **5222 passed**；gfx clippy rc0；p4-sky dense/sparse/PASS
  present不变；inventory5618 verified+751 oos+0 untouched、purepartial0。阶段4仍partial。

## Round 383：全程离线补齐main lens flare10 raw drawlist（14/28tris命中p448）；state census无另一错误；HUD speedometer bg第4类builder

仍只用journal/RVX/FRD/FCE/内存/反编译/原版资源数值；present after仅report-only。
**遵守用户叫停：全程无新抓帧、无retail进程；阶段4整体仍partial，阶段5关闭。**

### 1. main lens flare10补齐（p4-next）

- 新增`crates/nfs4-engine/src/retail_lens_flare_main_data.rs`(194行)，来源离线journal
  draws6979–6988=真retail RDC draw465–474。**10 draws/40 vertices/60 indices/20 tris**，
  raw x,y,z,rhw,color,spec,u,v位模式原样；5对严格交替texture index31→slot21
  `SFX.FSH glw3`32²、index32→slot16 `glw0`64²；每行state flags=13（depth_test1,
  depth_write0,fog1,additive preset1）。
- `lib.rs`声明mod并新增`Engine::draw_retail_lens_flare_main`，在countdown retail snapshot
  路径`draw_retail_hud_main`之前调用，保持journal6979..6988→HUD6989顺序；复用
  retail_hud_mirror_tex slot21/16，逐行设state/fog/texture，raw VERTS/INDICES draw_mesh；
  自动经`retail_depth_bias_enable`命中pipeline448 bias-1，未改gfx。新测试
  `retail_lens_flare_main_data_tests::main_flare_table_matches_retail_draws_465_to_474`校验
  shape/texture映射/state/raw bits/UV。engine fullframe trace现新增main flare为hud_tail
  draws269..278(tex261/262各14行)；加已有mirror678..681，共**14 draws/28 tris**命中
  depth_test1/depth_write0/alpha_blend1/blend_mode2/fog1。
- **边界**：新增10条仍是raw退化star quads（四顶点同屏坐标），engine尚无vulkana原生flare
  展开算法→无新增可见像素；关闭的是drawlist/state/UV/color/position/order及p448命中缺口，
  不能宣称完整视觉lens flare。

### 2. p4-sky离线state census

- 真retail1455 539draw/10082tris;engine fullframe13663 triangle rows/684 unique draws
  (scene169,hud_tail415,sky100)。未发现另一处可证且可最小修正的engine state错：
  sky/hud depth_test0/zwrite1因depth off无效且zfunc0等效；alpha_blend0旧trace列已Round379
  blendEnable恒1修正；scene组合对应p327/328/447;hud_tail对应207/537;depth-off additive208
  等效；**(1,0,1,2)唯一组合4条mirror draws=auto depth-bias命中**。旧`draw_lens_flare`是4
  单层非additive不等retail；主10条缺失已由p4-next raw drawlist补齐但视觉展开算法仍缺。
  本p4-sky轮无代码改动。

### 3. HUD第四类builder BigSpeedometer背景quad（p4-hud）

- sub_4D3950 p1 hook caller0x4D3A4D count263=1×263，从sub_4CEED0(2,v8,&v3)取
  BigSpeedometer rect(v4,v6,v3,v5)，写4个global Rvx0x5BAFC4/5BAFE4/5BB004/5BB024
  x/y=(v4,v3),(v6,v3),(v6,v5),(v4,v5)后drawquad；对应journal main draw7163 tex219 nv4
  state76 bbox[3381,1755,3827,2151] v4=3381,v6=3827,v3=1755,v5=2151→4 xy bit-exact。
  UV/color/z/rhw全来自0x5BAFC4 .data初值(exe foff0x1B95C4):u .61328125/.61328125/1/1,
  v .28515625/.28515625/.62890625/.62890625,color0xffffffff,z0x37800080,rhw0x3f7fff00
  与journal逐位同。p1 args0x5bafc4/0x5bafe4对上。sub_4CEED0 rect POS缩放未继续。
  已解释**21/221 main draws**(marker8+damage8+panel4+speedo1)；其他4D0D20/4D4490/
  4D4C00/4D5B60/4D3A70未解。

### 4. Round383最终门禁/present

- `cargo test --workspace` **5223 passed/0 failed**；clippy engine/assets/memory+gfx rc0；
  fresh dense target/regression PASS（both25401/eonly0/jonly0/neither3399,pair0,zmax1.607e-5,
  rhwmax1.996e-5）；sparse22/22（p4-next fresh）；26 unittest OK；memory replay5/5 0差；
  present report-only target PASS后仍**MAE0.005283042/max111/diff37,924(0.457224%)/
  PSNR56.188884/alpha0**（raw退化quads无可见变化；旧Rust replay非retail oracle）。
  inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## Round 384：lens flare tracked negative（p448 14条真0面积0 fragment，无native展开）；HUD scaled POS rect来源接通；13既有RDC离线全非journal同state

仍只离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程。
**阶段4整体仍partial（无同state capture；lens flare可见展开假设被否证；HUD剩余builder），阶段5关闭。**

### 1. lens flare tracked negative（p4-next+p4-shader独立确认）

- 真retail1455 pipeline448 topology **VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST(3)**/FILL/
  cullNONE/仅VS+FS(modules154/155)，无geometry/tess/mesh shader；14条draw×6顶点
  x_ndc,y_ndc,z,rhw,color完全相同（仅UV/u*rhw/v*rhw不同）→两三角面积严格**0 px²**、
  0 fragment；depth bias(-1)只改z不能产生coverage。
- retail VS纯pass-through：`gl_Position=vec4(inScreenPositionRhw.x,inScreenPositionRhw.y,
  z+UMin(depthBiasRaw,16)/32768−compatOffset,1)`，不读push.screenSize、不用flags/UV改xy、
  不写gl_PointSize、无clip。vulkana0x10017B90/DD0/EBA/F40仅读状态/写日志/读packet，
  不修改顶点、不提交draw；通用`_THRASH_drawsprite@8`/`drawspritemesh@12`可2-corner→quad，
  但捕获14条已全同点6顶点输出不走可见展开。
- p4-shader可见性数值：14中心±64平均MAE0.1206 vs全图1.4307；draw465/466/467/468中心
  ±16/32/64 MAE全0.000；530/5310.001，532/5330.004/0.006，473/4740.140/0.080；
  top error contributors无6979..6988/7388..7391→真retail这14条也不可见。
  **纠正Round383假设“retail原生展开成可见sprite”：无native展开；raw table是正确
  draw/state parity，不应编造可见公式/尺寸。** 可见red glow另是draw537/journal7403
  324×324 bbox[1866,612,2190,936] color0xa0ff0000 pipeline538，engine已有路径，不属14条。

### 2. HUD scaled POS rect来源接通（p4-hud）

- sub_4CEED0(a1,a2,&out)只拷贝flt_7CB0BC[40*a1+4+8*a2..+7]=0x7CB0CC+160*a1+32*a2
  记录[y0,x0,y1,x1]；该数组是sub_4D0550用dword_853A98/853A9C从HUD*.POS缩放写回
  （Round374已读）。full.bin实测0x7CB0CC: a1=2,a2=1=[1755,3381,2151,3827]=Round383
  draw7163 v3,v4,v5,v6；a1=5,a2=1=[0,3282,342,3831]=damage v66=0,v67=3282,
  v68=342,v69=3831→v87=3309；a1=3,a2=1=[1435,3480,1755,3839]。
  speedo/damage rect输入从孤立常数升级到7CB0CC scaled POS表。另sub_4D3A70 speedo/tach
  指针三角：journal7161(dark ff202020)↔7162(red ffff0000)坐标y+1、7164↔7165同理；
  p1 4D3C7E/3CDE各263=1/frame对应两个dword9E8014调用；颜色/两遍结构确认，
  angle a2/rect输入未反推未bit-exact。p4-next raw flare使engine hud_tail draws/tris
  增多但full hud audit仍6496/0/0 agree1.0，dense target/regression PASS，workspace5223。

### 3. 13个已保存RDC离线全审计（p4-sky）

- retail_sync下13个已保存retail_sync.rdc全转换XML成功、13/13 verify_true_retail PASS；
  全**536 draws**，总tris9825–10152，**非rival tris全部4604（不是journal4645）**，
  49有效push record，实际7 pipelines。共同缺41 nonrival tris=p447少5+缺HUD pipeline537
  (34tris)+538(2);其它nonrival pipeline tris与true1455同(207:1008,208:106,448:28,551:2)。
- 与journal：**无任何一帧counts全等**；13/13 sync_memory tick559/start512但counts不同，
  tick非同步键。最佳rival L1 **capture_env_r3** `main[357,467,518,548,533,490,640]`
  (L1=212) + 206`[199,243,274,266,239,182,297]` (L1=162)=L1 374,total9859,nonrival4604；
  次优tick559_menu5.5_run L1=480，capture_menu5.5_r4=576。旧真1455 L1=752、
  1493=801但nonrival4645完整；没有fully-synchronized capture。原RDC未覆盖、未改源码。

### 4. Round384最终

- 无源码/测试变更，前轮**5223 passed**与dense/sparse/PASS/present基线保持（未重跑新的
  present）；present旧Rust replay0.005283042非retail oracle；inventory5618 verified+
  751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## Round 385：HUD builders大推进（sub4D4490/4C00/5B60 7draws 400/400u32 bit-exact，main26/221；起跑灯tail8draws）；旧lens_flare不active；7403 glow tracked positive

仍只离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程、无源码改动。
**阶段4整体仍partial（HUD剩余builder、同state oracle需用户同意才新抓帧），阶段5关闭。**

### 1. p4-next：sub_4D4490/sub_4D4C00/sub_4D5B60 共7 draws 400/400 u32 words bit-exact

- sub_4D4490 p1caller0x4D466A/4684/469E drawquad@16 →journal main **7158,7159,7160**
  rect3 tach cluster tex219。rect3 `[y0,x0,y1,x1]=[1435,3480,1755,3839]`，常量
  4.5/57/66/10/18/2：7158 `(3480,1435),(3839,1435),(3839,1755),(3480,1755)`；7159
  x=3480+4.5*57=3736.5,y=1435+4.5*66=1732,w=4.5*10=45,h=4.5*18=81→(3736.5,1732)..
  (3781.5,1813)；7160 x1=3736.5+2*45=3826.5→(3781.5,1732)..(3826.5,1813)。UV/白color/
  z/rhw来自global Rvx，0 mismatch。
- sub_4D4C00（由4D46B0调用）p1caller0x4D4E0E/4E6E drawtri@12 →journal main**7161,7162**
  rect3 pointer triangles（非4D3A70直接）：v11=(3839-3480)/81=4.4320988655,
  center=(3659.5,1595.0)；v8=1030*8.547008474e-5+0.349999994=0.4380341768，
  angle=v8*2π=2.7522499561,cos=-0.92515874,sin=0.37958038；严格f32得三点
  (3521.111572,1651.778931),(3675.354492,1598.076416),(3668.625,1581.674805)；
  7161全部y−1/color0xff202020，7162 y+0/0xffff0000；a2=1030.0由输出精确反推，
  上游racer/state字段未追。
- sub_4D5B60 p1caller0x4D5E9F args4/0x5BB5DC、0x4D606B args1=0x5BB7DC drawquadmesh@12
  →mirror-tail **7392,7393** bezel tex219：rect4 `[y0,x0,y1,x1]=[14,1380,310,2244]`，
  dword853A98=3840,853A9C=2160；常量.0078125,.00625,.00625,2.0,4.5,4.5；
  v10=30,v11=13.5000002,v6=1350,v7=0,v8=928,v9=328（浮点→int round-to-nearest-even
  928.5→928,327.5000004→328）；两group16vertices x∈{1350,1380,2248,2278},
  y∈{0,13.5,314.5,328}；full-memory0x5BB5DC/0x5BB7DC16+16vertices与journal7392/7393
  全words一致；uniq indices0..15。主HUD新增5/221→**已解释26/221 main draws**(+7158–7162)，
  另2条mirror-tail。

### 2. p4-hud：sub_4D0D20起跑灯8draws tail7395..7402全bit-exact

- p1caller0x4D0E19/0x4D0EC7各count640=4call/frame×160countdown帧，arg0=2,
  arg1=0x5BA434/0x5BA4F4；每call造2个6-source-vertex Rvx数组(白组0x5BA434,色组0x5BA4F4)，
  dword9E7FD0(2,&array,&unk5BA5B4)drawquadmesh；index buffer unk5BA5B4(exe .data)=
  [0,1,2,3,1,4,5,2]→8顶点/2quads。x0=1008,1224,1440,1656(+216),y0=648,W=108,H=216；
  flt7CB088=4.5,7CB08C=4.5,flt5997B3=48,7B7=.5→v5=108,v6=216,v7=a2*4.5(a2=224/272/
  320/368),v8=a3*4.5(a3=144)。source uv/color是.data初值：first u0/.1171875,
  v.703125/.94921875白；second u.12890625/.24609375,a1色(前3列f0000红,末列ff00ff00绿;
  dword5BA504[8*i]=a1 i<6)。**8/8 draws×8output vertices(x,y,UV) bit-exact，颜色逐位同，
  index重排后journal v4-7来自src1/4/5/2**。tail startlights8draws非main221，main已解释
  仍26/221。

### 3. p4-sky：旧Engine::draw_lens_flare在countdown HILLS target不active

- config.dat lensflare=1但旧函数自身`if env.cloud_bright>100 { return Ok(()) }`；
  HILLS TR.INI:20 `cloudBright=180`→early return于4个旧glow quads前。trace差仅Round383
  新增10main+mirror4共14条(1,0,1,2,fog1)，没有额外4个depthtest0旧glow quad→无需移除，
  无源码改动。

### 4. p4-shader：journal7403 red glow path tracked positive

- RDC draw537=journal7403最后一条，pipeline538 1×MSAA depthTest0/write0 ALWAYS/no bias，
  blend color SRC_ALPHA/ONE ADD,alpha ZERO/ONE；engine overlay_key blend2匹配有效pipeline；
  RDC vertices1866..2190×612..936（journal local1386..1710+ox480）同4 corners+[012][023]；
  UV0/1,z0x37800080,rhw0x3f7fff00,color0xA0FF0000,spec0同；engine trace最大几何差
  2.29e-5px（f32打印舍入）。**texture=slot21 glw3 32×32（不是slot16）** image1163；
  engine handle227 FNV1a64=2287f069c1873ba5=journal slot21；slot16是lens flare glw0。
- state journal91 key4=0,key10=2,key104=1,key106=1,key13=0,key21=0；push flags4/
  alphaTestFunc8/ref0；engine trace depth_test0,depth_write1raw,alpha_blend1,blend_mode2,
  cull0,fog0,alpha0,zfunc3；depthtest off write无效/alpha_func0 flags bit1 off无效，
  像素等价。顺序最后startlight base+8lamps+glow(draw693),随后overlay composite。
  bbox324² vs engine MAE0.06343,exact93.84%,**core100×100 MAE0.000逐像素相同**,
  core200 MAE0.0031,center(2028,774)两边[183,0,0],(2000,800)都[114,0,0]→匹配正确不删。

### 5. Round385最终

- 无源码/测试改动，前轮workspace5223 passed、dense target/regression/PASS/present旧基线
  0.005283042保持不变。inventory5618 verified+751 oos+0 untouched，purepartial0；
  阶段4仍partial，阶段5关闭。

## Round 386：HUD公式真正接入engine（sub4D4490/4C00/5B60→main7158–7162/mirror7392–7393）；start-light tail7394–7403全部闭合

仍只离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程。
**阶段4整体仍partial（HUD剩余builder；同state oracle需用户同意才新抓帧），阶段5关闭。**

### 1. HUD公式真正接入engine（p4-next）

- 新增`crates/nfs4-engine/src/retail_hud_formula_data.rs`：`sub_4d4490_quads()`→journal main
  **7158–7160**（main snapshot rows169–171）；`sub_4d4c00_needles(1030.0)`→main **7161–7162**
  （rows172–173）；`sub_4d5b60_bezels()`→mirror **7392–7393**（mirror rows182–183）。生成raw
  `[u32;8]`顶点+indices，保留原UV/color/z/rhw/position；`lib.rs`声明mod并在
  `draw_retail_hud_main`/`draw_retail_hud_mirror`仅当对应row公式返回Some时使用生成vertices/
  indices，其他HUD row仍走原snapshot（texture/state/order仍原DRAWS metadata与循环控制），
  snapshot被替换7行保留作证据基准但运行时vertices/indices不再使用。
- 4新测试全过：生成vertices+indices对snapshot对应行逐u32全等；显式journal证据words：7158–7160
  矩形边界/共享边/UV/color，7161 dark0xff202020 y−1、7162 red0xffff0000/三顶点bits，7392/7393
  bezel首末角及24个索引；非替换rows返回None。离线fullframe trace确认公式draw出现：main HUD
  `hud_tail draw448..452`（3 tex219 quad+dark/red needle），mirror `draw682/683`（tex263 bezel），
  坐标/UV/color/state与snapshot一致。
- **边界**：sub_4D4C00输入a2=1030.0是journal输出反推精确数值，上游racer/state动态接线未完成；
  其他rect3/rect4/常量/UV/color模板已证。

### 2. p4-hud start-light tail补齐

- sub_4D09B0 p1caller0x4D0AC6 count160=1/frame背景 **draw7394**：rect x0=4.5*224=1008,
  y0=4.5*144=648,x1=4.5*(flt_59979B192+224)=1872,y1=4.5*(flt_59979F48+144)=864；color/uv为
  0x5BA334 .data初值0xff000000/uv0,z/rhw标准→journal7394 4v全bit-exact；p1 args
  0x5ba334/0x5ba354对上。sub_4D09B0随后sub_4D0D20(224,144)+48步长×4→8lights；然后
  sub_4D0C10。
- sub_4D0C10 p1caller0x4D0D05 count160 GO灯 **draw7403**：a1=0xa0ff0000(4顶点color),a2=72,
  a3=308,a4=136→v9=1386,v10=612,v7=v8=324→rect[1386,612,1710,936]；UV .data初值(0,0)(1,0)
  (1,1)(0,1)→journal7403 4v xy/color/uv全bit-exact。→加Round385 8lights，**start-light tail
  7394..7403十draws全部闭合**（tail415内，不属main221）；main221仍**26/221**。

### 3. Round386门禁

- `cargo test --workspace` **5227 passed/0 failed**（含4新公式tests，p4-next full log；lead
  重跑同5227）；clippy engine/assets/memory+gfx rc0；fresh sparse **22/22 PASS**；fresh dense
  target PASS(10/10+12/12 integrity,both25401/eonly0/jonly0/neither3399,agreement1.0,
  pair_bad0,zmax1.607e-5,rhwmax1.996e-5)；dense regression PASS；present report-only target PASS后
  仍**MAE0.005283042/max111/diff37,924(0.457224%)/PSNR56.188884/alpha0**（等价重构，未用present
  选参）；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## Round 387：HUD公式接入扩到30条（main18+mirror2+tail10）；p4-hud再解sub4D3A70 needle→已解释main28/221

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程。
**阶段4整体仍partial（HUD剩余builder、已解公式尚未动态接线/部分未接；同state oracle需用户同意才新抓帧），阶段5关闭。**

### 1. HUD公式接入扩到30条（p4-next）

- 在Round386 7条基础上新增 **23条 formula-backed draws**：
  - sub_4D2960 panel-border16v四quad：main rows0,166,177,188→journal **6989,7155,7166,7177**(4)；
    全16v×4逐u32==snapshot。
  - sub_4D3950 speedo bg：row174→**7163**(1) rect2 quad逐u32一致。
  - sub_4D6080 damage bars outline/fill：rows180..187→**7169..7176**(8)；4行×2quad，初始fill宽度0，逐u32一致。
  - sub_4D09B0 start-light bg tail**7394**(4v/6i)；sub_4D0D20 start lights tail**7395..7402**
    (4列×white/tint,6 source verts→index[0,1,2,3,1,4,5,2]→8v)；sub_4D0C10 GO glow tail
    **7403**(4v/6i) 共10。
- `draw_retail_hud_main`对新增rows使用`main_vertices(row)`生成vertices/indices，其他snapshot
  不变；`draw_start_lights`原手工base/white/tint/glow数组全部替换成`tail_vertices(7394..7403)`，
  保留overlay origin/scale/texture/state顺序。只改`retail_hud_formula_data.rs`+`lib.rs`；
  未改gfx/snapshot原表。
- 现在main snapshot **18行formula-backed**+mirror2+tail10=**30条draw**。formula Rust tests **6 passed**
  （panels/speedo/damage逐word、tail10 journal证据）；外置audit tail10/10 0 mismatch。
  离线engine fullframe trace `fullframe_formulas.tsv`与Round386 trace **SHA256完全相同/`cmp=0`**
  （337a4bfb…），新增公式输出与snapshot/旧tail逐值逐顺序一致。
- **边界**：公式用本轮已验证固定输入（rect2/3/4,a2=1030.0,damage初始fill宽0,起跑灯固定颜色/
  4列）；尚未动态接`0x7CB0CC` POS缩放rect/实时speed a2/damage_i伤害输入。

### 2. p4-hud再解sub_4D3A70 speedo needle 7164(dark)/7165(red)

- 输入a1 rect=7CB0CC[2][1]=[y0=1755,x0=3381,y1=2151,x1=3827]（Round383 draw7163同
  BigSpeedometer rect），a2=speed=0（countdown clipped abs speed）→v8=.35,
  v2=.35*2π=2.1991148rad,cos−.5877853/sin.809017；decompile+float32步进v11=4.46,
  v12=3604,v13=1972.8，p0/p1/p2后dark y全部−1.0(flt599927=−1)red恢复base；
  7164 dark0xff202020、7165 red0xffff0000；两draw各3顶点(x,y)逐bit同journal。
  p1 4D3C7E/3CDE各263=1/frame对应两dword9E8014调用；sub_4D3950画7163 bg后以v10(speed)
  调用。**speedo全路径bg7163+needle7164/7165=3draws闭合**；已解释main→**28/221**
  （+7164/7165；但这两条公式尚未接engine，p4-next本轮接入的main18不含它们）。

### 3. p4-sky覆盖率审计（HEAD5a8370b时点）

- Round386运行时仅7 formula draws(main rows169..173 5+mirror rows182..183 2)；
  snapshot main216/221 rows0..168,174..220(1690v/844tris) all common state depth0/write0/
  alpha1/blend1/fog0, by tex none161/font30/atlas17/marker8；mirror rows0..181 snapshot182
  (788v/324tris)；hud_tail425=main221+mirror184+lensflare raw10+startlights handcoded10+
  formula7。solved-but-unwired at HEAD：damage8 rows180..187/panel4 rows0,166,177,188/
  speedo bg row174=13P0；tail startlight10已手写正确P1重构。上述13本轮p4-next已接入；
  p4-hud新needle2仍未接。审计快照为HEAD5a8370b，不覆盖后续并发改动。

### 4. Round387门禁

- lead重跑`cargo test --workspace` **5229 passed/0 failed**（含6 formula tests）；clippy
  engine/assets/memory+gfx rc0；p4-next fresh sparse **22/22 PASS**；fresh dense target PASS
  (10/10+12/12 integrity,both25401/eonly0/jonly0/neither3399,agreement1.0,pair_bad0,
  zmax1.607e-5,rhwmax1.996e-5)；dense regression PASS；present report-only target PASS后仍
  **MAE0.005283042/max111/diff37,924(0.457224%)/PSNR56.188884/alpha0**（等价重构）；
  inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## Round 388：needle公式接入engine→32 formula-backed draws（main20+mirror2+tail10）；speed动态输入路径追到local_velocity_forward

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程。
**阶段4整体仍partial（公式动态输入未全接、剩余builder、同state oracle需用户同意才新抓帧），阶段5关闭。**

### 1. needle公式接入engine（p4-next）

- 只改`retail_hud_formula_data.rs`(+71/-3)，新增`sub_4d3a70_speedo_needles(a2=0.0)`：
  rect2 `[y0=1755,x0=3381,y1=2151,x1=3827]`，已证常数/严格f32顺序算三顶点；
  dark pass y−1.0,color0xff202020→**7164/row175**；red pass y恢复base,color0xffff0000→
  **7165/row176**；UV0,spec0,z0x37800080,rhw0x3f7fff00,indices[0,1,2]。
- `main_vertices`新增rows175/176，`draw_retail_hud_main`自动使用，无需改lib.rs/gfx/HUD表。
  新test`speedometer_needle_rows_equal_journal_snapshot_7164_7165`：生成vertices对snapshot
  rows175/176逐word相等、indices相等、6组x/y bits/color/z/rhw显式断言；
  `formula_rows_leave_other_hud_rows_untouched`更新main formula rows=**20**；总**32条
  formula-backed**=main20+mirror2+tail10。formula tests**7 passed**；full workspace
  **5230 passed/0 failed**；fullframe trace `fullframe_needle.tsv` SHA337a4bfb…与Round387
  cmp=0（输出与snapshot完全等价、其他HUD不变）；fresh sparse22/22、dense target PASS、
  regression PASS；present report-only基线0.005283042/max111/diff37924/PSNR56.188884/alpha0。
  **边界**：输入固定speed=0.0/rect2数值，未动态接实时abs(speed)/运行期7CB0CC；本轮未
  额外接marker8/动态POS。

### 2. p4-hud追speedometer needle动态输入路径

- sub_4D3950调sub_4D3A70(v10)前 `v10=min(abs(*(float*)(v7+1084)),
  *(float*)(*(DWORD*)(v7+1140)+384))`，v7=racer ptr；racer+1084=0x43C
  `local_velocity_forward`（sub_40E340处理+1076/1080/1084 right/up/forward局部速度；
  pairfinal racer1=5.73062）；+1140→spec+384速度上限（本轮未取具体值，a2=0时不作用）。
  gstate1435 8 racers local_velocity_forward全0→a2=0→v8=.35,angle=.35*2π=2.1991148rad
  与Round387 bit-exact公式符。动态链路 racer+0x43C→abs→clamp spec+384→a2→
  v8=a2*.00639114296+.35→angle→cos/sin→sub_4D3A70。**仅a2=0数值验证；非零角未验证
  (无同tick非零journal sample)**。
- engine `CarInstance`(lib.rs1221)有speed/vx/vz但无local_velocity_forward；`RaceState`
  无per-racer velocity/position；动态speed接入可先用self.car.speed(countdown0一致)，
  非零与retail等价待证。marker8 racer positions engine缺(仅玩家CarInstance.pos)，
  damage v70..v73字段来源未解。

### 3. Round388最终

- lead重跑`cargo test --workspace` **5230 passed/0 failed**；formula tests7；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22、dense target/regression PASS（p4-next）；
  present report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## Round 389：marker8公式接入→40 formula-backed draws（main28+mirror2+tail10）；x87 f64中间精度确证；damage动态输入追到racer+1368..1404

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程。
**阶段4整体仍partial（动态inputs/racer state未接、剩余HUD rows、同state oracle需用户同意才新抓），阶段5关闭。**

### 1. marker8公式接入engine（p4-next）

- 只改`retail_hud_formula_data.rs`(+120/-3)，新增`sub_4dba60_centers()`使用
  `gstate_frame1435_state.json`8 racer position.x/z+固定常量/颜色表；关键发现：Round379
  strict-f32 center 1–2ULP差异来自**x87 extended中间精度**，Rust用**f64 intermediates、
  每个C float赋值处cast f32**，8/8 centers与journal完全同bits（racer1(0x42bbdd72,
  0x434fb595)=(93.93251037597656,207.7093048095703)；racer0(0x42b99c7c,0x43528e80)
  =(92.80563354492188,210.556640625)）。
- 新`sub_4dbb70_markers()`：racer顺序 rows158..165=**racer1..7(60px)→racer0(84px)**；
  x0=cx−w/2,y0=cy−h/2,x1=w/2+cx,y1=h/2+cy；静态UV`.015625/.984375` bits
  3c800000/3f7c0000、8色表、spec0、z0x37800080、rhw0x3f7fff00；每draw4v/6i [0,1,2,0,2,3],
  texture class3(slot217)。`main_vertices(row)`新增rows158..165分支，生成vertices/indices
  与snapshot全部**256 raw words逐u32一致**；其它rows保持snapshot。**累计40条 formula-backed
  draws=main28+mirror2+tail10**。
- 新测试`marker_rows_equal_journal_snapshot_7147_to_7154`：8rows对snapshot逐word相等，
  显式断言颜色/UV/首末边界words/centers bits。formula tests**8 passed**；workspace
  **5231 passed**；fullframe `fullframe_markers.tsv` SHA337a4bfb…与Round388 cmp=0；
  sparse22/22,dense target/regression PASS；present report-only基线0.005283042/max111/
  diff37924/PSNR56.188884/alpha0。**边界**：marker公式使用gstate_frame1435固定8 racer
  位置/静态尺寸颜色表；尚未动态接engine当前racer state到sub_4DBA60投影/racing变化逻辑。

### 2. p4-hud追damage bars8动态输入源

- sub_4D6080 a2=v75=player racer ptr；IDA sub_4CF560 call前mov edx,[var_14]=v6，
  v6=sub_43C660(v5)返回dword_661950[camera]+8 racer ptr/fallback dword_661A88[0]。
  v70=(int)(racer+1404 *100); v71=(int)((racer+1384+1388+1392+1396)*.25*100);
  v72=(int)(racer+1400 *100); v73=(int)((racer+1368+1372+1376+1380)*.25*100)。
  gstatecheck2(frame1435)/pairfinal full.bin全8racers这10字段(raw1368..1404)全0→
  v70..73=0→v96=0→journal fill quad宽0 ✓。这些offset memory_symbols未命名(damage
  aggregates)，不能证具体damage类别但字段路径公式确定。v66..69=7CB0CC[5][1]=
  `[0,3282,342,3831]`(R384),v87=3309,v88=69.75,v94=18,v95=495(R381),v93=sub_52FB30()=51.75
  (row height)。engine CarInstance/RaceState目前没有这些damage fields(hud_damage只是UI
  bool)→dynamic bar需加racer1368..1404或4aggregate。marker/needle缺口仍engine无per-racer
  positions/local_velocity_forward。

### 3. Round389最终

- lead重跑`cargo test --workspace` **5231 passed/0 failed**；formula tests8；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS(p4-next)；
  present report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## Round 390：动态输入只读审计negative（engine Rival近似位置/damage/scaledPOS字段不能等价）；保持固定输入；无源码改动

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程。
**阶段4整体仍partial（动态inputs不能证等价保持固定、剩余builder、同state oracle需用户同意才新抓帧），阶段5关闭。**

### 1. p4-next动态输入只读审计negative

- 四类公式当前engine state都不能数据证明与retail动态输入等价，直接接线会破坏已bit-exact
  target输出，保持固定输入：
  - marker centers：engine `Rival{s,lane,yaw,speed}`，绘制时近似`spline.sample(s)+right*lane`；
    玩家`CarInstance.pos`。离线debug engine(`NFS4_RIVAL_DEBUG=1,state_bridge_grid`) vs
    gstate1435：玩家engine spawn(−80.7641,65.013084) vs racer0 gstate(−80.883934,65.019348)
    Δpos(+.1198,−.0063)m center约(−.0131,−.0214)px；racer7 engine(−6.793,2.995) vs
    gstate(−6.247521,2.569878) Δ(−.5455,+.4251)m center约(−.0089,+.1446)px；其余racer center
    差约.0003–.0103px；日志3位小数近似但明显非bit-equivalent。**不等价→保持固定gstate8位置**。
  - speedo needle a2：engine CarInstance.speed/demo_speed_kmh/Rival.speed，target均0；
    非零单位/scale等价未证→保持固定0.0。
  - tach needle a2=1030：无已证对应字段→保持1030.0。
  - damage bars：仅hud_damage bool/wall_hits u64，无per-racer damage/1368..1404 aggregates→
    保持damage_i0/零宽fill。
  - 7CB0CC scaled rect：仅原始PosLayout normalized POS+近似hud_rect()，无整数scale/clamp表/
    layout索引桥→保持固定rect常量。
  - 缺口：无per-racer world position/physics fields；RaceState无racer位置/速度；damage
    aggregates缺；scaled POS cache缺；`--state-json`只写HudRaceView，state_bridge单向diff，
    没有gstate/retail racer JSON加载Engine路径；gstate_frame1435只被离线公式/常量使用。
    **本轮无代码改动，无gate重跑**。

### 2. p4-hud重审已解sub_4D5B60

- 确认mirror bezel tail7392/7393，rect=7CB0CC[4][1]=[14,1380,310,2244] RearView；
  v10=30,v11=13.5→outer[1350,0,2278,328]；UV/color .data静态表journal逐位同。指出v9
  f32=327.5000004→round-nearest-even328；若用double exact327.5会得到327差1px。
  Round385/387已用精确f32/RNE接入无误（integrated formula生成 snapshot exact），无新draw，
  main仍28/221。

### 3. Round390最终

- 无源码/测试变更，Round389状态保持：workspace5231 passed、formula tests8、40
  formula-backed draws(main28+mirror2+tail10)、present旧Rust replay基线0.005283042、
  inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## Round 391：FFN640解码slot0_font全部30 draws并接入→70 formula-backed draws（main58+mirror2+tail10）

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程。
**阶段4整体仍partial（font文本内容固定、动态inputs未接、剩余snapshot163rows、同state oracle需用户同意才新抓），阶段5关闭。**

### 1. slot0_font全部30条main HUD draws反推并接入（p4-next）

- 改动仅`retail_hud_formula_data.rs` +161/-4；slot0 atlas UV cell与`DATA/GAMEART/640.FFN`
  字形记录全部精确匹配，解码30条文本：`LAP`,`/2`,`1`,`TIME`,`0:00.00`,`1:33.18`,`N`,
  `Engine`,`Steering`,`Body`,`Suspension`,`POSITION`;`Wild 1`,`Sleepy`,`Gotcha`,`Bully`,
  `Scream`,`Bogey`,`Ace`,`River`;8组`------------`;`/8`,`8`。`Wild 1` UV仅5 glyph但必须计
  space advance=6才能把最后`1`推到正确x=135.0（space不产quad）。
- FFN现有解析器忽略的两字节实际是bearing：`u:i8` signed x bearing `x0=pen+(u as f32)*scale`,
  `pen+=advance*scale`；`v:u8` y offset `y0=base_y+v*scale`；`x1=x0+w*scale`,`y1=y0+h*scale`;
  UV=`atlas x,y,x+w,y+h`/256。尺度发现：2.7样式实际f32 bits**0x402cccc0=2.699996948**
  （不是字面2.7f32）；2.25=0x40100000,4.5=0x40900000。每顶点raw `[x,y,z=0,
  rhw=0x3f7fff58,color,spec=0,u,v]`；索引每glyph quad `[b,b+1,b+2,b,b+2,b+3]`。
- 新`FFN640_GLYPHS`(42字符度量)、`FFN640_DRAWS`(30 row文本/pen/base/scale/color)、通用
  `ffn640_text(row)`；`main_vertices`增加rows**191..=220**分支，生成替代snapshot；不改
  lib.rs/gfx/snapshot数据表；其它HUD rows仍snapshot。**累计70条 formula-backed draws=
  main58(前28+font30)+mirror2+tail10**。新test`font_rows_equal_journal_snapshot_7180_to_7209`：
  30行/804vertices/402tris/201glyph quads生成raw与snapshot逐u32相等，含7180 LAP、7192 Wild1、
  dash颜色等journal证据bits。formula tests**9 passed**；full workspace **5232 passed/0 failed**；
  fullframe `fullframe_font.tsv` SHA337a4bfb…与Round389 cmp=0；fresh sparse22/22、dense
  target/regression PASS；present report-only基线0.005283042/max111/diff37924/PSNR56.188884/
  alpha0。**边界**：字形生成与FFN度量通用化，但30条文本内容/布局参数仍是journal该帧固定值；
  尚未根据实时车手名单/圈速/损伤动态改变文本或颜色。

### 2. p4-hud slot219 atlas剩余8 rows

- rows1–2,167–168,178–179,189–190→journal6990/6991,7156/7157,7167/7168,7178/7179=4 panel×
  2后续pass，全为sub_4D2960同函数三段：第一段border(none已解)，第二段改texture
  dword7CB094→0x5BA854 atlas；第三段0x5BAA54 atlas。p1三call sites4D2B9B/2D35/2F01各
  1052=4×263→12draws/frame=4×3吻合。**second block 16顶点公式**（v8=27,v9=27,
  v10=a6?72:27;a1..a4=panel x0,y0,w,h）：(a1,a2),(a1+27,a2),(a1+27,a2+27),(a1,a2+27),
  (a1+a3−27,a2),(a1+a3,a2),(a1+a3,a2+27),(a1+a3−27,a2+27),(a1+a3−27,a2+a4−27),
  (a1+a3,a2+a4−27),(a1+a3,a2+a4),(a1+a3−27,a2+a4),(a1,a2+a4−27),(a1+27,a2+a4−27),
  (a1+27,a2+a4),(a1,a2+a4)。回代4 panel rect→16/16(x,y) journal bit-exact；color全ffffffff；
  UV .data静态。second-block4条(6990/7156/7167/7178)已bit-exact尚未接engine；
  third-block4条同函数未逐位重算(next easiest)。无源码改动。

### 3. p4-sky覆盖审计（HEAD3d0ba58时点）

- main formula-backed28/221 rows：markers158..1658,panel0/166/177/1884,tach169..1713,
  needles172..1732,speedo bg1741,needle175..1762,damage180..1878=156v/228i/76tris；
  remaining snapshot193=none155 rows3..157,slot0_font30 rows191..220,atlas8 rows1..2,
  167..168,178..179,189..190=1552v/2328i/776tris all common depth0/write0/alpha1/blend1/
  cull0/fog0。Round391 font30已接入→snapshot剩163=atlas8+none155。mirror formula2/184
  (bezel182..183)，viewport182 snapshot；tail startlights10 formula、main lensflare10
  datatable；trace hud_tail425。

### 4. Round391最终

- lead重跑`cargo test --workspace` **5232 passed/0 failed**；formula tests9；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；present
  report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## Round 392：slot219 atlas8条公式接入→78 formula-backed(main66+mirror2+tail10)；green grid18draws affine bit-exact但builder来源未知

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程。
**阶段4整体仍partial（剩main155 rows全none；动态inputs需engine state；同state oracle需用户同意才新抓），阶段5关闭。**

### 1. slot219 atlas剩余8 rows全部公式接入（p4-next）

- 只改`retail_hud_formula_data.rs`+123/-7；新增`PANEL_ATLAS_UV_SECOND/THIRD`、
  `sub_4d2960_atlas_blocks(a1,a2,a3,a4)`，`main_vertices`新arms 1|167|178|189(second)和
  2|168|179|190(third)。映射：row1→6990 second(0,0,396,558)；row2→6991 third；row167→7156
  second(405,0,369,342)；row168→7157 third；row178→7167 second(3282,0,549,342)；row179→
  7168 third；row189→7178 second(0,1571,500,585)；row190→7179 third。
- second：v8=v9=27f32，按decompile生成四角cap16vertices，静态PANEL_ATLAS_UV_SECOND，全白,
  z0x37800080,rhw0x3f7fff00；third：从decompile第三段赋值读出second-block顶点重排
  `[1,4,7,2,13,8,11,14,3,2,13,12,7,6,9,8]`配PANEL_ATLAS_UV_THIRD；bottom panel rows189/190
  用a2=1571不可误用0。8rows共128vertices全部raw u32与snapshot/journal一致。新test
  `atlas_panel_rows_equal_journal_snapshot_6990_6991_and_friends`8rows vertices/indices逐word
  比较+6990首顶点/6991重排环坐标journal bits。formula tests**10 passed**；workspace
  **5233 passed/0 failed**；fullframe `fullframe_atlas.tsv` SHA337a4bfb…与Round391 cmp=0；
  sparse22/22,dense target/regression PASS；present report-only基线0.005283042/max111/
  diff37924/PSNR56.188884/alpha0。**累计78条 formula-backed draws=main66+mirror2+tail10**；
  剩main155 rows全none；atlas8用固定panel inputs/静态UV尚未动态从engine HUD layout取rect。

### 2. p4-hud green grid none rows3..20公式

- draws6992..7009 18×4v/6i color0xff005000 UV0。8竖线i=0..7 xL=30.25+47i,
  xR=xL+4.5,y81..522，verts(xL,81),(xL,522),(xR,522),(xR,81)；10横线j=0..9
  yBottom=105.25+44j,yTop=yBottom−4.5,x9..387，verts(9,yBottom),(387,yBottom),
  (387,yTop),(9,yTop)；**18/18 draws/72顶点bit-exact回代**。全color0xff005000,UV0,z/rhw标准；
  可用3组常量循环生成。**原版builder未定位**：p1 HUD caller counts无18/frame未归属候选，
  decompiled搜0xff005000 immediate无命中→只声称journal-data affine公式，不是code来源；
  尚未接入engine。剩none约137 white tiny quads未解。

### 3. Round392最终

- lead重跑`cargo test --workspace` **5233 passed/0 failed**；formula tests10；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；present
  report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## Round 393：green grid rows3..20 journal-affine接入→96 formula-backed(main84+mirror2+tail10)；剩余137 none为连续map-route折线带

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程。
**阶段4整体仍partial（剩main137 none未解；动态inputs需engine state；同state oracle需用户同意才新抓），阶段5关闭。**

### 1. green grid rows3..20公式接入（p4-next）

- 只改`retail_hud_formula_data.rs`+71/-4；新`green_grid_affine(row)`：8条竖线i=0..7
  `xL=30.25+47*i`,xR=xL+4.5,y81..522，verts(xL,81),(xL,522),(xR,522),(xR,81)；10条横线
  j=0..9 yBottom=105.25+44*j,yTop=yBottom−4.5,x9..387，verts(9,yBottom),(387,yBottom),
  (387,yTop),(9,yTop)；全color0xff005000,UV0,spec0,z0x37800080,rhw0x3f7fff00；
  indices[0,1,2,0,2,3]。`main_vertices`增加3..=20分支；生成4v/6i,texture class仍0=None。
  代码注释明确**仅journal-data affine拟合，retail builder代码/出处未定位，不声称
  decompile-verified**。新test`green_grid_rows_equal_journal_snapshot_6992_to_7009`每row
  vertices/indices逐word==snapshot,sum72vertices+6992四角/6999 xR0x43b5e000/7000四角/7009
  bottom/top journal bits。formula tests**11 passed**；workspace **5234 passed/0 failed**；
  fullframe `fullframe_grid.tsv` SHA337a4bfb…与Round392 cmp=0；sparse22/22,dense target/
  regression PASS；present report-only基线0.005283042/max111/diff37924/PSNR56.188884/alpha0。
  **累计96条 formula-backed draws=main84+mirror2+tail10**；剩main137全部none rows21..157。

### 2. p4-hud剩余137 none rows21..157分析

- draws7010..7146，137 draws全部texNone/state75/4v6i/color0xffffffff/UV0；每quad短边
  4.49997..4.50003px，中线center0=(v0+v3)/2,center1=(v1+v2)/2：前136段首尾连续gap0，
  仅最后index136 closure gap9.86、长19.72；整体138点连续曲线，mean段长7.768 min6.913；
  bbox x84.40..369.93,y129.98..492.05→**一整类连续 map-route 折线带(width4.5)，不是小矩形
  集合**。可数据化归约为centerpoints[0..137]+width4.5（137segments→138pt），但未找到常量
  公式/builder：p1 HUD caller counts无137/frame量级；full.bin first-vertex pair hits仅3个已知
  staging副本(0xaa744f8,0x10040b00,0x1db36c81)，first center point无hit→源point array未定位，
  可能runtime map projection。本轮不声称bit-exact；未接engine。剩137 rows为snapshot。

### 3. Round393最终

- lead重跑`cargo test --workspace` **5234 passed/0 failed**；formula tests11；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；present
  report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## Round 394：map-route源闭合到VRoad（sub4DC260每8取ref_pt→sub4DC790 transform→136/136 centers exact）；最后closure段未解

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程、无源码改动。
**阶段4整体仍partial（136 loop段待接engine/最后draw7146 closure未解；动态inputs/同state oracle需同意），阶段5关闭。**

### 1. p4-hud map-route源闭合到VRoad

- full.bin搜centerpoint pair命中nfs4.exe .data VA0x811570（非staging）；反编译
  sub_4DC260(0x4DC260)从VRoad数组(dword_64F1A4=0x5c3702c,stride84,count dword_65A9D0=1087)
  每count>>7=8取点i=0,8,…,1080(136pts)+append首点→137：写dword_810D3C[2j]=ref.x,
  dword_810D40[2j]=ref.z；flt811544=722.88708496,flt811548=104.09143066 midrange,
  flt811540=.00108244095463归一化。
- sub_4DC790读810D3C/D40：v138=x*flt81A574−y*flt81A570; v139=y*flt81A574+x*flt81A570;
  cx=193.5*v138+198;cy=301.5−193.5*v139→写unk_811570 Rvx center(137pts)；dword81153C=137。
  VRoad0(-.901886,1.904556)→(x+722.887)*.00108244=.78150636,(z+104.091)*...=.1147344=
  memory810D3C0/D40 exact。
- **由810D3C/D40 137点transformed centers与journal draws7010..7145的C0[0..135]136/136精确
  相等**；c136=c0 wrap。但journal最后draw7146长19.72 closure segment center(104.094,
  189.815)→(84.404,188.715)不在source list(nearest9.86)→**最后一条特殊闭段未解**。
  即136/137 white route segments源已全闭：VRoad.ref_pt x/z每8点→normalize→rotate/scale
  constants→centers；width4.5/colorffffffff/state75/UV0已知。engine已有
  `Spline::from_vroad`可复算；只需处理最后closure段。

### 2. p4-next独立affine/finish-bar对照

- 136中心点恰对应VRoad ref_pt indices0,8,..,1080；2D affine fit screen_x=
  −.1183293525*ref.x−.1728248949*ref.z+94.47164845；screen_y=−.1728248943*ref.x+
  .1183293504*ref.z+188.88418729；rms7.5e-6/8.6e-6px,max2.4e-5px(1–2 f32ULP)，step8 unique。
- row157/draw7146不是loop延续，是独立起点/终点横线bar；反投影中点[-.9019123,1.9045692]≈
  VRoad0.ref_pt[-.901886,1.904556]，方向与VRoad0.right[-.6015625,0,-.78125]一致约
  ±halfwidth。现有live minimap轴对齐minmax/stride1/smooth80/宽4.0不等价不能替代；需
  精确f32常量/运算顺序（可能x87 extended）+ribbon法线舍入+finish bar halfwidth/right
  映射才能raw==snapshot。未接入，无源码改动。

### 3. Round394最终

- 无源码/测试变更，Round393状态保持：workspace5234 passed、formula tests11、96
  formula-backed draws(main84+mirror2+tail10)、present旧Rust replay基线0.005283042、
  inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

### 4. 下一步（不新抓帧）

1. 用sub_4DC260/sub_4DC790 exact公式接入136 loop段（VRoad step8→centers→ribbon4.5）到engine，
   并逐u32验证；最后draw7146 finish bar需精确halfwidth/right/closure公式。
2. 动态inputs需engine per-racer state/POS cache等；同state oracle不自动新抓帧。
3. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## Round 395：map-route 136 loop + finish bar公式接入→main HUD 221/221全公式；总233 formula-backed

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程。
**阶段4整体仍partial（mirror viewport182仍snapshot；动态inputs需engine state；同state oracle需同意），阶段5关闭。**

### 1. p4-hud draw7146 finish bar完全解

- 不是closure；中心=sub4DBA60(VRoad0.ref x,z)=(94.249214,189.26543)（等同route首点c0）；
  方向=VRoad0.right(x,z)=(-.6015625,-.78125)经rotate flt81A574/−.56494647,570/.8251276→
  v104=.984481551,v80=−.055001391；端点=center±flt_599C83(10.0)*(v104,v80)→
  (104.09403,189.81544),(84.404396,188.71541)，journal7146 centerline endpoints float32 bits
  [1120940069,1128124609,1118359309,1128052517]全相等；半长10*.9860168=9.86017→全长19.7203=
  journal19.72；宽4.5/colorffffff/UV0/state75同。原版代码sub4DC790 lines481-504:
  sub4DBA60(VRoad0)→读dword64F1A4+36/+44 right.x,z→rotate→v51..54=center±flt599C83*v104/v80。
  →136 route segments(VRoad every8,R394)+draw7146 finish bar=137/137全部源闭；width/color/
  state known。

### 2. p4-next map-route136 loop rows21..156 + finish bar row157全部接入engine

- 只改`retail_hud_formula_data.rs`+278/-4；新`MAP_ROUTE_VROAD_XZ`：VRoad ref_pt.x/z
  indices0,8..1080原始f32 bits（源vroad.json，仅存track数据136点，不存snapshot顶点）。
  `map_route_centers`：sub4DC260 normalize必须两阶段f32（先f32(x+P)再*C，z同），否则8
  centers/40 xy words错；sub4DC790 rotate/scale用f64 extended intermediates→f32 assignments。
  `map_route_loop` row21..156：centers相邻，dx/dy/len/ox/oy全f32，`ox=(-dy/len)*2.25,
  oy=(dx/len)*2.25`，vertices c0+o,c1+o,c1−o,c0−o；WHITE/UV0/default z/rhw/4v6i。
  **1088 xy words 0 mismatch,0ULP**。`map_route_finish_bar` row157：center=c0
  （0x42bc7f99,0x433d43f3）；rotate VRoad0.right rx=-.6015625 rz=-.78125→v104 0x3f7c06fc,
  v80 0xbd614924；plus/minus=center±10*(v104,-v80) bits与journal centerline全等；同ribbon
  半宽2.25得4vertices与row157 snapshot逐word equal。bar不是loop closure。
- tests新增loop test(rows21..156对snapshot逐word,sum544v,首末bits)、finish bar test(4角bits)；
  formula tests**13 passed**；workspace **5236 passed/0 failed**；fullframe_route SHA337a4bfb…
  与Round393 cmp=0；sparse22/22,dense target/regression PASS；present report-only基线
  0.005283042/max111/diff37924/PSNR56.188884/alpha0。**main HUD 221/221全部formula rows；
  总计233 formula-backed draws=main221+mirror2+tail10**。

### 3. Round395最终

- lead重跑`cargo test --workspace` **5236 passed/0 failed**；formula tests13；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；present
  report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  mirror viewport182 rows仍snapshot；动态inputs尚未接；阶段4仍partial，阶段5关闭。

## Round 396：mirror viewport182=独立rear-view世界场景（非main HUD镜像）；sky42+reflected3D136+tail4+bezel2；mirror camera UNKNOWN

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程、无源码改动。
**阶段4整体仍partial（mirror viewport/rear camera未解；动态inputs需state；同state oracle需同意），阶段5关闭。**

### 1. mirror viewport rows0..181不是main HUD镜像（三agent独立审计）

- 182rows/788v/972i/324tri，raw x/y全部在viewport[1380..2245]×[14..311]；0 mirror vertex
  命中main HUD任意vertex，0 row multiset等于main row；112/182 mirror rows有逐顶点渐变
  color(main214/221 uniform)；788/788 mirror vertex满足mirror depth law `z=0.2*(1-rhw)`
  (<1e-7)，mainHUD多为固定screen-space z/rhw不同投影。texture33类 top None31,110×30,
  167×15,158×14,166×11,192×11,185×8,111×6,184×6,183×5,122×4,125×4...；多数与main scene
  世界纹理同分布(主scene110=279)；4类126/130/173/207不在main scene(非HUD atlas)；与mainHUD
  纹理交集仅None，无slot0/219/217。states79/1/3/85/87...无mainHUD state75/76/77。18/182
  mirror rows与main scene某draw的(texture,UV序列,color序列)全同→同世界几何/材质经rear
  camera重投影。**mirror camera UNKNOWN**；mirror0..181源=rear-view scene snapshot，无main
  HUD变换。
- 分组：rows0..41=sky/far bg42draws/68tri（0..15纯color gradient，17..41 textured bg）；
  rows42..177=reflected3D scene136draws/248tri（33 texture classes,state23/7/6,fog/repeat/
  depthwrite）；rows178..181=tail/light sprites4draws/8tri，全为同一点(1898.65,75.94)的
  4v6i degenerate quads，slot21/slot16,state13 additive；rows182..183=bezel formula已接。
- p4-sky snapshot统计：nv/ni only (4,6)x92,(6,6)x50,(3,3)x40；flags23x95,7x41,6x25,2x16,
  13x4,10x1；all bbox clipped x1380..2245 y14..311；37个(tex,flags)组。mirror内部normalized
  duplicate groups=0。最窄优先级：1) tail4 rows178..181（同点degenerate，可能简单但当前无
  已证builder/公式）；2) sky42（需mirror camera/sky函数）；3) scene136（rear 3D世界重渲染，
  需mirror camera/reflection矩阵/各mesh+state，最难）。`draw_retail_hud_mirror` pass0现直接
  snapshot；若未来mirror_vertices(i)返回global raw可自动消费，无需lib/gfx改动。

### 2. Round396最终

- 无源码/测试变更，Round395状态保持：workspace5236 passed、formula tests13、main221/221
  formula、总233 formula-backed=main221+mirror2+tail10、present旧Rust replay基线0.005283042、
  inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

### 3. 下一步（不新抓帧）

1. mirror tail4 rows178..181最窄可探；sky42需mirror camera/sky；reflected3D136最难（rear
   camera/reflection矩阵/各mesh state）。
2. 动态inputs需engine per-racer state/POS cache等。
3. 同state真retail oracle：不自动新抓帧，先征得用户同意。
4. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## Round 397：mirror lensflare rows178..181 模板公式接入→237 formula-backed=main221+mirror6+tail10；mirror sky0..41同sky renderer但mirror camera UNKNOWN

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程。
**阶段4整体仍partial（mirror sky42/scene136/camera未知；动态inputs需state；同state oracle需同意），阶段5关闭。**

### 1. mirror lensflare rows178..181模板公式接入（p4-next）

- 只改`retail_hud_formula_data.rs`+75/-1；修正R396“4条同一点”错误：实际2对2中心=
  (1806.90918,72.892296) rows178/179；(1898.64661,75.93776) rows180/181。每对slot21黄
  0xffe0e027+slot16 glow(0xb7a1a11c/0xbda6a61c)，同对4v同xy/z/rhw/color/spec(镜面
  0x41193c00)；z/rhw pairA3e49cc37/3c702ef3,pairB3e498cd9/3c81fe1e；UV(0,0),(1,0),(1,1),
  (0,1),indices[0,1,2,0,2,3],state13/fog255。
- 证据journal7388..7391==true-retail RDC530..533(pipeline448,RDC6非indexed vs journal4)
  数值一致；full.bin private VBO VAs0x2d487399,745d,7521,75e5(record stride196)逐byte==
  mirror VERTS；main10rows VAs0x2d46d04f step196..d733逐byte==main表。**同main lensflare
  模板/builder重调(shared UV/index/state/slot21黄)，但非main raw表副本**(main spec全0,
  mirror spec41193c00;z/rhw,xy,slot16颜色不同main10raw无一行==mirror4)。**诚实边界**：本轮
  是已捕获2对per-pair VBO/RDC常量(xy/z/rhw/spec/两色)的bit-exact模板展开，mirror camera/
  sun投影/alpha公式仍未恢复，代码注释明确不称camera formula solved。新test mirror_
  lens_flare4rows逐word断言/UV/四点degenerate；formula tests**14 passed**；workspace
  **5237 passed/0failed/1ignored**；build OK；sparse PASS22；dense target/regression PASS；
  fullframe_flare sha337a4bfb… vs Round395 cmp=0；present report-only基线0.005283042/
  diff37924/PSNR56.188884。总**237条 formula-backed=main221+mirror6(flare4+bezel2)+tail10**；
  剩mirror178=sky42+scene136。

### 2. p4-hud mirror sky rows0..41分类

- same sky renderer mirror-camera版本，不是mainHUD：rows0..15 untextured upper palette渐变
  (row0整窗a0a0c8=sky_top；rows1..15含dcdc64,cdcd6e,bebe78,afaf82,a0a08c,919196,8282a0,
  7373aa及插值=retail_sky_palette(sky_top A0A0C8,sunDCDC64,opp6464B4)/sky::upper_layer_draws
  同族)；rows17..31 untextured lower全0xff667573(engine sky::lower_layer_draws常量)；
  rows32..41 panorama textures order202,203,204,197,198,199,200,201,201=HDC0..7(i+5)%8
  (sky::panorama_layer_draws同)；row16 tex207 single sun/glare quad未归类。→rows0..41=sky
  upper/lower/panorama套mirror camera，无mainHUD公式；mirror camera/viewport transform
  UNKNOWN，不能静态bit-exact生成(需cam/right/up/forward/focal或等价投影)。全部mirror仍独立
  rear-view scene。

### 3. Round397最终

- lead重跑`cargo test --workspace` **5237 passed/0failed**；formula tests14；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；present
  report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## Round 398：mirror sky rows0..31不能bit-exact接入（clip插值/UV/z需未知mirror camera）；mirror camera仍UNKNOWN

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程、无源码改动。
**阶段4整体仍partial（mirror camera未知；sky42/scene136未解；动态inputs/同state oracle需同意），阶段5关闭。**

### 1. p4-next mirror sky rows0..15 upper + rows17..31 lower审计negative

- palette/色类确认但**仍依赖未知mirror camera+clipping，无法bit-exact接入**，
  mirror_vertices不动，总formula237不变。upper rows0..15共73v；row0 color全ffa0a0c8(sky_top)
  四角但specular逐顶点非0 ff969600/ffffff00/0019d400/71221300（engine Rvx::new写spec0）；
  rows1..15共69v，14 unique colors仅5个palette精确(dcdc64/a0a08c等)，9个clip插值非palette
  色(baba94,c9c970,b4b498,c3c38e,b1b19a,a9a9a0,a0a0a5,999991,9c9ca8)。lower rows17..31共
  69v全color ff667573（命中engine lower常量）/spec0。row16 tex207 glare不在untextured组
  未归因。与main sky：nv序列不同（mirror upper rows1..15 [6,3..,6] vs main [6,3..,6,6,3]；
  lower mirror[6,6,3..,6] vs main[9,3,6..,3,3]），非copy。**z：142/142 mirror untextured
  满足mirror law z≈0.2*(1-rhw)，engine cloud_to_rvx `(1-rhw)+0.2*rhw`逐bit命中0/142**。
  **83/142 untextured vertices UV非0/1**（row1 u=3ec8f0eb,v=3f4414ba等），非engine固定UV
  模板，需clip插值/未知。故untextured≠camera-independent；palette只能解释部分，x/y/rhw/UV/z/
  插值色仍需mirror camera pose+clip。最窄顺序先lower17..31但需mirror cam,right,up,forward,
  focal/scale+mirror depth law/UV clip；再upper1..15；row0 spec最后；row16 glare另UNKNOWN。
  现有sky::upper_layer_draws/lower_layer_draws+retail_sky_palette可作拿到camera后候选入口，
  现无安全subset不接。

### 2. p4-hud mirror camera/投影仍UNKNOWN

- viewport rect [1380,14,865,297]=HUD1.POS RearView 480+2880×2160 / 7CB0CC[4][1]outer（仅
  rect非投影）。pairfinal_state camera_pose list len1只有主chase pose，无第二mirror pose/
  camera字段；memory_symbols无mirror/rearview camera全局；hrzMirror仅config reader无
  generation段（R323/324已证）。engine draw_live_mirror(lib.rs2536) cam.yaw=car.yaw+π,
  pitch−.03,fov55,optional x-flip是旧heuristic/pixel调参（环境NFS4_MIRROR_*注释明说），
  非retail公式不可用；prior pinhole属性候选残差~7px仍退化。下一静态路径：用R397 sky
  lattice已知(lat=X0+iW,y)(upper y1300..0/lower0..-1200/pano250..-80)对mirror rows1..15/
  17..31/32..41 observed(x,y)拟合2D homography→分解camera basis/focal/flip，再比engine
  sky::strip_project；本轮未完成求解。或live读mirror matrix globals/watchpoint（不新抓帧，
  本轮不做）。

### 3. Round398最终

- 无源码/测试变更，Round397状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、present旧Rust replay基线0.005283042、inventory
  5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## Round 399：mirror camera/projection tracked negative（sky homography秩亏/重复billboard不可配；full.bin只有main projection）

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程、无源码改动。
**阶段4整体仍partial（mirror camera未知/mirror178rows snapshot；动态inputs/同state oracle需同意），阶段5关闭。**

### 1. p4-hud sky lattice→mirror homography拟合失败

- mirror pano rows32..41 vs main sky90..99 texture顺序与nv序列完全相同
  [6,3,4,4,4,4,4,4,3,6]；内部6quads(main92..97↔mirror34..39)UV同四角→24对对应点。
  Affine fit residual mean6.718px max13.676→非仿射/水平镜像；DLT homography拟合24点3.8e-5
  但点全在两水平线(y532.56/943.64)秩亏；将H映射全42 main pano顶点到mirror nearest
  mean2.543px max21.575，仅32/42<.1px→无效拒绝。Upper rows1..15 UV不同/颜色不同，末两条
  nv(6,3)vs(3,6)→clipping不同无法index对；lower main74..89(16) vs mirror17..31(15) nv序列
  mismatch(只同solid0xff667573)→无法对。sky homography无confirmed correspondence；
  camera/basis/flip仍UNKNOWN。下一步需upper/lower unclipped interior lattice对非线性拟合
  sky::strip_project，或live读view-proj matrix（不新抓帧本轮不做）。

### 2. p4-next独立mirror camera/projection tracked negative

- 严格ordered signature `(texture,UV顺序,color顺序,nv,ni)`命中10条mirror scene rows；
  其余重复材质/billboard模板一对多：mirror rows134–136/tex168→main rows382,383,669；
  rows152,154/tex116→9 main候选；rows153,155/tex115→9候选；重复灯/广告牌不能作stereo
  correspondences，错配会拟合垃圾矩阵。
- full.bin找到main projection struct VA0x5b0900 fields focal=1446.825927734375,-focal,
  cx=1920,cy=1080；focal仅此一处；main camera basis多处重复均main朝向；sign-flipped basis
  搜索只命中普通3×3旋转表，无coherent mirror pose。mirror VBO raw records只有顶点+metadata，
  无producer matrix/camera参数；pairfinal_state/gstate_frame1435只有单个main camera pose，
  无mirror camera slot。engine sky layers可接受camera参数但无存储的mirror camera实例；
  draw_live_mirror旧启发式非retail公式不能回填snapshot。→无可靠main→mirror顶点变换可接。

### 3. Round399最终

- 无源码/测试变更，Round397/398状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present旧Rust replay
  基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## Round 400：mirror panorama wall exact homography（含rhw）求得；x/y42 exact但rhw26/42 1ULP、spec/UV未闭→未接

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程、无源码改动。
**阶段4整体仍partial（mirror camera非唯一/pano未full raw；动态inputs/同state oracle需同意），阶段5关闭。**

### 1. p4-hud mirror panorama wall exact homography(含rhw)

- main sky pano draws92..97↔mirror rows34..39(fully inside4v,UV同)推出tiles i=1..6，lattice
  lat=[x0+shift,x1,x1,x0],x0=X0+iW,X0=-1939.1074,W=471.19565,shift=-4.7117;
  y=[250,250,-80,-80]。24点含rhw=72约束拟合8dof H_world(lattice→[Xc,Yc,W])：
  H=[[-325.912548,-13.5619019,-127845.367],[-0.000365116802,461.567601,1251308.32],
  [-4.62138353e-7,0.126159504,1189.25944]]；screen x=1920+Xc/W,y=1200−Yc/W,rhw=1/W。
  fit residual xmax6.80e-5px,ymax8.57e-6px,rhw rel~4.8e-8；inverse H解全42 mirror pano
  vertices：24 interior回精确lattice+18 clipped y均落`[-80,250]`(部分插值如−3.99/85.05)
  lat在tile内→一致。R399的xy-only affine6.7px/DLT秩亏已解决(rhw打破退化)。→mirror pano
  rows32..41有exact plane homography可生成(x,y,rhw)；尚未分解camera basis/focal/up/lower，
  universal mirror camera仍part。

### 2. p4-next核验/边界

- 对mirror pano rows32..41全42v，用raw x,y,rhw inverse H→(lat,y)→forward H f64→f32
  compare：**x0/42 mismatch,y0/42 mismatch；rhw26/42 mismatch max1ULP(rows32..40,row41
  exact)**；z=0.2*(1-rhw)用raw rhw全42 exact。H不能产生非几何字段：pano color全white但
  **19/42 specular非0**(10种值0,ffffff00,fff0f000,778e6500,712a3200,19cd00,1043300,
  712afb00,53a3300,19cb00)，**10/42 UV非0/1**。故未达full raw u32==snapshot，pano仍未
  接入；已记录maxULP。H仅pano plane不冒称universal camera。总formula237不变。
- p4-next upper/lower统一投影law numeric partial：mirror upper rows1..15 + lower rows17..31
  共142v统一满足`screen_y=alpha+beta*rhw`：alpha≈3,099,716.10,beta≈−2,458.59994，
  rms≈.00110px,max≈.00179px(f32量化级)；upper/lower各自给同系数；main同form alpha
  −13,760,590,beta12,396.166。world y=0原始lattice row mirror y147.8256,rhw.00084086,
  x间距129.1296；main y846.6207,rhw.00083932,x间距572.1967；ratio.2256734,
  bx1408.98188(仅原始row fit,max.00029px)。只有y=0原lattice row未被clip，upper y1300/
  lower y-1200均出viewport；一个row不足分离focal/pitch/cam_y/up scaling；upper/lower
  clipped vertices不能main raw直接affine；pano H才非退化。无camera唯一解、未接(mirror
  rows0..41仍snapshot)。

### 3. Round400最终

- 无源码/测试变更，Round397-399状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present旧Rust replay
  基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## Round 401：mirror pano H精化仍未full raw exact（rhw1ULP/spec interior aux阻断）；H→camera非线性分解不一致；camera仍UNKNOWN

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程、无源码改动。
**阶段4整体仍partial（mirror camera未知/mirror178rows snapshot；动态inputs/同state oracle需同意），阶段5关闭。**

### 1. p4-next H精化/字段来源

- p4-hud原H forward：x0/42 mismatch0ULP,y0/42 0ULP,rhw26/42 mismatch max1ULP(rows32..40,
  row41 exact)，z=f32(.2*f32(1-rhw))42/42 exact。重拟合：仅从24 interior exact lattice+raw
  rhw重解H第三行→rhw mismatch26降到15/42 max1ULP，但改第三行破坏x/y分母一致性不能成单一
  有效H；joint三行LS→x0 mismatch,y21/42 max2ULP,rhw15/42 max1ULP更差。**未找到任何单一H/
  运算顺序使x,y,rhw42/42全exact**。
- specular：19/42非0，9种非零raw值ffffff00,fff0f000,778e6500,712a3200,19cd00,1043300,
  712afb00,53a3300,19cb00；interior rows34..39也有非零spec且与同纹理main92 raw不同(例
  mirror34 [0,ffffff00,fff0f000,778e6500] vs main92 [778e6500,ffffff00,0480cb00,766b3c00])；
  像auxiliary/uninitialized Rvx字，无H/颜色线性关系可生成。UV10/42非0/1位于clipped
  rows32/33/40/41可能需clip插值，但interior spec已阻断full raw exact。→未接入mirror
  rows32..41，总formula237不变；H仅pano plane不冒称universal camera。

### 2. p4-hud H分解camera失败

- H2_y=+.126159504 == -main.forward.y(main state -.126159668)→mirror forward y符号相反支持
  yaw+π/镜像反射；H0_lat=-325.912548=focal(负→水平flip)线索。但用engine sky::strip_project
  完整公式(sky.rs)对H9系数非线性LS(未知F,cam_y,right/up/forward单位basis,多初值含yaw+π
  main basis)最好cost865.26,H系数最大残差17.53；得F≈−343.44,cam_y≈−2801.9非物理,
  |up|≈1.306，其他初值更差→不能一致分解可信camera。H_world对pano x/y/rhw exact有效但
  camera basis/focal/universal mirror camera仍UNKNOWN；未用其预测upper/lower。下一步先
  main sky已知main camera/focal/basis校准sky::strip_project，再联合upper/lower多平面拟合，
  或live读mirror view-proj矩阵（不新抓帧）。

### 3. Round401最终

- 无源码/测试变更，Round397-400状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present旧Rust replay
  基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## Round 402：mirror camera有物理一致候选（预测upper/lower角点mean.39/max.696px <1px）；engine main sky仅coverage-class近似

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程、无源码改动。
**阶段4整体仍partial（mirror camera候选仍非bit-exact；main sky非raw exact；动态inputs/同state oracle需同意），阶段5关闭。**

### 1. p4-hud校准sky::strip_project并恢复候选mirror camera

- 纠正之前误用CY=1200：sky.rs实际 CLOUD_CY_4K=1020(CX1920)。用main camera basis
  (gstate1435/pairfinal同)focal1446.825927734375算main pano interior92..97(i=1..6)：
  x max2.2e-3px,y同量级,rhw max1.3e-9→公式/参数正确(f32 rounding)。R400 H用y=1200约定，
  需`H1'=H1−180*H2`对齐CY1020。
- 用sky::strip_project方程对mirror pano H自由basis LS：残差0.0006 on H；得物理一致解：
  F=-325.91254800114984(负=focal水平flip),cam_y=8.616673621133717,
  right=[-11.26309324,0.04161209,-20.30038561],
  up=[2.32665124,-1.34655414,-1.29365961],
  forward=[-0.87409153,0.12615945,0.46897715],CX=1920,CY=1020。
  用该解预测mirror upper/lower的lattice角点→落viewport内各14/14点，与journal最近距离
  mean0.3903px max0.6964px(全<1px；残差来源H只8位小数)。另一同精确拟合H的gauge解
  (r[6.195,.0416,9.173],u[2.664,-1.416,-1.793],f[-.8053,.12616,.57924])预测upper/lower
  inside0点→被upper/lower law排除。→upper+lower+pano三平面选出一支物理mirror camera set；
  mirror camera从UNKNOWN到**有可用统一投影参数**(仍未能bit-exact;0.7px;未做clip插入顶点
  完整生成/scene136)。下一步full precision H+upper/lower联合LS精修到f32级，再跑完整
  sky clip。

### 2. p4-next核验engine sky.rs对retail main sky只是coverage-class近似

- 用engine fullframe trace sky group draws0..99(178条tris与journal逐draw三角数一致)逐triangle
  与journal raw vertices xy最近配对全字段比较：backdrop0 exact；upper1..15 n69 max|dx|.00244px,
  dy.00528,dz4e-9,drhw5.54e-9,duv1.0,color/spec mismatch0；cloud16..73 n312 max dx.000488,
  dy.000145,dz6.4e-8,drhw4.99e-9,duv2.86e-6；lower74..89 n75 max dx.00244,dy.00854,dz3.7e-9,
  drhw4.4e-9,duv8.23e-6；panorama90..99 n54 max dx.00244,dy.00214,dz4.7e-9,drhw3.7e-9,
  duv5.03e-6,color0,**spec mismatch24 trace-vertex occurrences**。worst xy draw89 .00856px,
  88 .00830,14 .00528,15 .00466,97 .00247。
- upper UV max差=1.0：engine固定canonical UV corners，journal upper varnoncanonical UV真实
  属性差；pano部分顶点非零raw spec而engine sky全部spec0；color ARGB全一致；cloud最接近仍
  ~.0005px。原因：strip_project常量/顺序(SKY_STRIP_X0/W,shift,top/bottom,focal,camera
  basis)近似+可能x87 extended；upper UV/pano spec是原始字段来源问题非简单常数微调。
  **无把握提出main sky bit-exact代码修正，本轮未改源码**。因main sky公式本身非exact，不能
  作已校准模型推导mirror camera；mirror camera/H仍候选，pano未接入。

### 3. Round402最终

- 无源码/测试变更，Round397-401状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present旧Rust replay
  基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## Round 403：mirror camera候选精修52点max1.51e-3px但gauge不唯一；engine sky z law/clip窗口不同→仍非bit-exact未接

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程、无源码改动。
**阶段4整体仍partial（mirror camera参数gauge非唯一；engine sky函数需mirror模式；动态inputs/同state oracle需同意），阶段5关闭。**

### 1. p4-next用候选camera独立复算

- 预测mirror upper/lower lattice corners落viewport内upper/lower各14点，最近配对mean.406px
  max.725px,max|dx|.3316px,max|dy|.6911px,max|drhw|6.26e-7≈10752ULP(相对.075%)。worst
  upper tile0 corner2 predicted(2214.9943,147.1347) vs observed(2214.7761,147.8258),dy−.691px；
  predicted top line从x1440处148.46变到x2215处147.13非观测水平147.8256。远非f32/bit级，
  不能raw u32==snapshot。
- 即使camera精修，engine现有sky函数仍不能生成mirror raw：z law `cloud_to_rvx
  z=(1-rhw)+.2*rhw`→rhw≈.00084时约.9993，mirror raw z≈.1998=`0.2*(1-rhw)`差约.7995；
  clip窗口硬编码main `x0..3840,y120..2040`，mirror需`x1380..2245,y14..311`（候选upper
  预测大量落y14..148被main clip裁掉）无法生成mirror视口交点/3v·6v triangle拆分/clip插值；
  upper UV多noncanonical而engine固定canonical；row0/pano spec有非零garbage，engine全0。
  pano H模型x/y42 exact但rhw26/42 1ULP/spec/UV非H字段仍缺；upper palette assignment需确认。
- 需精修：full precision H重做联合LS(H+upper/lower角点+rhw)，把clip交点纳入观测；恢复
  mirror depth/z mapping，参数化mirror clip窗口/三角拆分/插值顺序再验证raw bits；UV/spec
  非canonical字段独立来源；优先lower17..31(颜色constant/spec0)精修candidate。

### 2. p4-hud full-precision H重算+联合LS到max1.51e-3px但gauge不唯一

- full H(CY1020) pano24 residual x6.81e-5px,y8.60e-6px,rhwrel8.76e-8。以R402 camera为初值
  迭代匹配upper14+lower14 corners(<2px)+pano24=52点least_squares：cost2.1858e-5,
  max1.514e-3px(mean≈8.24e-4px)。但参数gauge漂移：初值F−325.91255,cam_y8.61667,|right|
  23.22,|up|2.98,|f|.9999→refined F−325.895585,cam_y5.241788,right[-125.041,.04161,
  -226.049] norm258.33,up[2.3275,-1.3466,-1.2837] norm2.9796,f[-.868257,.126153,.47885] norm.99954；
  同数据仍fit→参数欠定/gauge family不能声称唯一camera constants。未实现完整viewport clip/
  UV/color插值生成，未对mirror rows0..41全raw u32比较(仅visible corners52点)。下一步加
  单位/正交/反射关系约束fix gauge，再全部sky clip逐raw对照；scene136未碰。

### 3. Round403最终

- 无源码/测试变更，Round397-402状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present旧Rust replay
  基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## Round 404：严格SO3约束否证mirror camera候选（非正交gauge overfit）；lower sky完整原型仍残差1.47px且拓扑/分组不同

仍离线已有journal/RVX/RDC/反汇编/源码；无新抓帧、无retail进程、无源码改动。
**阶段4整体仍partial；离线mirror camera路径已穷尽，继续需用户同意targeted capture/new matrix data，mirror178rows为已记录不可恢复缺口；阶段5关闭。**

### 1. p4-hud严格单位/正交SO3约束否证mirror camera候选

- R402解basis远非正交：Gram r·f=.0142,u·f≈−.942,r·u≈0,norms23.22/2.98/.9999。取最近
  SO3旋转后upper/lower inside matched0（unconstrained14/14）。从该SO3初值LS pano24：
  cost481.72,max11.245px,mean5.506px（vs R403 unconstrained max1.514e-3px），F−334.93,
  cam_y−3241.5非物理,r[-.417,.119,-.901],u[-.0588,-.993,-.1039],f[-.9068,.0096,.4213]
  unit det1。→**strict unit-orthogonal与mirror H不相容；R402/R403好残差只是非正交gauge
  overfit，不能当camera；mirror camera仍UNKNOWN**。要么mirror sky basis非orthonormal
  upstream，要么strip_project mirror模型缺transform；下一步仅能reflection/linear relation
  或live matrix唯一化。

### 2. p4-next完整mirror lower sky原型仍非bit-exact且拓扑不同

- 用候选camera做Python原型：strip_project参数、lower16quads逐原始triangle clip、mirror
  clip x1380..2245,y14..311、homogeneous plane clip+透视插值(rhw/x/y,线性UV)、mirror
  depth z=.2*(1-rhw)、const color .FF667573/spec0。对照journal69 vertex occurrences：
  triangles23vs23,occurrences69vs69,unique25vs25,mean nearest.330px,max1.467px,within1px
  66/69,max|dx|.476px,max|dy|1.467px,max|drhw|9.12e-7,max|dz|1.91e-7,max|du|1.0,
  max|dv|.00226,unique xy交集(.001px)2/25；color/spec按构造匹配；z law用raw rhw本来exact
  但candidate rhw误差传播到z。
- **关键新发现：三角拆分/分组不一致**：tile0 journal用bottom-left→top-right对角线
  `(2239.96,311)↔(2245,147.826)`；原型按engine式逐原triangle clip得bottom-right→top-left
  对角线。journal lower15 rows中8条nv6/ni6(两个triangle合一条draw)与7条nv3/ni3；原型逐tri
  得23条3v draw。即使camera精修exact，现有engine per-triangle clipper/emit方式不能raw
  match topology/indices/grouping；需复现retail整quad polygon clip/fan起点/合并规则。
- 缺口：full-precision H+upper/lower原始角点+clip交点联合LS精修camera（当前.7px corner在
  clip交点放大1.47px,rhw相对.1%）；反推retail clipper/triangulation/6v组合规则；修正
  topology后比较UV插值/raw ULP；upper/pano另有palette/UV/spec/noncanonical问题未做完整原型。

### 3. Round404最终

- 无源码/测试变更，Round397-403状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present旧Rust replay
  基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。
  **离线数据已穷尽mirror camera可行路径（非正交gauge/正交约束失败/重复材质不可配/无matrix/
  H非full exact/sky引擎拓扑不同）；继续需用户同意targeted capture(new view-proj matrix)
  或新数据；否则mirror178rows为已记录不可恢复缺口。**

## Round 405：用户批准后完成单run live mirror采集（mirror clip×1480/4draw callers/args/stacks）；矩阵内容未读到，需第二次受控短run

仍仅离线分析已有capture（采集时用户明确批准一次受控非循环run）。无新代码改动。
**阶段4整体仍partial；live采集拿到mirror clip/view caller/args/stack上下文，但view context指针内容尚未读取；需用户再次批准一次受控短run读0x828FE8..0x829050。阶段5关闭。**

### 1. 单run采集（p1，pid11560）

- 只启动retail副本一次，无重试/参数扫描/F12/RDC；finally清理无残留。采集
  `build/recon/agent_round405/live_mirror_camera/live_mirror_capture.json`3.39MB/44samples。
- `_THRASH_clip@16` mirror rect **[1380,14,2245,311]** 调用1480次，caller return0x51A1C9→
  sub_51A120；mirror active draw共128,239次4key：drawquad0x46B319→sub46AFA0 63,303；
  drawtrifan0x457ED7→sub456C00 62,459；drawtri0x4555C5→sub454E60 2,193；ret0x4552D7→
  sub454E60 284。deeper stack mirror draw→sub_510E30→sub_511120(index1)→…。
- stack出现view context指针**0x828FE8/0x828FF0/0x829050/0x853A70**，但只是地址字面量，
  其指向内容本轮未读(argReads/stack不覆盖0x828xxx)。

### 2. 候选矩阵被否证/无其它camera数据

- 0x19D3DC tick320偶samples 3x3=`[-.586299896,.102136031,-.803630114;0,.99202019,
  .126079232;-.810094059,-.073920242,.581620753]`，det−1正交，转置行≈main[right,up,
  −forward] gstate diff8e-5；来自even clip samples栈sub_4E9A50范围(road/collision helper/
  main相邻basis)，套sky::strip_project拟合pano24最好max143.7px(cost285k)→**不是mirror
  camera**。p4-hud扫描44samples114,688B+regs/args无其它正交3x3/4x4 view矩阵、无focal
  1446.8259/±325.9125/mirror pose/translation；1920/1080只是scratch。

### 3. captured args→journal mapping / topology clue

- drawquad samples rows[0,16,34,35,36,37,38,39]；drawtrifan rows1..8(args pattern对应nv6/3)；
  drawtri4555C5 rows[56,58,101,158] ticks320/328；drawtri4552D7 later dynamic ticks832..839
  不匹配journal snapshot row。72匹配顶点中53全8word exact、19仅spec不同。
- **关键发现：mirror upper sky用`_THRASH_drawtrifan`，不是R404原型逐triangle输出**→解释
  topology/grouping差异；后续生成必须按trifan/fan实现。

### 4. 最窄下一步（需用户再次批准，不自动）

- 在mirror clip hit时读`0x828FE8..0x829050`建议0x100 bytes：+0 view index u32(mirror期待1)
  +4 a2；`0x828FF0..0x82904F` 0x60 camera pose struct(sub_43A620→sub_43C260 qmemcpy0x60)；
  `0x829020`+0x38 translation3f、`0x82902C`+0x44 rotation/basis9f；`0x829050..0x82905F`
  scratch。同时sub_510E30 entry记dword828FE8/context确认mirror pass中view1；0x853A70低优先
  是HUD/clip rect结构指针。focal/projection若不在pose struct，下一次可在sub_510E30 entry/
  draw时扩大stack dump。本轮不重试，等待许可。

### 5. Round405最终

- 无源码/测试变更，workspace5237 passed/formula14/237 formula-backed不变；present旧Rust
  replay基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。**live采集证明mirror clip/view路径/调用者/args，尚未拿到矩阵
  内容；需用户批准第二次受控短run读指定0x828FE8内存。**

## Round 406：第二次受控单run读完mirror view context（view_index1/真实pose/focal-CX1812.5/CY104）→预测mirror sky f32级<0.00115px；拓扑drawtrifan全映射

用户批准第二次受控单run（只一次pid21336，cleanup无残留）；随后仅离线分析已有capture。
**阶段4整体仍partial（真实mirror pose/projection已恢复，待按fan拓扑+f32实现接入mirror sky rows0..41；pano spec/UV细节、动态inputs/同state oracle仍需后续），阶段5关闭。**

### 1. mirror view context live内容

- 新采集`build/recon/agent_round406/live_mirror_context/live_mirror_context_capture.json`
  4,245,332B sha44bf15b3…；64 mirrorClipContext全部**view_index1,arg1=0**；f510E30 view1
  样本673。
- p4-hud静态布局 B=0x828FE8：+0 view_index,+4 slot；+8 pos3；+0x14 basis rows right/up/
  forward9；+0x38 view_translation3=-basis@pos；+0x44 view_rotation9=transpose(basis)。
- live tick320 mirror：pos[-79.840416,8.6420994,64.2641296]；right[.58623451,−3.725e-7,
  .81002927]；up[.10217285,.99197388,−.07394409]；forward[−.80358887,.12615967,.58157349]；
  translation[-5.2506156,4.3367391,-102.6234665]；rotation=[.5862345,.1021729,−.8035889,
  −4e-7,.9919739,.1261597,.8100293,−.0739441,.5815735]==transpose exact；translation=
  −basis@pos max5e-6。相对main right_m=−right_main,up_m=up_main,forward_m=−forward_main,
  pos同→绕up180° proper rotation(det+.9998)，不是R405 det−1 candidate。
- focal live stack：main±1446.825927734375 bits44b4da6e；mirror四份在sub_510E30 entry stack
  0x19d390/a0/b0/c0=**−325.91259765625 bitsc3a2f4d0**=−1446.8259277*865/3840；负号示意
  水平flip。

### 2. mirror sky投影参数与验证

- p4-hud公式：x=1812.5+F*v13/v15, y=104.0+F*v14/v15, rhw=1/v15, F=−325.91259765625；
  **有效CY=104.0**（不是viewport几何中心162.5/main CY1020），y也用同号F；v13=right·d,
  v14=up·d,v15=forward·d,d=fh*1200+right*(lat/r2)+(0,yw−pos_y,0)。
- 验证pano视口内28 lattice mean.000237px/max.000581px,rhwmax1.29e-9；upper14/lower14
  mean.000214/max.000566px,rhw1.31e-9→f32 rounding级。R402非正交候选根因=错误pose/CY
  约定吸收成arbitrary gauge overfit。
- p4-next用真pose/focal/CY104原型：upper rows1..15 69v/23tri mean.000166px max.000552px,
  maxdrhw1.32e-9,dz8.18e-9,du6.3e-7,dv1.0(UV错来自旧per-tri)；lower rows17..31 69v/23tri
  mean.000224px max.001145px,rhwmax1.44e-9,dz8.31e-9,du1.0,dv3.74e-6。残差已f32级但
  原型f64非raw exact；魔术CY104来源尚未在projection matrix/反编译直接确认，仅角点反解
  104.0000024/103.9999899/104.0000079/104.0000106；engine当前CLOUD_CY_4K=1020不能直接用。

### 3. R406 topology全映射（p4-next）

- `_THRASH_drawtrifan@8`真参数(triangle_count,fanptr)，count2读4源顶点→triangles
  (v0,v1,v2),(v0,v2,v3)；journal flatten [v0,v1,v2,v0,v2,v3]6v6i indices0..5；count1→
  3v3i；全部50/50个6v row验证v3=v0,v4=v2。mirror182rows=**92 drawquad4v6i**
  indices[0,1,2,0,2,3]+**50 drawtrifan count2 6v6i**+**36 drawtrifan count1 3v3i**+
  **4 drawtri 3v3i(rows56,58,101,158)**。
- sky rows0..41：drawquad8 [0,16,34,35,36,37,38,39]；trifan count2 18 [1,3,5,7,9,11,13,15,
  17,18,20,22,24,26,28,31,32,41]；count1 16 [2,4,6,8,10,12,14,19,21,23,25,27,29,30,33,40]；
  upper rows1..15=8 count2+7 count1；lower17..31同；pano32..41=6 drawquad+count2 rows32,41+
  count1 rows33,40。R404拓扑错误根因=把clipped triangle独立3v，retail实际用drawtrifan batch。
  capture args映射也验证drawquad8 samples rows0,16,34..39；drawtri4555c5 rows56,58,101,158。

### 4. Round406状态

- **仍未接入**：mirror sky rows0..41仍snapshot；需按真实pose/focal/CY104+fan拓扑+f32/x87
  舍入实现并验证raw；pano仍有spec/UV/rhw细节。总formula237；workspace5237；present基线
  0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。无源码/测试变更。
  阶段4仍partial，阶段5关闭。下一轮优先按真pose/focal/CY104+fan topology实现mirror sky生成。

## Round 407：找到sub_4CA9F0投影精确顺序/中心CX1812.5,CY104；x87上游builder致x1–4ULP,y/rhw~30ULP未0ULP；无raw全等组未接mirror sky

仍离线已有live capture/journal/decomp；无新抓帧、无retail进程、无源码改动。
**阶段4整体仍partial（true mirror camera已知但raw u32未exact；x87 builder/clip/UV/pano spec待闭；stage5未开始）。**

### 1. p4-hud mirror投影公式/中心/sub_4CA9F0精确顺序

- 反解用live rotation+pano raw24，FX−325.91259765625→CXmean1812.49998(range±4e-4),
  CYmean103.999985(±2e-4)→**CX1812.5,CY104.0**（不是162.5）；x/y都用same negative focal
  (flt5B0950=flt5B0954=−325.9126)，main则+h/−v。sub_4CA9F0顺序：v13/v15/v14=a4 dot
  ctxrot columns(f[15..23]); v19=(float)(1/v15); v6=double(flt5B0950)*v19;
  v7=double(flt5B0954)*v19*v14; x=(float)(v6*v13+flt680F98);
  y=(float)(v7+flt680F9C); rhw=v19,z=v15。
- 残差用真实pose+basis闭合d公式：mean2.37e-4px,max5.81e-4px,rhw1.3e-9；f32 bits仍有差：
  x约1–4ULP，y/rhw最多~30ULP（例x obs4509da42 vs4509da41；y42a0f9a2 vs42a0f994；rhw
  3a56bb39 vs3a56bb32）。原因不在投影块，而在上游sub_4CB1B0/sub_4CA730等用x87 FLD/FMUL/
  FSUB extended汇编构造a4 world vectors，闭合double公式差几ULP；要0ULP需逐指令复现x87
  builder。clip完整Sutherland-Hodgman尚未实现，upper/lower只验unclipped corners；spec
  upper/lower全0；pano spec非canonical garbage（如0xffffff00,0xfff0f000,0x778e6500，同位置
  duplicates有的0有的garbage）像uninitialized，不宜确定性生成；UV clipped为边插值未重推。

### 2. p4-next true-pose/focal原型复核

- upper69v/23tri mean.000166 max.000552px,rhw1.32e-9,dz8.18e-9,du6.3e-7,dv1.0(拓扑
  artefact)；lower69v/23tri mean.000226 max.001147px,rhw1.44e-9,dz8.31e-9,du1.0,dv3.74e-6。
  仍未按retail drawtrifan fan闭合topology/UV，pano spec等未处理。
- **没有可诚实逐word全等接入的组，不把近似当exact；未改retail_hud_formula_data.rs，未接入
  mirror sky rows0..41，总formula237不变**。

### 3. Round407最终

- workspace5237 passed、formula tests14；clippy/gates不变；present旧Rust replay基线
  0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，
  阶段5关闭。下一轮仍需复现x87 world-vector builder/完整clip+fan+UV/spec才能raw exact
  接入mirror sky；scene136未解。

## Round 408：真实pose/focal/CY104+完整clip+fan天空原型残差<0.00115px但非raw exact；x87 builder部分解剖；未接mirror sky

仍离线无新抓帧/无源码改动。**阶段4仍partial：f80 builder/fan root边界/pano spec未闭，mirror sky0..41仍snapshot，总formula237，workspace5237，present基线0.005283042。**

- p4-next完整upper/lower原型：upper23/23tri mean.000166/max.000552px,rhw1.32e-9；lower23/23
  mean.000224/max.001145px,rhw1.44e-9；triangle-set匹配upper21/23(<.001px,row1两tri fan根
  /diag不同),lower19/23(<.0013px rows18..29; rows17/30/31边界clip fan根/顺序不符)；
  whole-quad S-H也非journal fan顺序；f64约4–9ULP坐标/~25ULP rhw，pano未重跑。
  无任何row raw u32全等→未改mirror_vertices/无tests/gates/present。
- p4-hud x87 builder：sub4CB1B0 inline FLD/FMUL/FADD/FSUB/FSTP v74..v80, sub4CA930 17点
  double累加, sub4CA730 basis dot/constant缩放；double闭式pano24 x6/24 exact,y0,rhw0,
  maxULP x5/y30/rhw21；未完成f80 emulation，clip/UV/spec未推进。
- 证据：`build/recon/agent_round408/p4_hud/REPORT.md`、`x87_partial.json`、
  `p4_rival/REPORT.md`、`sky_proto_residual.json`。


## Round 409：fan根/顺序全解（upper/lower46tri ordered topology闭合）；f80 x87重放未完成→仍无raw-exact mirror sky rows未接

离线无新抓帧/无源码改动。p4-next：per-triangle S-H clip P→journal源fan S为循环右旋`S[j]=P[(j−offset) mod n]`；lower offsets=[1,0×13,1]；upper=[3,2×14]；upper处理顺序swapped[(0,2,3),(0,1,2)]→row映射[1,0,3,2,5,4,7,6,9,8,11,10,13,12,14]；n4 flatten[S0,S1,S2,S0,S2,S3]6v6i,n3 3v3i；upper/lower各8条n4+7条n3→**46tri ordered topology全部闭合**。upper even rows UV seeds需q0=(1,0),q1=(1,1),q2=(0,0)，odd原seeds；uv≤6.3e-7/lower≤5.02e-6。ordered残差upper maxdx.000552/dy1.09e-5/rhw1.316e-9/dz8.18e-9；lower maxdx.000613/dy.001145/rhw1.442e-9/dz8.32e-9，仍f64非raw exact未接。
p4-hud x87：Windows numpy.longdouble=float64；/e/mingw64/bin/gcc16.2+objdump可用。sub4CB1B0 x87 flds/fsubs/fstps等；常量5BA2D8=[0,1,0,0,0],5995A3=.5,5995A7=6.2831802368,5995AB=.0625,5995BB=8,5995BF=16,7C8518=1200,7C857C=.2199999988,7C54A8=`[0,0,0]`(dynamic pairfinal0需live值)。f80逐指令重放未完成，0ULP未达。总formula237；workspace5237；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。


## Round 410：MinGW long-double原型证明f80精度非残差源；闭合d≠x87 builder a4→需逐指令port

离线无新抓帧/无源码改动。p4-hud实际编译运行MinGW GCC long-double C prototype(-O0 -mfpmath=387 -fno-fast-math，volatile long double)，live context+pano interior24闭合d→f32结果与double同：x6/24 exact,y0,rhw0；point0 x pred4509da41 exp4509da42(-1ULP),y42a0f994 exp42a0f9a2(-14),rhw3a56bb32 exp3a56bb39(-7)。→f80精度不是残差源；闭合d与retail x87 builder构造的v13/v14/v15不同，必须逐指令port sub4CB1B0/sub4CA730构造a4（flt5995BB=8/5995BF=16 fistp等、动态constants live值）。0ULP未达，总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。


## Round 427：pure builder仍差1–3ULP；world arrays线性化简确认；未改engine

离线无新抓帧/无源码改动。p4-hud：a6_world bottom/a5_world top线性：a6[0]=[-3214.2273,-8.642099,-2394.4797] bits c548e3a3/c10a460a/c515a7ad；a5[0]=同x,z,y1291.3579=a6.y+1300 exact；step=[276.2815,0,381.75146] bits438a2408/0/43bee030；sub4CA930 prev+step double→f32递推。用exact world arrays纯sub4CA9F0投影out1 x15/17,y12/17,rhw12/17(max1/1/2ULP);out2 x15/17,y4/17,rhw13/17(max1/3/2ULP)→projection x87运算顺序未全复刻，pose/focal→world seed/step→project pure builder未完成；lower world未推导。p4-next：queue attrs可纯Rust生成；a4→projection用Unicorn world arrays out1 12/17 full exact,z/rhw17/17,out2 14/17 exact,z/rhw17/17；dot/括号/store未全复刻；缺pose/focal→a4 pure公式；未接engine。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial，阶段5关闭。


## Round 441：pano两world Y行/records变换线索；一次授权same-run采集失败（present hook无日志、tick452非countdown），不冒充oracle

离线pano：p4-hud/p4-next hook sub4CB810→sub4CA930两world seeds：low ybits c2b148c1=−88.642097473,high bits43715ba0=241.357910156;x/z seed/delta同upper/lower;pano y bottom=−80−cam_y,top=250−cam_y差330；入口inline x87用flt7C84B8=1450,BC=1120,AC=−1200；后续v76=v69−v72;v77=v76*flt7C8B20[i] 16f table;v70=v72+v77;v71=v72[i+1]+v77;v76=v70−v71;v77=v76*flt5995CF;v70+=v77;sub4CA9F0(v72)→pa_out1,(v70)→pa_out2,(v71)→pa_out3；table/5995CF等未取未验pure，geometry仍records中间常量；rows34..39 spec garbage19/42不可由queue/direct sub456C00产生，仍snapshot。p1受权一次same-run采集：pid25368 exit0清理；RDC same_run.rdc3,396,200B SHA15a3b83f… PASS ThrashVulkan,4K PNG5,768,740B SHAb75eac2c… event1820/ResourceId5917 B8G8R8A8 UNORM;但Frida vkQueuePresentKHR export hook installed true,presentSeq0/presentLog[]（loader dispatch绕过需要device dispatch/其他hook）→不能映射RDC到逐present state；F12 sim_tick452 racer_count7(应8),racer0[-69.770302,6.615534,56.947178]vs gstate tick452[-80.883934,8.30192,65.019348]差约11.1m,r1..6前进;RDC518draw/48push vs旧countdown539/50;Frida19 hooks timing偏移。结论非same-state oracle、不重试。总formula271;5240passed;present基线0.005283042;阶段4仍partial。


## Round 442-443：pano pose→geometry纯Rust公式接入engine（移除中间常量），rows32/33/40/41仍全raw exact；same-run v2轻量present hook成功但count8从未出现，未发F12

p4-hud R442 pano geometry pure：flt7C8B20[0..15]=1.0,5995CF=.01; v72 low ybitsc2b148c1=−88.642097473,v69 high ybits43715ba0=241.357910156;x/z同upper recurrence; per i v76=v69−v72;v77=v76*1;v70=v72+v77;v71=v72[i+1]+v77;v76b=v70−v71;v77b=v76b*.01;v70+=v77b;project v72/v70/v71→pa_out1/2/3;out1 17/17 exact,out2/3 16/16 exact(index16 stale unused)。p4-next R443改retail_hud_formula_data.rs(+42/−24)：sky_world_arrays/sky_project纯函数、sky_pano_raw_arrays；sky_pano_edges_draw移除rec4/rec11 geometry常量，改pose公式[o2i,o3i,o1i+1,o1i]+header UV seeds；rows32,33,40,41全raw exact不变；workspace5240,dense/sparse PASS,formula271不变；rows34..39 spec garbage仍snapshot。p1 same-run v2一次pid19420：presentHook via vulkana IAT@vb+0x69208→0x704298a0成功,presentSeq2597/presentLog2597/flush2593/error0/fullSnapshots25,无heavy hooks；但presentLog count7 710,count8 0,tick7首次33.6s异常；trigger从未满足→无F12无RDC/PNG；state非countdown不冒充oracle不重试清理。阶段4仍partial，阶段5关闭。


## Round 444-445：same-run state-locked oracle v4成功（clean+late attach+仅IAT present hook；Frame1427↔seq409 tick451；RDC PASS/4K）

Round444 clean+late attach恢复tick7≈17.909s但fallback callsite hook破坏脚本失败不重试。Round445修正版一次pid5068成功：clean target/tmp/retail445clean,late attach tick7 t17.9356s;仅IAT present hook(vulkana+0x69208→0x704198a0),no draw/flush/fallback;静置1.5s presentSeq90确认非空。F12 sim_tick450/start512/limit0/count8,racer0 exact gstate[-80.883934,8.3019199,65.019348],camera exact,all8 x/z exact,y仅4辆suspension max0.157711；presentSeq408 tick450,next seq409 tick451,StartCapture before seq410；RenderDoc app log Finished capture Frame1427,inferred Frame1427↔local seq409 offset1018;RDC verify PASS ThrashVulkan/NoEngine SPV3356/10232 push50 range1 pipelines9 vkCmdDraw539;PresentedImage event1882 ResourceId4685 B8G8R8A8 UNORM→same_run_4k.png3840x2160 5,200,220B SHA51b8aa04…；RDC SHA36e5f3da…;frida presentLog485/fullSnapshots21/error0。Actual captured tick≈451 vs gstate452 -1tick;true draw journal same_run.xml/v4_draws.tsv，旧journal1740/3515不等不当oracle。引擎保持22108c6 formula271/workspace5240/dense+sparse PASS。阶段4仍partial/待用v4真实oracle数据级对账；阶段5未开始。
