"""R725 tick451: dump the full VB (1,223,160 B of the 4,000,000 B resource 106) at cloud draw event 27."""
import hashlib
import os
import traceback
import renderdoc as rd

OUT = r"D:\GitHub\nfs4\build\recon\round725\run451\analysis"
CAP = r"D:\GitHub\nfs4\build\recon\round725\run451\capture\same_run.rdc"
LOG = os.path.join(OUT, "r725_t451_rdc_dumpvb.log")
log = open(LOG, "w", encoding="utf-8")


def p(*a):
    print(*a, file=log, flush=True)


try:
    cap = rd.OpenCaptureFile()
    cap.OpenFile(CAP, "", None)
    res, ctl = cap.OpenCapture(rd.ReplayOptions(), None)
    flat = []

    def walk(acts):
        for a in acts:
            flat.append(a)
            walk(a.children)

    walk(ctl.GetRootActions())
    a = [x for x in flat if x.eventId == 27][0]
    p("event 27", "numIndices", a.numIndices, "vertexOffset", getattr(a, "vertexOffset", None), "flags", a.flags)
    ctl.SetFrameEvent(27, True)
    pipe = ctl.GetPipelineState()
    vbs = pipe.GetVBuffers()
    for vb in vbs:
        p("vb", str(vb.resourceId), "stride", vb.byteStride, "offset", vb.byteOffset)
    vb = vbs[0]
    full = bytes(ctl.GetBufferData(vb.resourceId, 0, 1223160))
    fn = os.path.join(OUT, "r725_t451_rdc_vb_full.bin")
    open(fn, "wb").write(full)
    p("full", len(full), hashlib.sha256(full).hexdigest())
    n = int(a.numIndices)
    fv = int(getattr(a, "vertexOffset", 0))
    slice_ = bytes(ctl.GetBufferData(vb.resourceId, fv * vb.byteStride, n * vb.byteStride))
    fn2 = os.path.join(OUT, "r725_t451_rdc_vb_drawslice.bin")
    open(fn2, "wb").write(slice_)
    p("slice", n, "offset", fv * vb.byteStride, len(slice_), hashlib.sha256(slice_).hexdigest())
    ctl.Shutdown()
    cap.Shutdown()
    log.close()
    os._exit(0)
except Exception:
    p(traceback.format_exc())
    log.close()
    os._exit(1)
