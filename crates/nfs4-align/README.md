# nfs4-align — per-function retail dump alignment corpus

This crate holds the **evidence corpus** for the function-by-function alignment of
the retail `nfs4.exe` (Phase 2 of `docs/PHASE_GOALS.md`). It is split out from
`nfs4-engine` (Round 636) so the runtime engine no longer carries the ~1M-line corpus.

## What a module contains

One module per alignment batch (e.g. `retail_dump_align635_lm.rs`) with:

- `*_FUNCS`: one metadata row per function — name, EA, byte size, sha256, fnv64,
  a one-line semantic summary, and the name of the test that backs it.
- `*_OBS` (and similar const tables): the u32 word observed at an address in each
  of the seven ranges-mapped dumps, in `common::DUMPS` order
  (`pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog, pause`).
- model helper functions transcribed from the Hex-Rays body / capstone disasm.
- `mod tests`: numeric assertions against the observed dump values.

`common::{DUMPS, FnMeta, ObsRow, obs}` holds the shared types; modules alias them
(e.g. `pub type R635LmFn = crate::common::FnMeta;`).

## Re-creating the evidence (kit)

`tools/research/dump_align_kit.py` is the only reader used for dump values:
`kit.load()` (7 ranges-mapped sparse dumps), `kit.code_pin(ea, size)`,
`kit.row(...)`, `kit.write_ledger(out_dir, rows)`.

## Ledger

Every `verified` row of `docs/FUNCTION_ALIGNMENT.md` cites
`crates/nfs4-align/src/<module>.rs::tests::<test>` in its `rust_impl` cell. After the
Round 636 move those paths were rewritten from `crates/nfs4-engine/src/`.
`scripts/check_alignment_policy.py` guards the memory-first policy.

## Running

```bash
CARGO_BUILD_JOBS=1 CARGO_PROFILE_TEST_DEBUG=0 cargo test -p nfs4-align --lib
CARGO_BUILD_JOBS=1 CARGO_PROFILE_TEST_DEBUG=0 cargo test -p nfs4-align --lib retail_dump_align635_lm
```

Do not run several `cargo test` builds at once: the corpus crate is large and
rustc peaks at >1.4 GB per test build (two DSH crashes from OOM on 2026-12-24).
Use `CARGO_BUILD_JOBS=1`, `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_TEST_DEBUG=0`.
