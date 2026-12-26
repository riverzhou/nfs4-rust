//! 64/32-bit host for the THRASH driver.
//!
//! With no arguments it runs the ABI smoke test.  With `--replay MANIFEST OUT`
//! it asks the driver core to render the reconstructed dump frame; the same
//! binary built for i686 and x86_64 exercises both driver builds.

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 2 && args[1] == "--modes" {
        unsafe {
            let d = &*vulkan::about();
            let modes = d.modes as *const vulkan::Mode;
            for i in 0..d.mode_count as usize {
                let m = &*modes.add(i);
                println!("{i}: {}x{}x{} fmt={}", m.width, m.height, m.bits, m.format);
            }
        }
        return;
    }
    if args.len() >= 4 && args[1] == "--replay" {
        vulkan::replay::render(
            std::path::Path::new(&args[2]),
            std::path::Path::new(&args[3]),
        )
        .unwrap();
        println!("replayed {} -> {}", args[2], args[3]);
        return;
    }

    unsafe {
        assert_eq!(vulkan::init(), 1);
        // Retail _THRASH_is@0 @ 0x1001F330 returns 100.
        assert_eq!(vulkan::is(), 100);
        assert_eq!(vulkan::setvideomode(1, 0, 1), 1);
        // ABI entries added from the remaining retail exports.
        assert_eq!(vulkan::idle(), 1);
        assert_eq!(vulkan::createwindow(0, 0, 0, 0), 1);
        assert_eq!(vulkan::destroywindow(0), 1);
        assert_eq!(vulkan::getwindowtexture(0), 1);
        assert_eq!(vulkan::getstate(0x400), 1);
        let h1 = vulkan::talloc(4, 4, 6, 0, 0);
        assert_eq!(h1, 4097);
        assert_eq!(vulkan::treset(), 1);
        assert_eq!(vulkan::talloc(4, 4, 6, 0, 0), 4097);
        assert_eq!(vulkan::setstate(4, 1), 1);
        assert_eq!(vulkan::getstate(4), 1);
        assert_eq!(vulkan::setstate(4, 0), 1);
        assert_eq!(vulkan::getstate(4), 0);
        assert_eq!(vulkan::tfree(0), 1);
        assert_eq!(
            vulkan::tupdaterect(0, 0, 0, 0, 0, 0, 0, 0, 0),
            1
        );
        assert_eq!(vulkan::clip(0, 0, 0, 0), 1);
        assert_eq!(vulkan::selectdisplay(0), 1);
        assert_eq!(vulkan::sync(0), 0);
        assert_eq!(vulkan::sync(1), 0);
        assert_eq!(vulkan::restore(), 1);
        let mut probe = [0u32; 20];
        assert_eq!(
            vulkan::nfs4_get_frame_probe_stats(probe.as_mut_ptr(), 79),
            0
        );
        assert_eq!(
            vulkan::nfs4_get_frame_probe_stats(probe.as_mut_ptr(), 80),
            0
        );
        // Success path: THRASH_FRAME_HASH_LOG set, out non-null and size=80
        // returns 1 and dword0=2; flags are 0 or 0xF (four retail feature
        // bytes are all forced to UncappedFPS in 0x1001B4A0), and stat blocks
        // stay zero because frame-hash hooks are not installed.
        std::env::set_var("THRASH_FRAME_HASH_LOG", "1");
        // Retail reads THRASH_FRAME_HASH_LOG in 0x1001B4A0 (about) into
        // byte_110A516C; re-run about() so the cached flag is set before the
        // export is queried.
        let _ = vulkan::about();
        let mut stats = [0xDEADBEEFu32; 20];
        assert_eq!(
            vulkan::nfs4_get_frame_probe_stats(stats.as_mut_ptr(), 80),
            1
        );
        assert_eq!(stats[0], 2);
        assert!(stats[1] == 0 || stats[1] == 0xF);
        assert_eq!(&stats[2..], &[0u32; 18]);
        std::env::remove_var("THRASH_FRAME_HASH_LOG");
        let d = vulkan::about();
        assert!(!d.is_null());
        let d = &*d;
        let modes = d.modes as *const vulkan::Mode;
        let m1 = &*modes.add(1);
        println!(
            "descriptor: signature={:#x} size={} version={} modes={} mode1={}x{}@{}",
            d.signature, d.size, d.version, d.mode_count, m1.width, m1.height, m1.bits
        );
        let lock = vulkan::lockwindow();
        assert!(!lock.is_null());
        let lock = &*lock;
        println!(
            "lock: data={:#x} stride={} format={} {}x{}",
            lock.data, lock.stride, lock.format, lock.width, lock.height
        );
        assert_eq!(
            vulkan::unlockwindow(lock as *const _ as usize),
            1
        );
        // Retail 0x10020D20 updates the lock descriptor for the current
        // depth: mode 21 is 640x480x16 (format 4, stride 1280).
        assert_eq!(vulkan::setvideomode(21, 0, 1), 1);
        let lock16 = vulkan::lockwindow();
        assert!(!lock16.is_null());
        let lock16 = &*lock16;
        assert_eq!((lock16.width, lock16.height), (640, 480));
        assert_eq!(lock16.stride, 1280);
        assert_eq!(lock16.format, 4);
        // Restore the default mode used by the rest of the smoke output.
        assert_eq!(vulkan::setvideomode(1, 0, 1), 1);
    }
}
