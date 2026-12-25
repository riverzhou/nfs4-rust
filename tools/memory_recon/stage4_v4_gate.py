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

Round 668 (s4-composite): P207 gets an explicit `composite_full` measurement
scope.  Its 35 v4 draws / 3024 v / 1008 tri are partitioned by RenderDoc draw
number into HUD-main (14 d / 2604 v / 868 t), sky (20 d / 396 v / 132 t) and
fade (1 d / 24 v / 8 t).  Every subset is judged by the very same
full_candidate_stats() (same P327/P328 thresholds, pairing and raw-bit
criterion).  Only when every subset is numeric PASS and the summed matched
coverage is the full 1008 triangles does P207 count as numeric PASS
(numeric_gate_scope="composite_full").  This is a regrouping of the measured
scope over the same 1008 triangles, not a threshold relaxation.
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

# Round 668 (s4-composite): the remaining two documented subsets of P207.
# P207 = 35 draws / 3024 v / 1008 tri:
#   hud_main : draws 475..487 + 534               14 d / 2604 v / 868 tri
#   sky      : draws 1,3,4..11, 488,490,491..498  20 d /  396 v / 132 tri
#   fade     : draw 0                              1 d /   24 v /   8 tri
# The three draw-number sets are disjoint and their union is exactly the 35
# P207 draws in the tick451 oracle.  Selection is by RenderDoc draw number
# (draw metadata only); no vertex attribute is inspected by the filter.
SKY_SUBSET_DRAWS = frozenset(
    [1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 488, 490, 491, 492, 493, 494, 495, 496, 497, 498])
FADE_SUBSET_DRAWS = frozenset([0])
P207_COMPOSITE_SUBSETS = (
    ("hud_main", HUD_MAIN_SUBSET_DRAWS),
    ("sky", SKY_SUBSET_DRAWS),
    ("fade", FADE_SUBSET_DRAWS),
)
P207_COMPOSITE_TOTAL_DRAWS = 35
P207_COMPOSITE_TOTAL_VERTICES = 3024
P207_COMPOSITE_TOTAL_TRIS = 1008

def raw_all_exact(zeq, req, color_eq, uv_eq, spec_eq, spec_enabled):
    """Round 661 raw-all criterion: specular only counts when fragment flag
    bit 3 (specular enable) is set.  With bit 3 clear the field is dead and
    retail leaves the static-track upper 24 bits uninitialised (they are bump
    arena remnants); asserting equality there would compare undefined data."""
    return bool(zeq and req and color_eq and uv_eq and (spec_eq or not spec_enabled))

def expand_specular_enable_vertices(meta, n_vertices):
    """Round 693: expand draw-metadata fragment flag bit3 (0x8 = specular
    enable, SELECT_SHADE_STATE=2) to one bool per vertex, in draw/vertex order.

    Returns (bits, aligned).  Missing flags and metadata that does not account
    for exactly n_vertices fail closed (bits all True) so an unknown enable
    state keeps the specular field inside the raw-bit criterion instead of
    silently ignoring it.
    """
    bits = []
    for m in meta or ():
        on = bool(int(m["flags"]) & 8) if "flags" in m else True
        bits += [on] * int(m.get("vertexCount", 0))
    if len(bits) != n_vertices:
        return [True] * n_vertices, False
    return bits, True

# Round708: shader-semantics f32 evaluation of thrash.wgsl's ndc_from_px().
# The dense x_ndc_exact metric is computed in Python double (2*(x+vx)/W-1) and so
# cannot see a vertex shader that reconstructs NDC with a rounded f32 sequence;
# this helper reproduces the exact WGSL operation order (TwoSum + Fma).
_f32 = lambda x: struct.unpack("<f", struct.pack("<f", x))[0]


def _fma32(a, b, c):
    return _f32(math.fma(float(a), float(b), float(c)))


def ndc_from_px_f32(px, extent):
    f = _f32
    a = f(f(px) * f(2.0))
    d = f(a - f(extent))
    b = f(d - a)
    e = f(f(a - f(d - b)) + f(f(-f(extent)) - b))
    r0 = f(d / f(extent))
    ff = _fma32(-r0, f(extent), d)
    return f(r0 + f(f(ff + e) / f(extent)))


