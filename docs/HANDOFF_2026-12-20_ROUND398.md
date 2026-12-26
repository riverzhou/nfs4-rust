# Round 398 交接：mirror sky rows0..31不能bit-exact接入（clip插值/UV/z需未知mirror camera）；mirror camera仍UNKNOWN

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（mirror camera未知；sky42/scene136未解；动态inputs/同state oracle需用户同意才新抓帧），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. p4-next mirror sky rows0..15 upper + rows17..31 lower审计negative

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

## 2. p4-hud mirror camera/投影仍UNKNOWN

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

## 3. 最终状态

- 无源码/测试变更，Round397状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、present旧Rust replay基线0.005283042、inventory
  5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. mirror camera静态路径：sky lattice ↔ mirror rows observed xy拟合2D homography→分解
   camera basis/focal/flip，再比engine sky::strip_project；若失败记录缺口。
2. mirror camera/rear-view scene需更多数据；不自动新抓帧。
3. 动态inputs需engine per-racer state/POS cache等。
4. 同state真retail oracle：不自动新抓帧，先征得用户同意。
5. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round398/p4_rival/REPORT.md`、`mirror_sky_audit.json`、
`p4_hud/REPORT.md`、`mirror_camera_gap.json`。
