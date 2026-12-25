# Round 725 —— s4-enginethird725：engine 消费 capture-state 第三人称 CameraPose / countdown 显示本车

日期 2026-12-26。base **114cc7d3**；worktree `build/tmp/wt_g725_third`（branch `g725-s4-third`，base 114cc7d3）；
**commit `9283447e`**（4 files，+376/−1）。**0 launch、0 attach、0 kill**；未动 `E:\NFS4`（只读）、未动 `nfs4-align`；
没有跑 workspace test（只 `cargo test -p nfs4-engine --lib` + `cargo check -p nfs4`）。

---

## 0. TL;DR

| # | 结论 |
|---|---|
| 1 | **countdown camera 来源链（改动前）**：`Engine::spawn_car_at_start` 先装 derived grid camera（`lib.rs:12942-12979`：`position + fwd*1.2325 + up*0.4999`，`yaw_pitch_from_forward(fwd)`，`fov = DUMP_COUNTDOWN_FOV_Y_DEG = 73.47985`）；随后 `crates/nfs4/src/main.rs` 依次应用 `debug.static_cam`（更早，`skip_countdown`）→ `debug.countdown_camera`（`main.rs:686`）→ `debug.countdown_camera_basis`（`main.rs:703`）→ `NFS4_CAPTURED_STATE_OVERLAY` 的 8 个 racer 位置/basis + `set_captured_sim_tick`（`main.rs:722..`）→ 之后 `debug.static_cam`（`main.rs:940`）。**overlay 的 `tick451_camera` 以前在 main.rs 里完全没被读**（全仓只有 `sector.rs` 的注释提到）——R505/R720 的 countdown camera 实际来自 `configs/state_bridge_grid.yaml` 的 `countdown_camera`/`countdown_camera_basis`，其数值是 tick451 Bumper 的拷贝。 |
| 2 | **隐藏本车的规则（改动前）**：`lib.rs:6573-6580` 用 `.filter(\|_\| !self.hide_car && self.race.countdown <= 0.0)` 把玩家车 mesh 在**整个 countdown** 里滤掉（注释写明是因为 countdown camera 在车头内）。这只影响车体 draw；`draw_plate` / `draw_tail_lights` 只要 `!hide_car` 就一直画（`lib.rs:7003-7008`），未改。 |
| 3 | **新能力（本 commit）**：engine 现在可以消费 capture state 的 `CameraPose.kind`（1 In Car / 2 Bumper / 3 Heli / 4 Roof / 5 High / 6 Low）。显式 kind ∈ {3,4,5,6} → countdown 期间**画本车**；kind ∈ {0,1,2} 或 **未指定（None）→ 仍不画**，因此 R505/R720 canonical 默认行为不变。 |
| 4 | **两个入口**（都是 opt-in）：(a) 新 YAML 字段 `debug.countdown_camera_kind: <kind>`（配合已有 `countdown_camera` / `countdown_camera_basis`，把 capture 的 pos/basis 填进去即可）；(b) `NFS4_CAPTURED_STATE_OVERLAY` JSON 的 `tick451_camera` 新增 `kind`（或 `raw_190`/`raw_190_hex` 190-byte pose hex，首个小端 u32 就是 kind），或 top-level `camera_pose_raw_190`（hook state 原样字段）。有完整 pos/right/up/forward 时 overlay camera 会被**应用**为 countdown camera；可选 `fov_y_deg` 缺省则沿用当前 fov。 |
| 5 | **兼容性证据**：扫了 `build/recon/**/*.json` + `docs/data/*.json` 里 36 个带 `tick451_camera` 的 overlay：35 个与 `state_bridge_grid.yaml` 的 `countdown_camera`/`countdown_camera_basis` **逐值相同**（含 R720 用的 `docs/data/round678_tick451_canonical_overlay.json`），所以新加的 overlay-camera 应用对 canonical 是恒等操作；唯一不同的是 `round724/r724_overlay_tick1105.json`（tick1105 的 camera pos 随 racer 前移，不是 canonical；应用它自己的 camera 反而更一致）。 |
| 6 | **测试**：`cargo test -p nfs4-engine --lib` → **287 passed; 0 failed**（新增 6 个 test：5 个 camera parser/kind + 1 个 config）。`cargo check -p nfs4` OK。**未做真实第三人称 capture 的运行时验证**（本轮禁 launch，且第三人称 capture state 还没产出）→ 实际的 kind、位置、FOV 要等 lead 的 R725 capture 再验。 |

