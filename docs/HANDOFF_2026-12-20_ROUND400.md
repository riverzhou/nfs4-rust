# Round 400 交接：mirror panorama wall exact homography（含rhw）求得；x/y42 exact但rhw26/42 1ULP、spec/UV未闭→未接

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（mirror camera非唯一/pano未full raw；动态inputs/同state oracle需用户同意才新抓帧），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. p4-hud mirror panorama wall exact homography(含rhw)

- main sky pano draws92..97↔mirror rows34..39(fully inside4v,UV同)推出tiles i=1..6，lattice
  lat=[x0+shift,x1,x1,x0],x0=X0+iW,X0=-1939.1074,W=471.19565,shift=-4.7117;
  y=[250,250,-80,-80]。24点含rhw=72约束拟合8dof H_world(lattice→[Xc,Yc,W])：
  H=[[-325.912548,-13.5619019,-127845.367],[-0.000365116802,461.567601,1251308.32],
  [-4.62138353e-7,0.126159504,1189.25944]]；screen x=1920+Xc/W,y=1200−Yc/W,rhw=1/W。
- fit residual xmax6.80e-5px,ymax8.57e-6px,rhw rel~4.8e-8；inverse H解全42 mirror pano
  vertices：24 interior回精确lattice+18 clipped y均落`[-80,250]`(部分插值如−3.99/85.05)
  lat在tile内→一致。R399的xy-only affine6.7px/DLT秩亏已解决(rhw打破退化)。→mirror pano
  rows32..41有exact plane homography可生成(x,y,rhw)；尚未分解camera basis/focal/up/lower，
  universal mirror camera仍part。

## 2. p4-next核验/边界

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

## 3. 最终状态

- 无源码/测试变更，Round397-399状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present旧Rust replay
  基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. pano H可进一步精确f32舍入求rhw26/42 1ULP、spec/UV clip插值；若full raw可接mirror
   rows32..41。H仅pano plane，不冒称universal camera。
2. upper/lower统一投影law+main world y=0 row只给2约束，camera仍非唯一。
3. 动态inputs需engine per-racer state/POS cache等。
4. 同state真retail oracle：不自动新抓帧，先征得用户同意。
5. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round400/p4_hud/REPORT.md`、`mirror_pano_homography.json`、
`p4_rival/REPORT.md`、`mirror_pano_h_bitexact_audit.json`、`mirror_sky_camera_audit.json`。
