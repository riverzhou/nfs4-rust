#!/usr/bin/env python3
"""Round 725: read-only preflight + fresh copy for the cdb exact-frame capture.

Source = E:\\NFS4 (READ ONLY), including its CURRENT SAVEDATA (user played 03:46).
Copy-only edits inside target/tmp/retail725windbg:
  nfs4.ini   NoMovies=0 -> NoMovies=1
  drivers/vulkan/vulkana.dll <- vulkana.dll.retail.bak (retail 632320 B driver)
  drivers/vulkan/vulkan.ini: [Misc] UncappedFPS 1 -> 0  (USER: unified 60 fps),
      FPSLimit stays 0, AntiAliasing stays 8, everything else untouched.
  optional --camera-all-exterior: config.dat camera slots 0x94..0xA0 += mapped kinds
      0xAC..0xB8 += last-kind 0xA4/0xA8 -> all four slots become exterior camera kinds
      ([6,5,3,4] -> kinds [5,3,6,4], last kinds [5,3]).
Nothing else.  E:\\NFS4 is only read.
"""
from __future__ import annotations

import hashlib
import json
import re
import shutil
import struct
import subprocess
import sys
from pathlib import Path

ROOT = Path(r"D:/GitHub/nfs4")
SRC = Path(r"E:/NFS4")
DST = ROOT / "target/tmp/retail725windbg"
OUT = ROOT / "build/recon/round725"
RETAIL_DLL_SHA = "9c5afe8f"


def sha(p: Path) -> str:
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def manifest(root: Path) -> dict:
    files = []
    total = 0
    for p in sorted(root.rglob("*")):
        if p.is_file():
            st = p.stat()
            files.append({"path": str(p.relative_to(root)).replace("\\", "/"),
                          "size": st.st_size, "sha256": sha(p)})
            total += st.st_size
    h = hashlib.sha256()
    for f in files:
        h.update((f["path"] + "|" + str(f["size"]) + "|" + f["sha256"] + "\n").encode())
    return {"files": len(files), "bytes": total, "tree_sha256": h.hexdigest(), "manifest": files}


def cam_fields(b: bytes) -> dict:
    u = lambda o: list(struct.unpack_from("<4I", b, o))
    return {
        "config_sha256": hashlib.sha256(b).hexdigest(),
        "camera_slots_0x94": u(0x94),
        "last_kind_0xA4": u(0xA4),
        "mapped_kinds_0xAC": u(0xAC),
    }


