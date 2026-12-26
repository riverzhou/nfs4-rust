# Round 684 交接：**rival_primary_k 的 retail 整数 HSV 公式找到（不是 state，可删 K）**；0.75 = 2880/3840 HUD 逻辑画布宽（2880 内存派生，非矛盾）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。HEAD 前 `e57b0991`。本轮 docs-only（`961043e4`→`7aa78b8a`）。

## 1. 计数 / 测试
- inventory verified 5618 / out_of_scope 751；阶段 1 layout 698/3508/0/0。无代码改动；doc links OK。

## 2. s4-kstate684（无 commit）：**rival_primary_k 不是 state —— retail 整数 HSV 公式**
- 地址链：`sub_50DD60` @0x50DD60（0x50DF42 call sub_50D6F0(view, racer, a3=*(u32*)(racer+0x98C)); LOD<3）→ `sub_50D6F0`（算两色 → 0x50DBED call sub_4F0350(dark→5BCFFC, bright→5BD008)；内部 sub_4EDF60 RGB→HSV、sub_4EE210 HSV→RGB）→ `sub_4F0E00`(a9!=0) → `sub_4F0A70` @0x4F0A70（flags byte+7 bit3 选 5BD008/5BCFFC 写第二 pass 顶点 +0x74/+78/+7C flat）。
- 输入（无 K、无光照/太阳）：paint ARGB = **racer+0x98C**；**racer+0xA28** = HSV 的 V（hud_opponents paint_hsv[2]）；**dword_7C8B64** = sky palette[0]（pairfinal full dump = **0xFFA0A0C8** = RGB 160,160,200）；gate `*(u32*)(racer+0x910)` —— R505/run8 tick451 16 racers 全 0 → 走 g==0 直路。
- 公式：
  ```
  HSV1 = RGBtoHSV(paint);  HSV2 = RGBtoHSV(sky)
  dark   = HSVtoRGB(H2, (96*S2)>>8, clamp((V1*V2>>9)+128-(Vh>>2),127,255)); alpha=V
  bright = HSVtoRGB(H2, S2>>1,       clamp((V1*V2>>9)+128,127,255));          alpha=V
  packed = V<<24|R<<16|G<<8|B; clamp S 0..255, V 127..255
  ```
  - 1-LSB 陷阱：`sub_4EE210` 的 `f*256*S>>16` 是 **rounded shift**（(prod+0x8000)>>16）；写 floor 会让 G 全差 +1。
- 验证（58 checks）：用公式 + sky + captured 字段：R505 7 dark 全等、bright 7/7；run8 7 dark = v4 目标 7/7、bright 7/7（28 色全 exact）；旧反例解：R505 ri1 = racer2（FF50 HSV35/255/215, paint ff414683, V1=131）vs run8 ri3 = racer4（同 HSV 同 model, paint ff9ca5eb, V1=235）→ V1 不同。
- Caveats：7C8B64 无 R505/run8 tick451 直接内存读（值取 pairfinal full dump 0xFFA0A0C8，只有它让 28/28 全 exact → 强推断；要直接证明需同 run 读 0x7C8B64）；+0x910=0 的混合/邻居分支未验；7C4CF8（paint 修饰 gate）未采。
- **下一步（需改代码）**：`retail_runtime_layers.rs::rival_206_color` 的 K 换成 `rival_206_colors(paint, vh, sky)`（paint/vh 已在 raw_ad4：+0x98C/+0xA28），删 `rival_primary_k` overlay。测试向量在报告 §5（如 (0xff9ca5eb,215)→0xa69999a6/0xdbc5c5db）。

## 3. s4-factor075（`961043e4`→`7aa78b8a`）：0.75 = 2880/3840 HUD 逻辑画布宽
- 物理屏宽 **dword_853A98/9C = 3840/2160**（sub_51A710 从视频模式表 memcpy；driver 1008BB3C/38 同；R683 同 tick 直读）。
- **HUD 逻辑画布宽 2880 = 4H/3**，x 偏 480：retail driver `sub_10029A90`/`sub_100299E0` 4:3 fit → 视口 (480,0,2880,2160) → vkCmdSetViewport(sub_10029DA0)。
- 内存体现：**flt_7CB088 = 4.5 = 2880/640**（sub_10004F30 reflow: scale=H*4/(W*3)=0.75；flt_7CB084 36→27；FONT_UNITS 0x7CB068..78；0x7CB0BC 16×5 字体表 ×0.75；pairfinal 4.5/4.5/27/27/72）。
- → **Round 683 的“内存 3840 与 overlay 2880 矛盾”措辞更正**：3840 物理屏宽、2880 HUD 逻辑画布宽，不同量；overlay `hud_canvas_width`（HUD 逻辑画布宽）语义 2880 保留。
- **仍未闭合**：draw478 marker quad 84/60→63/45 的 ×0.75（x、y 两轴）具体在哪条乘子仍 UNKNOWN（4DDF90 flt_81A5E8/F8 取 853A98=3840→84/60；reflow 不写 flt_81A5xx；4:3 视口/vertex fit ×0.75 只压 NDC x）。新增证据：tick451 primary hpx 也是 45/63；R505 同；run8 20 tick 全 45/63 两轴；journal1455 rows 158..165 = 7×60+1×84。
- 文档更正：STAGE5_FINAL §7、STAGE4_FINAL §2.6、FUNCTION_ALIGNMENT sub_4CE720 行、oracleaudit 报告 addendum（读点改为 flt_7CB088*640 / viewport extent）。

## 4. 下一步
1. **实现 rival_206_colors**（去掉 rival_primary_k overlay）→ 重跑 run8 gate 看 P328 raw 是否仍 PASS；可能也改 R505 gate。
2. marker ×0.75 乘子仍未定位。
3. 清理 `build/tmp/wt_round684_*` 与 target。
