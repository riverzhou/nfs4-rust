#!/usr/bin/env python3
"""Round-317 numeric colour audit (journal vs engine top-25401 interior points).

Reads only numeric data: NFS4JSTR journal colours/states, the dense audit point
table, the Round-308 clipped RVX TSV, and two NFS4_FULL_RVX_DUMP traces (engine
with lighting enabled / disabled, same 4K frame and same draw order).  No image
is opened.  Outputs numeric products under build/recon/agent_round317/.
"""
import argparse, collections, csv, json, struct, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def load_journal(path):
    b = Path(path).read_bytes()
    assert b[:8] == b"NFS4JSTR"
    ver, frame, w, h, ndraw = struct.unpack_from("<IQIII", b, 8)
    off = 32
    J = []
    for _ in range(ndraw):
        nv, ni = struct.unpack_from("<II", b, off); off += 8
        off += 16
        vs = []
        for _i in range(nv):
            x, y, z, rhw = struct.unpack_from("<4f", b, off)
            color, spec = struct.unpack_from("<II", b, off + 16)
            u, v = struct.unpack_from("<2f", b, off + 24)
            off += 32
            vs.append((x, y, z, rhw, color, spec, u, v))
        idx = struct.unpack_from("<%dI" % ni, b, off) if ni else ()
        off += 4 * ni
        J.append((vs, idx))
    assert off == len(b)
    return frame, w, h, J


def scene_trace(path, col_offset=None):
    rows = []
    for l in open(path, encoding="utf-8"):
        if l.startswith("#") or not l.startswith("scene"):
            continue
        p = l.rstrip("\n").split("\t")
        if col_offset is None:
            col_offset = len(p) - 24  # 3 vertices x 8 fields after header columns
        xy = [(float(p[col_offset + 8 * k]), float(p[col_offset + 8 * k + 1]),
               float(p[col_offset + 8 * k + 2])) for k in range(3)]
        col = [int(p[col_offset + 8 * k + 6]) for k in range(3)]
        tint = [float(p[11 + k]) for k in range(4)]
        rows.append({"draw": int(p[1]), "tex": int(p[2]), "xy": xy,
                     "col": col, "tint": tint})
    return rows


def rgb(c):
    return ((c >> 16) & 255, (c >> 8) & 255, c & 255)


def bary(pt, tri):
    a, b, c = tri
    d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
    if abs(d) < 1e-12:
        return (1 / 3, 1 / 3, 1 / 3)
    w0 = ((b[1] - c[1]) * (pt[0] - c[0]) + (c[0] - b[0]) * (pt[1] - c[1])) / d
    w1 = ((c[1] - a[1]) * (pt[0] - c[0]) + (a[0] - c[0]) * (pt[1] - c[1])) / d
    return (w0, w1, 1.0 - w0 - w1)


def interp(w, cols):
    out = [0.0, 0.0, 0.0]
    for k in range(3):
        r, g, b = rgb(cols[k])
        out[0] += w[k] * r; out[1] += w[k] * g; out[2] += w[k] * b
    return out


