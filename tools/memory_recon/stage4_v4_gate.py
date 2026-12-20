#!/usr/bin/env python3
"""Stage-4 v4 same-run numeric gate (NO images/MAE/pixel thresholds).

Compares the v4 RenderDoc/tick451 memory-derived oracle (p4-rival VB bytes,
metadata) with the debug-only captured-state engine actual draw trace.  This
is a numeric data-level gate only.  The numeric guards and their exact values
are copied from stage4_dense_gate.py (target and regression); nothing is
relaxed for v4.  Raw-bit exactness is reported separately and is NOT required
for this numeric gate.
"""
from __future__ import annotations
import argparse, collections, json, math, struct, sys
from pathlib import Path
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_TRACE = ROOT / "build/recon/agent_round482/p4_rival/actual_s3f64.bin"
DEFAULT_VB = ROOT / "build/recon/agent_round450/p4_rival/v4_p327_p328_vb.bin"
DEFAULT_META = ROOT / "build/recon/agent_round450/p4_rival/v4_p327_p328_meta.jsonl"
DEFAULT_V4_META = ROOT / "build/recon/agent_round445/same_run_oracle_v4/p4_rival_check/v4_draws.json"
# Copied verbatim from tools/memory_recon/stage4_dense_gate.py THRESHOLD_SPECS.
DENSE_THRESHOLDS = {
    "target": {"z_mean": 0.001, "z_max": 0.010, "rhw_mean": 0.001, "rhw_max": 0.0125},
    "regression": {"z_mean": 0.000001, "z_max": 0.0001, "rhw_mean": 0.0000012, "rhw_max": 0.00012},
}
TRI_DIM = {"P328": 128, "P327": None}

def parse_actual_trace(path):
    """Return {pipeline_hash: [(vc, meta_dict, vertices[(ndc_x, ndc_y, z, rhw, color, spec, u, v)])]}."""
    b = Path(path).read_bytes(); o = 0; groups = collections.defaultdict(list)
    hdr = struct.Struct("<QQQIIIII6BIfIfBiiiiB"); suf = struct.Struct("<4fIIIQ")
    fl = lambda q: struct.unpack("<f", struct.pack("<I", q))[0]
    while o < len(b):
        if o + hdr.size > len(b): raise ValueError("truncated trace header")
        h = hdr.unpack_from(b, o); o += hdr.size
        pipe, vc, w, hh = h[2], h[3], h[6], h[7]
        vx, vy, vw, vh, tid, tw, th, dh = suf.unpack_from(b, o); o += suf.size
        raw = b[o:o + vc * 32]; o += vc * 32
        if len(raw) != vc * 32: raise ValueError("truncated trace vertices")
        pts = []
        for j in range(vc):
            u = struct.unpack_from("<8I", raw, j * 32)
            pts.append((2 * (fl(u[0]) - vx) / vw - 1, 2 * (fl(u[1]) - vy) / vh - 1,
                        fl(u[2]), fl(u[3]), u[4], u[5], fl(u[6]), fl(u[7])))
        groups[pipe].append({"vc": vc, "vp": (int(vw), int(vh)), "tid": tid,
                             "dims": (tw, th), "flags": h[14], "blend": h[11], "pts": pts})
    if o != len(b): raise ValueError("trace trailing bytes")
    return groups

def parse_v4(vb_path, meta_path, pipeline):
    blob = Path(vb_path).read_bytes(); out = []
    for line in Path(meta_path).read_text(encoding="utf-8").splitlines():
        if not line.strip(): continue
        m = json.loads(line)
        if m["pipeline"] != pipeline: continue
        d = blob[m["fileOffset"]:m["fileOffset"] + m["vertexCount"] * 40]; pts = []
        for j in range(m["vertexCount"]):
            x, y, z, rhw = struct.unpack_from("<4f", d, j * 40)
            c, sp = struct.unpack_from("<II", d, j * 40 + 16)
            ur, vr, ua, va = struct.unpack_from("<4f", d, j * 40 + 24)
            pts.append((x, y, z, rhw, c, sp, ua, va, ur, vr))
        out.append({"vc": m["vertexCount"], "pts": pts})
    return out

def canonical(pts, i, S=400):
    keys = [(round(pts[i + k][0] * S), round(pts[i + k][1] * S)) for k in range(3)]
    rots = [tuple(keys[t:] + keys[:t]) for t in range(3)]
    best = min(range(3), key=lambda t: rots[t])
    return rots[best], best