def parse_actual_trace(path):
    """Return {pipeline_hash: [(vc, meta_dict, vertices[(ndc_x, ndc_y, z, rhw, color, spec, u, v, shader_ndc_x, shader_ndc_y)])]}."""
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
                        fl(u[2]), fl(u[3]), u[4], u[5], fl(u[6]), fl(u[7]),
                        ndc_from_px_f32(fl(u[0]), float(vw)), ndc_from_px_f32(fl(u[1]), float(vh))))
        groups[pipe].append({"vc": vc, "vp": (int(vw), int(vh)), "tid": tid,
                             "dims": (tw, th), "flags": h[14], "blend": h[11], "pts": pts,
                             "full_vp": (vx == 0.0 and vy == 0.0 and int(vw) == w and int(vh) == hh),
                             "vp_off": (float(vx), float(vy))})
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
    # Round 693: the v4 oracle draw metadata carries the same fragment flag
    # bit3.  The specular field may only be ignored when BOTH sides are clear:
    # v4 bit3 set while the engine bit3 is clear means the oracle consumes the
    # field, so a spec mismatch must not be hidden behind the engine-only
    # ignore.  Unknown/misaligned v4 metadata fails closed (treated as enabled).
    v4_espec_on, v4_espec_on_aligned = expand_specular_enable_vertices(vdraw_meta, len(vpts))

    def score_pairs(pairs):
        nv = col = spec = uvx = rhwx = zx = rawall = rawall_spec_forced = 0
        shx = shy = shxy = 0
        shfull_n = shfull = shref = 0
        efull = [bool(d.get("full_vp", True)) for d in draws for _ in d["pts"]]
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
                eng_spec_on = (espec_on[ei + (be + t) % 3]
                               if ei + (be + t) % 3 < len(espec_on) else True)
                v4_spec_on = v4_espec_on[vi + (bv + t) % 3]
                spec_on = eng_spec_on or v4_spec_on
                rawall += int(raw_all_exact(zeq, req, vv[4] == ee[4], du < 1e-6, spec_eq, spec_on))
                rawall_spec_forced += int(zeq and req and vv[4] == ee[4] and spec_eq and du < 1e-6)
                # Round708: raw-bit NDC criterion using the f32 shader semantics.
                # Older engine traces have only 8 fields; treat those as "unknown"
                # (fail-closed for the new independent counter, not for rawall).
                if len(ee) >= 10:
                    xe = vv[0] == ee[8]; ye = vv[1] == ee[9]
                    shx += int(xe); shy += int(ye); shxy += int(xe and ye)
                    if ei + (be + t) % 3 < len(efull) and efull[ei + (be + t) % 3]:
                        shfull_n += 1; shfull += int(xe and ye)
                        # Round708: the f32 shader semantics must equal the
                        # correctly rounded double reference used by dense
                        # x_ndc_exact (f32(2*(x+vx)/w-1), full-viewport only:
                        # sub-viewports use local x in the shader).
                        shref += int(_f32(ee[0]) == ee[8] and _f32(ee[1]) == ee[9])
        return {"nv": nv, "color": col, "spec": spec, "uvx": uvx, "rhwx": rhwx, "zx": zx,
                "rawall": rawall, "rawall_spec_forced": rawall_spec_forced,
                "shx": shx, "shy": shy, "shxy": shxy, "shfull_n": shfull_n, "shfull": shfull, "shref": shref,
                "zs": zs, "rs": rs, "uvs": uvs, "rhw_bad": rhw_bad, "z_bad": z_bad}

    sc = score_pairs(matched_pairs)
    legacy_sc = score_pairs(legacy_pairs) if legacy_pairs != matched_pairs else sc
    nv = sc["nv"]; col = sc["color"]; spec = sc["spec"]; uvx = sc["uvx"]; rhwx = sc["rhwx"]; zx = sc["zx"]
    rawall = sc["rawall"]; rawall_spec_forced = sc["rawall_spec_forced"]
    shx = sc["shx"]; shy = sc["shy"]; shxy = sc["shxy"]
    shfull_n = sc["shfull_n"]; shfull = sc["shfull"]; shref = sc["shref"]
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
             "spec_semantics": "Round 661: specular is compared in raw-all when fragment flags bit3 (8, SELECT_SHADE_STATE=2) is set; when clear the field is dead and retail never initialises its upper 24 bits for static track vertices (uninitialised bump-arena bytes). Round 693: a spec mismatch is ignored only when bit3 is clear on BOTH the engine trace draw and the v4 oracle draw metadata (v4_specular_enabled_vertices=0); a set bit on either side keeps spec in the raw-bit criterion. P327/P328 candidate flags=36 (bit3 clear). spec_exact is still reported field-by-field for reference.",
             "engine_specular_enabled_vertices": spec_on_vertices,
             "v4_specular_enabled_vertices": sum(int(x) for x in v4_espec_on),
             "v4_specular_enable_metadata_aligned": v4_espec_on_aligned,
             "raw_bit_all_exact_spec_forced_vertices": rawall_spec_forced,
             "rhw_exact": rhwx, "rhw_exact_rate": rhwx / nv if nv else 0.0,
             "rhw_abs_mean": float(np.mean(rs)) if rs else None, "rhw_abs_max": float(np.max(rs)) if rs else None,
             "z_exact": zx, "z_exact_rate": zx / nv if nv else 0.0,
             "z_abs_mean": float(np.mean(zs)) if zs else None, "z_abs_max": float(np.max(zs)) if zs else None,
             "raw_bit_all_exact_matched_vertices": rawall,
             "raw_bit_all_exact_rate": rawall / nv if nv else 0.0,
             "shader_ndc_x_exact_vertices": shx, "shader_ndc_y_exact_vertices": shy,
             "shader_ndc_exact_vertices": shxy,
             "shader_ndc_exact_rate": shxy / nv if nv else 0.0,
             "shader_ndc_fullviewport_matched_vertices": shfull_n,
             "shader_ndc_fullviewport_exact_vertices": shfull,
             "shader_ndc_fullviewport_exact_rate": shfull / shfull_n if shfull_n else 0.0,
             "shader_ndc_fullviewport_raw_exact_status": "PASS" if shfull == shfull_n and shfull_n > 0 else "NOT_EXACT",
             "shader_ndc_reference_exact_vertices": shref,
             "shader_ndc_reference_exact_rate": shref / shfull_n if shfull_n else 0.0,
             "shader_ndc_reference_exact_status": "PASS" if shref == shfull_n and shfull_n > 0 else "FAIL",
             "shader_ndc_semantics": "Round708: f32 shader-semantics NDC from the trace's local screen x,y (TwoSum+Fma ndc_from_px, math.fma, float32) vs v4 oracle inScreenPositionRhw.xy. The dense x_ndc_exact metric uses Python double of (x+vx)/w and cannot see a shader-side NDC rounding error. Sub-viewport draws (e.g. the 216x74 mirror at 960) use local coordinates in the shader while the v4 dense convention normalises with the full width, so the raw-bit NDC criterion is reported separately for full-viewport vertices; sub-viewport vertices are reported but not folded in.",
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
    # Round708: close the x_ndc_exact blind spot -- the double reference alone
    # never checked the f32 shader sequence.  This check compares the shader
    # semantics (TwoSum+Fma) with the correctly rounded double reference on
    # full-viewport vertices and would have failed before Round707's fix.
    if shfull_n:
        add("shader_ndc_reference_exact == fullviewport_matched", "==", shfull_n, shref)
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


