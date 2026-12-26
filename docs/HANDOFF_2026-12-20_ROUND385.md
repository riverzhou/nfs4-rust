# Round 385 交接：HUD builders大推进（sub4D4490/4C00/5B60 7draws 400/400u32 bit-exact，main26/221；起跑灯tail8draws）；旧lens_flare不active；7403 glow tracked positive

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（HUD剩余builder、同state oracle需用户同意才新抓帧），阶段1/2 partial，阶段3强制，
阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target PASS后report-only。
maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程、无源码改动。**

## 1. p4-next：sub_4D4490/sub_4D4C00/sub_4D5B60 共7 draws 400/400 u32 words bit-exact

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

## 2. p4-hud：sub_4D0D20起跑灯8draws tail7395..7402全bit-exact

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

## 3. p4-sky：旧Engine::draw_lens_flare在countdown HILLS target不active

- config.dat lensflare=1但旧函数自身`if env.cloud_bright>100 { return Ok(()) }`；
  HILLS TR.INI:20 `cloudBright=180`→early return于4个旧glow quads前。trace差仅Round383
  新增10main+mirror4共14条(1,0,1,2,fog1)，没有额外4个depthtest0旧glow quad→无需移除，
  无源码改动。

## 4. p4-shader：journal7403 red glow path tracked positive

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

## 5. 最终状态

- 无源码/测试改动，前轮workspace5223 passed、dense target/regression/PASS/present旧基线
  0.005283042保持不变。inventory5618 verified+751 oos+0 untouched，purepartial0；
  阶段4仍partial，阶段5关闭。

## 6. 下一步（不新抓帧）

1. HUD builders已解释main26/221；continue sub_4D09B0/sub_4D0C10/sub_4D3A70等余项/把公式接到engine（尚未写engine builders，仅离线数值对齐）。
2. 若需同state真retail oracle：既有capture均不匹配；不自动新抓帧，先征用户同意。
3. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 7. 证据

`build/recon/agent_round385/p4_rival/REPORT.md`、`p4_hud/REPORT.md`、`p4_state/report.md`、
`p4_shader/REPORT.md`、`p4_rival/hud_builders_audit.json`、`p4_hud/start_lights_evidence.json`。