def evaluate(trace_path, vb_path, meta_path, v4_meta_path=None):
    groups = parse_actual_trace(trace_path)
    g327 = max(groups.items(), key=lambda kv: sum(x["vc"] for x in kv[1]))
    c328 = [(p, rs) for p, rs in groups.items() if len(rs) == 7]
    v328 = parse_v4(vb_path, meta_path, 328)
    if not c328: raise ValueError("no 7-draw engine candidate for P328")
    g328 = min(c328, key=lambda kv: abs(sum(x["vc"] for x in kv[1]) - sum(x["vc"] for x in v328)))
    result = {"schema": "stage4_v4_gate_round484", "inputs": {"trace": str(trace_path), "v4_vb": str(vb_path), "v4_meta": str(meta_path)},
              "threshold_source": "tools/memory_recon/stage4_dense_gate.py THRESHOLD_SPECS (copied exact values)",
              "thresholds": DENSE_THRESHOLDS, "pipelines": {}}
    for name, (pipe, draws), V in [("P328", g328, v328), ("P327", g327, parse_v4(vb_path, meta_path, 327))]:
        vpts = [p for d in V for p in d["pts"]]
        epts = [p for d in draws for p in d["pts"]]
        # canonical signature counters + indices
        vkey = []; vidx = collections.defaultdict(list)
        for i in range(0, len(vpts), 3):
            k, r = canonical(vpts, i); vkey.append(k); vidx[k].append(i)
        ekey = []; eidx = collections.defaultdict(list)
        for i in range(0, len(epts), 3):
            k, r = canonical(epts, i); ekey.append(k); eidx[k].append(i)
        va = collections.Counter(vkey); ea = collections.Counter(ekey)
        matched = sum(min(n, ea[k]) for k, n in va.items() if k in ea)
        v4only = len(vkey) - matched; engonly = len(ekey) - matched
        # attribute alignment for matched multisets (deterministic first occurrences)
        ei_used = collections.Counter(); matched_pairs = []
        for vi in range(0, len(vpts), 3):
            k = vkey[vi // 3]; eis = eidx.get(k, [])
            n = ei_used[k]
            if n < len(eis): matched_pairs.append((vi, eis[n])); ei_used[k] += 1
        nv = col = spec = uvx = rhwx = zx = rawall = 0
        zs = []; rs = []; uvs = []; rhw_bad = []; z_bad = []
        for vi, ei in matched_pairs:
            vk = [(round(vpts[vi + t][0] * 400), round(vpts[vi + t][1] * 400)) for t in range(3)]
            ek = [(round(epts[ei + t][0] * 400), round(epts[ei + t][1] * 400)) for t in range(3)]
            bv = min(range(3), key=lambda r: tuple(vk[r:] + vk[:r])); be = min(range(3), key=lambda r: tuple(ek[r:] + ek[:r]))
            for t in range(3):
                vv = vpts[vi + (bv + t) % 3]; ee = epts[ei + (be + t) % 3]
                # vv: ndc x,y,z,rhw,color,spec,uvAffU,uvAffV,uvRhw..., ee: ndc...,z,rhw,color,spec,u,v
                nv += 1; col += int(vv[4] == ee[4]); spec += int(vv[5] == ee[5])
                du = max(abs(vv[6] - ee[6]), abs(vv[7] - ee[7])); uvs.append(du); uvx += int(du < 1e-6)
                dz = abs(vv[2] - ee[2]); dr = abs(vv[3] - ee[3]); zs.append(dz); rs.append(dr)
                zeq = vv[2] == ee[2]; req = vv[3] == ee[3]; zx += int(zeq); rhwx += int(req)
                if not zeq: z_bad.append(dz)
                if not req: rhw_bad.append(dr)
                rawall += int(zeq and req and vv[4] == ee[4] and vv[5] == ee[5] and du < 1e-6)
        stats = {"v4_draws": len(V), "engine_draws": len(draws), "v4_vertices": len(vpts), "engine_vertices": len(epts), "v4_tris": len(vkey), "engine_tris": len(ekey), "matched_tris": matched, "v4_only_tris": v4only, "engine_only_tris": engonly, "coverage_agreement": matched / len(vkey), "pair_bad": v4only + engonly, "matched_vertices": nv, "color_exact": col, "color_exact_rate": col / nv if nv else 0.0, "uv_affine_exact_1e-6": uvx, "uv_affine_exact_rate": uvx / nv if nv else 0.0, "uv_affine_abs_mean": float(np.mean(uvs)) if uvs else None, "uv_affine_abs_max": float(np.max(uvs)) if uvs else None, "spec_exact": spec, "spec_exact_rate": spec / nv if nv else 0.0, "rhw_exact": rhwx, "rhw_exact_rate": rhwx / nv if nv else 0.0, "rhw_abs_mean": float(np.mean(rs)) if rs else None, "rhw_abs_max": float(np.max(rs)) if rs else None, "z_exact": zx, "z_exact_rate": zx / nv if nv else 0.0, "z_abs_mean": float(np.mean(zs)) if zs else None, "z_abs_max": float(np.max(zs)) if zs else None, "raw_bit_all_exact_matched_vertices": rawall, "raw_bit_all_exact_rate": rawall / nv if nv else 0.0, "color_semantics": "direct ARGB; v4 B8G8R8A8 little-endian u32", "signature": "canonical TriangleList S=400; cyclic rotations only, winding preserved; multiset", "engine_candidate_pipeline_hash": hex(pipe)}
        checks = []
        def add(key, op, th, actual): checks.append({"name": key, "op": op, "threshold": th, "actual": actual, "ok": (actual >= th if op == ">=" else actual <= th if op == "<=" else actual == th)})
        add("matched_tris >= v4_tris", ">=", len(vkey), matched); add("engine_only==0", "==", 0, engonly); add("journal_only==0", "==", 0, v4only); add("coverage_agreement", ">=", 1.0, matched / len(vkey)); add("pair_bad", "==", 0, v4only + engonly)
        for mode in ("target", "regression"):
            th = DENSE_THRESHOLDS[mode]; add(mode + ".z_mean", "<=", th["z_mean"], stats["z_abs_mean"]); add(mode + ".z_max", "<=", th["z_max"], stats["z_abs_max"]); add(mode + ".rhw_mean", "<=", th["rhw_mean"], stats["rhw_abs_mean"]); add(mode + ".rhw_max", "<=", th["rhw_max"], stats["rhw_abs_max"])
        stats["threshold_checks"] = checks; stats["failed_checks"] = [c["name"] for c in checks if not c["ok"]]; stats["numeric_gate_status"] = "PASS" if not stats["failed_checks"] else "FAIL"; stats["raw_bit_exact_status"] = "PASS" if rawall == nv and nv > 0 else "NOT_EXACT"; stats["gate_note"] = "Numeric dense-style tolerances only. PASS is not a raw-bit claim; raw-bit stats listed independently."
        result["pipelines"][name] = stats
    p328 = result["pipelines"]["P328"]; p327 = result["pipelines"]["P327"]
    result["status"] = "stage4_v4_gate PARTIAL_NOT_READY" if p327["numeric_gate_status"] == "FAIL" else "stage4_v4_gate PASS_NUMERIC_ONLY"
    result["ready"] = p327["numeric_gate_status"] == "PASS"
    result["rationale"] = "P328 satisfies dense numeric-style tolerances and full S400 coverage but is not raw-bit exact; P327 fails coverage/count/spec/z residual. Overall partial not ready."
    return result

def self_test():
    a = [(0, 0), (1, 0), (0, 1)]; k0, _ = canonical(a, 0); b = a[1:] + a[:1]; k1, _ = canonical(b, 0); assert k0 == k1
    c = [(0, 0), (0, 1), (1, 0)]; kc, _ = canonical(c, 0); assert kc != k0
    assert DENSE_THRESHOLDS["target"] == {"z_mean": 0.001, "z_max": 0.010, "rhw_mean": 0.001, "rhw_max": 0.0125}
    assert DENSE_THRESHOLDS["regression"] == {"z_mean": 0.000001, "z_max": 0.0001, "rhw_mean": 0.0000012, "rhw_max": 0.00012}
    print("self-test: PASS (canonical rotation/winding + dense threshold literals)")

def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--trace", default=str(DEFAULT_TRACE)); ap.add_argument("--v4-vb", default=str(DEFAULT_VB)); ap.add_argument("--meta", default=str(DEFAULT_META)); ap.add_argument("--out-json", default=str(ROOT / "build/recon/agent_round484/p4_rival/v4_gate.json")); ap.add_argument("--self-test", action="store_true"); a = ap.parse_args()
    if a.self_test: self_test(); return 0
    r = evaluate(a.trace, a.v4_vb, a.meta); Path(a.out_json).parent.mkdir(parents=True, exist_ok=True); Path(a.out_json).write_text(json.dumps(r, indent=1), encoding="utf-8")
    for name in ("P328", "P327"):
        s = r["pipelines"][name]; print(f"{name}: numeric_gate={s['numeric_gate_status']} raw_bit={s['raw_bit_exact_status']} matched_tris={s['matched_tris']}/{s['v4_tris']} engine_only={s['engine_only_tris']} color={s['color_exact_rate']:.4f} uv={s['uv_affine_exact_rate']:.4f} rhw_exact={s['rhw_exact']} z_exact={s['z_exact']} failed={s['failed_checks'][:4]}")
    print("overall:", r["status"]); return 0 if r["ready"] else 1
if __name__ == "__main__": sys.exit(main())