---

## 1. 改动前 engine 的 countdown camera / 隐藏本车（读码结论）

### 1.1 相机写入点（main.rs 顺序）

| 顺序 | 位置 | 作用 |
|---:|---|---|
| 1 | `spawn_car_at_start`（engine `lib.rs:12942..12979`） | derived grid camera：`pos = position + fwd*1.2325 + up*0.4999`；`yaw/pitch = yaw_pitch_from_forward(fwd)`；`fov_y = 73.47985°`。注释说明这是 NFS4GST1 frame1435 的 Bumper 几何。 |
| 2 | `main.rs:686` `if let Some(cam) = cfg.debug.countdown_camera` | `[x,y,z,yaw,pitch,fov_deg]` → `engine.set_camera_pose(...)`；`state_bridge_grid.yaml:43` 的值就是 tick451 Bumper（pos `(-79.8404,8.6421,64.2641)`）。 |
| 3 | `main.rs:703` `countdown_camera_basis` | 9 个 f32 的 raw retail basis（right3/up3/forward3）→ `set_camera_exact_basis`，与第 2 步的 yaw/pitch（fallback）配对；`state_bridge_grid.yaml:53` 的 basis 来自 gstate frame1435。 |
| 4 | `main.rs:722..` `NFS4_CAPTURED_STATE_OVERLAY` | 只读 `tick451_racers`（pos + raw_ad4 的 basis/shadow/oh/paint）；`set_captured_sim_tick(captured_tick,start_tick)` 把 countdown 设为 `(start−tick)/64` 并 freeze。**此前没有任何 `tick451_camera` 读取代码。** |
| 5 | `main.rs:940` `static_cam` | `skip_countdown()` + `set_camera_pose`（在 spawn/overlay 之后；会 `clear_exact_basis`）。 |
| 6 | `main.rs` 末尾 `set_camera_mode(...)` | 只设 `camera_mode` 字段（GO 之后 chase 用），不改当前 pose。 |

- `set_camera_pose`（`lib.rs:13742`）先 `clear_exact_basis()` 再写 position/yaw/pitch/fov。
- `set_camera_exact_basis`（`lib.rs:13757`）把 raw basis 作为 exact 视图矩阵来源；普通相机更新（look/move/直接写字段）会自动丢掉它（既有测试 `exact_basis_is_dropped_by_look_move_and_direct_pose_writes`）。

### 1.2 隐藏本车（改动前）

```rust
// crates/nfs4-engine/src/lib.rs:6573-6580（改动前）
if let Some(car) = self.car.as_ref()
    .filter(|_| !self.hide_car && self.race.countdown <= 0.0)
{ ... 车体 mesh draw ... }
```
- 只看 `race.countdown`，不看相机；countdown camera 是 Bumper（kind2，在车头前上）所以干脆整段不画。
- 其它车相关 draw：`draw_plate` / `draw_tail_lights` 只 gate 在 `!self.hide_car` 上（`lib.rs:7003-7008`），countdown 期间照常画（Bumper 相机下被近裁剪/投影剪掉，剩不下可见像素）；`hide_car: true` 仍全隐藏。
- 没有任何 `camera kind` 字段进入 engine；`camera_lookup.rs` 有 `CameraNodeFields.kind`（sub_43ADC0 的 road-node lookup），但那是道路节点查找，不是相机配置。

### 1.3 retail `CameraPose.kind` 表（R724 报告 §1.2，本 commit 的 engine 常量）

| kind | 名字 | 本 commit 的 countdown 行为 |
|---:|---|---|
| 0 | None | 不画本车（按 legacy 处理） |
| 1 | In Car | 不画本车 |
| 2 | Bumper | 不画本车（= R505/R720 canonical） |
| 3 | Heli | **画本车** |
| 4 | Roof | **画本车** |
| 5 | High | **画本车** |
| 6 | Low | **画本车** |

（config 槽值 → kind 映射见 R724 报告 §1.3：0→0, 1→2, 2→1, 3→6, 4→4, 5→3, 6→5。engine 直接吃 **kind**，不吃 config 槽值。）

---

## 2. 改动（commit 9283447e）

### 2.1 `crates/nfs4-engine/src/camera.rs`（+292）