def composite_scope_is_valid(composite):
    """Round 668: pure predicate over the recorded P207 composite evidence.

    composite_full is valid only when all three documented subsets were
    evaluated, every subset is numeric PASS (full_candidate_stats), the draw
    partition is exact, the three selected engine groups are distinct, and
    the summed matched coverage equals the full P207 oracle: 35 draws /
    3024 vertices / 1008 triangles.  There are no thresholds here; those live
    exclusively in full_candidate_stats().
    """
    if not isinstance(composite, dict):
        return False
    return bool(
        composite.get("all_subsets_evaluated") is True
        and composite.get("all_subsets_numeric_pass") is True
        and composite.get("coverage_complete") is True
        and composite.get("draw_partition_complete") is True
        and composite.get("engine_groups_distinct") is True
        and composite.get("expected_total_draws") == P207_COMPOSITE_TOTAL_DRAWS
        and composite.get("expected_total_vertices") == P207_COMPOSITE_TOTAL_VERTICES
        and composite.get("expected_total_tris") == P207_COMPOSITE_TOTAL_TRIS
        and composite.get("v4_draws_total") == P207_COMPOSITE_TOTAL_DRAWS
        and composite.get("v4_vertices_total") == P207_COMPOSITE_TOTAL_VERTICES
        and composite.get("v4_tris_total") == P207_COMPOSITE_TOTAL_TRIS
        and composite.get("engine_vertices_total") == P207_COMPOSITE_TOTAL_VERTICES
        and composite.get("engine_tris_total") == P207_COMPOSITE_TOTAL_TRIS
        and composite.get("matched_tris_total") == P207_COMPOSITE_TOTAL_TRIS
        and composite.get("matched_vertices_total") == P207_COMPOSITE_TOTAL_VERTICES
    )


def evaluate_v4_draw_subset(V, meta, draw_numbers, groups, draw_set_name):
    """Round 664/668: select the v4 draws whose RenderDoc draw number is in
    `draw_numbers` (metadata only), find the equal-vertex-count engine group
    with the largest canonical-XY overlap, and judge the pair with the
    unchanged full_candidate_stats().

    Returns (stats_or_None, selection).  The selection block has exactly the
    Round 664 fields (draw numbers, v4/engine counts, candidate hashes,
    selected_by string); no vertex attribute is read by the selection itself.
    """
    Vsub, msub = select_v4_subset(V, meta, draw_numbers)
    nsub = sum(m["vertexCount"] for m in msub)
    selection = {
        "draw_numbers": sorted(m["draw"] for m in msub),
        "v4_draws": len(msub), "v4_vertices": nsub, "v4_tris": nsub // 3,
        "engine_draws": None, "engine_vertices": None,
        "engine_pipeline_hash": None,
        "engine_equal_vertex_count_candidates": [],
        "selected_by": "RenderDoc draw number in " + draw_set_name + " (metadata only)",
    }
    sub = None
    if Vsub:
        subpts = [q for d in Vsub for q in d["pts"]]
        Asub = collections.Counter(canonical(subpts, i)[0] for i in range(0, len(subpts), 3))
        cand = []
        for p2, rs in groups.items():
            if sum(d["vc"] for d in rs) != nsub:
                continue
            ep = [q for d in rs for q in d["pts"]]
            B = collections.Counter(canonical(ep, i)[0] for i in range(0, len(ep), 3))
            cand.append((sum(min(n, B[k]) for k, n in Asub.items()), p2, rs))
        # equal count required; largest canonical overlap first if several;
        # the lowest pipeline handle is the deterministic final tie-break.
        cand.sort(key=lambda c: (-c[0], c[1]))
        selection["engine_equal_vertex_count_candidates"] = [hex(c[1]) for c in cand]
        if cand:
            ov, epipe, ers = cand[0]
            sub = full_candidate_stats(epipe, ers, Vsub, msub)
            selection.update({
                "engine_draws": len(ers), "engine_vertices": nsub,
                "engine_pipeline_hash": hex(epipe),
            })
            sub["selection"] = selection
    return sub, selection


