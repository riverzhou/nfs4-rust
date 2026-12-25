"""R725: enumerate RDC draw calls / buffers to locate the cloud draw in the tick451 frame."""
import os
import sys
import traceback
import renderdoc as rd

OUT = r"D:\GitHub\nfs4\build\recon\round725\run451\analysis"
CAP = r"D:\GitHub\nfs4\build\recon\round725\run451\capture\same_run.rdc"
LOG = os.path.join(OUT, "r725_t451_rdc_findcloud.log")
log = open(LOG, "w", encoding="utf-8")


def p(*a):
    print(*a, file=log, flush=True)


try:
    cap = rd.OpenCaptureFile()
    res = cap.OpenFile(CAP, "", None)
    res, ctl = cap.OpenCapture(rd.ReplayOptions(), None)
    p("capture", res)
    flat = []

    def walk(acts):
        for a in acts:
            flat.append(a)
            walk(a.children)

    walk(ctl.GetRootActions())
    p("actions", len(flat))

    bufs = list(ctl.GetBuffers())
    p("buffers", len(bufs))
    for b in bufs:
        try:
            sz = getattr(b, "length", None) or getattr(b, "byteSize", None)
            p("  buf", str(b.resourceId), sz, getattr(b, "creationFlags", ""))
        except Exception as e:
            p("  buf err", e)

    draws = [a for a in flat if (a.flags & rd.ActionFlags.Drawcall)]
    p("drawcalls", len(draws))
    from collections import Counter
    cnt = Counter((a.numIndices, getattr(a, "vertexOffset", None)) for a in draws)
    p("counts(numIndices,vertexOffset):", cnt.most_common(30))
    big = []
    for a in draws:
        try:
            ctl.SetFrameEvent(a.eventId, True)
            pipe = ctl.GetPipelineState()
            vbs = pipe.GetVBuffers()
            gpo = str(pipe.GetGraphicsPipelineObject())
            for vb in vbs:
                sz = None
                for b in bufs:
                    if str(b.resourceId) == str(vb.resourceId):
                        sz = getattr(b, "length", None) or getattr(b, "byteSize", None)
                if sz and sz >= 1223160:
                    p("BIG VB draw", a.eventId, "numIndices", a.numIndices,
                      "vertexOffset", getattr(a, "vertexOffset", None),
                      "stride", vb.byteStride, "vb", str(vb.resourceId), "vbOffset", vb.byteOffset,
                      "size", sz, "pipeline", gpo, "flags", a.flags)
                    big.append(a.eventId)
        except Exception as e:
            p("draw err", a.eventId, repr(e))
    p("big_vb_draws", big)
    # also dump the biggest numIndices draws
    top = sorted(draws, key=lambda x: -int(x.numIndices))[:15]
    p("top_numIndices", [(a.eventId, a.numIndices, getattr(a, "vertexOffset", None)) for a in top])
    ctl.Shutdown()
    cap.Shutdown()
    log.close()
    os._exit(0)
except Exception:
    p(traceback.format_exc())
    log.close()
    os._exit(1)
