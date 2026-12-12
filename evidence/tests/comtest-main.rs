// COM activation harness (EV-038): CoCreateInstance through the
// registry-registered in-proc server — proves DllRegisterServer +
// DllGetClassObject + factory CreateInstance work via real COM
// activation, not just LoadLibrary. Usage: comtest.exe (no args;
// run after regsvr32 on the DLL under test).
use std::sync::atomic::{AtomicU32, Ordering};

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: *mut u8, mode: u32) -> u32;
    fn CoCreateInstance(
        clsid: *const G,
        outer: *mut u8,
        ctx: u32,
        iid: *const G,
        out: *mut *mut u8,
    ) -> u32;
    fn CoGetClassObject(
        clsid: *const G,
        ctx: u32,
        reserved: *mut u8,
        iid: *const G,
        out: *mut *mut u8,
    ) -> u32;
    fn CoUninitialize();
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
struct G {
    d1: u32,
    d2: u16,
    d3: u16,
    d4: [u8; 8],
}
const fn g(d1: u32, d2: u16, d3: u16, b: [u8; 8]) -> G {
    G { d1, d2, d3, d4: b }
}
const CLSID_DP: G = g(0xd1eb6d20, 0x8923, 0x11d0, [0x9d, 0x97, 0x00, 0xa0, 0xc9, 0x0a, 0x43, 0xcb]);
const CLSID_LOBBY: G = g(0x2fe8f810, 0xb2a5, 0x11d0, [0xa7, 0x87, 0x00, 0x00, 0xf8, 0x03, 0xab, 0xfc]);
const IID4: G = g(0x0ab1c530, 0x4745, 0x11d1, [0xa7, 0xa1, 0x00, 0x00, 0xf8, 0x03, 0xab, 0xfc]);
const IID_LOBBY3: G = g(0x2db72490, 0x652c, 0x11d1, [0xa7, 0xa8, 0x00, 0x00, 0xf8, 0x03, 0xab, 0xfc]);
const IID_FACTORY: G = g(
    0x00000001,
    0x0000,
    0x0000,
    [0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
);
const BOGUS: G = g(0xeeeeeeee, 0xeeee, 0xeeee, [0xee; 8]);

type QiFn = unsafe extern "system" fn(*mut u8, *const G, *mut *mut u8) -> u32;

static FAILS: AtomicU32 = AtomicU32::new(0);
fn check(name: &str, ok: bool) {
    println!("CHECK {name} {}", if ok { "PASS" } else { "FAIL" });
    if !ok {
        FAILS.fetch_add(1, Ordering::SeqCst);
    }
}

unsafe fn slot<T>(obj: *mut u8, idx: usize) -> T {
    let vt = unsafe { *(obj as *const *const usize) };
    let addr = unsafe { *vt.add(idx) };
    unsafe { std::mem::transmute_copy(&addr) }
}

fn main() {
    unsafe {
        // COINIT_APARTMENTTHREADED = 2; RPC_E_CHANGED_MODE (0x80010106)
        // is tolerated (already initialized as MTA by the loader).
        let hr_init = CoInitializeEx(std::ptr::null_mut(), 2);
        check(
            &format!("CoInitialize hr={hr_init:#010x}"),
            hr_init == 0 || hr_init == 0x80010106,
        );
        // CLSCTX_INPROC_SERVER = 4
        let mut obj: *mut u8 = std::ptr::null_mut();
        let hr = CoCreateInstance(&CLSID_DP, std::ptr::null_mut(), 4, &IID4, &mut obj);
        check(
            &format!("CoCreate(DirectPlay,IID4) hr={hr:#010x}"),
            hr == 0 && !obj.is_null(),
        );
        if obj.is_null() {
            // Diagnostic (EV-038): split class-object retrieval from
            // CreateInstance. (A CLSCTX_ALL retry segfaulted on the
            // runner against the orphaned registration — removed.)
            let mut fac: *mut u8 = std::ptr::null_mut();
            let hr2 = CoGetClassObject(&CLSID_DP, 4, std::ptr::null_mut(), &IID_FACTORY, &mut fac);
            println!("DIAG CoGetClassObject(DirectPlay,INPROC) hr={hr2:#010x} fac={fac:p}");
            println!("FAILS={}", FAILS.load(Ordering::SeqCst));
            std::process::exit(1);
        }
        let qi: QiFn = slot(obj, 0);
        let mut out: *mut u8 = std::ptr::null_mut();
        let hr = qi(obj, &IID4, &mut out);
        check(
            &format!("QI(IID4) hr={hr:#x} identity"),
            hr == 0 && out == obj,
        );
        out = obj;
        let hr = qi(obj, &BOGUS, &mut out);
        check(
            &format!("QI(bogus) hr={hr:#010x} null"),
            hr == 0x80004002 && out.is_null(),
        );
        let mut lobby: *mut u8 = std::ptr::null_mut();
        let hr = CoCreateInstance(&CLSID_LOBBY, std::ptr::null_mut(), 4, &IID_LOBBY3, &mut lobby);
        check(
            &format!("CoCreate(Lobby,Lobby3) hr={hr:#010x}"),
            hr == 0 && !lobby.is_null() && lobby != obj,
        );
        CoUninitialize();
        println!("FAILS={}", FAILS.load(Ordering::SeqCst));
        std::process::exit(if FAILS.load(Ordering::SeqCst) == 0 { 0 } else { 1 });
    }
}