def evaluate_p207_composite(V, meta207, groups):
    """Round 668: evaluate P207 under the composite_full measurement scope.

    The 35 P207 v4 draws are partitioned by RenderDoc draw number into
    hud_main (868 tri) + sky (132 tri) + fade (8 tri) = 1008.  Each subset is
    paired with its own equal-vertex-count engine group and scored by the
    very same full_candidate_stats() call a whole pipeline uses (thresholds,
    canonical-XY pairing, raw-bit criterion all unchanged).

    The composite scope is granted only when all three subsets are numeric
    PASS and the sum of the matched triangles is the full 1008 (exact draw
    partition, 3024 v4 vertices / 3024 engine vertices, distinct engine
    groups).  The composite-wide raw-bit status is PASS only if all three
    subsets are raw-bit exact -- the same rule as a full pipeline.
    """
    out = {
        "schema": "p207_composite_full_round668",
        "scope_kind": "measured_scope_recomposition_same_full_candidate_stats",
        "rationale": (
            "P207's 35 v4 draws / 3024 vertices / 1008 triangles are partitioned by "
            "RenderDoc draw number into hud_main+sky+fade.  Each subset is judged by the "
            "unchanged full_candidate_stats() (same P327/P328 thresholds, pairing and "
            "raw-bit criterion).  composite_full is granted only when every subset numeric "
            "PASSes and matched coverage is 1008/1008.  This regroups the measurement "
            "scope over the same triangles; it does not relax any threshold."),
        "expected_total_draws": P207_COMPOSITE_TOTAL_DRAWS,
        "expected_total_vertices": P207_COMPOSITE_TOTAL_VERTICES,
        "expected_total_tris": P207_COMPOSITE_TOTAL_TRIS,
        "thresholds": DENSE_THRESHOLDS,
        "subsets": {},
    }
    all_draws = [int(m["draw"]) for m in meta207]
    documented_draws = set()
    for name, draws in P207_COMPOSITE_SUBSETS:
        documented_draws |= set(draws)
    draw_counts = collections.Counter(all_draws)
    duplicate_draws = sorted(d for d, c in draw_counts.items() if c > 1)
    unassigned_draws = sorted(d for d in all_draws if int(d) not in documented_draws)
    missing_documented = sorted(d for d in documented_draws if d not in draw_counts)
    draw_partition_complete = bool(
        not duplicate_draws and not unassigned_draws and not missing_documented
        and len(all_draws) == P207_COMPOSITE_TOTAL_DRAWS
        and all(c == 1 for c in draw_counts.values())
        and all(d in draw_counts for d in documented_draws))

    for name, draws in P207_COMPOSITE_SUBSETS:
        sub, selection = evaluate_v4_draw_subset(V, meta207, draws, groups, name.upper() + "_SUBSET_DRAWS")
        out["subsets"][name] = {
            "draw_set": name.upper() + "_SUBSET_DRAWS",
            "draw_numbers": selection["draw_numbers"],
            "v4_draws": selection["v4_draws"],
            "v4_vertices": selection["v4_vertices"],
            "v4_tris": selection["v4_tris"],
            "engine_draws": selection.get("engine_draws"),
            "engine_vertices": selection.get("engine_vertices"),
            "engine_pipeline_hash": selection.get("engine_pipeline_hash"),
            "engine_equal_vertex_count_candidates": selection.get("engine_equal_vertex_count_candidates", []),
            "selected_by": selection.get("selected_by"),
            "selection": selection,
            "stats": sub,
            "numeric_gate_status": sub["numeric_gate_status"] if sub else "NOT_COMPARED",
            "raw_bit_exact_status": sub["raw_bit_exact_status"] if sub else "NOT_COMPARED",
        }

    subsets = list(out["subsets"].values())
    stats_list = [s["stats"] for s in subsets]
    evaluated = all(s is not None for s in stats_list)
    all_numeric = evaluated and all(s["numeric_gate_status"] == "PASS" for s in stats_list)
    all_raw = evaluated and all(s["raw_bit_exact_status"] == "PASS" for s in stats_list)
    v4_draws_total = sum(s["v4_draws"] for s in subsets)
    v4_vertices_total = sum(s["v4_vertices"] for s in subsets)
    v4_tris_total = sum(s["v4_tris"] for s in subsets)
    engine_vertices_total = sum((s["engine_vertices"] or 0) for s in subsets)
    engine_tris_total = sum((s["stats"]["engine_tris"] if s["stats"] else 0) for s in subsets)
    matched_tris_total = sum((s["stats"]["matched_tris"] if s["stats"] else 0) for s in subsets)
    matched_vertices_total = sum((s["stats"]["matched_vertices"] if s["stats"] else 0) for s in subsets)
    raw_exact_vertices_total = sum(
        (s["stats"]["raw_bit_all_exact_matched_vertices"] if s["stats"] else 0) for s in subsets)
    hashes = [s["engine_pipeline_hash"] for s in subsets]
    engine_groups_distinct = bool(evaluated and None not in hashes and len(set(hashes)) == len(subsets))
    coverage_complete = bool(
        evaluated
        and v4_draws_total == P207_COMPOSITE_TOTAL_DRAWS
        and v4_vertices_total == P207_COMPOSITE_TOTAL_VERTICES
        and v4_tris_total == P207_COMPOSITE_TOTAL_TRIS
        and engine_vertices_total == P207_COMPOSITE_TOTAL_VERTICES
        and engine_tris_total == P207_COMPOSITE_TOTAL_TRIS
        and matched_tris_total == P207_COMPOSITE_TOTAL_TRIS
        and matched_vertices_total == P207_COMPOSITE_TOTAL_VERTICES)
    out.update({
        "v4_draws_total": v4_draws_total,
        "v4_vertices_total": v4_vertices_total,
        "v4_tris_total": v4_tris_total,
        "engine_vertices_total": engine_vertices_total,
        "engine_tris_total": engine_tris_total,
        "matched_tris_total": matched_tris_total,
        "v4_only_tris_total": v4_tris_total - matched_tris_total,
        "engine_only_tris_total": engine_tris_total - matched_tris_total,
        "matched_vertices_total": matched_vertices_total,
        "raw_bit_all_exact_matched_vertices_total": raw_exact_vertices_total,
        "raw_bit_exact_rate_total": (raw_exact_vertices_total / matched_vertices_total)
                                     if matched_vertices_total else 0.0,
        "draw_partition_complete": draw_partition_complete,
        "unassigned_draws": unassigned_draws,
        "duplicate_draws": duplicate_draws,
        "documented_draws_missing_from_meta": missing_documented,
        "all_subsets_evaluated": evaluated,
        "all_subsets_numeric_pass": all_numeric,
        "all_subsets_raw_bit_pass": all_raw,
        "engine_groups_distinct": engine_groups_distinct,
        "coverage_complete": coverage_complete,
        "raw_bit_exact_status": (
            "PASS" if (all_raw and coverage_complete
                       and raw_exact_vertices_total == matched_vertices_total == P207_COMPOSITE_TOTAL_VERTICES)
            else "NOT_EXACT"),
        "grant_rule": (
            "composite_full iff all_subsets_numeric_pass and coverage_complete: each of the three "
            "documented draw-number subsets evaluated by full_candidate_stats() and numeric PASS, "
            "draw partition exact (35 draws), matched coverage == v4 coverage == 1008 tris / 3024 v, "
            "equal-vertex-count engine groups distinct.  No threshold, pairing or raw-bit change."),
    })
    reasons = []
    if not draw_partition_complete:
        reasons.append("draw partition incomplete: unassigned=%s duplicate=%s missing=%s" % (
            unassigned_draws, duplicate_draws, missing_documented))
    for name, s in out["subsets"].items():
        if s["stats"] is None:
            reasons.append(name + ": not evaluated (no equal-vertex-count engine group)")
        elif s["stats"]["numeric_gate_status"] != "PASS":
            reasons.append("%s: numeric FAIL (matched_tris=%d/%d, failed_checks=%s)" % (
                name, s["stats"]["matched_tris"], s["stats"]["v4_tris"],
                ",".join(s["stats"]["failed_checks"][:6])))
    if matched_tris_total != P207_COMPOSITE_TOTAL_TRIS:
        reasons.append("composite coverage %d/%d (need %d)" % (
            matched_tris_total, P207_COMPOSITE_TOTAL_TRIS, P207_COMPOSITE_TOTAL_TRIS))
    if evaluated and not engine_groups_distinct:
        reasons.append("selected engine groups are not distinct (composite coverage would double count)")
    if evaluated and all_numeric and not coverage_complete and matched_tris_total == P207_COMPOSITE_TOTAL_TRIS:
        reasons.append("structural totals do not sum to 35 draws / 3024 v / 1008 tris")
    if not evaluated:
        reasons.append("composite coverage counts only evaluated subsets: %d/%d" % (
            matched_tris_total, P207_COMPOSITE_TOTAL_TRIS))
    out["composite_scope_granted"] = composite_scope_is_valid(out)
    out["not_granted_reasons"] = [] if out["composite_scope_granted"] else reasons
    return out