def main() -> int:
    args = sys.argv[1:]
    camera_all_exterior = "--camera-all-exterior" in args
    resume = "--resume" in args
    OUT.mkdir(parents=True, exist_ok=True)
    procs = subprocess.run(["tasklist", "/FO", "CSV", "/NH"], capture_output=True, text=True).stdout
    leftovers = [l for l in procs.splitlines()
                 if any(x in l.lower() for x in ("nfs4.exe", "renderdoccmd", "qrenderdoc", "cdb.exe", "cdbx64"))]
    if leftovers:
        print("refusing: leftover processes", leftovers)
        return 2
    if DST.exists() and not resume:
        print("refusing: destination exists", DST)
        return 3

    before = manifest(SRC)
    if not resume:
        (OUT / "source_manifest_before.json").write_text(json.dumps(before, indent=0), encoding="utf-8")
    print("source", before["files"], before["bytes"], before["tree_sha256"], flush=True)

    if not resume:
        rc = subprocess.run([
            "robocopy", str(SRC), str(DST), "/E", "/COPY:DAT", "/DCOPY:T", "/XJ",
            "/R:1", "/W:1", "/NFL", "/NDL", "/NJH", "/NJS", "/NP",
        ]).returncode
        print("robocopy rc", rc, flush=True)
        if rc not in (0, 1):
            return 4

    after_copy = manifest(DST)
    edited_rel = {"nfs4.ini", "drivers/vulkan/vulkana.dll", "drivers/vulkan/vulkan.ini"}
    src_map = {f["path"]: (f["size"], f["sha256"]) for f in before["manifest"]}
    dst_map = {f["path"]: (f["size"], f["sha256"]) for f in after_copy["manifest"]}
    same = set(src_map) == set(dst_map) and all(
        src_map[p] == dst_map[p] or (resume and p in edited_rel) for p in src_map)
    print("copy files", after_copy["files"], "bytes", after_copy["bytes"], "match", same,
          "(resume: edited files exempt)" if resume else "", flush=True)
    if not same:
        return 5

    ini = DST / "nfs4.ini"
    before_ini = ini.read_bytes()
    new_ini = re.sub(rb"NoMovies\s*=\s*\d+", b"NoMovies=1", before_ini)
    if not resume:
        assert new_ini != before_ini
    if new_ini != before_ini:
        ini.write_bytes(new_ini)

    bak = DST / "drivers/vulkan/vulkana.dll.retail.bak"
    dll = DST / "drivers/vulkan/vulkana.dll"
    dll_before = sha(dll)
    bak_sha = sha(bak)
    assert bak_sha.startswith(RETAIL_DLL_SHA), bak_sha
    shutil.copyfile(bak, dll)
    dll_after = sha(dll)
    assert dll_after == bak_sha
    print("vulkana.dll retail sha", dll_after, "was", dll_before, flush=True)

    # ---------------- vulkan.ini: UncappedFPS 1 -> 0  (60 fps FIFO), keep FPSLimit/AA
    vk = DST / "drivers/vulkan/vulkan.ini"
    vk_before = vk.read_bytes()
    vk_text = vk_before.decode("latin-1")
    # find the [Misc] section and replace UncappedFPS = 1 inside it only
    m = re.search(r"(?m)^(\s*UncappedFPS\s*=\s*)(\d+)", vk_text)
    assert m, "UncappedFPS key not found in vulkan.ini"
    assert m.group(2) in ("0", "1"), "unexpected UncappedFPS value " + m.group(2)
    if m.group(2) == "1":
        vk_new = vk_text[:m.start(2)] + "0" + vk_text[m.end(2):]
        vk.write_bytes(vk_new.encode("latin-1"))
    else:
        vk_new = vk_text
        print("vulkan.ini UncappedFPS already 0 (resume)", flush=True)
    vk_after = vk.read_bytes()
    assert vk_after.count(b"UncappedFPS = 0") == 1
    aa = re.search(r"(?m)^\s*AntiAliasing\s*=\s*(\d+)", vk_new)
    fpslim = re.search(r"(?m)^\s*FPSLimit\s*=\s*(\d+)", vk_new)
    aa_v = int(aa.group(1)) if aa else None
    fpslim_v = int(fpslim.group(1)) if fpslim else None
    print("vulkan.ini: UncappedFPS 1->0, FPSLimit =", fpslim_v, "AntiAliasing =", aa_v, flush=True)
    assert fpslim_v == 0 and aa_v == 8

    # ---------------- optional camera edit (copy only)
    cfg = DST / "SAVEDATA/config.dat"
    cfg_before = cfg.read_bytes()
    cam_before = cam_fields(cfg_before)
    print("config.dat before:", json.dumps(cam_before), flush=True)
    cam_edit = None
    if camera_all_exterior:
        b = bytearray(cfg_before)
        slots = [6, 5, 3, 4]      # menu choices -> kinds [5,3,6,4]
        kinds = [5, 3, 6, 4]
        struct.pack_into("<4I", b, 0x94, *slots)
        struct.pack_into("<4I", b, 0xAC, *kinds)
        struct.pack_into("<2I", b, 0xA4, 5, 3)  # only dword_7C3CA8[0..2) (next dword is kinds[0])
        cfg.write_bytes(bytes(b))
        cam_edit = {"slots": slots, "kinds": kinds, "last_kind": [5, 3],
                    "camera_slots_after": cam_fields(bytes(b))}
        print("config.dat camera -> all exterior:", json.dumps(cam_edit), flush=True)
    cam_after = cam_fields(cfg.read_bytes())

    src_after = manifest(SRC)
    record = {
        "source": str(SRC), "copy": str(DST),
        "source_before": {"files": before["files"], "bytes": before["bytes"], "tree_sha256": before["tree_sha256"]},
        "source_after": {"files": src_after["files"], "bytes": src_after["bytes"], "tree_sha256": src_after["tree_sha256"]},
        "source_unchanged": before["tree_sha256"] == src_after["tree_sha256"],
        "copy_matches_source_before_edits": same,
        "nfs4_ini_before_sha256": hashlib.sha256(before_ini).hexdigest(),
        "nfs4_ini_after_sha256": sha(ini),
        "vulkana_dll_before_sha256": dll_before,
        "vulkana_dll_after_sha256": dll_after,
        "vulkan_ini_before_sha256": hashlib.sha256(vk_before).hexdigest(),
        "vulkan_ini_after_sha256": hashlib.sha256(vk_after).hexdigest(),
        "vulkan_ini_edits": ["UncappedFPS 1->0 (60 fps FIFO)"],
        "vulkan_ini_UncappedFPS_after": 0,
        "vulkan_ini_FPSLimit": fpslim_v,
        "vulkan_ini_AntiAliasing_after": aa_v,
        "config_dat_before": cam_before,
        "config_dat_after": cam_after,
        "camera_edit": cam_edit,
        "nfs4_exe_sha256": sha(DST / "nfs4.exe"),
        "leftover_processes": leftovers,
    }
    (OUT / "prepare_copy.json").write_text(json.dumps(record, indent=2), encoding="utf-8")
    print(json.dumps({k: v for k, v in record.items() if k not in ("source_before", "source_after")}, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
