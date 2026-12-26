# 交接 — 可玩 Demo 里程碑（2026-12-26 晚）

> 新会话从根 [README.md](../README.md) → [docs/README.md](README.md) → 本页开始。
> **必读** [AGENTS.md](../AGENTS.md) 的 §0.0 工程原则（包括 2026-12-26 新增的
> 「GitHub CI 只在正式 tag 跑」）、§0.0.1 验证原则与 §8 当前交接。
> 可玩 Demo 的完整说明：[PLAYABLE_DEMO.md](PLAYABLE_DEMO.md)。

## 0. 一句话现状

**可玩 Demo 里程碑**：`nfs4 --demo` 走通 标题卡 → 主菜单 → 比赛类型 → 单场设置 →
选车 → 选赛道 → 读盘 → 8 s 倒计时/发车灯 → GO → 驾驶 → 暂停/成绩页 → 再来一局。
**用户 2026-12-26 实机手动确认：能从 `--demo` 进入赛道**。自动走查另外覆盖到成绩页
与再来一局。当前里程碑 tag：`playable-demo-2026-12-26`（指向 `fe4a6e6b`，已推双远端；tag CI run
`51931864148` 六个 job 全成功）。`master` 在 tag 后仅补记了 CI 结果，没有代码改动。

金标准未变：`tick451` 0 diff exact_equal；`tick640` 仍为 1 px `(1517,144)` blue 1 LSB = known issue。

## 1. 立即验收 / 试玩

```powershell
cd D:\GitHub\nfs4
cargo run --release -p nfs4 -- --game E:\NFS4 --demo
# 或者用已构建的二进制（不需要 cargo 选包）
.\target\release\nfs4.exe --game E:\NFS4 --demo
```

- 在 workspace 根用 `cargo run` 必须带 `-p nfs4`（workspace 有多个 bin）。
- 菜单：`↑↓←→` 选择，`Enter` 确认，`Esc` 返回；主菜单选 `Single Player Arcade` →
  `Single Race` → 单场设置（`Laps` 可改 1 圈）→ `RACE`。比赛中 `W/S/A/D` 驾驶，
  `Esc` 暂停，`F11` 全屏。
- 自动走查：`bash scripts/demo_walkthrough.sh E:/NFS4`（重生成 `docs/images/demo/`）。
- 可复现帧脚本（1500 帧，`--frames` 时固定 1/60 s 步进）：
  `NAV="70:enter,80:enter,90:enter,100:enter,110:right,120:enter,130:down,140:enter,150:right,160:enter,170:down,180:down,190:right,200:down,210:enter"`，
  `./target/debug/nfs4.exe --game E:/NFS4 --demo --demo-script "$NAV,680:+w,1200:-w" --frames 1500 --screenshot build/demo_racing.png --state-json build/demo_racing.json`
  → `countdown_s≈0`、`speed_kmh≈44.96`、`time_s≈13.47`、`lap=1/2`。

## 2. 本轮（2026-12-26 下午到晚上）完成的事

1. **平台抽象审计**（提交 `c02a0941`）：`b53aefea` 的 `renderer/platform` 与 driver
   `platform` facade 经 4 路独立只读复审，修真回归：
   - Windows `replace_win32_window` 先 `create_swapchain` 后 `set_hwnd` → FSE 用旧 HWND；
     现在先发布新 HWND；FSE 初始化恢复用 probe 快照（不再二次读全局 flag）。
   - `readrect` 非 32 bpp + GPU active 失败时误落陈旧 CPU 影子并返回 1 → 恢复返回 0。
   - 非 Windows `clearwindow(load_slide)` 把空 stub 当 GPU 已接管 → 新
     `platform::capture_load_frame() -> bool`；非 Windows 仍走 CPU 清屏。
   - 最终独立 delta 复审 NO_FINDINGS。
2. **跨平台验证**（WSL2 Ubuntu 24.04 x64，host 为 x86_64）：装了 Rust **1.98.0**
   （rustup 在 `/root/.cargo/bin`，`RUSTUP_HOME=/root/.rustup`，rsproxy 镜像）与
   `aarch64-unknown-linux-gnu` target；`gcc-aarch64-linux-gnu` 13.3 + `libc6-dev-arm64-cross`
   用来做 SDL3 的 C 交叉构建（WSL 里已有）。`CARGO_TARGET_DIR=/root/nfs4-target`。
   - `RUSTFLAGS="-D warnings" cargo check --locked --target aarch64-unknown-linux-gnu --workspace --exclude nfs4-align --all-targets` → 0 warning；
   - WSL native Linux `cargo test --workspace --exclude nfs4-align` → 642 passed / 0 failed / 2 ignored；
   - Windows：workspace all-targets check、i686 driver/host check 0 warning；测试 667 passed / 0 failed / 2 ignored；
   - `cargo fmt --all -- --check`、doc links、金标准均通过（tick451 0 diff，tick640 1 px）。
   - 日志在本机 `build/audit20261226/`（gitignored）。
3. **CI 与规则**（`ba16937c`、`d7b8cf3f`、`c3234637`、`fe4a6e6b`）：
   - 三平台 build job 加 `cargo check --workspace --all-targets --locked --target <matrix>`（覆盖 `nfs4-align` 测试目标，只 check 不跑）；
     Linux job 加 `gcc-aarch64-linux-gnu` + `libc6-dev-arm64-cross` 与全 workspace aarch64 `--all-targets` check
     （该 check 带 `--features sdl3/build-from-source-unix-console`：runner 没有目标架构 X11/Wayland 开发库，
     第一次 tag CI 失败后补上，重跑成功）；
     smoke 加 `set -euxo pipefail`；cross-target check/smoke 补 `--locked`；
   - **GitHub Actions 现在只在 tag push 或手动 `workflow_dispatch` 跑**（AGENTS §0.0.5；
     `master` 日常 push 与 PR 不再自动触发）。之前 push 触发的那次 run 已取消。
   - `scripts/verify_platform.sh` 去掉非门 clippy 步，`cargo test` 加 `--exclude nfs4-align`，与 AGENTS 一致；
     README/README.en 的 `cargo run` 示例加 `-p nfs4`。