- `pub mod camera_kind`：常量 `NONE=0, IN_CAR=1, BUMPER=2, HELI=3, ROOF=4, HIGH=5, LOW=6`。
- `pub fn camera_kind_hides_own_car(kind: Option<u32>) -> bool`：
  - `None` → `true`（历史默认：dumped Bumper → 继续隐藏，R505/R720 不变）；
  - `Some(0..=2)` → `true`；`Some(3..=6)` → `false`；其它值 `>2` 也按 exterior 处理（`k <= BUMPER` 才隐藏）。
- `pub struct CapturedCameraPose { position, right, up, forward, kind: Option<u32>, fov_y_deg: Option<f32> }`
  - `from_overlay_json(&serde_json::Value) -> Option<Self>`：解析 `tick451_camera` 对象的 `pos/right/up/forward`（3 个有限 f32；缺失/长度不是 3/非有限 → `None`，调用方保持 config camera 不变）；
  - `kind`：优先 `camera["kind"]`（数值），否则从 `raw_190` / `raw_190_hex` / `camera_pose_raw_190` hex 的前 4 字节（小端 u32）取；`raw_190_sha256` 不算（旧 overlay 只有它 → `kind=None` → legacy hide）；
  - `fov_y_deg`：可选 `>0` 有限值；
  - `with_raw_kind(raw_hex: Option<&str>)`：`kind` 缺省时再从外部（top-level `camera_pose_raw_190`）补，已有 kind 优先。

### 2.2 `crates/nfs4-engine/src/lib.rs`（+29/−1）

- Engine 新字段 `countdown_camera_kind: Option<u32>`（init `None`，`lib.rs:1429/1665`）。
- 新 API（`lib.rs:13452`）：
  - `set_countdown_camera_kind(&mut self, kind: u32)`；
  - `countdown_hides_own_car(&self) -> bool`（委托 `camera::camera_kind_hides_own_car`）。
- 车体 draw filter（`lib.rs:6586-6590`）改为：
  ```rust
  let countdown_hides_own_car = self.race.countdown > 0.0 && self.countdown_hides_own_car();
  ... .filter(|_| !self.hide_car && !countdown_hides_own_car)
  ```
  语义：countdown>0 时只有 inside/bumper/未知 才隐藏；countdown 结束后照旧画（`race.countdown > 0.0` 才可能为 true）。

### 2.3 `crates/nfs4-engine/src/config.rs`（+17）

- `DebugConfig.countdown_camera_kind: Option<u32>`（`#[serde(default)]`），配在 `countdown_camera` / `countdown_camera_basis` 旁边。
- 无 kind 的旧 YAML → `None` → 行为完全不变（deny_unknown_fields 允许这个新键）。

### 2.4 `crates/nfs4/src/main.rs`（+38）

- `main.rs:716`：`if let Some(kind) = cfg.debug.countdown_camera_kind { engine.set_countdown_camera_kind(kind); }`（紧跟 `countdown_camera_basis` 之后，先于 overlay）。
- `main.rs:817..846`：在 overlay 的 racer 应用 + `set_captured_sim_tick` 之后：
  ```rust
  if let Some(cam) = CapturedCameraPose::from_overlay_json(&v["tick451_camera"])
      .map(|c| c.with_raw_kind(v["camera_pose_raw_190"].as_str()))
  {
      let (yaw, pitch) = yaw_pitch_from_forward(cam.forward);
      let fov_deg = cam.fov_y_deg.unwrap_or_else(|| engine.camera.fov_y.to_degrees());
      engine.set_camera_pose(cam.position, yaw, pitch, fov_deg);
      engine.set_camera_exact_basis(cam.right, cam.up, cam.forward);
      if let Some(kind) = cam.kind { engine.set_countdown_camera_kind(kind); }
      log::warn!("captured camera: kind {:?} pos [...] yaw ... pitch ... fov ... own_car_shown_during_countdown {}", ...);
  }
  ```
  - 旧 overlay（无 `kind`，数值与 config 相同）→ 视图数值恒等（见 §4），`kind=None` → 保持 hide；新 overlay 带 kind → 第三人称 + 显示本车。
  - 后续 `static_cam` 仍然会覆盖（`set_camera_pose` 会清 exact basis）；`static_cam` 配置的行为不变。

---

## 3. R725 capture / lead 的对接格式

### 3.1 用 overlay（推荐，和现有 `NFS4_CAPTURED_STATE_OVERLAY` 一条命令）