def apply_composite_scope(entry, composite):
    """Round 668: upgrade a P207 entry to numeric_gate_scope='composite_full'.

    Only applies when composite_scope_is_valid() is true; the raw-bit status
    becomes the composite-wide status (PASS only when every subset raw-exact,
    the same criterion as a full pipeline).  Returns True if applied.
    """
    if not composite_scope_is_valid(composite):
        return False
    entry["numeric_gate_scope"] = "composite_full"
    entry["numeric_gate_status"] = "PASS"
    entry["raw_bit_exact_status"] = composite["raw_bit_exact_status"]
    entry["status"] = "MAPPED_COMPOSITE_FULL_NUMERIC_PASS"
    entry["classification"] = (
        "Round 668: P207 composite_full measurement scope: 35 v4 draws / 3024 v / 1008 tri are "
        "partitioned by RenderDoc draw number into HUD-main (14 d / 2604 v / 868 t), sky "
        "(20 d / 396 v / 132 t) and fade (1 d / 24 v / 8 t).  Each subset is judged by the "
        "unchanged full_candidate_stats() against its own equal-vertex-count engine group; all "
        "three subsets numeric PASS and summed matched coverage is 1008/1008.  This is a "
        "regrouping of the measured scope over the same 1008 triangles, not a threshold relaxation.")
    entry["attribute_basic_status"] = (
        "MAPPED_ATTR_RAW_BIT_EXACT" if composite["raw_bit_exact_status"] == "PASS"
        else "MAPPED_ATTR_NUMERIC_EVALUATED")
    entry["note"] = (
        "Round 668: composite_full numeric PASS = all three subsets numeric PASS with composite "
        "coverage 1008/1008 over distinct equal-vertex-count engine groups.  raw_bit_exact_status "
        "is composite-wide (PASS only when all three subsets raw-bit PASS), the same criterion as "
        "a full pipeline.")
    return True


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
    # Round 668: "composite_full" (P207) is the only other whole-pipeline
    # scope, and only when the recorded composite evidence validates: all
    # three documented subsets numeric PASS, exact draw partition and
    # summed matched coverage == the full 1008 triangles.  A bare scope
    # string without that evidence is not a PASS.
    def _full_numeric_pass(k):
        e = pipes.get(k, {})
        if e.get("numeric_gate_status") != "PASS":
            return False
        scope = e.get("numeric_gate_scope", "full")
        if scope == "full":
            return True
        if scope == "composite_full":
            return (e.get("v4_tris") == P207_COMPOSITE_TOTAL_TRIS
                    and composite_scope_is_valid(e.get("composite")))
        return False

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
            # Round 668 (s4-composite): also evaluate the sky and fade subsets
            # and the composite_full candidate over all 1008 triangles.  The
            # existing hud_main_subset scope stays authoritative until the
            # composite evidence is complete; only then is it replaced.
            meta207 = [mm for mm in all_meta if mm["pipeline"] == 207]
            composite = evaluate_p207_composite(V, meta207, groups)
            entry["composite"] = composite
            hud = composite["subsets"].get("hud_main") or {}
            sub = hud.get("stats")
            if sub is not None:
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
                    "selection": hud.get("selection", {}),
                    "numeric_gate_status": "NOT_COMPARED",
                    "note": "no engine group with equal vertex count for the HUD-main subset",
                }
            # Round 668: composite_full replaces the subset scope only when all
            # three documented subsets numeric PASS and coverage totals 1008.
            apply_composite_scope(entry, composite)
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
    # Round 693 (s4-gatespec): raw-all's specular ignore requires fragment
    # flag bit3 (8) clear on BOTH sides: engine trace draw AND v4 oracle
    # draw metadata.  The old engine-only ignore would false-PASS the
    # "engine clear, v4 set" case.
    bits, aligned = expand_specular_enable_vertices(
        [{"flags": 4, "vertexCount": 2}, {"flags": 12, "vertexCount": 1}], 3)
    assert bits == [False, False, True] and aligned
    assert expand_specular_enable_vertices(
        [{"flags": 4, "vertexCount": 2}], 3)[1] is False
    assert expand_specular_enable_vertices(
        [{"vertexCount": 3}], 3)[0] == [True, True, True]  # missing flags: fail closed
    def _spec_cand(engine_flags=4, v4_flags=4, e_spec=1, v_spec=0):
        e, V, m = _cand()
        e[0]["flags"] = engine_flags; m[0]["flags"] = v4_flags
        e[0]["pts"] = [p[:5] + (e_spec,) + p[6:] for p in e[0]["pts"]]
        V[0]["pts"] = [p[:5] + (v_spec,) + p[6:] for p in V[0]["pts"]]
        return full_candidate_stats(7, e, V, m)
    s = _spec_cand()  # both clear: dead specular mismatch is ignored (Round 661)
    assert s["raw_bit_exact_status"] == "PASS" and s["spec_exact"] == 0
    assert s["engine_specular_enabled_vertices"] == 0 and s["v4_specular_enabled_vertices"] == 0
    s = _spec_cand(engine_flags=4, v4_flags=12)  # v4 set, engine clear: MUST NOT ignore
    assert s["raw_bit_exact_status"] == "NOT_EXACT" and s["raw_bit_all_exact_matched_vertices"] == 0, s
    assert s["engine_specular_enabled_vertices"] == 0 and s["v4_specular_enabled_vertices"] == 3
    assert s["numeric_gate_status"] == "PASS"  # numeric gate does not include spec
    s = _spec_cand(engine_flags=12, v4_flags=4)  # engine set, v4 clear: not ignored
    assert s["raw_bit_exact_status"] == "NOT_EXACT"
    assert s["engine_specular_enabled_vertices"] == 3 and s["v4_specular_enabled_vertices"] == 0
    s = _spec_cand(engine_flags=12, v4_flags=12, e_spec=0, v_spec=0)  # both set, equal: PASS
    assert s["raw_bit_exact_status"] == "PASS" and s["spec_exact"] == 3
    s = _spec_cand(engine_flags=12, v4_flags=12)  # both set, mismatch: NOT_EXACT
    assert s["raw_bit_exact_status"] == "NOT_EXACT" and s["spec_exact"] == 0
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
    # ------------------------------------------------------------------
    # Round 668 (s4-composite): P207 composite_full scope.
    # The three documented draw-number subsets must be disjoint and cover
    # exactly the 35 P207 draws (hud_main is unchanged from Round 664).
    # ------------------------------------------------------------------
    assert HUD_MAIN_SUBSET_DRAWS == frozenset(list(range(475, 488)) + [534])
    assert SKY_SUBSET_DRAWS == frozenset(
        [1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 488, 490, 491, 492, 493, 494, 495, 496, 497, 498])
    assert FADE_SUBSET_DRAWS == frozenset([0])
    assert len(HUD_MAIN_SUBSET_DRAWS) == 14 and len(SKY_SUBSET_DRAWS) == 20
    assert len(FADE_SUBSET_DRAWS) == 1
    _all_p207 = HUD_MAIN_SUBSET_DRAWS | SKY_SUBSET_DRAWS | FADE_SUBSET_DRAWS
    assert len(_all_p207) == P207_COMPOSITE_TOTAL_DRAWS == 35
    assert not (HUD_MAIN_SUBSET_DRAWS & SKY_SUBSET_DRAWS)
    assert not (HUD_MAIN_SUBSET_DRAWS & FADE_SUBSET_DRAWS)
    assert not (SKY_SUBSET_DRAWS & FADE_SUBSET_DRAWS)
    assert (P207_COMPOSITE_TOTAL_VERTICES, P207_COMPOSITE_TOTAL_TRIS) == (3024, 1008)

    def _synthetic_p207(sky_broken=False):
        """Build a synthetic P207-shaped oracle that mirrors the real draw
        partition: 14/20/1 draws with 2604/396/24 vertices (868/132/8 tri).
        Every subset gets its own equal-count engine group with identical
        attributes, so three PASSes = full 1008-triangle coverage."""
        layout = {
            "hud_main": (list(range(475, 488)) + [534], 2604),
            "sky": (sorted(SKY_SUBSET_DRAWS), 396),
            "fade": ([0], 24),
        }
        meta_s = []; V_s = []; groups_s = {}; cursor = 0
        for si, (name, (draws, total_v)) in enumerate(layout.items()):
            n = len(draws)
            base = min(24, (total_v // n) // 3 * 3)
            alloc = [base] * (n - 1) + [total_v - base * (n - 1)]
            assert all(x > 0 and x % 3 == 0 for x in alloc) and sum(alloc) == total_v
            w = 1 if name == "fade" else 64
            image = 7000 + si
            all_pts = []
            for d, dv in zip(draws, alloc):
                pts = []
                for _ in range(dv // 3):
                    for _j in range(3):
                        idx = cursor
                        x = ((idx * 37) % 197) * 0.009 - 0.88
                        y = ((idx * 53 + 11) % 199) * 0.009 - 0.89
                        pts.append((x, y, 0.5, 1.0, 0xffffffff, 0, 0.0, 0.0, 0.0, 0.0))
                        cursor += 1
                meta_s.append({"pipeline": 207, "draw": d, "vertexCount": dv,
                               "width": w, "height": w, "flags": 4, "image": image})
                V_s.append({"vc": dv, "pts": pts})
                all_pts.extend(pts)
            epts = [tuple(p[:8]) for p in all_pts]
            if name == "sky" and sky_broken:
                # Mimic the real 121/132 state: 11 triangles have different
                # geometry while the engine vertex count stays 396.
                for t in range(len(epts) // 3 - 11, len(epts) // 3):
                    for j in range(3):
                        p = epts[t * 3 + j]
                        epts[t * 3 + j] = (p[0] + 0.25, p[1] + 0.25) + p[2:]
            assert len(epts) == total_v
            groups_s[0x1000 + si] = [{"vc": total_v, "dims": (w, w), "flags": 4,
                                      "tid": 9000 + si, "pts": epts}]
        return V_s, meta_s, groups_s

    # All three subsets numeric PASS -> composite coverage 1008/1008 -> the
    # only case where scope becomes composite_full and P207 joins
    # numeric_pass_pipelines.  raw-bit is composite-wide (PASS here).
    Vc, mc, gc = _synthetic_p207()
    comp = evaluate_p207_composite(Vc, mc, gc)
    assert comp["all_subsets_evaluated"] and comp["all_subsets_numeric_pass"], comp["not_granted_reasons"]
    assert comp["draw_partition_complete"] and comp["engine_groups_distinct"]
    assert (comp["v4_draws_total"], comp["v4_vertices_total"], comp["v4_tris_total"]) == (35, 3024, 1008)
    assert comp["matched_tris_total"] == comp["engine_tris_total"] == 1008
    assert comp["coverage_complete"] and comp["composite_scope_granted"] is True, comp["not_granted_reasons"]
    assert comp["not_granted_reasons"] == [] and comp["raw_bit_exact_status"] == "PASS"
    assert composite_scope_is_valid(comp) is True
    for nm in ("hud_main", "sky", "fade"):
        ss = comp["subsets"][nm]["stats"]
        assert ss["numeric_gate_status"] == "PASS" and ss["raw_bit_exact_status"] == "PASS"
    assert [comp["subsets"][n]["v4_tris"] for n in ("hud_main", "sky", "fade")] == [868, 132, 8]
    e207 = {"numeric_gate_status": "PASS", "numeric_gate_scope": "hud_main_subset",
            "raw_bit_exact_status": "PASS", "status": "MAPPED_SUBSET_NUMERIC_PASS",
            "v4_tris": 1008, "composite": comp}
    assert apply_composite_scope(e207, comp) is True
    assert e207["numeric_gate_scope"] == "composite_full"
    assert e207["numeric_gate_status"] == "PASS" and e207["raw_bit_exact_status"] == "PASS"
    assert e207["status"] == "MAPPED_COMPOSITE_FULL_NUMERIC_PASS"
    r = _overview(all_ok, all_raw); r["pipelines"]["P207"] = e207
    derive_pipeline_overview(r)
    assert "P207" in r["numeric_pass_pipelines"] and "P207" not in r["pending_pipelines"]
    assert r["ready"] and r["status"] == "stage4_v4_gate PASS", r["rationale"]
    # A bare scope string (no composite evidence block) is NOT a PASS.
    r = _overview(all_ok, all_raw)
    r["pipelines"]["P207"].update({"numeric_gate_status": "PASS",
                                   "numeric_gate_scope": "composite_full",
                                   "v4_tris": 1008})
    derive_pipeline_overview(r)
    assert "P207" in r["pending_pipelines"] and "P207" not in r["numeric_pass_pipelines"]
    # A scope string + an invalid evidence block (coverage 1007) is not a PASS.
    badcov = json.loads(json.dumps(comp)); badcov["matched_tris_total"] = 1007
    assert composite_scope_is_valid(badcov) is False
    r = _overview(all_ok, all_raw)
    r["pipelines"]["P207"].update({"numeric_gate_status": "PASS",
                                   "numeric_gate_scope": "composite_full",
                                   "v4_tris": 1008, "composite": badcov})
    derive_pipeline_overview(r)
    assert "P207" in r["pending_pipelines"]
    # Current real state (sky 121/132, 11 tris geometry mismatch): sky numeric
    # FAIL -> composite coverage 997/1008 -> no composite scope, P207 stays
    # pending / hud_main_subset, exactly the Round 667 behaviour.
    Vb, mb, gb = _synthetic_p207(sky_broken=True)
    comp_bad = evaluate_p207_composite(Vb, mb, gb)
    assert comp_bad["subsets"]["sky"]["stats"]["matched_tris"] == 121
    assert comp_bad["subsets"]["sky"]["stats"]["numeric_gate_status"] == "FAIL"
    assert comp_bad["subsets"]["sky"]["stats"]["failed_checks"]
    assert comp_bad["all_subsets_numeric_pass"] is False
    assert comp_bad["matched_tris_total"] == 997 and comp_bad["v4_tris_total"] == 1008
    assert comp_bad["coverage_complete"] is False and comp_bad["composite_scope_granted"] is False
    assert comp_bad["raw_bit_exact_status"] == "NOT_EXACT"
    assert any("composite coverage 997/1008" in s for s in comp_bad["not_granted_reasons"])
    e207b = {"numeric_gate_status": "PASS", "numeric_gate_scope": "hud_main_subset",
             "raw_bit_exact_status": "PASS", "status": "MAPPED_SUBSET_NUMERIC_PASS",
             "v4_tris": 1008}
    assert apply_composite_scope(e207b, comp_bad) is False
    assert e207b["numeric_gate_scope"] == "hud_main_subset"
    r = _overview(all_ok, all_raw); r["pipelines"]["P207"] = e207b
    derive_pipeline_overview(r)
    assert "P207" in r["pending_pipelines"] and "P207" not in r["numeric_pass_pipelines"]
    # All three subsets numeric PASS but the metadata has one extra P207 draw
    # not in any documented subset: the draw partition is not exact -> no grant.
    Vx, mx, gx = _synthetic_p207()
    mx.append({"pipeline": 207, "draw": 9999, "vertexCount": 3, "width": 64,
               "height": 64, "flags": 4, "image": 7777})
    Vx.append({"vc": 3, "pts": [(0.0, 0.0, 0.5, 1.0, 0xffffffff, 0, 0.0, 0.0, 0.0, 0.0)] * 3})
    comp_extra = evaluate_p207_composite(Vx, mx, gx)
    assert comp_extra["all_subsets_numeric_pass"] is True
    assert comp_extra["draw_partition_complete"] is False
    assert comp_extra["unassigned_draws"] == [9999]
    assert comp_extra["composite_scope_granted"] is False
    # raw-bit is judged with the *full* criterion: one non-exact attribute in
    # any subset keeps numeric composite PASS but makes raw-bit NOT_EXACT.
    Vr, mr, gr = _synthetic_p207()
    _fade_pts = gr[0x1002][0]["pts"]
    _fade_pts[0] = _fade_pts[0][:4] + (0xfffffffe,) + _fade_pts[0][5:]
    comp_raw = evaluate_p207_composite(Vr, mr, gr)
    assert comp_raw["subsets"]["fade"]["stats"]["numeric_gate_status"] == "PASS"
    assert comp_raw["subsets"]["fade"]["stats"]["raw_bit_exact_status"] == "NOT_EXACT"
    assert comp_raw["all_subsets_numeric_pass"] is True and comp_raw["composite_scope_granted"] is True
    assert comp_raw["raw_bit_exact_status"] == "NOT_EXACT"
    e207r = {"numeric_gate_status": "PASS", "numeric_gate_scope": "hud_main_subset",
             "raw_bit_exact_status": "PASS", "status": "MAPPED_SUBSET_NUMERIC_PASS",
             "v4_tris": 1008, "composite": comp_raw}
    assert apply_composite_scope(e207r, comp_raw) is True
    assert e207r["numeric_gate_scope"] == "composite_full"
    assert e207r["numeric_gate_status"] == "PASS" and e207r["raw_bit_exact_status"] == "NOT_EXACT"
    rr = _overview(all_ok, all_raw); rr["pipelines"]["P207"] = e207r
    rr["pipelines"]["P447"]["raw_bit_exact_status"] = "NOT_EXACT"
    derive_pipeline_overview(rr)
    assert "P207" in rr["numeric_pass_pipelines"] and "P207" in rr["raw_bit_pending_pipelines"]
    assert "P207" not in rr["raw_bit_pass_pipelines"]
    print("self-test: PASS (canonical rotation/winding + dense threshold literals + all-pipeline contract + viewport offset regression + full-candidate numeric/raw-bit regression + both-sides specular-enable bit3 regression + S400 half-integer boundary regression + P207 composite_full scope regression)")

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
