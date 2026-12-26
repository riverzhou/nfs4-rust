# Round 642 交接：partial 解锁第五波（不编译子代）→ verified 5466 / partial 152（+22，25 ledger rows）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `745df54a`。

## 1. 计数（Round642 末）

| 项 | R641 末 | R642 末 |
|---|---:|---:|
| verified | 5444 | **5466**（+22 unique） |
| partial | 174 | **152**（−22） |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- **25 条 ledger 行 partial→verified**（其中 4F64E0/40E340/43A990 原本已有另一条 verified 行，故 inventory 唯一计数 +22）。
- `cargo test -p nfs4-align --lib` **9968 passed / 0 failed**；`cargo test --workspace` **10438 passed / 0 failed**（log `build/recon/round642/lead_workspace_test.log`）。
- policy OK；doc links OK。

**升级 25 行**（组：t0 5、t1 2、t2 1、t3 2、t4 3、t5 8、t6 2、t7 2）：
`sub_43A990, sub_44E070, sub_4E58F0, sub_56DF30, sub_40E340, sub_41F540, sub_54CA10, sub_56E120, sub_4F64E0, sub_4ACA70, sub_4ACC60, sub_409300, sub_456000, sub_56E3A0, sub_517680, sub_51C230, sub_537950, sub_540E30, sub_536A10, sub_537F30, sub_54F100, sub_43BF60, sub_4481B0, sub_525210, sub_411B30`。

## 2. 方法（同 R640/R641）

8 子代 × 21–22 行（174 行全覆盖，`build/recon/round642_partial_groups.json`），**子代不运行 cargo**，只分析 + 编辑 + rustfmt 语法检查 + 纯 Python/Unicorn oracle；lead cherry-pick 后在 main 编译一次。
- worktree `build/tmp/wt_round642_t0..t7`，branch `round642-batch-t*`，base `745df54a`。
- 合并：t2/t3/t4/t5/t7/t1 的 inventory 冲突（`--ours` + main 里 `python tools/analysis/function_inventory.py`）；t0 两个 commit 且无冲突。
- 合并后 main 修复（commit `5f342e84`）——都是子代测试期望/用法错误：
  1. `592_e` 537F30 dialog clip 探针：case5 `(640,480,0,0)` 的 vertex1 (0,0) flags 应为 **8**（y<120）；vertex3 flags 仍是 previous_flags=0（模型只算 v0/v1）。
  2. `594_b` 56DF30 oracle 测试：直接 `r594_56df30(node,&mut l)` 前应先处于 **pop 后** 状态（head=0x52EE72C, count=39），否则 old_head 是自己。
  3. `598_d` 56E3A0 oracle 测试：callback 必须返回 **false**（原写 `n < 40` 恒 true → 立即停 → accept 被调用触发 panic）。
  4. `609_ca` 409300 oracle 测试：`r609ca_409300_gate(mask,event,table)` 返回 `(mask&bit)==0`，断言极性写反（`1<<e` 应 assert!(!gate)）。

## 3. 证据/纠错要点

- **t0**：536A10（dialog gate 0：43/43 rec 与 536110 oracle 一致）、4F64E0（24/24 fsqrt 位等）、44E070（x87 部分和顺序 **x→y→z 每步 f32**；旧 `r591_dot3` z,y,x 错 → 已改 56/56）、40E340（**语义方向错**：damp 已存 local 后用 basis 重建 world velocity/angular，新增 r642_40e340_apply）、43A990（camera target switch：48/48 pos copy，旧“pos 拷贝不被 dump 支持”结论错）。
- **t1**：456000（live material-node pools 6 份 dump：1371/1220/1220/1369/1375/309 节点，78 oracle runs；非布尔 vis bytes）、537F30（dialog gate 0 的 live quad；hook 归一化）。
- **t2**：4ACA70（dialog 576-widget 表里 6 条 live `laps/direction/...` 列表 + 53 个 callback；**模型纠错** `used` 掩码是 u16[] 不是 u8）。
- **t3**：537950（caller 45FCC0 oracle：8×5374F0、537150 写 5C2EBC 顶点全局）、43BF60（7/7 anchor 65E550 走 Blend，9 子调用；dialog anchor=0 早退）。
- **t4**：517680（7×30 codes：消息 id / width / texts 全命中）、4E58F0（50 个 live 单节点双链表的 pop 到空）、4ACC60（637 live widget callbacks：race 71 each + dialog 211；新增 r607bo_4acc60_align_x）。
- **t5**：41F540、409300（308 runs）、540E30、4481B0、525210、56DF30、54CA10（**模型纠错**：54CA40 callback_ret!=0 时要 qmemcpy 56B）、54F100。
- **t6**：411B30（3 个 live racer：inputlive 1 个、inputlive2 2 个 → 返回 6/10/12；旧“无活实体”结论错）、51C230（pause 120 次调用走 default；用 pause 捕获附带的同进程内存数值计数 `state_samples.jsonl`；若要求严格只用 7 dump 可退回 partial）。
- **t7**：56E3A0/56E120（`[0x9E9510]+0x1C` 是 live 40 节点 list，header count 40；之前以为三 caller 队列空）。同发现：28B list header 全 dump 只此一个非空列表。

## 4. 下一步

1. 剩 **152 partial**。继续第六波（同法：子代不编译）。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 清理 `build/tmp/wt_round642_t*` 与 target。