在现有 overlay JSON 的 `tick451_camera` 里加 `kind`（或 `raw_190`），其它 schema 不变：

```json
"tick451_camera": {
  "ptr": "0x65b030",
  "kind": 5,
  "pos": [x, y, z],
  "right": [rx, ry, rz], "up": [ux, uy, uz], "forward": [fx, fy, fz],
  "fov_y_deg": 73.47985
}
```
- `kind` = tick451 state 的 `camera_pose_raw_190` 首 dword（小端 u32）：`02 00 00 00` → 2 Bumper；`05 00 00 00` → 5 High，等。
- 也可以不写 `kind`、改成相机对象里 `"raw_190": "<190-byte hex>"`（就是 hook_tick_state 的 `camera_pose_raw_190` 原串；首 4 字节即 kind），或放在 overlay top-level `"camera_pose_raw_190": "<hex>"`。
- `fov_y_deg` 可选；不填沿用 config 的 fov（`state_bridge_grid.yaml` 的 73.47985，若 config 有 `countdown_camera`）或 spawn 的 DUMP_COUNTDOWN_FOV_Y_DEG。CameraPose 本身不带 FOV（FOV 来自 view-context）；若新 capture 的 projection 变了，请从 `view_context_raw_120` 推出来填这里。
- 运行时 log（WARN，方便确认）：`captured camera: kind Some(5) pos [...] yaw ... pitch ... fov ... own_car_shown_during_countdown true`。**没有 kind 时 `own_car_shown_during_countdown false` = 旧行为。**

### 3.2 用 YAML（不用 overlay camera）

```yaml
debug:
  countdown_camera: [x, y, z, yaw, pitch, fov_deg]
  countdown_camera_basis: [[rx,ry,rz],[ux,uy,uz],[fx,fy,fz]]
  countdown_camera_kind: 3      # 3 Heli / 4 Roof / 5 High / 6 Low
```
（`countdown_camera_basis` 是 raw f32，优先于 yaw/pitch；`countdown_camera_kind` 不带时隐藏本车如旧。）

---

## 4. 兼容性 / 未破坏 canonical 默认

- **默认跑法（无 overlay 或旧 overlay）**：`countdown_camera_kind = None` → `camera_kind_hides_own_car(None) = true` → countdown 仍不画本车，与 `lib.rs:6579` 旧 filter 等价；相机仍由 config `countdown_camera`/`countdown_camera_basis` 决定。
- **旧 overlay 的 `tick451_camera`**：之前 main.rs 不读它 → 不重要；现在会解析并应用。为确认恒等，扫了 36 个 overlay JSON：
  - 35 个（含 `docs/data/round678_tick451_canonical_overlay.json`，R720 `r720_run.py` 用的 overlay）的 `pos/right/up/forward` 与 `state_bridge_grid.yaml` 的 `countdown_camera` / `countdown_camera_basis` **完全相等**（pos 逐字面相同；basis 同 9 个 f32）；
  - `fov` 不来自 overlay（旧 overlay 没有 `fov_y_deg`）→ 沿用 config 的 73.47985；`pos` 相等 → `yaw/pitch` 为 fallback（exact basis 优先，且 equal basis）。
  - 唯一不同：`build/recon/round724/r724_overlay_tick1105.json`（captured_tick 1105，camera pos `(-78.6860,8.4620,63.4302)`，因 racer 已前进 9.27 s）→ 现在会用 overlay 自己的 camera（之前用 tick451 的 config camera，显然不一致）。该文件不是 canonical baseline。
- **overlay 解析失败（缺向量/非有限）** → `None`，config camera 原样保留。
- 没改 `spawn_car_at_start`、没改 `countdown_camera` 数值、没改任何 config、没有新环境变量默认值。

---

## 5. 测试

命令（worktree；`CARGO_TARGET_DIR=D:/GitHub/nfs4/target` 共享已编译依赖）：

```
cargo test -p nfs4-engine --lib
  -> test result: ok. 287 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
cargo check -p nfs4
  -> Finished dev profile
```

新增（`camera.rs:532` `mod captured_camera_pose_tests`；`config.rs:607`）：

