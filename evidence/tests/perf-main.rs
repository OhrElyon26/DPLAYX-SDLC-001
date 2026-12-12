// Perf harness (EV-052): timing loops over the DP4A surface, run
// against a DLL path argument:
//   perf.exe <dllpath>
// Prints PERF op=<name> n=<count> ms=<elapsed> lines. Used by the
// self-hosted oracle job for PERF-001/002 baselines (ours vs the
// Microsoft runtime on the same machine). LoadLibrary-based like
// winetest-main.rs; slot numbers mirror it.
use std::ffi::CString;
use std::io::Write;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

fn flush_out() {
    let _ = std::io::stdout().flush();
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut u8;
    fn GetProcAddress(module: *mut u8, name: *const u8) -> *mut u8;
}

type CreateFn = unsafe extern "system" fn(*const u8, *mut *mut u8, *mut u8) -> u32;

/// DPSPGUID_TCPIP in on-memory GUID layout (matches winetest-main).
/// Passing NULL fails on the Microsoft runtime with E_INVALIDARG
/// and MODEM fails there with DPERR_UNAVAILABLE when no MODEM SP
/// is installed (oracle run EV-052) — TCP/IP is the provider both
/// runtimes accept. Ours also accepts NULL/MODEM (documented
/// divergence candidates for the differential report).
#[repr(C)]
#[derive(Clone, Copy)]
struct G {
    d1: u32,
    d2: u16,
    d3: u16,
    d4: [u8; 8],
}
const TCPIP: G = G {
    d1: 0x36e9_5ee0,
    d2: 0x8577,
    d3: 0x11cf,
    d4: [0x96, 0x0c, 0x00, 0x80, 0xc7, 0x53, 0x4e, 0x82],
};
/// IID_IDirectPlay4A {0AB1C531-4745-11D1-A7A1-0000F803ABFC} (EV-053;
/// bytes match dplay-types catalogue + winetest_main).
const IID4A_G: G = G {
    d1: 0x0ab1_c531,
    d2: 0x4745,
    d3: 0x11d1,
    d4: [0xa7, 0xa1, 0x00, 0x00, 0xf8, 0x03, 0xab, 0xfc],
};
type OpenFn = unsafe extern "system" fn(*mut u8, *mut u8, u32) -> u32;
type CreatePlayerFn =
    unsafe extern "system" fn(*mut u8, *mut u32, *mut u8, *mut u8, *mut u8, u32, u32) -> u32;
type DestroyPlayerFn = unsafe extern "system" fn(*mut u8, u32) -> u32;
type EnumPlayersFn =
    unsafe extern "system" fn(*mut u8, *const u8, *mut u8, *mut u8, u32) -> u32;
type SendFn = unsafe extern "system" fn(*mut u8, u32, u32, u32, *mut u8, u32) -> u32;
type ReceiveFn = unsafe extern "system" fn(*mut u8, *mut u32, *mut u32, u32, *mut u8, *mut u32) -> u32;
type CloseFn = unsafe extern "system" fn(*mut u8) -> u32;

static ENUM_COUNT: AtomicU32 = AtomicU32::new(0);
unsafe extern "system" fn enum_cb(
    _id: u32,
    _flags: u32,
    _name: *const u8,
    _flags2: u32,
    _ctx: *mut u8,
) -> i32 {
    ENUM_COUNT.fetch_add(1, Ordering::SeqCst);
    1
}

unsafe fn slot<T>(obj: *mut u8, idx: usize) -> T {
    let vt = unsafe { *(obj as *const *const usize) };
    let addr = unsafe { *vt.add(idx) };
    unsafe { std::mem::transmute_copy(&addr) }
}

