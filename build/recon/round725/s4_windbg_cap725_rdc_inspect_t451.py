"""Round723: inspect the AA=0 same_run.rdc (run under qrenderdoc --ui-python).

- locate the 312-vertex P208 cloud draw, dump its full vertex buffer (1,223,160 B)
  and the 312-record slice
- find the final Presented image, save it as 4K PNG (candidate per big texture)
- log 3840x2160 textures incl. sampleCount -> evidence that retail really ran 1x
"""
import os
import sys
import traceback
import hashlib

import renderdoc as rd

OUT = r"D:\GitHub\nfs4\build\recon\round725\run451\analysis"
CAP = r"D:\GitHub\nfs4\build\recon\round725\run451\capture\same_run.rdc"
LOG = os.path.join(OUT, "r725_t451_rdc_inspect.log")
log = open(LOG, "w", encoding="utf-8")


def p(*a):
    print(*a, file=log, flush=True)


try:
    cap = rd.OpenCaptureFile()
    res = cap.OpenFile(CAP, "", None)
    p("open", res)
    res, ctl = cap.OpenCapture(rd.ReplayOptions(), None)
    p("capture", res)
    if res != rd.ResultCode.Succeeded:
        raise RuntimeError(str(res))

    flat = []

    def walk(acts):
        for a in acts:
            flat.append(a)
            walk(a.children)

    walk(ctl.GetRootActions())
    p("actions", len(flat), "last_event", flat[-1].eventId)

    texs = list(ctl.GetTextures())
    big = [t for t in texs if t.width == 3840 and t.height == 2160]
    p("textures", len(texs), "big3840x2160")
    for t in big:
        attrs = {}
        for k in ("width", "height", "depth", "format", "mips", "samples", "sampleCount", "creationFlags", "resourceId"):
            try:
                v = getattr(t, k)
                attrs[k] = str(v)
            except Exception:
                pass
        p("  big", str(t.resourceId), attrs)
    # raw dir of one texture for API discovery
    if big:
        p("  tex_dir", [k for k in dir(big[0]) if not k.startswith("_")])

    pres = []
    for a in flat:
        if ("present" in str(a.flags).lower()) or ("swapchain" in str(a.flags).lower()):
            pres.append((a.eventId, str(a.flags)))
    p("present_actions", len(pres), pres[-12:])

    clouds = [a for a in flat if (a.flags & rd.ActionFlags.Drawcall) and a.numIndices == 312]
    p("draws_312", [(a.eventId, a.numIndices, getattr(a, "vertexOffset", None), str(a.flags)) for a in clouds])
    vb_full_sha = None
    for a in clouds:
        ctl.SetFrameEvent(a.eventId, True)
        pipe = ctl.GetPipelineState()
        vbs = pipe.GetVBuffers()
        gpo = str(pipe.GetGraphicsPipelineObject())
        p("cloud_draw", a.eventId, "pipeline", gpo, "vbs", [(str(v.resourceId), v.byteStride, v.byteOffset) for v in vbs])
        vb = vbs[0]
        stride = vb.byteStride
        fv = getattr(a, "vertexOffset", 0)
        p(" firstVertex(vertexOffset)", fv, "numIndices", a.numIndices, "stride", stride)
        for label, fv_use in (("action", fv), ("at93", 93)):
            off = vb.byteOffset + fv_use * stride
            size = 312 * stride
            try:
                data = bytes(ctl.GetBufferData(vb.resourceId, off, size))
                fn = os.path.join(OUT, f"r725_t451_rdc_p208_vb_{label}.bin")
                open(fn, "wb").write(data)
                p(" vb", label, "off", off, "size", len(data), "sha", hashlib.sha256(data).hexdigest(), "->", fn)
            except Exception as e:
                p(" vb err", label, repr(e))
        # full VB (1,223,160 B)
        try:
            full = bytes(ctl.GetBufferData(vb.resourceId, 0, 1223160))
            fn = os.path.join(OUT, "r725_t451_rdc_vb_full.bin")
            open(fn, "wb").write(full)
            vb_full_sha = hashlib.sha256(full).hexdigest()
            p(" fullvb", vb.resourceId, "size", len(full), "sha", vb_full_sha)
        except Exception as e:
            p(" fullvb err", repr(e))
        # sample count evidence: pipeline outputs
        try:
            outs = pipe.GetOutputTargets()
            p(" outputs", [str(o.resource) for o in outs])
            for o in outs:
                try:
                    d = ctl.GetTexture(o.resource)
                    p("   out_tex", str(o.resource), d.width, d.height, getattr(d, "samples", "?"), d.format.Name())
                except Exception as e:
                    p("   out_tex err", repr(e))
        except Exception as e:
            p(" outputs err", repr(e))
        break

    if pres:
        ev = pres[-1][0]
        ctl.SetFrameEvent(ev, True)
        p("at_present", ev)
        for t in big:
            ts = rd.TextureSave()
            ts.resourceId = t.resourceId
            ts.destType = rd.FileType.PNG
            ts.mip = 0
            fn = os.path.join(OUT, "r725_t451_present_%s.png" % str(t.resourceId).replace("::", "_"))
            try:
                ok = ctl.SaveTexture(ts, fn)
                p(" save", str(t.resourceId), ok, fn, os.path.getsize(fn) if os.path.exists(fn) else -1)
            except Exception as e:
                p(" save err", str(t.resourceId), repr(e))

    ctl.Shutdown()
    cap.Shutdown()
    log.close()
    os._exit(0)
except Exception:
    p(traceback.format_exc())
    log.close()
    os._exit(1)
