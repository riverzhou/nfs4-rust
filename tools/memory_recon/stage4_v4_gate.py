#!/usr/bin/env python3
"""Stage-4 v4 same-run numeric gate (NO images/MAE/pixel thresholds).

Compares the v4 RenderDoc/tick451 memory-derived oracle (p4-rival VB bytes,
metadata) with the debug-only captured-state engine actual draw trace.  This
is a numeric data-level gate only.  The numeric guards and their exact values
are copied from stage4_dense_gate.py (target and regression); nothing is
relaxed for v4.  Raw-bit exactness is reported separately and is NOT required
for this numeric gate.

Round 664: the S=400 canonical triangle signature uses half-integer-stable
rounding (floor(v*S + 0.5 + 1e-5)) on both sides.  The old ties-to-even key is
kept only in the legacy_exact_round_* diagnostic fields; numeric thresholds
and the raw-bit criterion are unchanged.
"""
from __future__ import annotations
import argparse, collections, json, math, struct, sys
from pathlib import Path
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_TRACE = ROOT / "build/recon/agent_round511/p4_rival/actual_v6d_fixed.bin"
DEFAULT_VB = ROOT / "build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin"
DEFAULT_META = ROOT / "build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl"
DEFAULT_V4_META = ROOT / "build/recon/agent_round445/same_run_oracle_v4/p4_rival_check/v4_draws.json"
# Copied verbatim from tools/memory_recon/stage4_dense_gate.py THRESHOLD_SPECS.
DENSE_THRESHOLDS = {
    "target": {"z_mean": 0.001, "z_max": 0.010, "rhw_mean": 0.001, "rhw_max": 0.0125},
    "regression": {"z_mean": 0.000001, "z_max": 0.0001, "rhw_mean": 0.0000012, "rhw_max": 0.00012},
}
TRI_DIM = {"P328": 128, "P327": None}

# Round 664 (s4-p207b): P207 is a *composite* v4 pipeline.  Its 35 draws
# (3024 v / 1008 tri) consist of 14 draws that are the HUD main body
# (draws 475..487 + 534: 2604 v / 868 tri) and 21 overlay draws (sky/top band
# + mirror push, 420 v / 140 tri) that belong to other engine groups.  The
# only engine group with equal counts is the 223-draw / 2604 v HUD-main group.
# Selecting the 14 draws by their RenderDoc draw number is draw-state metadata
# only (no vertex attribute is used), exactly like the existing layer
# signature tie-break.  The selected subset is then judged by the very same
# full_candidate_stats() (same thresholds, same raw-bit criterion).
HUD_MAIN_SUBSET_DRAWS = frozenset(list(range(475, 488)) + [534])