fn report(op: &str, n: u32, start: Instant, ok: bool) {
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    println!("PERF op={op} n={n} ms={ms:.3} us_per_op={:.3} ok={ok}", ms * 1000.0 / f64::from(n));
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_default();
    let cpath = CString::new(path.replace('/', "\\")).expect("path");
    unsafe {
        let dll = LoadLibraryA(cpath.as_ptr() as *const u8);
        if dll.is_null() {
            println!("PERF_FAIL LoadLibrary");
            flush_out();
            std::process::exit(1);
        }
        let create: CreateFn =
            std::mem::transmute(GetProcAddress(dll, b"DirectPlayCreate\0".as_ptr()));
        // EV-053: CoInitialize before COM use (Microsoft runtime
        // factory/Open paths require it; oracle runner evidence).
        unsafe {
            let ole = LoadLibraryA(b"ole32.dll\0".as_ptr());
            if !ole.is_null() {
                let coinit: unsafe extern "system" fn(*mut u8) -> u32 = std::mem::transmute(
                    GetProcAddress(ole, b"CoInitialize\0".as_ptr()),
                );
                let _ = coinit(std::ptr::null_mut());
            }
        }
        let mut obj: *mut u8 = std::ptr::null_mut();
        let hr = create(&TCPIP as *const G as *const u8, &mut obj, std::ptr::null_mut());
        if hr != 0 || obj.is_null() {
            println!("PERF_FAIL DirectPlayCreate hr={hr:#x}");
            flush_out();
            std::process::exit(1);
        }
        println!("PERF_STAGE create ok");
        flush_out();
        // EV-053: switch to the QI'd IID4A pointer (Microsoft's
        // create pointer crashes at Open on the oracle runner).
        {
            let qi_fn: unsafe extern "system" fn(*mut u8, *const G, *mut *mut u8) -> u32 =
                slot(obj, 0);
            let mut o4a: *mut u8 = std::ptr::null_mut();
            let hr = qi_fn(obj, &IID4A_G, &mut o4a);
            println!("PERF_STAGE qi4a hr={hr:#x} same={}", o4a == obj);
            flush_out();
            if hr == 0 && !o4a.is_null() {
                obj = o4a;
            }
        }
        // Open(CREATE) with a minimal desc (mirrors winetest-main).
        let sess_name = b"PerfRoom\0";
        let mut desc = [0u32; 20];
        desc[0] = 80;
        // EV-053: nonzero instance/application GUIDs (zero GUIDs
        // crash Microsoft's Open; see winetest-main).
        desc[2] = 0x1111_1111;
        desc[3] = 0x2222_3333;
        desc[4] = 0x4444_5555;
        desc[5] = 0x6666_7777;
        desc[6] = 0x8888_8888;
        desc[7] = 0x9999_aaaa;
        desc[8] = 0xbbbb_cccc;
        desc[9] = 0xdddd_eeee;
        desc[10] = 8;
        desc[12] = sess_name.as_ptr() as u32;
        let open_fn: OpenFn = slot(obj, 24);
        let hr = open_fn(obj, desc.as_mut_ptr() as *mut u8, 2);
        if hr != 0 {
            println!("PERF_FAIL Open hr={hr:#x}");
            flush_out();
            std::process::exit(1);
        }
        println!("PERF_STAGE open ok");
        flush_out();
        let cp: CreatePlayerFn = slot(obj, 6);
        let pname = b"Perf\0";
        let p = pname.as_ptr() as usize;
        let mut name_struct = [p, 0usize, p, p];
        // DPName is 16 bytes: dwSize, dwFlags, short*, long*. The
        // array above puts the size in the low half on 32-bit.
        name_struct[0] = 16;
        let mut me: u32 = 0;
        let hr = cp(
            obj,
            &mut me,
            name_struct.as_mut_ptr() as *mut u8,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
            0,
        );
        if hr != 0 || me == 0 {
            println!("PERF_FAIL CreatePlayer hr={hr:#x} id={me}");
            flush_out();
            std::process::exit(1);
        }
        println!("PERF_STAGE createplayer ok id={me}");
        flush_out();
        let send_fn: SendFn = slot(obj, 26);
        let recv_fn: ReceiveFn = slot(obj, 25);
        let ep: EnumPlayersFn = slot(obj, 12);
        let dp: DestroyPlayerFn = slot(obj, 9);
        let close_fn: CloseFn = slot(obj, 4);

        let hello = b"hello";
        let mut mbuf = vec![0u8; 2048];
        // Warmup (first-call init costs differ per implementation).
        for _ in 0..50 {
            let _ = send_fn(obj, me, me, 0, hello.as_ptr() as *mut u8, 5);
            let (mut f, mut t, mut msz) = (0u32, 0u32, 0u32);
            let _ = recv_fn(obj, &mut f, &mut t, 0, std::ptr::null_mut(), &mut msz);
            msz = mbuf.len() as u32;
            let _ = recv_fn(obj, &mut f, &mut t, 0, mbuf.as_mut_ptr(), &mut msz);
        }

        // 1) Send+Receive ping-pong (small payloads).
        let n = 2000u32;
        let mut ok = true;
        let t0 = Instant::now();
        for _ in 0..n {
            if send_fn(obj, me, me, 0, hello.as_ptr() as *mut u8, 5) != 0 {
                ok = false;
            }
            let (mut f, mut t, mut msz) = (0u32, 0u32, mbuf.len() as u32);
            if recv_fn(obj, &mut f, &mut t, 0, mbuf.as_mut_ptr(), &mut msz) != 0 {
                ok = false;
            }
        }
        report("send_recv_small", n, t0, ok);

        // 2) EnumPlayers (count callback).
        let n = 200u32;
        let t0 = Instant::now();
        for _ in 0..n {
            let _ = ep(
                obj,
                std::ptr::null(),
                enum_cb as *mut u8,
                std::ptr::null_mut(),
                0,
            );
        }
        report("enum_players", n, t0, true);

        // 3) Create+Destroy player churn.
        let n = 200u32;
        let mut ok = true;
        let t0 = Instant::now();
        for _ in 0..n {
            let mut id: u32 = 0;
            if cp(
                obj,
                &mut id,
                name_struct.as_mut_ptr() as *mut u8,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
                0,
            ) != 0
            {
                ok = false;
                break;
            }
            if dp(obj, id) != 0 {
                ok = false;
                break;
            }
        }
        report("create_destroy_player", n, t0, ok);

        // 4) Send+Receive 1 KiB payloads.
        let big = vec![b'x'; 1024];
        let n = 500u32;
        let mut ok = true;
        let t0 = Instant::now();
        for _ in 0..n {
            if send_fn(obj, me, me, 0, big.as_ptr() as *mut u8, big.len() as u32) != 0 {
                ok = false;
            }
            let (mut f, mut t, mut msz) = (0u32, 0u32, mbuf.len() as u32);
            if recv_fn(obj, &mut f, &mut t, 0, mbuf.as_mut_ptr(), &mut msz) != 0 {
                ok = false;
            }
        }
        report("send_recv_1k", n, t0, ok);

        let _ = close_fn(obj);
        println!("PERF_DONE ok=true");
    }
}