| test | 断言 |
|---|---|
| `legacy_bumper_overlay_parses_with_unknown_kind_and_keeps_hide_rule` | R505/R663 `tick451_camera` JSON（只有 pos/basis/sha256）→ `kind=None`，`camera_kind_hides_own_car(None)=true`，horizon = true |
| `third_person_overlay_reads_kind_from_field_or_raw_190` | `kind:5` → High，`!hide`；`raw_190="03000000..."` → Heli，`!hide`；top-level raw 经 `with_raw_kind` 补 High；已有 kind 不被 raw 覆盖 |
| `all_retail_camera_kinds_map_to_the_expected_visibility` | {0,1,2} 隐藏；{3,4,5,6} 显示；`None` 隐藏 |
| `malformed_camera_object_is_rejected` | 缺字段/长度不对/无效 hex → `None` 或 `kind=None` |
| `legacy_overlay_yaw_pitch_matches_the_canonical_config` | 由旧 forward 反算 yaw = 0.94432752（<1e-6）、pitch = −0.12650（f32 asin 与 f64 字面差 6.4e-6 rad，<1e-5；真实视图由 exact basis 接管） |
| `countdown_camera_kind_is_opt_in_and_parses` | `debug: {}` → None；`debug.countdown_camera_kind: 5` → Some(5) |

`cargo check -p nfs4` 也通过（main.rs 的 overlay parser 接入）。**未跑** workspace test、未 launch/attach。

---

## 6. 未闭环 / 风险 / 给 lead 的下一步

1. **真实第三人称 capture 还没跑**：本轮只做 engine 支持；`kind` 从 `camera_pose_raw_190@+0` 读、kind 3..6 时“retail 会画本车”是几何推断（R724 报告 §1.2 + 相机在车外 3.2–5.2 m）。需要 R725 capture 的 state 验证 `kind ∈ {3,4,5,6}`、camera pos 与 racer0 的差、以及帧里本车可见。
2. **`tick451_camera` 的 `kind` 需由 capture 侧写入**：hook state 只在 top-level `camera_pose_raw_190` 有 kind；overlay builder 要把它复制到 `tick451_camera.kind`（或 `raw_190` / top-level `camera_pose_raw_190`）。否则 `kind=None` → 仍隐藏本车（故意的安全默认）。
3. **FOV**：CameraPose 没 FOV；新 capture 若 projection 与 tick451 不同，overlay 里加 `fov_y_deg` 或 YAML 的 countdown_camera[5]。
4. **724 的 config camera1=Heli 但 kind 仍=2** 的谜没解（engine 不管 config）：R725 直接读 state 的 `camera_pose_raw_190` 首 dword；若仍为 2，就得走菜单/内存写相机指针（R724 报告 §4.1 方案 B）。
5. 旧 overlay 的 `tick451_camera` 现在会被应用（canonical 恒等；只有 r724 tick1105 那个非 canonical overlay 会换到它自己的 camera）。
6. 不算“已完成”到用户可见帧：还需要一次真实的 R725 第三人称 capture + engine 跑帧对比。

## 7. 证据文件

- 改动：`build/tmp/wt_g725_third` branch `g725-s4-third`, commit `9283447e`
  - `crates/nfs4-engine/src/camera.rs`（camera_kind / camera_kind_hides_own_car / CapturedCameraPose / 5 tests）
  - `crates/nfs4-engine/src/lib.rs`（field 1429；filter 6586-6590；API 13452）
  - `crates/nfs4-engine/src/config.rs`（field 415；test 607）
  - `crates/nfs4/src/main.rs`（716, 817-846）
- 改动前代码：`crates/nfs4-engine/src/lib.rs:6573-6580`（hide），`12942-12979`（spawn grid camera），`13742-13765`（set_camera_pose / exact_basis），`13902`（set_captured_sim_tick）；`crates/nfs4/src/main.rs:686-711, 722-846, 940`。
- config：`configs/state_bridge_grid.yaml:37-58`（countdown_camera/basis 注释和值）。
- overlay 对比：`docs/data/round678_tick451_canonical_overlay.json`（R720 `build/recon/round720/r720_run.py:9` 用的 overlay；其 tick451_camera pos/right/up/forward == config）；扫描（临时 python，36 个 overlay，35 同、1 差 = `build/recon/round724/r724_overlay_tick1105.json`）。
- 上一轮：`build/recon/round724/s4_camplan724_REPORT.md` §1.2 kind 表 / §1.3 config→kind / §1.5 724 config 谜。
- hook state 里 kind 的字节：`build/recon/round723/capture/hook_tick_state_451.json` 的 `camera_pose_raw_190` 以 `02000000` 开头（kind 2）；`view_context_raw_120` 未用于 FOV 推导。