4. **文档**：README/README.en、STATUS、PLAYABLE_DEMO、PLATFORM_VERIFICATION、
   ARCHITECTURE、PLATFORMS、SNAPDRAGON_870_LINUX、docs/README 与 AGENTS §8 更新到本里程碑；
   旧 `HANDOFF_2026-12-26_NEXT_SESSION.md` 顶部标注历史，由本页取代。
5. **Tag**：新建 annotated tag `playable-demo-2026-12-26`，已推 origin 与 gitlab。
   本地/双远端此前都没有 `playable*`/`demo*` 旧 tag，所以没有旧可玩 tag 需要删除；
   其它里程碑 tag 未动。

## 3. 关键规则 / 坑（下个会话必须遵守）

1. **CI 只在 tag**：日常改动不推 CI、不等 GitHub；本地按 AGENTS §9 全过后提交。
   打正式 tag 时推 tag，让 GitHub Actions 自己跑完整 CI；**tag push 后才看 CI 结果**。
   手动触发：`gh workflow run ci.yml --ref <ref>`。
2. `cargo run` 在 workspace 根要 `-p nfs4`（或 `--bin nfs4`）。
3. 不要 `cargo test --workspace`（`nfs4-align` ~1M 行，OOM 风险）；CI 里只 `--exclude` 跑测试，
   另以 `cargo check --workspace --all-targets` 覆盖其测试目标。
4. 不要为 tick640 的 1 px 改 WGSL 算术/NDC；那是用户确认的 known issue。
5. WSL 的 cargo 不在 PATH（用 `/root/.cargo/bin/cargo` 或加 PATH）；用它跑针对
   `/mnt/d/GitHub/nfs4` 的 check 时按 `PLATFORM_VERIFICATION.md` 的命令带 `CARGO_TARGET_DIR=/root/nfs4-target`。
6. 相关证据/命令见 [PLATFORM_VERIFICATION.md](PLATFORM_VERIFICATION.md) 与
   [PLAYABLE_DEMO.md](PLAYABLE_DEMO.md)；`docs/README.md` 是文档总入口。

## 4. 下一步（建议优先级）

1. **Tag CI 已通过**：run `51931864148` 六个 job 全 success（tag-only 触发、三平台 all-targets、
   ARM64 workspace + console SDL、libc 包都已实际跑过）。第一次 run `51929435413` 的 Ubuntu ARM64
   check 因 SDL3 缺目标架构 X11/Wayland 开发库失败，已在 `fe4a6e6b` 用
   `sdl3/build-from-source-unix-console` 修好并重推 tag。以后新 tag 同样等 GitHub 结果。
2. 手动把比赛真正跑完（本次手动只确认到进赛道；自动 `finish` 诊断验证过成绩页）。
   在 Windows 上按默认 2 圈或改 1 圈跑完，检查暂停、成绩页、Race Again、换赛道。
3. macOS 26 / Linux 实机 Vulkan（KosmicKrisp / 真实 GPU）仍未验证；WSL 只是编译检查。
4. 可玩性后续：片头 FMV 解码（MAD）、生涯/多模式、3D 展厅、输入选项、BGM/事件音频对齐。
5. 性能实测（draw 合并 / descriptor buffer 等）。不要宣称“完整游戏已完成”。

## 5. 常用命令

```bash
# 本地门禁（x64 Windows host）
RUSTFLAGS="-D warnings" cargo check --workspace --all-targets --locked
RUSTFLAGS="-D warnings" cargo check --locked --target i686-pc-windows-msvc -p nfs4-thrash-driver -p nfs4-thrash-host
cargo test --locked --workspace --exclude nfs4-align
cargo fmt --all -- --check
python scripts/check_doc_links.py
./target/debug/nfs4-state-render tick451   # exit 0, 0 diff
./target/debug/nfs4-state-render tick640   # exit 4, 1 px known issue

# WSL（root; PATH 见上）
export PATH=/root/.cargo/bin:$PATH RUSTUP_HOME=/root/.rustup CARGO_HOME=/root/.cargo CARGO_TARGET_DIR=/root/nfs4-target
export RUSTFLAGS="-D warnings"
cargo check --locked --target aarch64-unknown-linux-gnu --workspace --exclude nfs4-align --all-targets
cargo test --locked --workspace --exclude nfs4-align
```

## 6. 关键提交（master 顶）

- `fe4a6e6b` ci: use SDL console build for the ARM64 cross-check
- `2199d801` docs: record the playable demo milestone; add the next-session handoff
- `c3234637` docs: select the nfs4 package in cargo run examples
- `d7b8cf3f` ci: run GitHub Actions on tags only; record the principle
- `ba16937c` ci: gate all targets and the full ARM64 workspace; refresh audit docs
- `c02a0941` fix: restore semantics regressed by platform abstraction
- `b53aefea` refactor: centralize platform code behind explicit platform modules（前一轮）
- `7ff91287` feat: playable --demo flow from title card to race start and results（Demo 初版）
- `playable-demo-2026-12-26` → 本页所在提交（文档更新后打在 HEAD）。