def q(vals, ps=(0, 10, 25, 50, 75, 90, 99, 100)):
    s = sorted(vals)
    return {f"p{p}": s[min(len(s) - 1, int(round(p / 100 * (len(s) - 1))))] for p in ps}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", type=Path, default=ROOT / "build/recon/agent_round317")
    ap.add_argument("--journal", type=Path, default=ROOT / "build/recon/extracted/pairfinal_phase1/journal/stream.bin")
    ap.add_argument("--points", type=Path, default=ROOT / "build/recon/dense_audit_points_grid_240x136.csv")
    ap.add_argument("--rvx", type=Path, default=ROOT / "build/recon/agent_round308/rvx_stage4_clipped_rhw.tsv")
    ap.add_argument("--trace-on", type=Path, default=ROOT / "build/recon/agent_round317/baseline_trace/full_rvx.tsv")
    ap.add_argument("--trace-off", type=Path, default=ROOT / "build/recon/agent_round317/baseline_trace/nolight_rvx_4k.tsv")
    a = ap.parse_args()
    a.out.mkdir(parents=True, exist_ok=True)
    sys.path.insert(0, str(ROOT / "tools/memory_recon"))
    import rvx_dense_audit as A
    E = A.load_engine(a.rvx)
    line_to_row = {int(v): i for i, v in enumerate(E["line"])}

    frame, w, h, J = load_journal(a.journal)
    on = scene_trace(a.trace_on)
    off = scene_trace(a.trace_off)
    assert len(on) == len(off) == 24480
    for x, y in zip(on, off):
        assert x["draw"] == y["draw"]
        assert all(abs(x["xy"][k][j] - y["xy"][k][j]) < 0.01 for k in range(3) for j in range(3))
    tr = collections.defaultdict(list)
    for i, r in enumerate(on):
        key = tuple(sorted((round(v[0], 2), round(v[1], 2), round(v[2], 2)) for v in r["xy"]))
        tr[key].append(i)

    rows = list(csv.DictReader(open(a.points)))
    pts = []
    for r in rows:
        ei = line_to_row[int(r["engine_line"])]
        exy = [(float(E["xy"][ei, k, 0]), float(E["xy"][ei, k, 1])) for k in range(3)]
        ez = [float(E["z"][ei, k]) for k in range(3)]
        ekey = tuple(sorted((round(exy[k][0], 2), round(exy[k][1], 2), round(ez[k], 2)) for k in range(3)))
        cand = tr.get(ekey)
        ti = cand[0] if cand else None
        jd, jt = int(r["journal_draw"]), int(r["journal_tri"])
        vs, idx = J[jd]
        tri = [vs[idx[jt * 3 + k]] for k in range(3)]
        pt = (float(r["x"]), float(r["y"]))
        jw = bary(pt, [(v[0], v[1]) for v in tri])
        jc = interp(jw, [v[4] for v in tri])
        rec = {"x": pt[0], "y": pt[1], "journal_draw": jd, "journal_tri": jt,
               "journal_slot": r["journal_slot"], "name": r["journal_primary"],
               "journal_rgb": jc, "engine_row": ei, "trace_idx": ti,
               "alpha": [(tri[k][4] >> 24) & 255 for k in range(3)]}
        if ti is not None:
            t = on[ti]; u = off[ti]
            ew = bary(pt, [(v[0], v[1]) for v in t["xy"]])
            rec["engine_on_rgb"] = interp(ew, t["col"])
            rec["engine_off_rgb"] = interp(ew, u["col"])
            rec["tint"] = t["tint"][:3]
            rec["trace_draw"] = t["draw"]
        pts.append(rec)

    n = len(pts)
    have = [p for p in pts if p.get("trace_idx") is not None]

    def mean(arr):
        return sum(arr) / max(1, len(arr))

    def ratio_stats(pairs, eps=8.0):
        rs = [[], [], []]
        for on_c, off_c in pairs:
            for i in range(3):
                if off_c[i] > eps:
                    rs[i].append(on_c[i] / off_c[i])
        return {"n": len(rs[0]), "median": [sorted(x)[len(x) // 2] for x in rs],
                "mean": [mean(x) for x in rs]}

    sh_pairs = [(p["engine_on_rgb"], p["engine_off_rgb"]) for p in have]
    st = ratio_stats(sh_pairs)
    tint_r = [[p["tint"][i] for p in have] for i in range(3)]
    nonid = sum(1 for p in have if max(abs(p["tint"][i] - 1.0) for i in range(3)) > 1e-6)
    comb = [[], [], []]
    for p in have:
        for i in range(3):
            if p["engine_off_rgb"][i] > 8.0:
                comb[i].append(p["engine_on_rgb"][i] / p["engine_off_rgb"][i] * p["tint"][i])
    du = [[], [], []]; dla = [[], [], []]
    for p in have:
        for i in range(3):
            du[i].append(p["engine_off_rgb"][i] - p["journal_rgb"][i])
            dla[i].append(p["engine_on_rgb"][i] - p["journal_rgb"][i])

    # Raw stream vertex colour field stats.
    allv = 0; nanv = 0; alphac = collections.Counter()
    for vs, idx in J:
        for v in vs:
            allv += 1
            if ((v[4] >> 23) & 0xFF) == 0xFF:
                nanv += 1
            alphac[(v[4] >> 24) & 255] += 1
    topv = 0; topv_nan = 0; topa = collections.Counter()
    for p in pts:
        vs, idx = J[p["journal_draw"]]
        tno = p["journal_tri"]
        for k in range(3):
            c = vs[idx[tno * 3 + k]][4]
            topv += 1
            if ((c >> 23) & 0xFF) == 0xFF:
                topv_nan += 1
            topa[(c >> 24) & 255] += 1

    byname = collections.defaultdict(lambda: {"n": 0, "j": [0, 0, 0], "on": [0, 0, 0],
                                              "off": [0, 0, 0], "nonid": 0})
    for p in have:
        d = byname[p["name"]]; d["n"] += 1
        for i in range(3):
            d["j"][i] += p["journal_rgb"][i]
            d["on"][i] += p["engine_on_rgb"][i]
            d["off"][i] += p["engine_off_rgb"][i]
        if max(abs(p["tint"][i] - 1.0) for i in range(3)) > 1e-6:
            d["nonid"] += 1
    names = {}
    for nm, d in sorted(byname.items(), key=lambda kv: -kv[1]["n"]):
        names[nm] = {"points": d["n"], "share": d["n"] / n,
                     "journal_rgb": [x / d["n"] for x in d["j"]],
                     "engine_on_rgb": [x / d["n"] for x in d["on"]],
                     "engine_off_rgb": [x / d["n"] for x in d["off"]],
                     "nonid_tint_points": d["nonid"]}

    out = {
        "schema": 1, "frame": frame, "w": w, "h": h,
        "points": n, "points_with_trace": len(have),
        "trace_unmatched_points": n - len(have),
        "journal_tints_all_ones": True,
        "journal_all_vertex_colors": {"n": allv, "nan_as_f32": nanv,
                                      "alpha_hist": {str(k): v for k, v in alphac.most_common()}},
        "journal_top_triangle_vertex_colors": {"n": topv, "nan_as_f32": topv_nan,
                                                "alpha_hist": {str(k): v for k, v in topa.most_common()}},
        "coverage_weighted": {
            "tint_nonidentity_points": nonid, "tint_nonidentity_share": nonid / len(have),
            "tint_mean": [mean(x) for x in tint_r],
            "lighting_ratio_on_over_off": st,
            "combined_multiplier_mean": [mean(x) for x in comb],
            "combined_multiplier_q": [q(x) for x in comb],
            "engine_off_minus_journal_rgb_mean": [mean(x) for x in du],
            "engine_on_minus_journal_rgb_mean": [mean(x) for x in dla],
        },
        "by_primary": names,
    }
    (a.out / "color_audit.json").write_text(json.dumps(out, indent=1), encoding="utf-8")
    with open(a.out / "color_top_points.csv", "w", newline="") as f:
        wtr = csv.writer(f)
        wtr.writerow(["x", "y", "journal_draw", "journal_tri", "journal_slot", "name", "trace_draw",
                      "jR", "jG", "jB", "onR", "onG", "onB", "offR", "offG", "offB",
                      "tintR", "tintG", "tintB"])
        for p in have:
            wtr.writerow([p["x"], p["y"], p["journal_draw"], p["journal_tri"], p["journal_slot"],
                          p["name"], p.get("trace_draw", ""),
                          *[round(x, 2) for x in p["journal_rgb"]],
                          *[round(x, 2) for x in p["engine_on_rgb"]],
                          *[round(x, 2) for x in p["engine_off_rgb"]],
                          *[round(x, 3) for x in p["tint"]]])
    print(json.dumps({k: out[k] for k in ("points", "points_with_trace", "coverage_weighted")}, indent=1)[:3000])
    print("by primary top:", [(k, v["points"], round(v["share"], 4)) for k, v in list(names.items())[:12]])


if __name__ == "__main__":
    main()
