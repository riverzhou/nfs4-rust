# Round 397 交接：mirror lensflare rows178..181 模板公式接入→237 formula-backed=main221+mirror6+tail10；mirror sky0..41同sky renderer但mirror camera UNKNOWN

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（mirror sky42/scene136/camera未知；动态inputs需state；同state oracle需用户同意才新抓帧），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. mirror lensflare rows178..181模板公式接入（p4-next）

- 只改`retail_hud_formula_data.rs`+75/-1；修正R396“4条同一点”错误：实际2对2中心=
  (1806.90918,72.892296) rows178/179；(1898.64661,75.93776) rows180/181。每对slot21黄
  0xffe0e027+slot16 glow(0xb7a1a11c/0xbda6a61c)，同对4v同xy/z/rhw/color/spec(镜面
  0x41193c00)；z/rhw pairA3e49cc37/3c702ef3,pairB3e498cd9/3c81fe1e；UV(0,0),(1,0),(1,1),
  (0,1),indices[0,1,2,0,2,3],state13/fog255。
- 证据journal7388..7391==true-retail RDC530..533(pipeline448,RDC6非indexed vs journal4)
  数值一致；full.bin private VBO VAs0x2d487399,745d,7521,75e5(record stride196)逐byte==
  mirror VERTS；main10rows VAs0x2d46d04f step196..d733逐byte==main表。**同main lensflare
  模板/builder重调(shared UV/index/state/slot21黄)，但非main raw表副本**(main spec全0,
  mirror spec41193c00;z/rhw,xy,slot16颜色不同main10raw无一行==mirror4)。
- **诚实边界**：本轮是已捕获2对per-pair VBO/RDC常量(xy/z/rhw/spec/两色)的bit-exact模板
  展开，mirror camera/sun投影/alpha公式仍未恢复，代码注释明确不称camera formula solved。
  新test mirror_lens_flare4rows逐word断言/UV/四点degenerate；formula tests**14 passed**；
  workspace **5237 passed/0failed/1ignored**；build OK；sparse PASS22；dense target/
  regression PASS；fullframe_flare sha337a4bfb… vs Round395 cmp=0；present report-only基线
  0.005283042/diff37924/PSNR56.188884。总**237条 formula-backed=main221+mirror6(flare4+
  bezel2)+tail10**；剩mirror178=sky42+scene136。

## 2. p4-hud mirror sky rows0..41分类

- same sky renderer mirror-camera版本，不是mainHUD：rows0..15 untextured upper palette渐变
  (row0整窗a0a0c8=sky_top；rows1..15含dcdc64,cdcd6e,bebe78,afaf82,a0a08c,919196,8282a0,
  7373aa及插值=retail_sky_palette(sky_top A0A0C8,sunDCDC64,opp6464B4)/sky::upper_layer_draws
  同族)；rows17..31 untextured lower全0xff667573(engine sky::lower_layer_draws常量)；
  rows32..41 panorama textures order202,203,204,197,198,199,200,201,201=HDC0..7(i+5)%8
  (sky::panorama_layer_draws同)；row16 tex207 single sun/glare quad未归类。→rows0..41=sky
  upper/lower/panorama套mirror camera，无mainHUD公式；mirror camera/viewport transform
  UNKNOWN，不能静态bit-exact生成(需cam/right/up/forward/focal或等价投影)。全部mirror仍独立
  rear-view scene。

## 3. 最终状态

- lead重跑`cargo test --workspace` **5237 passed/0failed**；formula tests14；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；present
  report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. mirror sky42需mirror camera/投影；reflected scene136最难；mirror camera UNKNOWN。
2. mirror lensflare4已模板接入但非camera公式（per-pair常量）。
3. 动态inputs需engine per-racer state/POS cache等。
4. 同state真retail oracle：不自动新抓帧，先征得用户同意。
5. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round397/p4_rival/REPORT.md`、`mirror_flare_evidence.json`、
`p4_hud/REPORT.md`、`mirror_sky_evidence.json`。