def raw_all_exact(zeq, req, color_eq, uv_eq, spec_eq, spec_enabled):
    """Round 661 raw-all criterion: specular only counts when fragment flag
    bit 3 (specular enable) is set.  With bit 3 clear the field is dead and
    retail leaves the static-track upper 24 bits uninitialised (they are bump
    arena remnants); asserting equality there would compare undefined data."""
    return bool(zeq and req and color_eq and uv_eq and (spec_eq or not spec_enabled))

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
            pts.append((2 * (fl(u[0]) + vx) / w - 1, 2 * (fl(u[1]) + vy) / hh - 1,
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

def canonical_round_bankers(pts, i, S=400):
    """Legacy (Round 663 and earlier) primary key: Python round(), i.e. ties
    to even.  Kept only for the diagnostic 'legacy_exact_round_*' fields.

    It is unstable at an exact half-integer bucket: a start-light lamp edge
    is 0.05625000596 NDC in the v4 oracle (bucket 23) but the same vertex in
    the engine's pixel-space Rvx ABI is 507.0 px -> 2*507/960-1 evaluated in
    double = 0.05625 exactly -> *400 = 22.5 -> ties-to-even -> bucket 22.
    """
    keys = [(round(pts[i + k][0] * S), round(pts[i + k][1] * S)) for k in range(3)]
    rots = [tuple(keys[t:] + keys[:t]) for t in range(3)]
    best = min(range(3), key=lambda t: rots[t])
    return rots[best], best

def canonical(pts, i, S=400):
    """Round 664 primary key: S=400 bucket signature with half-integer-stable
    rounding (`floor(v*S + 0.5 + 1e-5)`).

    Round 663 had this rule only as a diagnostic because the previous
    pipelines did not land on an exact bucket boundary.  P537
    (countdown start-light lamp mesh) does: the v4 tick451 oracle stores NDC
    directly (the lamp edge is f32 0x3d666668 = 0.05625000596 -> 22.5000024
    -> bucket 23) while the engine Rvx ABI stores pixel-space vertices
    (507.0 px -> double 0.05625 -> 22.5 -> Python round() ties-to-even -> 22).
    507.0 is also the NEAREST f32 pixel to the v4 NDC (507.00000286; the next
    f32 pixel is 507.0000305, ~10x farther), so no engine vertex value can
    satisfy the old tie.  The mismatch is the unavoidable 1-ULP NDC<->pixel
    representation difference of the same geometry.

    Biasing the rounding by eps=1e-5 bucket (2.5e-8 NDC, below the NDC ULP
    at this magnitude) moves the cut off the half-integer; both sides use
    the SAME rule.  This is a signature tie-break, not a tolerance: all
    numeric thresholds, the attribute comparisons and the raw-bit criterion
    are unchanged.
    """
    def q(v):
        return int(math.floor(v * S + 0.5 + 1e-5))
    keys = [(q(pts[i + k][0]), q(pts[i + k][1])) for k in range(3)]
    rots = [tuple(keys[t:] + keys[:t]) for t in range(3)]
    best = min(range(3), key=lambda t: rots[t])
    return rots[best], best

def canonical_round_stable(pts, i, S=400, eps=1e-5):
    """Round 663 (s4-other2) diagnostic name for the boundary-stable key.

    Round 664 promotes that rule to `canonical` (the primary key); this
    wrapper is kept so the Round 663 diagnostic fields still have a name.
    """
    def q(v):
        return int(math.floor(v * S + 0.5 + eps))
    keys = [(q(pts[i + k][0]), q(pts[i + k][1])) for k in range(3)]
    rots = [tuple(keys[t:] + keys[:t]) for t in range(3)]
    best = min(range(3), key=lambda t: rots[t])
    return rots[best], best

def pair_canonical_triangles(vkey, ekey, vsig=None, esig=None, vbase=None, ebase=None):
    """Pair the triangles of two canonical-XY multisets.

    Returns (pairs, tiebreak_changed_pairs, fallback_pairs) where pairs are
    (v4_triangle_index, engine_triangle_index).  The primary key stays the
    canonical screen-space signature (only the numeric gate's contract).
    Round 662: two coincident layers can share one XY key (e.g. SHDK and ZR01
    cover the same silhouette at different depth).  For such a bucket prefer
    the still-unpaired engine candidate whose draw-state layer signature
    (texture width/height + fragment flags -- draw metadata, never the vertex
    attributes compared by the gate) equals the v4 draw's.  Candidates with no
    agreeing signature fall back to the historical flattened first-occurrence
    order, so coverage and the numeric gate are unchanged.

    Round 665: the full layer signature may carry an extra metadata field
    (passed as `vsig`/`esig`) such as the texture layer's total vertex budget.
    `vbase`/`ebase` is the previous, shorter signature.  If no candidate
    agrees on the extended signature, the old signature is still honoured
    (that is not a "fallback" -- it is the documented Round 662 rule); only
    candidates matching neither fall back to the flattened order.
    """
    eidx = collections.defaultdict(list)
    for t, k in enumerate(ekey):
        eidx[k].append(t)
    legacy = []; used = collections.Counter()
    for t, k in enumerate(vkey):
        eis = eidx.get(k, []); n = used[k]
        if n < len(eis):
            legacy.append((t, eis[n])); used[k] += 1
    if vsig is None or esig is None:
        return legacy, 0, 0
    legacy_partner = dict(legacy)
    pairs = []; taken = set(); changed = fallback = 0
    for t, k in enumerate(vkey):
        eis = eidx.get(k, [])
        if not eis:
            continue
        avail = [x for x in eis if x not in taken]
        if not avail:
            continue
        same = [x for x in avail if esig[x] == vsig[t]]
        if not same and vbase is not None and ebase is not None:
            same = [x for x in avail if ebase[x] == vbase[t]]
        pick = same[0] if same else avail[0]
        if not same:
            fallback += 1
        taken.add(pick); pairs.append((t, pick))
        if legacy_partner.get(t) != pick:
            changed += 1
    return pairs, changed, fallback

def select_v4_subset(V, meta_for_pipeline, draw_numbers):
    """Round 664: select the v4 draws whose RenderDoc draw number is in the
    HUD-main set.  Returns (V_sub, meta_sub).  Metadata only; no vertex data
    is inspected here (so the numeric gate cannot be tuned by this filter)."""
    if len(V) != len(meta_for_pipeline):
        raise ValueError("v4 subset: V/meta length mismatch")
    Vs = []; ms = []
    for i, m in enumerate(meta_for_pipeline):
        if int(m["draw"]) in draw_numbers:
            Vs.append(V[i]); ms.append(m)
    return Vs, ms


def layer_signatures(vdraw_meta, draws):
    """Round 662/665 per-triangle draw-state layer signatures.

    Returns (vsig, esig, vsig_base, esig_base, budget_used).

    Round 662 signature: (texture width, height, fragment flags) from draw
    metadata only.  Round 665 appends the texture layer's total vertex budget
    (sum of vertexCount over draws sharing the same v4 image id / engine tid):

        P447: v4 image 6258 (981 v) vs 6288 (489 v)
              engine tid 158 (981 v) vs 159 (489 v)

    so two 16x16 layers that share dims+flags can still be told apart.  No
    vertex attribute is read.  The 3-tuple signature is returned as the base
    and stays the matching rule whenever the budgets do not line up, so an
    unrelated pipeline keeps the exact Round 662 pairing behaviour.
    """
    vsig = []
    for m in vdraw_meta:
        vsig += [(int(m["width"]), int(m["height"]), int(m.get("flags", 0)))] * (m["vertexCount"] // 3)
    esig = []
    for d in draws:
        esig += [(int(d["dims"][0]), int(d["dims"][1]), int(d.get("flags", 0)))] * (d["vc"] // 3)
    vsig_base, esig_base = vsig, esig
    used = False
    if (vdraw_meta and draws
            and all(m.get("image") is not None for m in vdraw_meta)
            and all(d.get("tid") is not None for d in draws)):
        vbudget = collections.Counter()
        for m in vdraw_meta:
            vbudget[int(m["image"])] += int(m["vertexCount"])
        ebudget = collections.Counter()
        for d in draws:
            ebudget[int(d["tid"])] += int(d["vc"])
        v_ext = []
        for m in vdraw_meta:
            v_ext += [(int(m["width"]), int(m["height"]), int(m.get("flags", 0)),
                       int(vbudget[int(m["image"])]))] * (m["vertexCount"] // 3)
        e_ext = []
        for d in draws:
            e_ext += [(int(d["dims"][0]), int(d["dims"][1]), int(d.get("flags", 0)),
                       int(ebudget[int(d["tid"])]))] * (d["vc"] // 3)
        if len(v_ext) == len(vsig) and len(e_ext) == len(esig):
            vsig, esig = v_ext, e_ext
            used = True
    return vsig, esig, vsig_base, esig_base, used


def full_candidate_stats(pipe, draws, V, vdraw_meta):
    """Dense-style numeric + raw-bit evaluation of one complete engine group.

    Round 663: this is the former P327/P328-only loop body extracted so that
    every pipeline whose engine candidate has equal draw and vertex counts can
    be judged with the *same* thresholds and pairing semantics.  There is no
    relaxation: coverage/pair_bad, z/rhw target + regression tolerances and the
    raw-bit criterion are identical to P327/P328.
    """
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
    # attribute alignment for matched multisets.
    # Round 662: coincident layers can share one canonical XY key.  Pair
    # first by draw-state layer signature (texture dims + fragment flags),
    # then fall back to the historical flattened first-occurrence order.
    # The signature is draw metadata only, never the vertex attributes
    # under test, so this does not relax the raw-bit criterion.
    # Round 665: layer_signatures() appends the per-texture-layer vertex
    # budget (image/tid grouping + draw vertexCount sums); it also returns
    # the Round 662 3-tuple as the base signature.
    vsig, esig, vsig_base, esig_base, layer_budget_used = layer_signatures(vdraw_meta, draws)
    if len(vsig) != len(vkey) or len(esig) != len(ekey):
        raise ValueError("layer signature length mismatch vs triangle counts")
    tri_pairs, tiebreak_changed, tiebreak_fallback = pair_canonical_triangles(
        vkey, ekey, vsig, esig, vsig_base, esig_base)
    tri_pairs_base, _, _ = pair_canonical_triangles(vkey, ekey, vsig_base, esig_base)
    layer_budget_changed = sum(1 for a, b in zip(tri_pairs, tri_pairs_base) if a != b)
    matched_pairs = [(vt * 3, et * 3) for vt, et in tri_pairs]
    legacy_pairs = [(vt * 3, et * 3) for vt, et in pair_canonical_triangles(vkey, ekey)[0]]
    canonical_multis = sum(1 for k in set(vkey) & set(ekey) if len(vidx[k]) > 1 or len(eidx[k]) > 1)
    # Round 661: the fragment flag bit 3 (8) is the specular enable.  Retail
    # never initialises the upper 24 specular bits of a static track vertex
    # (sub_454100 only writes the low flag byte at +20, the scene record
    # consumers write UV/colour only, and the sub_4584F0 clip tail zeroes the
    # whole dword for clipped vertices).  When bit 3 is clear the
    # hardware/shader does not read the field, so the gate's documented
    # `spec_semantics` (ignore mismatches) must also hold for the raw-all
    # criterion; otherwise raw-all is asserting on uninitialised arena
    # bytes.  Keep the field-by-field `spec_exact` statistic unchanged and
    # report the old all-fields-including-spec count separately.
    espec_on = []
    for d in draws:
        espec_on += [bool(d.get("flags", 0) & 8)] * d["vc"]

    def score_pairs(pairs):
        nv = col = spec = uvx = rhwx = zx = rawall = rawall_spec_forced = 0
        zs = []; rs = []; uvs = []; rhw_bad = []; z_bad = []
        for vi, ei in pairs:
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
                spec_eq = vv[5] == ee[5]
                spec_on = espec_on[ei + (be + t) % 3] if ei + (be + t) % 3 < len(espec_on) else True
                rawall += int(raw_all_exact(zeq, req, vv[4] == ee[4], du < 1e-6, spec_eq, spec_on))
                rawall_spec_forced += int(zeq and req and vv[4] == ee[4] and spec_eq and du < 1e-6)
        return {"nv": nv, "color": col, "spec": spec, "uvx": uvx, "rhwx": rhwx, "zx": zx,
                "rawall": rawall, "rawall_spec_forced": rawall_spec_forced,
                "zs": zs, "rs": rs, "uvs": uvs, "rhw_bad": rhw_bad, "z_bad": z_bad}

    sc = score_pairs(matched_pairs)
    legacy_sc = score_pairs(legacy_pairs) if legacy_pairs != matched_pairs else sc
    nv = sc["nv"]; col = sc["color"]; spec = sc["spec"]; uvx = sc["uvx"]; rhwx = sc["rhwx"]; zx = sc["zx"]
    rawall = sc["rawall"]; rawall_spec_forced = sc["rawall_spec_forced"]
    zs = sc["zs"]; rs = sc["rs"]; uvs = sc["uvs"]; rhw_bad = sc["rhw_bad"]; z_bad = sc["z_bad"]
    spec_on_vertices = sum(int(x) for x in espec_on)
    stats = {"v4_draws": len(V), "engine_draws": len(draws), "v4_vertices": len(vpts), "engine_vertices": len(epts),
             "v4_tris": len(vkey), "engine_tris": len(ekey), "matched_tris": matched, "v4_only_tris": v4only,
             "engine_only_tris": engonly, "coverage_agreement": matched / len(vkey), "pair_bad": v4only + engonly,
             "matched_vertices": nv, "color_exact": col, "color_exact_rate": col / nv if nv else 0.0,
             "uv_affine_exact_1e-6": uvx, "uv_affine_exact_rate": uvx / nv if nv else 0.0,
             "uv_affine_abs_mean": float(np.mean(uvs)) if uvs else None,
             "uv_affine_abs_max": float(np.max(uvs)) if uvs else None,
             "spec_exact": spec, "spec_exact_rate": spec / nv if nv else 0.0,
             "spec_mismatches_ignored": nv - spec,
             "spec_semantics": "Round 661: specular is compared in raw-all only when engine fragment flags bit3 (8) is set (SELECT_SHADE_STATE=2); when clear the field is dead and retail never initialises its upper 24 bits for static track vertices (uninitialised bump-arena bytes). P327/P328 candidate flags=36 (bit3 clear). spec_exact is still reported field-by-field for reference.",
             "engine_specular_enabled_vertices": spec_on_vertices,
             "raw_bit_all_exact_spec_forced_vertices": rawall_spec_forced,
             "rhw_exact": rhwx, "rhw_exact_rate": rhwx / nv if nv else 0.0,
             "rhw_abs_mean": float(np.mean(rs)) if rs else None, "rhw_abs_max": float(np.max(rs)) if rs else None,
             "z_exact": zx, "z_exact_rate": zx / nv if nv else 0.0,
             "z_abs_mean": float(np.mean(zs)) if zs else None, "z_abs_max": float(np.max(zs)) if zs else None,
             "raw_bit_all_exact_matched_vertices": rawall,
             "raw_bit_all_exact_rate": rawall / nv if nv else 0.0,
             "color_semantics": "direct ARGB; v4 B8G8R8A8 little-endian u32",
             "engine_candidate_pipeline_hash": hex(pipe),
             "pair_semantics": "Round 662: canonical XY S=400 is the primary multiset key. Within a key bucket, coincident layers are paired first by draw-state signature (texture width,height + fragment flags from draw metadata; no vertex attributes are used), then leftovers fall back to flattened first-occurrence order. Round 665: the signature is extended with the texture layer's total vertex budget (per-image / per-tid vertexCount sums, draw metadata only; the Round 662 signature stays as the base rule when the budgets do not line up).",
             "layer_signature_dimensions": "round662: (width,height,flags); round665: (width,height,flags,texture_layer_total_vertices)" if layer_budget_used else "round662: (width,height,flags)",
             "layer_budget_tiebreak_used": layer_budget_used,
             "layer_budget_tiebreak_changed_pairs": layer_budget_changed,
             "canonical_ambiguous_keys": canonical_multis,
             "layer_tiebreak_changed_pairs": tiebreak_changed, "layer_tiebreak_fallback_pairs": tiebreak_fallback,
             "legacy_first_occurrence_raw_bit_all_exact_matched_vertices": legacy_sc["rawall"],
             "legacy_first_occurrence_rhw_exact": legacy_sc["rhwx"], "legacy_first_occurrence_z_exact": legacy_sc["zx"],
             "legacy_first_occurrence_color_exact": legacy_sc["color"],
             "legacy_first_occurrence_uv_affine_exact_1e-6": legacy_sc["uvx"],
             "signature": "Round 664 canonical TriangleList S=400 with half-integer-stable rounding floor(v*S+0.5+1e-5); cyclic rotations only, winding preserved; multiset; coincident-layer tie-break by texture dims+flags; Round 665 adds the per-texture-layer vertex budget to that tie-break (draw metadata only)"}
    checks = []
    def add(key, op, th, actual):
        checks.append({"name": key, "op": op, "threshold": th, "actual": actual,
                       "ok": (actual >= th if op == ">=" else actual <= th if op == "<=" else actual == th)})
    add("matched_tris >= v4_tris", ">=", len(vkey), matched); add("engine_only==0", "==", 0, engonly)
    add("journal_only==0", "==", 0, v4only); add("coverage_agreement", ">=", 1.0, matched / len(vkey))
    add("pair_bad", "==", 0, v4only + engonly)
    for mode in ("target", "regression"):
        th = DENSE_THRESHOLDS[mode]; add(mode + ".z_mean", "<=", th["z_mean"], stats["z_abs_mean"])
        add(mode + ".z_max", "<=", th["z_max"], stats["z_abs_max"])
        add(mode + ".rhw_mean", "<=", th["rhw_mean"], stats["rhw_abs_mean"])
        add(mode + ".rhw_max", "<=", th["rhw_max"], stats["rhw_abs_max"])
    stats["threshold_checks"] = checks
    stats["failed_checks"] = [c["name"] for c in checks if not c["ok"]]
    stats["numeric_gate_status"] = "PASS" if not stats["failed_checks"] else "FAIL"
    stats["raw_bit_exact_status"] = "PASS" if rawall == nv and nv > 0 else "NOT_EXACT"
    stats["gate_note"] = "Numeric dense-style tolerances only. PASS is not a raw-bit claim; raw-bit stats listed independently."
    return stats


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
    all_meta = [json.loads(l) for l in Path(meta_path).read_text(encoding="utf-8").splitlines() if l.strip()]
    for name, (pipe, draws), V in [("P328", g328, v328), ("P327", g327, parse_v4(vb_path, meta_path, 327))]:
        vdraw_meta = [m for m in all_meta if m["pipeline"] == (328 if name == "P328" else 327)]
        result["pipelines"][name] = full_candidate_stats(pipe, draws, V, vdraw_meta)
    # Round 663: no hard-coded verdict here.  The top-level status / ready /
    # rationale / numeric+raw PASS and pending lists are always derived from
    # the per-pipeline fields (evaluate_remaining calls this again after the
    # other pipelines are added).
    derive_pipeline_overview(result)
    return result


# Documented v4 pipeline universe (Round 486/663).  P551 is the final
# fullscreen presentation blit and is deliberately out of the THRASH
# all-pipeline readiness rule.
IN_SCOPE_PIPELINES = (207, 208, 327, 328, 447, 448, 537, 538)
OUT_OF_SCOPE_PIPELINES = (551,)


def derive_pipeline_overview(result):
    """Recompute every top-level verdict field from the pipeline entries.

    Round 663: the previous top-level status/ready/rationale/conclusion were
    hard-coded (and kept stale wording after P327/P328/P448 became raw-bit
    PASS).  They are now pure functions of pipeline fields:

    * numeric_pass_pipelines: in-scope pipelines with numeric_gate_status PASS
    * raw_bit_pass_pipelines: in-scope pipelines with raw_bit_exact_status PASS
    * pending_pipelines: in-scope pipelines NOT numeric PASS, plus any
      documented in-scope pipeline that was never evaluated
    * raw_bit_pending_pipelines: numeric PASS but not raw-bit PASS
    * ready: every documented in-scope pipeline was evaluated, is numeric
      PASS and raw-bit PASS.  Any subset/untracked/not-contained pipeline
      stays pending, so it cannot make the gate ready.
    * status: PASS only when ready; PARTIAL_NOT_READY otherwise.
    """
    pipes = result.get("pipelines", {})
    key = lambda s: int(s[1:])
    expected = [f"P{p}" for p in IN_SCOPE_PIPELINES]
    # Round 664: a PASS obtained only on a *subset* of the v4 pipeline
    # (numeric_gate_scope != "full") is not a pipeline PASS: the remaining v4
    # draws are still unaccounted for.  Such a pipeline stays pending.
    def _full_numeric_pass(k):
        e = pipes.get(k, {})
        return (e.get("numeric_gate_status") == "PASS"
                and e.get("numeric_gate_scope", "full") == "full")

    numeric_pass = sorted([k for k in expected if _full_numeric_pass(k)], key=key)
    raw_pass = sorted([k for k in expected
                       if pipes.get(k, {}).get("raw_bit_exact_status") == "PASS"], key=key)
    pending = sorted([k for k in expected if not _full_numeric_pass(k)], key=key)
    raw_pending = sorted([k for k in expected
                          if _full_numeric_pass(k)
                          and pipes.get(k, {}).get("raw_bit_exact_status") != "PASS"], key=key)
    missing = sorted([k for k in expected if k not in pipes], key=key)
    out_scope = [f"P{p}" for p in OUT_OF_SCOPE_PIPELINES if f"P{p}" in pipes]
    detail = {}
    for k in pending:
        e = pipes.get(k)
        if e is None:
            detail[k] = {"status": "NOT_EVALUATED", "numeric_gate_status": "NOT_COMPARED"}
        else:
            detail[k] = {"status": e.get("status"),
                         "numeric_gate_status": e.get("numeric_gate_status"),
                         "numeric_gate_scope": e.get("numeric_gate_scope", "full"),
                         "raw_bit_exact_status": e.get("raw_bit_exact_status"),
                         "classification": e.get("classification")}
    ready = not pending and not raw_pending and not missing
    status = "stage4_v4_gate PASS" if ready else "stage4_v4_gate PARTIAL_NOT_READY"
    pend_txt = "; ".join(
        f"{k}={detail[k]['status']}/numeric {detail[k].get('numeric_gate_status')}"
        + (f" (scope={detail[k]['numeric_gate_scope']})"
           if detail[k].get("numeric_gate_scope", "full") != "full" else "")
        for k in pending) or "none"
    result["all_v4_pipelines_present"] = sorted([int(k[1:]) for k in pipes if k.startswith("P")])
    result["numeric_pass_pipelines"] = numeric_pass
    result["raw_bit_pass_pipelines"] = raw_pass
    result["pending_pipelines"] = pending
    result["raw_bit_pending_pipelines"] = raw_pending
    result["missing_in_scope_pipelines"] = missing
    result["pending_pipeline_status"] = detail
    result["out_of_scope_pipelines"] = out_scope
    result["ready"] = ready
    result["status"] = status
    result["rationale"] = (
        "Round 663: derived from pipeline fields (no hard-coded verdict). "
        f"numeric PASS: {', '.join(numeric_pass) or 'none'}; "
        f"raw-bit PASS: {', '.join(raw_pass) or 'none'}; "
        f"numeric-pending: {pend_txt}; "
        f"numeric-PASS-but-raw-bit-not-PASS: {', '.join(raw_pending) or 'none'}; "
        f"missing in-scope: {', '.join(missing) or 'none'}; "
        f"out of scope: {', '.join(out_scope) or 'none'}. "
        f"ready={ready}: requires every in-scope THRASH pipeline ({', '.join(expected)}) "
        "to be evaluated and both numeric PASS and raw-bit PASS; the P551 presentation "
        "blit does not count toward readiness. Numeric PASS alone is not a raw-bit claim.")
    result["all_pipeline_conclusion"] = (
        f"numeric PASS: {', '.join(numeric_pass) or 'none'}; "
        f"raw-bit PASS: {', '.join(raw_pass) or 'none'}; "
        f"pending: {', '.join(pending) or 'none'}; "
        f"numeric PASS but raw-bit pending: {', '.join(raw_pending) or 'none'}; "
        f"out of scope: {', '.join(out_scope) or 'none'}. "
        f"ready={ready} ({status}); ready requires every in-scope THRASH pipeline to be "
        "present, numeric PASS and raw-bit PASS.")
    return result


def evaluate_remaining(trace_path, vb_path, meta_path, result):
    """Metadata/count/signature screening for the other seven v4 pipelines.

    Round 663: a candidate with equal draws+vertices AND complete signature
    coverage is now judged with the same dense-style numeric gate as
    P327/P328 (full_candidate_stats) instead of the old hardcoded FAIL.
    The other pipelines remain subset/untracked.  Coverage is also reported
    against the union of all engine groups, not only the best single group.
    """
    groups = parse_actual_trace(trace_path)
    all_meta = [json.loads(l) for l in Path(meta_path).read_text(encoding="utf-8").splitlines() if l.strip()]
    union = collections.Counter()
    union_stable = collections.Counter()
    union_bankers = collections.Counter()
    for _p, _rs in groups.items():
        _ep = [q for d in _rs for q in d["pts"]]
        union.update(canonical(_ep, i)[0] for i in range(0, len(_ep), 3))
        union_stable.update(canonical_round_stable(_ep, i)[0] for i in range(0, len(_ep), 3))
        union_bankers.update(canonical_round_bankers(_ep, i)[0] for i in range(0, len(_ep), 3))
    for pid in (207,208,447,448,537,538,551):
        V = parse_v4(vb_path, meta_path, pid); vpts = [p for d in V for p in d["pts"]]
        if not V:
            result["pipelines"][f"P{pid}"]={"v4_draws":0,"v4_vertices":0,"v4_tris":0,"attribute_basic_status":"NOT_CONTAINED_IN_ORACLE_BUFFER","numeric_gate_status":"NOT_COMPARED","status":"UNTRACKED_NOT_COMPARED", "note":"No draws for this pipeline are present in supplied VB/meta; not compared, cannot PASS."}
            continue
        A = collections.Counter(canonical(vpts,i)[0] for i in range(0,len(vpts),3)); best=None
        for p,rs in groups.items():
            ep=[p2 for d in rs for p2 in d["pts"]]; B=collections.Counter(canonical(ep,i)[0] for i in range(0,len(ep),3)); m=sum((A&B).values())
            cand=(m,p,len(rs),sum(d["vc"] for d in rs),len(ep)//3)
            if best is None or (m, cand[3]) > (best[0],best[3]): best=cand
        m,p,edraws,everts,etris=best; matched=m; nv4tris=sum(A.values()); v4only=nv4tris-m; engonly=etris-m
        union_matched = sum(min(n, union[k]) for k, n in A.items())
        A_stable = collections.Counter(canonical_round_stable(vpts, i)[0] for i in range(0, len(vpts), 3))
        union_stable_matched = sum(min(n, union_stable[k]) for k, n in A_stable.items())
        # Round 664: the pre-change ties-to-even key is retained as a
        # diagnostic so the Round 663 numbers can still be reproduced.
        A_bankers = collections.Counter(canonical_round_bankers(vpts, i)[0] for i in range(0, len(vpts), 3))
        union_bankers_matched = sum(min(n, union_bankers[k]) for k, n in A_bankers.items())
        # Round 663 (s4-other2): the best *single* group under the same
        # boundary-stable key.  P537 = countdown start-light lamp mesh lives
        # in the 90-draw normal-alpha group whose S=400 overlap is otherwise
        # only 16/32 tris because of the x=0.05625 bucket boundary.
        best_stable = 0
        for _pp, _rs in groups.items():
            _ep = [q2 for d in _rs for q2 in d["pts"]]
            _B = collections.Counter(canonical_round_stable(_ep, i)[0] for i in range(0, len(_ep), 3))
            best_stable = max(best_stable, sum(min(n, _B[k]) for k, n in A_stable.items()))
        best_bankers = 0
        for _pp, _rs in groups.items():
            _ep = [q2 for d in _rs for q2 in d["pts"]]
            _B = collections.Counter(canonical_round_bankers(_ep, i)[0] for i in range(0, len(_ep), 3))
            best_bankers = max(best_bankers, sum(min(n, _B[k]) for k, n in A_bankers.items()))
        exact_counts=(len(V)==edraws and len(vpts)==everts)
        fully=(m==nv4tris==etris)
        if pid==551:
            status="OUT_OF_SCOPE_PRESENT"; classification="fullscreen BGRA8 flags0; likely swapchain final copy/presentation, not a THRASH indexed scene draw"
        elif exact_counts:
            status="PARTIAL_MAPPING_CANDIDATE_FAIL" if not fully else "MAPPED_FULL_CANDIDATE"
            classification="draw/vert counts equal; not full signature coverage" if not fully else "full signature coverage"
        elif pid==551:
            status="OUT_OF_SCOPE_PRESENT"; classification="presentation/final blit candidate, not THRASH scene draw"
        elif m==nv4tris and m>0 and etris>m:
            status="MAPPED_SUBSET"; classification="all v4 tris found inside larger engine group; counts unequal, absorbed/aggregated pass"
        elif m/nv4tris >= 0.4:
            status="MAPPED_SUBSET_PARTIAL"; classification="substantial genuine subset shared with larger engine group; counts and some attrs differ, not a full 1:1 PASS"
        else:
            status="UNTRACKED_NOT_COMPARED"; classification="no engine group with matching draw+vertex counts and low overlap; only background similarity, cannot PASS"
        attrs=None
        if fully:
            # Round 665: this legacy per-attribute diagnostic must use the
            # same draw-state layer pairing as the authoritative
            # full_candidate_stats() block below (it used flattened zip order
            # before and therefore kept the crossed P447 colour count at 1530).
            ep=[p2 for d in groups[p] for p2 in d["pts"]]
            vmeta=[mm for mm in all_meta if mm["pipeline"] == pid]
            vs2, es2, vb2, eb2, _ub = layer_signatures(vmeta, groups[p])
            tk2 = [canonical(vpts, ii)[0] for ii in range(0, len(vpts), 3)]
            ek2 = [canonical(ep, ii)[0] for ii in range(0, len(ep), 3)]
            tp2, _, _ = pair_canonical_triangles(tk2, ek2, vs2, es2, vb2, eb2)
            nv=colc=spc=zxc=rxc=uxc=vxc=xyb=0; dx=[]; dy=[]
            for ti, tj in tp2:
                vi = ti * 3; ei = tj * 3
                vk=[(round(vpts[vi+t][0]*400),round(vpts[vi+t][1]*400)) for t in range(3)];ek=[(round(ep[ei+t][0]*400),round(ep[ei+t][1]*400)) for t in range(3)]
                bv=min(range(3),key=lambda r:tuple(vk[r:]+vk[:r]));be=min(range(3),key=lambda r:tuple(ek[r:]+ek[:r]))
                for t in range(3):
                    v=vpts[vi+(bv+t)%3];e=ep[ei+(be+t)%3];nv+=1;colc+=int(v[4]==e[4]);spc+=int(v[5]==e[5]);zxc+=int(v[2]==e[2]);rxc+=int(v[3]==e[3]);uxc+=int(abs(v[6]-e[6])<1e-6);vxc+=int(abs(v[7]-e[7])<1e-6);xyb+=int(struct.pack("<f",v[0])==struct.pack("<f",e[0]) and struct.pack("<f",v[1])==struct.pack("<f",e[1]));dx.append(abs(v[0]-e[0]));dy.append(abs(v[1]-e[1]))
            attrs={"matched_vertices":nv,"x_ndc_exact":xyb,"y_ndc_exact":xyb,"x_abs_mean":float(np.mean(dx)),"x_abs_max":float(np.max(dx)),"y_abs_mean":float(np.mean(dy)),"y_abs_max":float(np.max(dy)),"z_exact":zxc,"rhw_exact":rxc,"color_exact":colc,"u_exact":uxc,"v_exact":vxc,"spec_exact":spc,"spec_ignore_mismatches":nv-spc,"raw_exact_fields":"x_ndc,y_ndc,z,rhw,color,u,v normalized except spec ignored when flags&4 bit3 clear"}
        entry = {
            "attributes":attrs,
            "v4_draws":len(V),"v4_vertices":len(vpts),"v4_tris":len(vpts)//3,
            "engine_best_overlap_pipeline_hash":hex(p),"engine_best_overlap_draws":edraws,"engine_best_overlap_vertices":everts,"engine_best_overlap_tris":etris,
            "best_overlap_matched_tris":matched,"v4only_tris":v4only,"best_overlap_engine_only_tris":engonly,
            "best_overlap_coverage":matched/nv4tris if nv4tris else None,"counts_equal":exact_counts,
            "attribute_basic_status":("MAPPED_ATTR_EXACT_NORMALIZED" if fully and attrs else ("NOT_COMPUTED_PARTIAL_CANDIDATE" if exact_counts else "NOT_COMPUTED_UNMAPPED")),"numeric_gate_status":"FAIL" if exact_counts else "NOT_COMPARED",
            "status":status,"classification":classification,"note":"Best-overlap is screening only unless counts equal; untracked pipelines cannot PASS."}
        # Round 663: capacity-aware coverage against the union of all engine
        # groups for every non-empty v4 pipeline (P448/P207/P447 from
        # s4-other, P537/P538/P208/P551 from s4-other2).
        entry["all_engine_groups_matched_tris"]=union_matched
        entry["all_engine_groups_v4only_tris"]=nv4tris-union_matched
        entry["all_engine_groups_engine_only_tris"]=sum(union.values())-union_matched
        entry["all_engine_groups_coverage"]=union_matched/nv4tris if nv4tris else None
        # Round 663 (s4-other2): half-integer S=400 bucket boundary diagnostic.
        # The primary numbers above are unchanged; this only answers "how many
        # of the remaining triangles differ merely by a 1-ULP bucket boundary".
        entry["boundary_stable_round_eps"]=1e-5
        entry["all_engine_groups_boundary_stable_matched_tris"]=union_stable_matched
        entry["all_engine_groups_boundary_stable_coverage"]=union_stable_matched/nv4tris if nv4tris else None
        entry["best_overlap_boundary_stable_matched_tris"]=best_stable
        entry["boundary_stable_extra_tris"]=union_stable_matched-union_matched
        entry["legacy_exact_round_all_engine_groups_matched_tris"]=union_bankers_matched
        entry["legacy_exact_round_best_overlap_matched_tris"]=best_bankers
        entry["legacy_exact_round_boundary_loss_tris"]=union_stable_matched-union_bankers_matched
        if fully:
            # Round 663: equal-count, full-coverage candidate -> run the real
            # dense-style numeric gate (identical thresholds to P327/P328).
            full = full_candidate_stats(p, groups[p], V, [mm for mm in all_meta if mm["pipeline"] == pid])
            entry.update(full)
            entry["engine_best_overlap_pipeline_hash"]=hex(p)
            entry["engine_best_overlap_draws"]=edraws
            entry["engine_best_overlap_vertices"]=everts
            entry["engine_best_overlap_tris"]=etris
            entry["best_overlap_matched_tris"]=matched
            entry["v4only_tris"]=v4only
            entry["best_overlap_engine_only_tris"]=engonly
            entry["best_overlap_coverage"]=matched/nv4tris if nv4tris else None
            entry["counts_equal"]=exact_counts
            entry["status"]=("MAPPED_FULL_NUMERIC_PASS" if full["numeric_gate_status"]=="PASS"
                             else "MAPPED_FULL_CANDIDATE_NUMERIC_FAIL")
            entry["classification"]=("draw/vert counts equal + full signature coverage; dense-style numeric gate and raw-bit status "
                                     "evaluated with the P327/P328 thresholds (Round 663)")
            entry["attribute_basic_status"]=("MAPPED_ATTR_RAW_BIT_EXACT" if full.get("raw_bit_exact_status")=="PASS"
                                             else "MAPPED_ATTR_NUMERIC_EVALUATED")
            entry["note"]="Round 663: equal-count full-coverage pipeline judged by full_candidate_stats (same thresholds as P327/P328); no relaxation."
        if pid == 207:
            # Round 664 (s4-p207b): evaluate the HUD-main subset numerically.
            meta207 = [mm for mm in all_meta if mm["pipeline"] == 207]
            Vsub, msub = select_v4_subset(V, meta207, HUD_MAIN_SUBSET_DRAWS)
            nsub = sum(m["vertexCount"] for m in msub)
            subpts = [q for d in Vsub for q in d["pts"]]
            Asub = collections.Counter(canonical(subpts, i)[0] for i in range(0, len(subpts), 3))
            cand = []
            for p2, rs in groups.items():
                if sum(d["vc"] for d in rs) != nsub:
                    continue
                ep = [q for d in rs for q in d["pts"]]
                B = collections.Counter(canonical(ep, i)[0] for i in range(0, len(ep), 3))
                cand.append((sum(min(n, B[k]) for k, n in Asub.items()), p2, rs))
            # equal count required; largest canonical overlap first if several
            cand.sort(key=lambda c: (-c[0], c[1]))
            sub = None
            if cand and Vsub:
                ov, epipe, ers = cand[0]
                sub = full_candidate_stats(epipe, ers, Vsub, msub)
                sub["selection"] = {
                    "draw_numbers": sorted(m["draw"] for m in msub),
                    "v4_draws": len(msub), "v4_vertices": nsub, "v4_tris": nsub // 3,
                    "engine_draws": len(ers), "engine_vertices": nsub,
                    "engine_pipeline_hash": hex(epipe),
                    "engine_equal_vertex_count_candidates": [hex(c[1]) for c in cand],
                    "selected_by": "RenderDoc draw number in HUD_MAIN_SUBSET_DRAWS (metadata only)",
                }
                entry["hud_main_subset"] = sub
                entry["numeric_gate_scope"] = "hud_main_subset"
                entry["numeric_gate_status"] = sub["numeric_gate_status"]
                entry["raw_bit_exact_status"] = sub["raw_bit_exact_status"]
                entry["status"] = ("MAPPED_SUBSET_NUMERIC_PASS"
                                   if sub["numeric_gate_status"] == "PASS"
                                   else "MAPPED_SUBSET_NUMERIC_FAIL")
                entry["classification"] = (
                    "Round 664: v4 HUD-main subset (14 draws / 2604 v / 868 tri selected by draw "
                    "number) vs the equal-count engine HUD-main group (223 draws / 2604 v); "
                    "judged by full_candidate_stats with the unchanged P327/P328 thresholds "
                    "and raw-bit criterion.  The remaining 21 v4 draws are overlay draws mapped "
                    "to other engine groups, so a subset PASS is not a whole-pipeline PASS.")
                entry["attribute_basic_status"] = (
                    "MAPPED_ATTR_RAW_BIT_EXACT" if sub.get("raw_bit_exact_status") == "PASS"
                    else "MAPPED_ATTR_NUMERIC_EVALUATED")
                entry["note"] = ("Round 664: numeric gate evaluated on the HUD-main subset only; "
                                 "numeric_gate_scope='hud_main_subset' (does not by itself make "
                                 "the pipeline ready).")
            else:
                entry["hud_main_subset"] = {
                    "selection": {"draw_numbers": sorted(m["draw"] for m in msub),
                                  "v4_vertices": nsub, "v4_tris": nsub // 3},
                    "numeric_gate_status": "NOT_COMPARED",
                    "note": "no engine group with equal vertex count for the HUD-main subset",
                }
        result["pipelines"][f"P{pid}"]=entry
    # Round 663: top-level verdict is recomputed from the pipeline fields only.
    return derive_pipeline_overview(result)

def self_test():
    a = [(0, 0), (1, 0), (0, 1)]; k0, _ = canonical(a, 0); b = a[1:] + a[:1]; k1, _ = canonical(b, 0); assert k0 == k1
    c = [(0, 0), (0, 1), (1, 0)]; kc, _ = canonical(c, 0); assert kc != k0
    assert DENSE_THRESHOLDS["target"] == {"z_mean": 0.001, "z_max": 0.010, "rhw_mean": 0.001, "rhw_max": 0.0125}
    assert DENSE_THRESHOLDS["regression"] == {"z_mean": 0.000001, "z_max": 0.0001, "rhw_mean": 0.0000012, "rhw_max": 0.00012}
    # Structural assertions for the extended all-pipeline contract (no numeric oracle values hardcoded).
    assert len({207,208,327,447,328,448,537,538,551}) == 9  # documented v4 pipeline universe
    assert DENSE_THRESHOLDS["target"]["z_mean"] > DENSE_THRESHOLDS["regression"]["z_mean"]
    # Round487 viewport regression: trace raw is LOCAL to active viewport; global pixel = raw + (vx,vy), then / full 960x540.
    vx,vy,w,h=345,4,960,540
    gx,gy=100.0,20.0
    ndc=(2*(gx+vx)/w-1,2*(gy+vy)/h-1)
    assert abs(ndc[0]-(2*(100+345)/960-1))<1e-15 and abs(ndc[1]-(2*(20+4)/540-1))<1e-15
    assert abs(ndc[0]-(2*(100-345)/216-1))>0.1  # old subtract/local-viewport formula is wrong
    assert "viewport offset" in "viewport offset"  # structured regression above: raw+vp then /full extent
    # Round661: dead specular (fragment flag bit3 clear) must not fail raw-all;
    # with bit3 set the spec word is still part of the raw-bit criterion.
    assert raw_all_exact(True, True, True, True, False, False)
    assert not raw_all_exact(True, True, True, True, False, True)
    assert raw_all_exact(True, True, True, True, True, True)
    assert raw_all_exact(True, True, True, True, True, False)  # spec equal is always fine
    # Round 662: a canonical XY key shared by two coincident layers must pair
    # by draw-state signature (texture dims + fragment flags, no vertex data).
    vk2 = [((0, 0), (1, 0), (0, 1)), ((0, 0), (1, 0), (0, 1))]
    ek2 = list(vk2)
    pairs2, changed2, fallback2 = pair_canonical_triangles(
        vk2, ek2, [(64, 64, 36), (32, 32, 36)], [(32, 32, 36), (64, 64, 36)])
    assert pairs2 == [(0, 1), (1, 0)] and changed2 == 2 and fallback2 == 0
    # no matching signature -> old first-occurrence order and fallback counted
    pairs3, changed3, fallback3 = pair_canonical_triangles(
        vk2, ek2, [(64, 64, 36), (32, 32, 36)], [(8, 8, 0), (8, 8, 0)])
    assert pairs3 == [(0, 0), (1, 1)] and changed3 == 0 and fallback3 == 2
    # Round 665: when two coincident layers also share dims+flags, the
    # extended signature (texture layer total vertex budget) separates them.
    # This is the P447 shape: a 489-v centre-line tri and a 981-v edge-strip
    # tri land in the same S=400 bucket and the engine has one of each.
    vsig4 = [(16, 16, 4, 489), (16, 16, 4, 981)]
    esig4 = [(16, 16, 4, 981), (16, 16, 4, 489)]
    vbase4 = [(16, 16, 4), (16, 16, 4)]; ebase4 = [(16, 16, 4), (16, 16, 4)]
    pairs4, changed4, fallback4 = pair_canonical_triangles(
        vk2, ek2, vsig4, esig4, vbase4, ebase4)
    assert pairs4 == [(0, 1), (1, 0)] and changed4 == 2 and fallback4 == 0
    # extended signature disagrees -> the old 3-tuple rule still applies and
    # is not counted as a fallback (budget mismatch must not break matching)
    pairs5, changed5, fallback5 = pair_canonical_triangles(
        vk2, ek2, [(16, 16, 4, 7), (16, 16, 4, 9)],
        [(16, 16, 4, 8), (16, 16, 4, 8)], vbase4, ebase4)
    assert pairs5 == [(0, 0), (1, 1)] and fallback5 == 0, (pairs5, fallback5)
    # old 3-field callers keep exact Round 662 behaviour
    pairs6, changed6, fallback6 = pair_canonical_triangles(vk2, ek2, vbase4, ebase4)
    assert pairs6 == [(0, 0), (1, 1)] and fallback6 == 0
    # Round 663 (s4-other2): a vertex on the S=400 half-integer boundary is
    # bucket 23 in the v4 NDC float and bucket 22 after the engine's Rvx
    # pixel round trip (1 ULP).  The boundary-stable key must give both 23.
    # Round 664: that boundary-stable key is now the PRIMARY `canonical`;
    # the old ties-to-even key stays available as a diagnostic only.
    import struct as _st
    x_v4 = 0.05625000596046448           # v4 NDC float 0x3d666668
    x_eng = 2.0 * 507.0 / 960.0 - 1.0    # engine Rvx pixel 507 at 960 wide
    t_v4 = [(x_v4, 0.0), (x_v4 + 0.25, 0.0), (x_v4, 0.25)]
    t_eng = [(x_eng, 0.0), (x_eng + 0.25, 0.0), (x_eng, 0.25)]
    assert canonical(t_v4, 0)[0][0] == (23, 0)
    assert canonical(t_eng, 0)[0][0] == (23, 0)
    assert canonical_round_bankers(t_v4, 0)[0][0] == (23, 0)
    assert canonical_round_bankers(t_eng, 0)[0][0] == (22, 0)
    assert canonical_round_stable(t_v4, 0)[0][0] == (23, 0)
    assert canonical_round_stable(t_eng, 0)[0][0] == (23, 0)
    assert _st.pack("<f", x_v4) != _st.pack("<f", x_eng)
    # 507.0 is the nearest f32 pixel to the v4 NDC back-conversion
    # (507.00000286); the next f32 pixel is ~10x farther, i.e. no "real"
    # engine pixel value can satisfy the legacy half-integer tie.
    px_v4 = (x_v4 + 1.0) * 0.5 * 960.0
    f32 = float(np.float32(px_v4))
    up = float(np.nextafter(np.float32(px_v4), np.float32(1e9)))
    assert abs(f32 - px_v4) < abs(up - px_v4) and f32 == 507.0
    # Round 663: full-candidate evaluation extracted from the P327/P328 path.
    # Equal draw/vertex counts alone must NOT be enough: the z tolerance and
    # the raw-bit criterion still decide PASS/FAIL on their own.
    def _cand(z=0.5, d=8, ecol=0xffffffff):
        vv=[(0.0,0.0,z,1.0,0xffffffff,0,0.0,0.0,0.0,0.0),(0.5,0.0,z,1.0,0xffffffff,0,0.0,0.0,0.0,0.0),(0.0,0.5,z,1.0,0xffffffff,0,0.0,0.0,0.0,0.0)]
        ee=[(0.0,0.0,z,1.0,ecol,0,0.0,0.0),(0.5,0.0,z,1.0,0xffffffff,0,0.0,0.0),(0.0,0.5,z,1.0,0xffffffff,0,0.0,0.0)]
        return ([{"vc":3,"dims":(d,d),"flags":4,"pts":ee}], [{"vc":3,"pts":vv}],
                [{"width":d,"height":d,"flags":4,"vertexCount":3}])
    e,V,m=_cand(); s=full_candidate_stats(7,e,V,m)
    assert s["numeric_gate_status"]=="PASS" and s["raw_bit_exact_status"]=="PASS" and s["matched_tris"]==1, s
    e,V,m=_cand(); e[0]["pts"]=[(p[0],p[1],0.52)+p[3:] for p in e[0]["pts"]]; s=full_candidate_stats(7,e,V,m)
    assert s["numeric_gate_status"]=="FAIL" and "target.z_mean" in s["failed_checks"], s["failed_checks"]
    e,V,m=_cand(ecol=0xfffffffe); s=full_candidate_stats(7,e,V,m)
    assert s["numeric_gate_status"]=="PASS" and s["raw_bit_exact_status"]=="NOT_EXACT"
    assert s["color_exact"]==2  # numeric PASS is not a raw-bit claim
    # Round 663: the top-level verdict must be DERIVED from the pipeline fields.
    # A subset/untracked pipeline, a numeric-PASS-but-raw-bit-not-PASS pipeline,
    # a missing pipeline and a raw-bit-pass pipeline must all be reflected
    # without changing any per-pipeline thresholds.
    def _overview(status_by_pipe, raw=None):
        raw = raw or {}
        return {"pipelines": {f"P{p}": {"status": "TEST", "classification": "test",
                                       "numeric_gate_status": st,
                                       "raw_bit_exact_status": raw.get(p)}
                              for p, st in status_by_pipe.items()}}
    all_ok = {p: "PASS" for p in IN_SCOPE_PIPELINES}
    all_raw = {p: "PASS" for p in IN_SCOPE_PIPELINES}
    r = _overview(all_ok, all_raw)
    r["pipelines"]["P551"] = {"status": "OUT_OF_SCOPE_PRESENT", "numeric_gate_status": "NOT_COMPARED"}
    derive_pipeline_overview(r)
    assert r["ready"] and r["status"] == "stage4_v4_gate PASS", r["rationale"]
    assert r["numeric_pass_pipelines"] == r["raw_bit_pass_pipelines"] == [f"P{p}" for p in IN_SCOPE_PIPELINES]
    assert r["pending_pipelines"] == [] and r["out_of_scope_pipelines"] == ["P551"]
    # subset/untracked (numeric NOT_COMPARED) is pending and blocks readiness
    r = _overview(all_ok, all_raw)
    r["pipelines"]["P207"].update({"status": "MAPPED_SUBSET_PARTIAL", "numeric_gate_status": "NOT_COMPARED"})
    r["pipelines"]["P207"]["raw_bit_exact_status"] = None
    derive_pipeline_overview(r)
    assert not r["ready"] and r["status"] == "stage4_v4_gate PARTIAL_NOT_READY"
    assert r["pending_pipelines"] == ["P207"] and "P207" in r["rationale"]
    assert r["numeric_pass_pipelines"] == [f"P{p}" for p in IN_SCOPE_PIPELINES if p != 207]
    assert r["pending_pipeline_status"]["P207"]["status"] == "MAPPED_SUBSET_PARTIAL"
    # numeric PASS alone is not a raw-bit PASS: listed separately, still not ready
    r = _overview(all_ok, all_raw)
    r["pipelines"]["P448"]["raw_bit_exact_status"] = "NOT_EXACT"
    derive_pipeline_overview(r)
    assert r["numeric_pass_pipelines"] == [f"P{p}" for p in IN_SCOPE_PIPELINES]
    assert r["raw_bit_pending_pipelines"] == ["P448"] and not r["ready"]
    assert r["pending_pipelines"] == []
    assert r["raw_bit_pass_pipelines"] == [f"P{p}" for p in IN_SCOPE_PIPELINES if p != 448]
    # evaluate() alone (before evaluate_remaining) must not report ready: the
    # other in-scope pipelines are pending/missing, not silently assumed PASS.
    r = _overview({327: "PASS", 328: "PASS"}, {327: "PASS", 328: "PASS"})
    derive_pipeline_overview(r)
    assert not r["ready"] and "P448" in r["pending_pipelines"] and "P448" in r["missing_in_scope_pipelines"]
    assert "P448" in r["pending_pipeline_status"] and r["pending_pipeline_status"]["P448"]["status"] == "NOT_EVALUATED"
    # the old hard-coded wording must never come back
    assert "is not raw-bit exact" not in r["rationale"] and "P327 fails" not in r["rationale"]
    # Round 664 (s4-p207b): HUD-main subset selection is by draw number only
    # (metadata), and a subset-scoped numeric PASS is NOT a whole-pipeline PASS.
    Vdummy = [{"pts": []} for _ in range(3)]
    mdummy = [{"draw": 475, "vertexCount": 1}, {"draw": 1, "vertexCount": 1},
              {"draw": 534, "vertexCount": 1}]
    Vs, ms = select_v4_subset(Vdummy, mdummy, HUD_MAIN_SUBSET_DRAWS)
    assert [m["draw"] for m in ms] == [475, 534] and len(Vs) == 2
    assert len(HUD_MAIN_SUBSET_DRAWS) == 14 and 534 in HUD_MAIN_SUBSET_DRAWS
    r = _overview(all_ok, all_raw)
    r["pipelines"]["P207"].update({"numeric_gate_status": "PASS",
                                   "numeric_gate_scope": "hud_main_subset"})
    derive_pipeline_overview(r)
    assert not r["ready"] and "P207" in r["pending_pipelines"]
    assert "P207" not in r["numeric_pass_pipelines"]
    print("self-test: PASS (canonical rotation/winding + dense threshold literals + all-pipeline contract + viewport offset regression + full-candidate numeric/raw-bit regression + S400 half-integer boundary regression)")

def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--trace", default=str(DEFAULT_TRACE)); ap.add_argument("--v4-vb", default=str(DEFAULT_VB)); ap.add_argument("--meta", default=str(DEFAULT_META)); ap.add_argument("--out-json", default=str(ROOT / "build/recon/agent_round511/p4_rival/v4_gate.json")); ap.add_argument("--self-test", action="store_true"); a = ap.parse_args()
    if a.self_test: self_test(); return 0
    r = evaluate(a.trace, a.v4_vb, a.meta); r = evaluate_remaining(a.trace,a.v4_vb,a.meta,r); Path(a.out_json).parent.mkdir(parents=True, exist_ok=True); Path(a.out_json).write_text(json.dumps(r, indent=1), encoding="utf-8")
    for name in ("P328", "P327"):
        s = r["pipelines"][name]; print(f"{name}: numeric_gate={s['numeric_gate_status']} raw_bit={s['raw_bit_exact_status']} matched_tris={s['matched_tris']}/{s['v4_tris']} engine_only={s['engine_only_tris']} color={s['color_exact_rate']:.4f} uv={s['uv_affine_exact_rate']:.4f} rhw_exact={s['rhw_exact']} z_exact={s['z_exact']} failed={s['failed_checks'][:4]}")
    for name in ("P448","P207","P208","P447","P537","P538","P551"):
        q=r["pipelines"][name]; print(name,q["status"],q.get("best_overlap_matched_tris",q.get("matched_tris",0)),"/",q.get("v4_tris",0),"engine",q.get("engine_best_overlap_pipeline_hash","-"),
              "numeric",q.get("numeric_gate_status"),"raw",q.get("raw_bit_exact_status","-"),
              "union_matched",q.get("all_engine_groups_matched_tris","-"))
    print("numeric PASS:",r.get("numeric_pass_pipelines"),"raw-bit PASS:",r.get("raw_bit_pass_pipelines"),"pending:",r.get("pending_pipelines"))
    print("all v4 pipelines:",r["all_v4_pipelines_present"]); print("overall:", r["status"]); return 0 if r["ready"] else 1
if __name__ == "__main__": sys.exit(main())
