# HUD v4 buffer locator (round666): retail `vulkana.dll` final-VB globals

**Context (2026-12-25, round 666).** The same-run "v4 buffer" oracle used for the HUD
(P207/P208/P327…) alignment is the **retail THRASH Vulkan driver's own final vertex
buffer**: 30,579 records × 40 B = 1,223,160 B (539 draws; P208 cloud draw = records
93..405, 312 v). It is written by `sub_1003B640` inside the retail
`drivers/vulkan/vulkana.dll` (632,320 B, sha256 `9c5afe8f…`), not by `nfs4.exe`.

**Why the 8×full40 signature locator stopped working.** `E:\NFS4`'s
`drivers/vulkan/vulkana.dll` is now the project's Rust THRASH driver (1,125,376 B,
sha256 `e9cb02ea…`; `_THRASH_flushwindow@0` RVA 0x71230, writes `NFS4_THRASH_LOG`).
The retail driver is still next to it as `vulkana.dll.retail.bak` (632,320 B,
`9c5afe8f…`, `_THRASH_flushwindow@0` RVA 0x1EE00, IAT slot `vb+0x69208` is a real
import pointer). The Rust driver does **not** create the 1.22 MB stride-40 final
VB at all: its `rw-` memory has 5× 33,181,696-byte arenas (4 zeroed, one 1.0f-filled)
and no Rvx records. The R505–R517 runs were made with the retail driver (their IAT
hook at `vb+0x69208` worked and they had no THRASH driver log).

## Locator under the retail driver (add only to a *copy*)

Copy-only swap in the working copy: `vulkana.dll.retail.bak` → `vulkana.dll`
(never touch `E:\NFS4`). Then the final-VB base pointers are two **vulkana module
globals** (IDA imagebase 0x10000000, retail DB `re/ida/bin/drivers/vulkan/vulkana.dll.i64`):

| quantity | vulkana RVA | run8 tick425 value |
|---|---:|---:|
| primary VB base | **0x1095AF8** (`dword_11095AF8`) | 0x9a75000 |
| mirror VB base | **0x10D8004** (`dword_110D8004`) | 0x1b159020 |
| writer cursor (records) | 0x1095A98 (`dword_11095A98`) | 0 |

`*(u32*)(vulkana_base + 0x1095AF8)` / `*(u32*)(vulkana_base + 0x10D8004)`; byte
offset of the next write = `40 * *(u32*)(vulkana_base + 0x1095A98)`. Both buffers are
1,223,160 B and were byte-identical at tick 451.
Present hook for the retail driver: the R505 `vulkana_iat@vb+0x69208` pointer (or the
export `_THRASH_flushwindow@0` at RVA 0x1EE00). Add `menu_ready_launcher` + the
unchanged `tools/memory_recon/auto_race.py` for automatic race entry.

Fallback (no globals): `Memory.scanSync` the 480-byte anchor
`primary_seq403_tick451.bin[0:480]` (records 0..11, identical over R485/R505/R512/
R513/R517) in `rw-`; it is more robust than the 40-byte signatures because those
depend on low bits of animated HUD vertices (run8 tick451 matched 7/8 exactly, the
8th differed only in the spec word).

## Evidence / artifacts

Full evidence: `build/recon/round666/s4_locator_REPORT.md` (build/ is gitignored):
run1–run6 = Rust-driver negative controls (old8 locate at tick 426/440 → 0 hits;
480 B anchor over all `rw-` <4 GB → 0 hits; tick 425 / tick 454 full `rw-` dumps
483 MB / 485 MB → no 40 B Rvx block; retail globals under Rust = garbage);
run7 = retail driver + anchor scan (found 0x9a75000 at tick 483); **run8 = retail
driver + global chain → tick 451 primary/mirror** (primary_seq3720_tick451.bin,
sha256 `1dc1ede4…`; tick 439..463 primary+mirror saved). Gate with the old
round662 trace and this new oracle fails by construction (per-run rival paint etc.),
so it is not an alignment verdict.
