//! Session/player lifecycle for the singleton DirectPlay object (DOC-005 §3–4).
//!
//! Local-only semantics: no networking yet (Phase 11 transport). Open
//! records session state locally; JOIN creates a local placeholder host
//! player so enumeration behaves sanely. All state lives behind one
//! mutex; callbacks are invoked only after releasing it (REQ-SEC-006).

use std::collections::BTreeMap;
use std::ffi::c_void;

use dplay_types::{DpName, DpSessionDesc2, Guid, HResult, guids, hresults};
use win32_abi::{append_chunk, catch_ffi, read_u32, write_u32};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Idle,
    Hosting,
    Joined,
    Closed,
}

pub struct PlayerInfo {
    pub name: String,
    pub data: Vec<u8>,
    pub flags: u32,
    pub account: Vec<u8>,
}

pub struct GroupInfo {
    pub name: String,
    pub data: Vec<u8>,
    pub parent: u32,
    pub members: std::collections::BTreeSet<u32>,
    pub owner: u32,
    pub flags: u32,
    pub connection: Vec<u8>,
}

pub struct Msg {
    pub id: u32,
    pub from: u32,
    pub to: u32,
    pub flags: u32,
    pub data: Vec<u8>,
}

/// EV-055 (bug hunt): inbound-queue bounds. Previously the queue
/// grew without bound — a flooding peer (or a local Send loop)
/// whose messages the app never Receives could OOM the endpoint.
/// Count cap matches the GetMessageQueue-reported maximum (65535,
/// catalogue); the byte cap is a COMPATIBILITY-DECISION safety
/// bound (oracle internal byte limit unmeasured).
pub const MAX_QUEUE_MSGS: usize = 65535;
pub const MAX_QUEUE_BYTES: usize = 64 * 1024 * 1024;

pub struct SessionInner {
    pub state: SessionState,
    pub players: BTreeMap<u32, PlayerInfo>,
    pub groups: BTreeMap<u32, GroupInfo>,
    pub queue: std::collections::VecDeque<Msg>,
    /// Running sum of `queue` payload lengths (EV-055); updated on
    /// every push/remove/clear so the byte cap check is O(1).
    pub queued_bytes: usize,
    pub next_msg_id: u32,
    pub connection_blob: Vec<u8>,
    pub session_started: bool,
    pub session_name: String,
    pub password: String,
    pub session_guid: Guid,
    pub application_guid: Guid,
    pub max_players: u32,
    pub flags: u32,
}

impl SessionInner {
    pub fn new() -> Self {
        Self {
            state: SessionState::Idle,
            players: BTreeMap::new(),
            groups: BTreeMap::new(),
            queue: std::collections::VecDeque::new(),
            queued_bytes: 0,
            next_msg_id: 1,
            connection_blob: Vec::new(),
            session_started: false,
            session_name: String::new(),
            password: String::new(),
            session_guid: Guid::ZERO,
            application_guid: Guid::ZERO,
            max_players: 0,
            flags: 0,
        }
    }
    fn reset(&mut self, state: SessionState) {
        self.state = state;
        self.players.clear();
        self.groups.clear();
        self.queue.clear();
        self.queued_bytes = 0;
        self.next_msg_id = 1;
        self.connection_blob.clear();
        self.session_started = false;
        self.session_name.clear();
        self.password.clear();
        self.session_guid = Guid::ZERO;
        self.application_guid = Guid::ZERO;
        self.max_players = 0;
        self.flags = 0;
    }
    fn alloc_id(&self) -> u32 {
        self.alloc_id_bounded(u32::MAX)
    }

    /// Lowest free positive ID up to `max_id`, or 0 (the sentinel)
    /// when exhausted. EV-045 (RISK-012): previously exhaustion
    /// panicked via expect() — contained by catch_ffi as a generic
    /// failure, with silent wrap to the DPID_ALLPLAYERS sentinel
    /// avoided only by that panic. Callers must treat 0 as
    /// allocation failure (all three do).
    fn alloc_id_bounded(&self, max_id: u32) -> u32 {
        let mut id = 1u32;
        loop {
            if id > max_id {
                return 0;
            }
            if !self.players.contains_key(&id) && !self.groups.contains_key(&id) {
                return id;
            }
            match id.checked_add(1) {
                Some(n) => id = n,
                None => return 0,
            }
        }
    }
}

impl Default for SessionInner {
    fn default() -> Self {
        Self::new()
    }
}

fn with_session<R>(f: impl FnOnce(&mut SessionInner) -> R) -> R {
    let mut guard = super::object()
        .session
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    f(&mut guard)
}

/// Bounded C-string read (max 4096 bytes); lossy UTF-8.
/// # Safety: `ptr` must be null or point to a readable NUL-terminated string.
pub(crate) unsafe fn read_cstr(ptr: *const u8) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut bytes = Vec::new();
    for i in 0..4096usize {
        let b = unsafe { *ptr.add(i) };
        if b == 0 {
            break;
        }
        bytes.push(b);
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

unsafe fn name_from_dpname(ptr: *const DpName) -> String {
    if ptr.is_null() {
        return "Player".to_string();
    }
    let short = unsafe { (*ptr).short_name as *const u8 };
    if short.is_null() {
        "Player".to_string()
    } else {
        let s = unsafe { read_cstr(short) };
        if s.is_empty() {
            "Player".to_string()
        } else {
            s
        }
    }
}

pub unsafe extern "system" fn close(_this: *mut c_void) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { close_impl(_this) })
}

unsafe fn close_impl(_this: *mut c_void) -> u32 {
    super::transport::stop();
    with_session(|s| s.reset(SessionState::Closed));
    HResult::S_OK.0
}

pub unsafe extern "system" fn initialize(_this: *mut c_void, _guid: *const Guid) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { initialize_impl(_this, _guid) })
}

unsafe fn initialize_impl(_this: *mut c_void, _guid: *const Guid) -> u32 {
    HResult::S_OK.0
}

/// dwMaxPlayers contract (BUG_REPORT B1): 0 means unlimited.
fn can_add_player(s: &SessionInner) -> bool {
    s.max_players == 0 || (s.players.len() as u32) < s.max_players
}

/// Remove a player id from every group's membership set (BUG_REPORT B2).
fn scrub_player_from_groups(s: &mut SessionInner, id: u32) {
    for g in s.groups.values_mut() {
        g.members.remove(&id);
    }
}

pub unsafe extern "system" fn create_player(
    _this: *mut c_void,
    out_id: *mut u32,
    name: *mut DpName,
    _event: *mut c_void,
    _data: *mut c_void,
    _data_size: u32,
    flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe {
        create_player_impl(_this, out_id, name, _event, _data, _data_size, flags)
    })
}

unsafe fn create_player_impl(
    _this: *mut c_void,
    out_id: *mut u32,
    name: *mut DpName,
    _event: *mut c_void,
    _data: *mut c_void,
    _data_size: u32,
    flags: u32,
) -> u32 {
    if out_id.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let player_name = unsafe { name_from_dpname(name) };
    let account = player_name.as_bytes().to_vec();
    let wire_name = player_name.clone();
    let result = with_session(|s| {
        // EV-036: same seeding class as the EV-033 Send guard —
        // CreatePlayer outside Hosting/Joined created a player that
        // survived into the next Open (Open does not clear players).
        if s.state != SessionState::Hosting && s.state != SessionState::Joined {
            return Err(hresults::DPERR_UNINITIALIZED.0);
        }
        if !can_add_player(s) {
            return Err(hresults::DPERR_CANTCREATEPLAYER.0);
        }
        let id = s.alloc_id();
        if id == 0 {
            return Err(hresults::DPERR_CANTCREATEPLAYER.0);
        }
        s.players.insert(
            id,
            PlayerInfo {
                name: player_name,
                data: Vec::new(),
                flags,
                account,
            },
        );
        Ok(id)
    });
    match result {
        Ok(id) => {
            // Joined clients announce their real player name to the host
            // (reference bug 3.1: local name lost on join).
            super::transport::announce_name(id, &wire_name);
            unsafe { write_u32(out_id, id) };
            HResult::S_OK.0
        }
        Err(hr) => hr,
    }
}

pub unsafe extern "system" fn destroy_player(_this: *mut c_void, id: u32) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { destroy_player_impl(_this, id) })
}

unsafe fn destroy_player_impl(_this: *mut c_void, id: u32) -> u32 {
    let removed = with_session(|s| {
        if s.players.remove(&id).is_some() {
            scrub_player_from_groups(s, id);
            true
        } else {
            false
        }
    });
    if removed {
        // EV-039: also forget the transport peer mapping (the LEAVE
        // path already did). Without this, packets from the
        // destroyed player's address keep resolving to the dead id
        // (phantom sender) and a re-JOIN resurrects the dead id.
        super::transport::forget_peer(id);
        HResult::S_OK.0
    } else {
        hresults::DPERR_INVALIDPLAYER.0
    }
}

type EnumPlayersCb = unsafe extern "system" fn(u32, u32, *const DpName, u32, *mut c_void) -> i32;

pub unsafe extern "system" fn enum_players(
    _this: *mut c_void,
    _guid: *const Guid,
    callback: *mut c_void,
    ctx: *mut c_void,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { enum_players_impl(_this, _guid, callback, ctx, _flags) })
}

unsafe fn enum_players_impl(
    _this: *mut c_void,
    _guid: *const Guid,
    callback: *mut c_void,
    ctx: *mut c_void,
    _flags: u32,
) -> u32 {
    if callback.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let snapshot: Vec<(u32, String)> = with_session(|s| {
        s.players
            .iter()
            .map(|(id, p)| (*id, p.name.clone()))
            .collect()
    });
    let cb: EnumPlayersCb = unsafe { std::mem::transmute_copy(&callback) };
    for (id, pname) in snapshot {
        let cname = std::ffi::CString::new(pname)
            .unwrap_or_else(|_| std::ffi::CString::new("Player").unwrap());
        let dpname = DpName {
            dw_size: 16,
            dw_flags: 0,
            short_name: cname.as_ptr() as *mut u8,
            long_name: cname.as_ptr() as *mut u8,
        };
        let cont = unsafe { cb(id, 0, &dpname, 0, ctx) };
        if cont == 0 {
            break;
        }
    }
    HResult::S_OK.0
}

pub unsafe extern "system" fn get_player_name(
    _this: *mut c_void,
    id: u32,
    data: *mut c_void,
    size: *mut u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { get_player_name_impl(_this, id, data, size) })
}

unsafe fn get_player_name_impl(
    _this: *mut c_void,
    id: u32,
    data: *mut c_void,
    size: *mut u32,
) -> u32 {
    let Some(have) = (unsafe { read_u32(size) }) else {
        return HResult::E_INVALIDARG.0;
    };
    let found = with_session(|s| s.players.get(&id).map(|p| p.name.clone()));
    let Some(pname) = found else {
        return hresults::DPERR_INVALIDPLAYER.0;
    };
    // EV-054: size counts both short and long names (see write_dpname).
    let required = 16 + 2 * (pname.len() + 1);
    if data.is_null() || (have as usize) < required {
        unsafe { write_u32(size, required as u32) };
        return hresults::DPERR_BUFFERTOOSMALL.0;
    }
    let base = data as *mut u8;
    unsafe {
        std::ptr::write_unaligned(base as *mut u32, 16);
        std::ptr::write_unaligned(base.add(4) as *mut u32, 0);
        std::ptr::write_unaligned(base.add(8) as *mut usize, base as usize + 16);
        std::ptr::write_unaligned(
            base.add(12) as *mut usize,
            base as usize + 16 + pname.len() + 1,
        );
        std::ptr::copy_nonoverlapping(pname.as_ptr(), base.add(16), pname.len());
        *base.add(16 + pname.len()) = 0;
        let long_off = 16 + pname.len() + 1;
        std::ptr::copy_nonoverlapping(pname.as_ptr(), base.add(long_off), pname.len());
        *base.add(long_off + pname.len()) = 0;
        write_u32(size, required as u32);
    }
    HResult::S_OK.0
}

fn snapshot_desc(desc: *const DpSessionDesc2) -> (Guid, Guid, u32, String, String) {
    let d = unsafe { &*desc };
    let name = if d.session_name.is_null() {
        String::new()
    } else {
        unsafe { read_cstr(d.session_name as *const u8) }
    };
    let password = if d.password.is_null() {
        String::new()
    } else {
        unsafe { read_cstr(d.password as *const u8) }
    };
    (
        d.guid_instance,
        d.guid_application,
        d.dw_max_players,
        name,
        password,
    )
}

pub unsafe extern "system" fn set_session_desc(
    _this: *mut c_void,
    desc: *mut c_void,
    flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { set_session_desc_impl(_this, desc, flags) })
}

unsafe fn set_session_desc_impl(_this: *mut c_void, desc: *mut c_void, flags: u32) -> u32 {
    if desc.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let (inst, app, maxp, pname, password) = snapshot_desc(desc as *const DpSessionDesc2);
    with_session(|s| {
        s.session_guid = inst;
        s.application_guid = app;
        s.max_players = maxp;
        s.session_name = pname;
        s.password = password;
        s.flags = flags;
    });
    HResult::S_OK.0
}

pub unsafe extern "system" fn get_session_desc(
    _this: *mut c_void,
    data: *mut c_void,
    size: *mut u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { get_session_desc_impl(_this, data, size) })
}

unsafe fn get_session_desc_impl(_this: *mut c_void, data: *mut c_void, size: *mut u32) -> u32 {
    let Some(have) = (unsafe { read_u32(size) }) else {
        return HResult::E_INVALIDARG.0;
    };
    let (inst, app, maxp, flags, cur, sname) = with_session(|s| {
        (
            s.session_guid,
            s.application_guid,
            s.max_players,
            s.flags,
            s.players.len() as u32,
            s.session_name.clone(),
        )
    });
    let required = 80 + sname.len() + 1;
    if data.is_null() || (have as usize) < required {
        unsafe { write_u32(size, required as u32) };
        return hresults::DPERR_BUFFERTOOSMALL.0;
    }
    let base = data as *mut u8;
    let desc = DpSessionDesc2 {
        dw_size: 80,
        dw_flags: flags,
        guid_instance: inst,
        guid_application: app,
        dw_max_players: maxp,
        dw_current_players: cur,
        session_name: unsafe { base.add(80) },
        password: std::ptr::null_mut(),
        dw_reserved1: 0,
        dw_reserved2: 0,
        dw_user1: 0,
        dw_user2: 0,
        dw_user3: 0,
        dw_user4: 0,
    };
    unsafe {
        std::ptr::copy_nonoverlapping(
            &desc as *const DpSessionDesc2 as *const u8,
            base,
            core::mem::size_of::<DpSessionDesc2>(),
        );
        std::ptr::copy_nonoverlapping(sname.as_ptr(), base.add(80), sname.len());
        *base.add(80 + sname.len()) = 0;
        write_u32(size, required as u32);
    }
    HResult::S_OK.0
}

pub unsafe extern "system" fn open(_this: *mut c_void, desc: *mut c_void, flags: u32) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { open_impl(_this, desc, flags) })
}

unsafe fn open_impl(_this: *mut c_void, desc: *mut c_void, flags: u32) -> u32 {
    if desc.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    const DPOPEN_JOIN: u32 = 0x0000_0001;
    const DPOPEN_CREATE: u32 = 0x0000_0002;
    if flags & (DPOPEN_JOIN | DPOPEN_CREATE) == 0 {
        return HResult::E_INVALIDARG.0;
    }
    let (inst, app, maxp, pname, password) = snapshot_desc(desc as *const DpSessionDesc2);
    let is_create = flags & DPOPEN_CREATE != 0;
    let already = with_session(|s| {
        if s.state == SessionState::Hosting || s.state == SessionState::Joined {
            return true;
        }
        s.session_guid = inst;
        s.application_guid = app;
        s.max_players = maxp;
        s.flags = flags;
        s.session_name = pname.clone();
        s.password = password.clone();
        if is_create {
            s.state = SessionState::Hosting;
        } else {
            s.state = SessionState::Joined;
            if s.players.is_empty() {
                let host_name = if pname.is_empty() {
                    "Host".to_string()
                } else {
                    pname
                };
                s.players.insert(
                    1,
                    PlayerInfo {
                        account: host_name.as_bytes().to_vec(),
                        name: host_name,
                        data: Vec::new(),
                        flags: 0,
                    },
                );
            }
        }
        false
    });
    if already {
        hresults::DPERR_ALREADYINITIALIZED.0
    } else {
        let ok = if is_create {
            super::transport::start_host()
        } else {
            super::transport::set_join_password(password.as_bytes());
            super::transport::join_host()
        };
        if ok {
            HResult::S_OK.0
        } else {
            // EV-040: transport refused/failed (no host ACK, bind
            // failure). Previously ignored: S_OK with a phantom
            // Joined/Hosting state and host player. Roll back.
            with_session(|s| s.reset(SessionState::Idle));
            hresults::DPERR_CONNECTIONLOST.0
        }
    }
}

type EnumConnectionsCb = unsafe extern "system" fn(
    *const Guid,
    *const c_void,
    u32,
    *const DpName,
    u32,
    *mut c_void,
) -> i32;

fn connection_blob(provider: &Guid) -> Vec<u8> {
    let mut blob = Vec::new();
    append_chunk(&mut blob, &guids::DPAID_TotalSize, &80u32.to_le_bytes());
    append_chunk(
        &mut blob,
        &guids::DPAID_ServiceProvider,
        &win32_abi::guid_bytes(provider),
    );
    blob.extend_from_slice(&[0u8; 20]);
    blob
}

pub unsafe extern "system" fn enum_connections(
    _this: *mut c_void,
    _app: *const Guid,
    callback: *mut c_void,
    ctx: *mut c_void,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { enum_connections_impl(_this, _app, callback, ctx, _flags) })
}

unsafe fn enum_connections_impl(
    _this: *mut c_void,
    _app: *const Guid,
    callback: *mut c_void,
    ctx: *mut c_void,
    _flags: u32,
) -> u32 {
    if callback.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let cb: EnumConnectionsCb = unsafe { std::mem::transmute_copy(&callback) };
    let providers: [(Guid, &str); 3] = [
        (guids::DPSPGUID_SERIAL, "Serial Connection For DirectPlay"),
        (guids::DPSPGUID_MODEM, "Modem Connection For DirectPlay"),
        (
            guids::DPSPGUID_TCPIP,
            "Internet TCP/IP Connection For DirectPlay",
        ),
    ];
    for (provider, display) in providers {
        let blob = connection_blob(&provider);
        debug_assert_eq!(blob.len(), 80);
        let cname = std::ffi::CString::new(display).unwrap();
        let dpname = DpName {
            dw_size: 16,
            dw_flags: 0,
            short_name: cname.as_ptr() as *mut u8,
            long_name: cname.as_ptr() as *mut u8,
        };
        let cont = unsafe {
            cb(
                &provider,
                blob.as_ptr() as *const c_void,
                blob.len() as u32,
                &dpname,
                0,
                ctx,
            )
        };
        if cont == 0 {
            break;
        }
    }
    HResult::S_OK.0
}

// -------------------------------------------------- Phase 10 slice 2: data

/// Hard cap for caller-supplied blob copies. FFI sizes are untrusted:
/// without a cap a bogus 4 GiB claim would attempt a 4 GiB allocation
/// and over-read the caller's buffer (bug hunt 2026-12-12, EV-030).
const MAX_COPY_SIZE: u32 = 16 * 1024 * 1024;

fn copy_in(ptr: *mut c_void, size: u32) -> Option<Vec<u8>> {
    if size == 0 {
        return Some(Vec::new());
    }
    if size > MAX_COPY_SIZE {
        return None;
    }
    if ptr.is_null() {
        return None;
    }
    Some(unsafe { std::slice::from_raw_parts(ptr as *const u8, size as usize) }.to_vec())
}

/// Shared size-probe/copy for blob getters (data payloads).
/// Caller has already validated `size` is non-null.
/// # Safety: `data` must be null or writable for up to `*size` bytes.
unsafe fn probe_or_copy(data: *mut c_void, size: *mut u32, payload: &[u8]) -> u32 {
    let have = unsafe { read_u32(size) }.unwrap_or(0);
    let required = payload.len() as u32;
    if (have as usize) < payload.len() || (data.is_null() && required > 0) {
        unsafe { write_u32(size, required) };
        return hresults::DPERR_BUFFERTOOSMALL.0;
    }
    if required > 0 {
        unsafe { std::ptr::copy_nonoverlapping(payload.as_ptr(), data as *mut u8, payload.len()) };
    }
    unsafe { write_u32(size, required) };
    HResult::S_OK.0
}

/// Shared DPNAME+inline-string writer for GetPlayerName/GetGroupName.
/// # Safety: same contract as `probe_or_copy`.
unsafe fn write_dpname(data: *mut c_void, size: *mut u32, pname: &str) -> u32 {
    // EV-054 (oracle differential): required size counts BOTH the
    // short and long name strings ("Tester" -> 30, "Alpha" -> 28
    // on Microsoft's runtime); both are written.
    let required = 16 + 2 * (pname.len() + 1);
    let have = unsafe { read_u32(size) }.unwrap_or(0);
    if data.is_null() || (have as usize) < required {
        unsafe { write_u32(size, required as u32) };
        return hresults::DPERR_BUFFERTOOSMALL.0;
    }
    let base = data as *mut u8;
    unsafe {
        std::ptr::write_unaligned(base as *mut u32, 16);
        std::ptr::write_unaligned(base.add(4) as *mut u32, 0);
        std::ptr::write_unaligned(base.add(8) as *mut usize, base as usize + 16);
        std::ptr::write_unaligned(
            base.add(12) as *mut usize,
            base as usize + 16 + pname.len() + 1,
        );
        std::ptr::copy_nonoverlapping(pname.as_ptr(), base.add(16), pname.len());
        *base.add(16 + pname.len()) = 0;
        let long_off = 16 + pname.len() + 1;
        std::ptr::copy_nonoverlapping(pname.as_ptr(), base.add(long_off), pname.len());
        *base.add(long_off + pname.len()) = 0;
        write_u32(size, required as u32);
    }
    HResult::S_OK.0
}

pub unsafe extern "system" fn set_player_data(
    _this: *mut c_void,
    id: u32,
    data: *mut c_void,
    size: u32,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { set_player_data_impl(_this, id, data, size, _flags) })
}

unsafe fn set_player_data_impl(
    _this: *mut c_void,
    id: u32,
    data: *mut c_void,
    size: u32,
    _flags: u32,
) -> u32 {
    let Some(bytes) = copy_in(data, size) else {
        return HResult::E_INVALIDARG.0;
    };
    let ok = with_session(|s| match s.players.get_mut(&id) {
        Some(p) => {
            p.data = bytes;
            true
        }
        None => false,
    });
    if ok {
        HResult::S_OK.0
    } else {
        hresults::DPERR_INVALIDPLAYER.0
    }
}

pub unsafe extern "system" fn get_player_data(
    _this: *mut c_void,
    id: u32,
    data: *mut c_void,
    size: *mut u32,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { get_player_data_impl(_this, id, data, size, _flags) })
}

unsafe fn get_player_data_impl(
    _this: *mut c_void,
    id: u32,
    data: *mut c_void,
    size: *mut u32,
    _flags: u32,
) -> u32 {
    if size.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let found = with_session(|s| s.players.get(&id).map(|p| p.data.clone()));
    match found {
        Some(bytes) => unsafe { probe_or_copy(data, size, &bytes) },
        None => hresults::DPERR_INVALIDPLAYER.0,
    }
}

pub unsafe extern "system" fn set_player_name(
    _this: *mut c_void,
    id: u32,
    name: *mut DpName,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { set_player_name_impl(_this, id, name, _flags) })
}

unsafe fn set_player_name_impl(_this: *mut c_void, id: u32, name: *mut DpName, _flags: u32) -> u32 {
    let pname = unsafe { name_from_dpname(name) };
    let ok = with_session(|s| match s.players.get_mut(&id) {
        Some(p) => {
            p.name = pname;
            true
        }
        None => false,
    });
    if ok {
        HResult::S_OK.0
    } else {
        hresults::DPERR_INVALIDPLAYER.0
    }
}

// ------------------------------------------------- Phase 10 slice 2: groups

fn create_group_impl(parent: u32, gname: String, bytes: Vec<u8>) -> u32 {
    with_session(|s| {
        let id = s.alloc_id();
        s.groups.insert(
            id,
            GroupInfo {
                name: gname,
                data: bytes,
                parent,
                members: std::collections::BTreeSet::new(),
                owner: 1,
                flags: 0,
                connection: connection_blob(&guids::DPSPGUID_TCPIP),
            },
        );
        id
    })
}

pub unsafe extern "system" fn create_group(
    _this: *mut c_void,
    out_id: *mut u32,
    name: *mut DpName,
    data: *mut c_void,
    data_size: u32,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { create_group_entry_impl(_this, out_id, name, data, data_size, _flags) })
}

unsafe fn create_group_entry_impl(
    _this: *mut c_void,
    out_id: *mut u32,
    name: *mut DpName,
    data: *mut c_void,
    data_size: u32,
    _flags: u32,
) -> u32 {
    if out_id.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    // EV-036: same seeding class as EV-033 Send — see create_player.
    if !with_session(|s| s.state == SessionState::Hosting || s.state == SessionState::Joined) {
        return hresults::DPERR_UNINITIALIZED.0;
    }
    let Some(bytes) = copy_in(data, data_size) else {
        return HResult::E_INVALIDARG.0;
    };
    let gname = unsafe { name_from_dpname(name) };
    let id = create_group_impl(0, gname, bytes);
    if id == 0 {
        return hresults::DPERR_CANTCREATEGROUP.0;
    }
    unsafe { write_u32(out_id, id) };
    HResult::S_OK.0
}

pub unsafe extern "system" fn create_group_in_group(
    _this: *mut c_void,
    parent: u32,
    out_id: *mut u32,
    name: *mut DpName,
    data: *mut c_void,
    data_size: u32,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe {
        create_group_in_group_impl(_this, parent, out_id, name, data, data_size, _flags)
    })
}

unsafe fn create_group_in_group_impl(
    _this: *mut c_void,
    parent: u32,
    out_id: *mut u32,
    name: *mut DpName,
    data: *mut c_void,
    data_size: u32,
    _flags: u32,
) -> u32 {
    if out_id.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    // EV-036: same seeding class as EV-033 Send — see create_player.
    if !with_session(|s| s.state == SessionState::Hosting || s.state == SessionState::Joined) {
        return hresults::DPERR_UNINITIALIZED.0;
    }
    let parent_ok = with_session(|s| s.groups.contains_key(&parent));
    if !parent_ok {
        return hresults::DPERR_INVALIDGROUP.0;
    }
    let Some(bytes) = copy_in(data, data_size) else {
        return HResult::E_INVALIDARG.0;
    };
    let gname = unsafe { name_from_dpname(name) };
    let id = create_group_impl(parent, gname, bytes);
    unsafe { write_u32(out_id, id) };
    HResult::S_OK.0
}

pub unsafe extern "system" fn destroy_group(_this: *mut c_void, id: u32) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { destroy_group_impl(_this, id) })
}

unsafe fn destroy_group_impl(_this: *mut c_void, id: u32) -> u32 {
    // Children are reparented to the destroyed group's parent instead
    // of being orphaned with a dangling parent id (hunt 2026-12-12,
    // EV-033; previously documented as "no cascade" — the orphaned
    // parent pointer was the defect). Members of the destroyed group
    // itself are dropped with it; child groups survive.
    let removed = with_session(|s| {
        let Some(dead) = s.groups.remove(&id) else {
            return false;
        };
        let new_parent = dead.parent;
        for g in s.groups.values_mut() {
            if g.parent == id {
                g.parent = new_parent;
            }
        }
        true
    });
    if removed {
        HResult::S_OK.0
    } else {
        hresults::DPERR_INVALIDGROUP.0
    }
}

pub unsafe extern "system" fn add_player_to_group(
    _this: *mut c_void,
    group: u32,
    player: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { add_player_to_group_impl(_this, group, player) })
}

unsafe fn add_player_to_group_impl(_this: *mut c_void, group: u32, player: u32) -> u32 {
    with_session(|s| {
        if !s.groups.contains_key(&group) {
            return hresults::DPERR_INVALIDGROUP.0;
        }
        if !s.players.contains_key(&player) {
            return hresults::DPERR_INVALIDPLAYER.0;
        }
        s.groups.get_mut(&group).unwrap().members.insert(player);
        HResult::S_OK.0
    })
}

pub unsafe extern "system" fn delete_player_from_group(
    _this: *mut c_void,
    group: u32,
    player: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { delete_player_from_group_impl(_this, group, player) })
}

unsafe fn delete_player_from_group_impl(_this: *mut c_void, group: u32, player: u32) -> u32 {
    with_session(|s| {
        if !s.groups.contains_key(&group) {
            return hresults::DPERR_INVALIDGROUP.0;
        }
        if !s.players.contains_key(&player) {
            return hresults::DPERR_INVALIDPLAYER.0;
        }
        s.groups.get_mut(&group).unwrap().members.remove(&player);
        HResult::S_OK.0
    })
}

fn invoke_name_callbacks(
    callback: *mut c_void,
    ctx: *mut c_void,
    snapshot: Vec<(u32, String)>,
) -> u32 {
    if callback.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let cb: EnumPlayersCb = unsafe { std::mem::transmute_copy(&callback) };
    for (id, gname) in snapshot {
        let cname =
            std::ffi::CString::new(gname).unwrap_or_else(|_| std::ffi::CString::new("").unwrap());
        let dpname = DpName {
            dw_size: 16,
            dw_flags: 0,
            short_name: cname.as_ptr() as *mut u8,
            long_name: cname.as_ptr() as *mut u8,
        };
        let cont = unsafe { cb(id, 0, &dpname, 0, ctx) };
        if cont == 0 {
            break;
        }
    }
    HResult::S_OK.0
}

pub unsafe extern "system" fn enum_groups(
    _this: *mut c_void,
    _guid: *const Guid,
    callback: *mut c_void,
    ctx: *mut c_void,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { enum_groups_impl(_this, _guid, callback, ctx, _flags) })
}

unsafe fn enum_groups_impl(
    _this: *mut c_void,
    _guid: *const Guid,
    callback: *mut c_void,
    ctx: *mut c_void,
    _flags: u32,
) -> u32 {
    let snapshot: Vec<(u32, String)> = with_session(|s| {
        s.groups
            .iter()
            .map(|(id, g)| (*id, g.name.clone()))
            .collect()
    });
    invoke_name_callbacks(callback, ctx, snapshot)
}

pub unsafe extern "system" fn enum_group_players(
    _this: *mut c_void,
    group: u32,
    _guid: *const Guid,
    callback: *mut c_void,
    ctx: *mut c_void,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { enum_group_players_impl(_this, group, _guid, callback, ctx, _flags) })
}

unsafe fn enum_group_players_impl(
    _this: *mut c_void,
    group: u32,
    _guid: *const Guid,
    callback: *mut c_void,
    ctx: *mut c_void,
    _flags: u32,
) -> u32 {
    let snapshot = with_session(|s| {
        let g = s.groups.get(&group)?;
        Some(
            g.members
                .iter()
                .filter_map(|pid| s.players.get(pid).map(|p| (*pid, p.name.clone())))
                .collect::<Vec<_>>(),
        )
    });
    match snapshot {
        Some(list) => invoke_name_callbacks(callback, ctx, list),
        None => hresults::DPERR_INVALIDGROUP.0,
    }
}

pub unsafe extern "system" fn get_group_name(
    _this: *mut c_void,
    id: u32,
    data: *mut c_void,
    size: *mut u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { get_group_name_impl(_this, id, data, size) })
}

unsafe fn get_group_name_impl(
    _this: *mut c_void,
    id: u32,
    data: *mut c_void,
    size: *mut u32,
) -> u32 {
    if size.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let found = with_session(|s| s.groups.get(&id).map(|g| g.name.clone()));
    match found {
        Some(gname) => unsafe { write_dpname(data, size, &gname) },
        None => hresults::DPERR_INVALIDGROUP.0,
    }
}

pub unsafe extern "system" fn set_group_name(
    _this: *mut c_void,
    id: u32,
    name: *mut DpName,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { set_group_name_impl(_this, id, name, _flags) })
}

unsafe fn set_group_name_impl(_this: *mut c_void, id: u32, name: *mut DpName, _flags: u32) -> u32 {
    let gname = unsafe { name_from_dpname(name) };
    let ok = with_session(|s| match s.groups.get_mut(&id) {
        Some(g) => {
            g.name = gname;
            true
        }
        None => false,
    });
    if ok {
        HResult::S_OK.0
    } else {
        hresults::DPERR_INVALIDGROUP.0
    }
}

pub unsafe extern "system" fn set_group_data(
    _this: *mut c_void,
    id: u32,
    data: *mut c_void,
    size: u32,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { set_group_data_impl(_this, id, data, size, _flags) })
}

unsafe fn set_group_data_impl(
    _this: *mut c_void,
    id: u32,
    data: *mut c_void,
    size: u32,
    _flags: u32,
) -> u32 {
    let Some(bytes) = copy_in(data, size) else {
        return HResult::E_INVALIDARG.0;
    };
    let ok = with_session(|s| match s.groups.get_mut(&id) {
        Some(g) => {
            g.data = bytes;
            true
        }
        None => false,
    });
    if ok {
        HResult::S_OK.0
    } else {
        hresults::DPERR_INVALIDGROUP.0
    }
}

pub unsafe extern "system" fn get_group_data(
    _this: *mut c_void,
    id: u32,
    data: *mut c_void,
    size: *mut u32,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { get_group_data_impl(_this, id, data, size, _flags) })
}

unsafe fn get_group_data_impl(
    _this: *mut c_void,
    id: u32,
    data: *mut c_void,
    size: *mut u32,
    _flags: u32,
) -> u32 {
    if size.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let found = with_session(|s| s.groups.get(&id).map(|g| g.data.clone()));
    match found {
        Some(bytes) => unsafe { probe_or_copy(data, size, &bytes) },
        None => hresults::DPERR_INVALIDGROUP.0,
    }
}

// ---------------------------------------------- Phase 10 slice 2: messaging

fn send_impl(from: u32, to: u32, flags: u32, data: *mut c_void, size: u32) -> u32 {
    send_impl_id(from, to, flags, data, size).0
}

fn send_impl_id(from: u32, to: u32, flags: u32, data: *mut c_void, size: u32) -> (u32, u32) {
    let Some(bytes) = copy_in(data, size) else {
        return (HResult::E_INVALIDARG.0, 0);
    };
    // Local loopback model: one shared inbound queue per endpoint object.
    // Recipient 0 = DPID_ALLPLAYERS. Unknown non-zero recipients are
    // still queued (single-process model) — documented simplification;
    // per-endpoint routing arrives with Phase 11 transport.
    let route_bytes = bytes.clone();
    // EV-046: checked before the session lock (transport lock must
    // never be taken while holding it — host_loop takes transport
    // then session in scoped blocks).
    let transport_active = super::transport::transport_active();
    let queued = with_session(|s| {
        // Hunt 2026-12-12 (EV-033): the EV-030 state guard covered only
        // remote enqueue paths. A local Send in Idle/Closed queued a
        // message that survived into the next session (Open does not
        // clear the queue). Require an active session like the remote
        // paths do; DPERR_UNINITIALIZED is the not-opened contract.
        if s.state != SessionState::Hosting && s.state != SessionState::Joined {
            return Err(hresults::DPERR_UNINITIALIZED.0);
        }
        // EV-046: over the DPX1 datagram cap the message would be
        // queued locally but silently dropped by route_outbound.
        // Fail loudly instead of reporting false success. (Loopback-
        // only sends with no transport socket still deliver locally.)
        if transport_active && bytes.len() > super::transport::MAX_REMOTE_DATA {
            return Err(hresults::DPERR_SENDTOOBIG.0);
        }
        // EV-055: bound queue growth (see MAX_QUEUE_*). Fail loud
        // locally instead of queuing unboundedly.
        if s.queue.len() >= MAX_QUEUE_MSGS || s.queued_bytes + bytes.len() > MAX_QUEUE_BYTES {
            return Err(hresults::DPERR_QUEUEFULL.0);
        }
        let id = s.next_msg_id;
        s.next_msg_id = s.next_msg_id.wrapping_add(1);
        if s.next_msg_id == 0 {
            s.next_msg_id = 1;
        }
        let n = bytes.len();
        s.queue.push_back(Msg {
            id,
            from,
            to,
            flags,
            data: bytes,
        });
        s.queued_bytes += n;
        Ok(id)
    });
    let id = match queued {
        Ok(id) => id,
        Err(code) => return (code, 0),
    };
    super::transport::route_outbound(from, to, flags, &route_bytes);
    (HResult::S_OK.0, id)
}

pub unsafe extern "system" fn send(
    _this: *mut c_void,
    from: u32,
    to: u32,
    flags: u32,
    data: *mut c_void,
    size: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { send_entry_impl(_this, from, to, flags, data, size) })
}

unsafe fn send_entry_impl(
    _this: *mut c_void,
    from: u32,
    to: u32,
    flags: u32,
    data: *mut c_void,
    size: u32,
) -> u32 {
    send_impl(from, to, flags, data, size)
}

pub unsafe extern "system" fn send_ex(
    _this: *mut c_void,
    from: u32,
    to: u32,
    flags: u32,
    data: *mut c_void,
    size: u32,
    _priority: u32,
    _recipient_flags: u32,
    _reserved_ptr: *mut c_void,
    _reserved_size: *mut u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe {
        send_ex_impl(
            _this,
            from,
            to,
            flags,
            data,
            size,
            _priority,
            _recipient_flags,
            _reserved_ptr,
            _reserved_size,
        )
    })
}

#[allow(clippy::too_many_arguments)] // slot 49 SendEx signature is fixed by the vtable
unsafe fn send_ex_impl(
    _this: *mut c_void,
    from: u32,
    to: u32,
    flags: u32,
    data: *mut c_void,
    size: u32,
    _priority: u32,
    _recipient_flags: u32,
    _reserved_ptr: *mut c_void,
    _reserved_size: *mut u32,
) -> u32 {
    // Priority/recipient filtering are transport concerns (Phase 11);
    // local semantics reuse Send. Last param receives the message ID.
    let (hr, id) = send_impl_id(from, to, flags, data, size);
    if hr == HResult::S_OK.0 {
        unsafe { write_u32(_reserved_size, id) };
    }
    hr
}

pub unsafe extern "system" fn get_message_count(
    _this: *mut c_void,
    id: u32,
    out_count: *mut u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { get_message_count_impl(_this, id, out_count) })
}

unsafe fn get_message_count_impl(_this: *mut c_void, id: u32, out_count: *mut u32) -> u32 {
    if out_count.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    super::transport::poll_inbound();
    let count = with_session(|s| {
        if s.players.contains_key(&id) {
            Some(s.queue.len() as u32)
        } else {
            None
        }
    });
    match count {
        Some(n) => {
            unsafe { write_u32(out_count, n) };
            HResult::S_OK.0
        }
        None => hresults::DPERR_INVALIDPLAYER.0,
    }
}

pub unsafe extern "system" fn receive(
    _this: *mut c_void,
    out_from: *mut u32,
    out_to: *mut u32,
    flags: u32,
    data: *mut c_void,
    size: *mut u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { receive_impl(_this, out_from, out_to, flags, data, size) })
}

unsafe fn receive_impl(
    _this: *mut c_void,
    out_from: *mut u32,
    out_to: *mut u32,
    flags: u32,
    data: *mut c_void,
    size: *mut u32,
) -> u32 {
    if size.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    super::transport::poll_inbound();
    // DPRECEIVE_FROMPLAYER (0x04, dplay.h): *out_from on input selects
    // the sender; DPRECEIVE_PEEK (0x08): fetch without popping.
    // DPRECEIVE_TOPLAYER (0x02) is a no-op here (single-layer queue).
    // (Reference bug 2.7 in bug_report.md: flags were ignored.)
    let desired_from = if flags & 0x04 != 0 {
        unsafe { read_u32(out_from) }.unwrap_or(0)
    } else {
        0
    };
    let have = unsafe { read_u32(size) }.unwrap_or(0);
    // Single critical section (BUG_REPORT B3): probe or take ownership
    // atomically, so the delivered payload always matches the removed
    // message. PEEK clones inside the same section without removing.
    enum Step {
        Empty,
        TooSmall { from: u32, to: u32, required: u32 },
        Ready { from: u32, to: u32, bytes: Vec<u8> },
    }
    let step = with_session(|s| {
        let Some(pos) = s
            .queue
            .iter()
            .position(|m| desired_from == 0 || m.from == desired_from)
        else {
            return Step::Empty;
        };
        let required = s.queue[pos].data.len() as u32;
        if data.is_null() || have < required {
            return Step::TooSmall {
                from: s.queue[pos].from,
                to: s.queue[pos].to,
                required,
            };
        }
        if flags & 0x08 != 0 {
            let m = &s.queue[pos];
            Step::Ready {
                from: m.from,
                to: m.to,
                bytes: m.data.clone(),
            }
        } else {
            let m = s.queue.remove(pos).expect("position found above");
            s.queued_bytes -= m.data.len();
            Step::Ready {
                from: m.from,
                to: m.to,
                bytes: m.data,
            }
        }
    });
    match step {
        Step::Empty => hresults::DPERR_NOMESSAGES.0,
        Step::TooSmall { from, to, required } => {
            unsafe {
                write_u32(out_from, from);
                write_u32(out_to, to);
                write_u32(size, required);
            }
            hresults::DPERR_BUFFERTOOSMALL.0
        }
        Step::Ready { from, to, bytes } => {
            if !bytes.is_empty() {
                unsafe {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), data as *mut u8, bytes.len());
                }
            }
            unsafe {
                write_u32(out_from, from);
                write_u32(out_to, to);
                write_u32(size, bytes.len() as u32);
            }
            HResult::S_OK.0
        }
    }
}

// -------------------------------------------- Phase 10 slice 2: EnumSessions

type EnumSessionsCb =
    unsafe extern "system" fn(*const DpSessionDesc2, *mut u32, u32, *mut c_void) -> i32;

pub unsafe extern "system" fn enum_sessions(
    _this: *mut c_void,
    template: *mut c_void,
    timeout: u32,
    callback: *mut c_void,
    ctx: *mut c_void,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { enum_sessions_impl(_this, template, timeout, callback, ctx, _flags) })
}

unsafe fn enum_sessions_impl(
    _this: *mut c_void,
    template: *mut c_void,
    timeout: u32,
    callback: *mut c_void,
    ctx: *mut c_void,
    _flags: u32,
) -> u32 {
    if callback.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let local_active =
        with_session(|s| s.state == SessionState::Hosting || s.state == SessionState::Joined);
    if !local_active {
        // Remote discovery (Phase 11): broadcast DISCOVER, invoke the
        // callback per ANNOUNCE responder, remember first as join target.
        let app_filter = if template.is_null() {
            None
        } else {
            let t = unsafe { &*(template as *const DpSessionDesc2) };
            if t.guid_application == Guid::ZERO {
                None
            } else {
                Some(t.guid_application)
            }
        };
        let results = super::transport::discover(timeout, app_filter);
        let cb: EnumSessionsCb = unsafe { std::mem::transmute_copy(&callback) };
        for (_addr, mut blob) in results {
            // Relocate session_name pointer (offset 48) into this buffer:
            // the ANNOUNCE blob carries the host process's address.
            if blob.len() >= 80 {
                let name_addr = unsafe { blob.as_mut_ptr().add(80) } as u32;
                blob[48..52].copy_from_slice(&name_addr.to_le_bytes());
            }
            let mut tv = timeout;
            let cont = unsafe { cb(blob.as_ptr() as *const DpSessionDesc2, &mut tv, 0, ctx) };
            if cont == 0 {
                break;
            }
        }
        return HResult::S_OK.0;
    }
    let snapshot = with_session(|s| {
        if s.state != SessionState::Hosting && s.state != SessionState::Joined {
            return None;
        }
        if !template.is_null() {
            let t = unsafe { &*(template as *const DpSessionDesc2) };
            if t.guid_instance != Guid::ZERO && t.guid_instance != s.session_guid {
                return None;
            }
            if t.guid_application != Guid::ZERO && t.guid_application != s.application_guid {
                return None;
            }
        }
        Some((
            s.session_guid,
            s.application_guid,
            s.flags,
            s.max_players,
            s.players.len() as u32,
            s.session_name.clone(),
        ))
    });
    let Some((inst, app, sflags, maxp, cur, sname)) = snapshot else {
        return HResult::S_OK.0;
    };
    let mut blob = vec![0u8; 80 + sname.len() + 1];
    let name_ptr = unsafe { blob.as_mut_ptr().add(80) };
    let desc = DpSessionDesc2 {
        dw_size: 80,
        dw_flags: sflags,
        guid_instance: inst,
        guid_application: app,
        dw_max_players: maxp,
        dw_current_players: cur,
        session_name: name_ptr,
        password: std::ptr::null_mut(),
        dw_reserved1: 0,
        dw_reserved2: 0,
        dw_user1: 0,
        dw_user2: 0,
        dw_user3: 0,
        dw_user4: 0,
    };
    unsafe {
        std::ptr::copy_nonoverlapping(
            &desc as *const DpSessionDesc2 as *const u8,
            blob.as_mut_ptr(),
            core::mem::size_of::<DpSessionDesc2>(),
        );
        std::ptr::copy_nonoverlapping(sname.as_ptr(), name_ptr, sname.len());
    }
    let cb: EnumSessionsCb = unsafe { std::mem::transmute_copy(&callback) };
    let mut timeout_val = timeout;
    let _cont = unsafe {
        cb(
            blob.as_ptr() as *const DpSessionDesc2,
            &mut timeout_val,
            0,
            ctx,
        )
    };
    HResult::S_OK.0
}

// ------------------------------------------ Phase 10 slice 3: completion

pub unsafe extern "system" fn add_group_to_group(
    _this: *mut c_void,
    parent: u32,
    group: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { add_group_to_group_impl(_this, parent, group) })
}

unsafe fn add_group_to_group_impl(_this: *mut c_void, parent: u32, group: u32) -> u32 {
    with_session(|s| {
        if !s.groups.contains_key(&parent) || !s.groups.contains_key(&group) {
            return hresults::DPERR_INVALIDGROUP.0;
        }
        // Hunt 2026-12-12 (EV-033): reject self-parenting and cycles —
        // walking up from `parent` must not reach `group`. The walk is
        // bounded by the group count so a pre-existing cycle (from
        // state inserted before this guard) cannot spin forever.
        let mut cur = parent;
        for _ in 0..=s.groups.len() {
            if cur == 0 {
                break;
            }
            if cur == group {
                return hresults::DPERR_INVALIDGROUP.0;
            }
            match s.groups.get(&cur) {
                Some(g) => cur = g.parent,
                None => break,
            }
        }
        if cur != 0 && s.groups.contains_key(&cur) {
            // Walk exhausted without reaching 0: parent chain cycles.
            return hresults::DPERR_INVALIDGROUP.0;
        }
        s.groups.get_mut(&group).unwrap().parent = parent;
        HResult::S_OK.0
    })
}

pub unsafe extern "system" fn delete_group_from_group(
    _this: *mut c_void,
    parent: u32,
    group: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { delete_group_from_group_impl(_this, parent, group) })
}

unsafe fn delete_group_from_group_impl(_this: *mut c_void, parent: u32, group: u32) -> u32 {
    with_session(|s| {
        if !s.groups.contains_key(&parent) || !s.groups.contains_key(&group) {
            return hresults::DPERR_INVALIDGROUP.0;
        }
        let g = s.groups.get_mut(&group).unwrap();
        if g.parent == parent {
            g.parent = 0;
        }
        HResult::S_OK.0
    })
}

pub unsafe extern "system" fn enum_groups_in_group(
    _this: *mut c_void,
    group: u32,
    _guid: *const Guid,
    callback: *mut c_void,
    ctx: *mut c_void,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { enum_groups_in_group_impl(_this, group, _guid, callback, ctx, _flags) })
}

unsafe fn enum_groups_in_group_impl(
    _this: *mut c_void,
    group: u32,
    _guid: *const Guid,
    callback: *mut c_void,
    ctx: *mut c_void,
    _flags: u32,
) -> u32 {
    let exists = with_session(|s| s.groups.contains_key(&group));
    if !exists {
        return hresults::DPERR_INVALIDGROUP.0;
    }
    let snapshot: Vec<(u32, String)> = with_session(|s| {
        s.groups
            .iter()
            .filter(|(_, g)| g.parent == group)
            .map(|(id, g)| (*id, g.name.clone()))
            .collect()
    });
    invoke_name_callbacks(callback, ctx, snapshot)
}

fn read_blob_size(ptr: *mut c_void) -> Option<usize> {
    if ptr.is_null() {
        return None;
    }
    let size = unsafe { std::ptr::read_unaligned(ptr as *const u32) } as usize;
    if size == 0 || size > 16 * 1024 * 1024 {
        None
    } else {
        Some(size)
    }
}

pub unsafe extern "system" fn get_group_connection_settings(
    _this: *mut c_void,
    _flags: u32,
    id: u32,
    data: *mut c_void,
    size: *mut u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { get_group_connection_settings_impl(_this, _flags, id, data, size) })
}

unsafe fn get_group_connection_settings_impl(
    _this: *mut c_void,
    _flags: u32,
    id: u32,
    data: *mut c_void,
    size: *mut u32,
) -> u32 {
    if size.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let found = with_session(|s| s.groups.get(&id).map(|g| g.connection.clone()));
    match found {
        Some(bytes) => unsafe { probe_or_copy(data, size, &bytes) },
        None => hresults::DPERR_INVALIDGROUP.0,
    }
}

pub unsafe extern "system" fn set_group_connection_settings(
    _this: *mut c_void,
    _flags: u32,
    id: u32,
    conn: *mut c_void,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { set_group_connection_settings_impl(_this, _flags, id, conn) })
}

unsafe fn set_group_connection_settings_impl(
    _this: *mut c_void,
    _flags: u32,
    id: u32,
    conn: *mut c_void,
) -> u32 {
    let Some(size) = read_blob_size(conn) else {
        return HResult::E_INVALIDARG.0;
    };
    let Some(bytes) = copy_in(conn, size as u32) else {
        return HResult::E_INVALIDARG.0;
    };
    let ok = with_session(|s| match s.groups.get_mut(&id) {
        Some(g) => {
            g.connection = bytes;
            true
        }
        None => false,
    });
    if ok {
        HResult::S_OK.0
    } else {
        hresults::DPERR_INVALIDGROUP.0
    }
}

pub unsafe extern "system" fn initialize_connection(
    _this: *mut c_void,
    conn: *mut c_void,
    _flags: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { initialize_connection_impl(_this, conn, _flags) })
}

unsafe fn initialize_connection_impl(_this: *mut c_void, conn: *mut c_void, _flags: u32) -> u32 {
    if conn.is_null() {
        with_session(|s| s.connection_blob.clear());
        return HResult::S_OK.0;
    }
    let Some(size) = read_blob_size(conn) else {
        return HResult::E_INVALIDARG.0;
    };
    let Some(bytes) = copy_in(conn, size as u32) else {
        return HResult::E_INVALIDARG.0;
    };
    with_session(|s| s.connection_blob = bytes);
    HResult::S_OK.0
}

pub unsafe extern "system" fn secure_open(
    this: *mut c_void,
    desc: *mut c_void,
    flags: u32,
    _security: *mut c_void,
    _credentials: *mut c_void,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { secure_open_impl(this, desc, flags, _security, _credentials) })
}

unsafe fn secure_open_impl(
    this: *mut c_void,
    desc: *mut c_void,
    flags: u32,
    _security: *mut c_void,
    _credentials: *mut c_void,
) -> u32 {
    // Security descriptors are recorded nowhere locally in Phase 10;
    // authentication semantics arrive with the Phase 11/14 work. The
    // open itself follows exactly the Open contract.
    unsafe { open(this, desc, flags) }
}

pub unsafe extern "system" fn send_chat_message(
    _this: *mut c_void,
    from: u32,
    to: u32,
    flags: u32,
    chat: *mut c_void,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { send_chat_message_impl(_this, from, to, flags, chat) })
}

unsafe fn send_chat_message_impl(
    _this: *mut c_void,
    from: u32,
    to: u32,
    flags: u32,
    chat: *mut c_void,
) -> u32 {
    if chat.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    // EV-044 (LIM-04): validate dwSize covers the pointer field at
    // offset 8 before reading it. DPCHAT is 12 bytes on the 32-bit
    // ABI (dwSize + dwFlags + pointer); require at least through
    // the pointer field for this build's pointer width.
    let dw_size = unsafe { std::ptr::read_unaligned(chat as *const u32) };
    let need = 8 + core::mem::size_of::<usize>() as u32;
    if dw_size < need {
        return HResult::E_INVALIDARG.0;
    }
    // DPCHAT layout: [dwSize][dwFlags][lpszMessageA pointer] (dplay.h:297).
    let msg_ptr = unsafe { std::ptr::read_unaligned(chat.add(8) as *const usize) } as *const u8;
    if msg_ptr.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let text = unsafe { read_cstr(msg_ptr) };
    send_impl(
        from,
        to,
        flags,
        text.as_ptr() as *mut c_void,
        text.len() as u32,
    )
}

pub unsafe extern "system" fn start_session(_this: *mut c_void, _flags: u32, group: u32) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { start_session_impl(_this, _flags, group) })
}

unsafe fn start_session_impl(_this: *mut c_void, _flags: u32, group: u32) -> u32 {
    // EV-036: starting a session that was never Opened mutated
    // session_started persistently (same seeding class as EV-033).
    if !with_session(|s| s.state == SessionState::Hosting || s.state == SessionState::Joined) {
        return hresults::DPERR_UNINITIALIZED.0;
    }
    if group != 0 && !with_session(|s| s.groups.contains_key(&group)) {
        return hresults::DPERR_INVALIDGROUP.0;
    }
    with_session(|s| s.session_started = true);
    HResult::S_OK.0
}

pub unsafe extern "system" fn get_group_flags(_this: *mut c_void, id: u32, out: *mut u32) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { get_group_flags_impl(_this, id, out) })
}

unsafe fn get_group_flags_impl(_this: *mut c_void, id: u32, out: *mut u32) -> u32 {
    if out.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let found = with_session(|s| s.groups.get(&id).map(|g| g.flags));
    match found {
        Some(v) => {
            unsafe { write_u32(out, v) };
            HResult::S_OK.0
        }
        None => hresults::DPERR_INVALIDGROUP.0,
    }
}

pub unsafe extern "system" fn get_group_parent(_this: *mut c_void, id: u32, out: *mut u32) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { get_group_parent_impl(_this, id, out) })
}

unsafe fn get_group_parent_impl(_this: *mut c_void, id: u32, out: *mut u32) -> u32 {
    if out.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let found = with_session(|s| s.groups.get(&id).map(|g| g.parent));
    match found {
        Some(v) => {
            unsafe { write_u32(out, v) };
            HResult::S_OK.0
        }
        None => hresults::DPERR_INVALIDGROUP.0,
    }
}

pub unsafe extern "system" fn get_group_owner(_this: *mut c_void, id: u32, out: *mut u32) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { get_group_owner_impl(_this, id, out) })
}

unsafe fn get_group_owner_impl(_this: *mut c_void, id: u32, out: *mut u32) -> u32 {
    if out.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let found = with_session(|s| s.groups.get(&id).map(|g| g.owner));
    match found {
        Some(v) => {
            unsafe { write_u32(out, v) };
            HResult::S_OK.0
        }
        None => hresults::DPERR_INVALIDGROUP.0,
    }
}

pub unsafe extern "system" fn set_group_owner(_this: *mut c_void, id: u32, owner: u32) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { set_group_owner_impl(_this, id, owner) })
}

unsafe fn set_group_owner_impl(_this: *mut c_void, id: u32, owner: u32) -> u32 {
    let ok = with_session(|s| match s.groups.get_mut(&id) {
        Some(g) => {
            g.owner = owner;
            true
        }
        None => false,
    });
    if ok {
        HResult::S_OK.0
    } else {
        hresults::DPERR_INVALIDGROUP.0
    }
}

pub unsafe extern "system" fn get_player_account(
    _this: *mut c_void,
    id: u32,
    _flags: u32,
    data: *mut c_void,
    size: *mut u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { get_player_account_impl(_this, id, _flags, data, size) })
}

unsafe fn get_player_account_impl(
    _this: *mut c_void,
    id: u32,
    _flags: u32,
    data: *mut c_void,
    size: *mut u32,
) -> u32 {
    if size.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let found = with_session(|s| s.players.get(&id).map(|p| p.account.clone()));
    match found {
        Some(bytes) => unsafe { probe_or_copy(data, size, &bytes) },
        None => hresults::DPERR_INVALIDPLAYER.0,
    }
}

pub unsafe extern "system" fn get_player_flags(_this: *mut c_void, id: u32, out: *mut u32) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { get_player_flags_impl(_this, id, out) })
}

unsafe fn get_player_flags_impl(_this: *mut c_void, id: u32, out: *mut u32) -> u32 {
    if out.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let found = with_session(|s| s.players.get(&id).map(|p| p.flags));
    match found {
        Some(v) => {
            unsafe { write_u32(out, v) };
            HResult::S_OK.0
        }
        None => hresults::DPERR_INVALIDPLAYER.0,
    }
}

pub unsafe extern "system" fn get_message_queue(
    _this: *mut c_void,
    from: u32,
    to: u32,
    _flags: u32,
    out_max: *mut u32,
    out_num: *mut u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { get_message_queue_impl(_this, from, to, _flags, out_max, out_num) })
}

unsafe fn get_message_queue_impl(
    _this: *mut c_void,
    from: u32,
    to: u32,
    _flags: u32,
    out_max: *mut u32,
    out_num: *mut u32,
) -> u32 {
    if out_max.is_null() && out_num.is_null() {
        return HResult::E_INVALIDARG.0;
    }
    let num = with_session(|s| {
        s.queue
            .iter()
            .filter(|m| (from == 0 || m.from == from) && (to == 0 || m.to == to))
            .count() as u32
    });
    unsafe {
        write_u32(out_max, 65535);
        write_u32(out_num, num);
    }
    HResult::S_OK.0
}

fn cancel_by_id(msg_id: u32) -> u32 {
    let removed = with_session(|s| {
        if let Some(pos) = s.queue.iter().position(|m| m.id == msg_id) {
            let m = s.queue.remove(pos);
            if let Some(m) = m {
                s.queued_bytes -= m.data.len();
            }
            true
        } else {
            false
        }
    });
    if removed {
        HResult::S_OK.0
    } else {
        hresults::DPERR_UNKNOWNMESSAGE.0
    }
}

pub unsafe extern "system" fn cancel_message(_this: *mut c_void, msg_id: u32, _flags: u32) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { cancel_message_impl(_this, msg_id, _flags) })
}

unsafe fn cancel_message_impl(_this: *mut c_void, msg_id: u32, _flags: u32) -> u32 {
    cancel_by_id(msg_id)
}

pub unsafe extern "system" fn cancel_priority(
    _this: *mut c_void,
    msg_id: u32,
    _arg2: u32,
    _arg3: u32,
) -> u32 {
    // Panic containment (EV-034, REQ-ABI-005): vtable slots are
    // entry points too — never unwind across the ABI boundary.
    catch_ffi(|| unsafe { cancel_priority_impl(_this, msg_id, _arg2, _arg3) })
}

unsafe fn cancel_priority_impl(_this: *mut c_void, msg_id: u32, _arg2: u32, _arg3: u32) -> u32 {
    // Header leaves these params unnamed; INFERRED first param is the
    // message ID (same cancellation as CancelMessage locally).
    cancel_by_id(msg_id)
}

// ------------------------------------------ Phase 11: transport helpers

/// Current session application GUID (host-side DISCOVER filtering).
pub(crate) fn application_guid() -> Guid {
    with_session(|s| s.application_guid)
}

pub(crate) fn session_password() -> Vec<u8> {
    with_session(|s| s.password.as_bytes().to_vec())
}

pub(crate) fn is_hosting() -> bool {
    with_session(|s| s.state == SessionState::Hosting)
}

/// Roster membership probe for slot18/19 player-existence semantics
/// (oracle differential EV-053: Microsoft returns errors for
/// nonexistent player ids instead of catalogue defaults).
pub(crate) fn player_exists(id: u32) -> bool {
    with_session(|s| s.players.contains_key(&id))
}

/// Truncate a remote-supplied name at the first NUL. Names arrive as
/// length-prefixed wire bytes and may contain interior NULs; stored
/// verbatim they read differently through C-string consumers
/// (EnumPlayers CString, GetPlayerName) than through the account blob.
/// Hunt 2026-12-12 (EV-033).
fn sanitize_remote_name(name: String) -> String {
    match name.find('\0') {
        Some(pos) => name[..pos].to_string(),
        None => name,
    }
}

pub(crate) fn enqueue_inbound(from: u32, to: u32, flags: u32, data: Vec<u8>) {
    with_session(|s| {
        // Drop late remote packets after Close/reset instead of
        // seeding the next session's queue (bug hunt EV-030).
        if s.state != SessionState::Hosting && s.state != SessionState::Joined {
            return;
        }
        // EV-055: a flooding peer must not grow the queue without
        // bound; drop newest beyond the caps (remote senders get
        // no error channel — dropping is the transport contract).
        if s.queue.len() >= MAX_QUEUE_MSGS || s.queued_bytes + data.len() > MAX_QUEUE_BYTES {
            return;
        }
        let id = s.next_msg_id;
        s.next_msg_id = s.next_msg_id.wrapping_add(1);
        if s.next_msg_id == 0 {
            s.next_msg_id = 1;
        }
        let n = data.len();
        s.queue.push_back(Msg {
            id,
            from,
            to,
            flags,
            data,
        });
        s.queued_bytes += n;
    });
}

pub(crate) fn add_remote_player(name: String) -> u32 {
    let name = sanitize_remote_name(name);
    let account = name.as_bytes().to_vec();
    with_session(|s| {
        if s.state != SessionState::Hosting && s.state != SessionState::Joined {
            return 0;
        }
        if !can_add_player(s) {
            return 0; // host suppresses JOIN_ACK when id == 0 (B1)
        }
        let id = s.alloc_id();
        if id == 0 {
            return 0; // EV-045: exhausted (host suppresses JOIN_ACK)
        }
        s.players.insert(
            id,
            PlayerInfo {
                name,
                data: Vec::new(),
                flags: 0,
                account,
            },
        );
        id
    })
}

pub(crate) fn remove_player(id: u32) {
    with_session(|s| {
        // State guard (EV-034, same pattern as EV-030 enqueue): a late
        // LEAVE processed after Close/reopen must not evict a player
        // belonging to the next session.
        if s.state != SessionState::Hosting && s.state != SessionState::Joined {
            return;
        }
        s.players.remove(&id);
        scrub_player_from_groups(s, id);
    });
}

/// (id, name) snapshot for JOIN_ACK rosters (bug 1.2 fix).
pub(crate) fn player_roster() -> Vec<(u32, String)> {
    with_session(|s| {
        s.players
            .iter()
            .map(|(id, p)| (*id, p.name.clone()))
            .collect()
    })
}

/// Insert or refresh a remote player by its host-assigned ID.
pub(crate) fn insert_player_with_id(id: u32, name: String) {
    // EV-036: id 0 is the DPID_ALLPLAYERS sentinel, never a real
    // player — a roster entry claiming it must not create an entry.
    if id == 0 {
        return;
    }
    let name = sanitize_remote_name(name);
    with_session(|s| {
        if s.state != SessionState::Hosting && s.state != SessionState::Joined {
            return;
        }
        match s.players.get_mut(&id) {
            Some(p) => {
                p.name = name.clone();
                p.account = name.into_bytes();
            }
            None => {
                s.players.insert(
                    id,
                    PlayerInfo {
                        account: name.as_bytes().to_vec(),
                        name,
                        data: Vec::new(),
                        flags: 0,
                    },
                );
            }
        }
    });
}

/// Rename an existing player (remote name updates, bug 3.1 fix).
pub(crate) fn rename_player(id: u32, name: String) {
    let name = sanitize_remote_name(name);
    with_session(|s| {
        // State guard (EV-034): a late NAME_UPDATE after Close/reopen
        // must not rename a player belonging to the next session.
        if s.state != SessionState::Hosting && s.state != SessionState::Joined {
            return;
        }
        if let Some(p) = s.players.get_mut(&id) {
            p.account = name.as_bytes().to_vec();
            p.name = name;
        }
    });
}

/// This endpoint's joined player ID for LEAVE packets (bug 2.4 fix):
/// the smallest non-host player ID while Joined, else 0.
pub(crate) fn leave_id() -> u32 {
    with_session(|s| {
        if s.state != SessionState::Joined {
            return 0;
        }
        s.players
            .keys()
            .filter(|id| **id != 1)
            .min()
            .copied()
            .unwrap_or(0)
    })
}

pub(crate) fn current_desc_blob() -> Option<Vec<u8>> {
    let snap = with_session(|s| {
        if s.state != SessionState::Hosting && s.state != SessionState::Joined {
            return None;
        }
        Some((
            s.session_guid,
            s.application_guid,
            s.flags,
            s.max_players,
            s.players.len() as u32,
            s.session_name.clone(),
        ))
    })?;
    let (inst, app, sflags, maxp, cur, sname) = snap;
    let mut blob = vec![0u8; 80 + sname.len() + 1];
    let name_ptr = unsafe { blob.as_mut_ptr().add(80) };
    let desc = DpSessionDesc2 {
        dw_size: 80,
        dw_flags: sflags,
        guid_instance: inst,
        guid_application: app,
        dw_max_players: maxp,
        dw_current_players: cur,
        session_name: name_ptr,
        password: std::ptr::null_mut(),
        dw_reserved1: 0,
        dw_reserved2: 0,
        dw_user1: 0,
        dw_user2: 0,
        dw_user3: 0,
        dw_user4: 0,
    };
    unsafe {
        std::ptr::copy_nonoverlapping(
            &desc as *const DpSessionDesc2 as *const u8,
            blob.as_mut_ptr(),
            core::mem::size_of::<DpSessionDesc2>(),
        );
        std::ptr::copy_nonoverlapping(sname.as_ptr(), name_ptr, sname.len());
    }
    Some(blob)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Session tests share the one global SessionInner and reset its
    /// state; run them serially or they reset each other mid-test
    /// (caught by Windows CI, EV-034: add_remote_player returned a
    /// Hosting-allocated id inside the Idle-guard assert).
    static SESSION_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn session_test_guard() -> std::sync::MutexGuard<'static, ()> {
        SESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn copy_in_caps_oversized_claims() {
        let mut buf = [7u8; 8];
        let p = buf.as_mut_ptr() as *mut c_void;
        // Bogus 17 MiB claim against an 8-byte buffer: rejected by the
        // cap before any read (EV-030).
        assert!(copy_in(p, 17 * 1024 * 1024).is_none());
        assert_eq!(copy_in(p, 3).unwrap(), vec![7, 7, 7]);
        assert!(copy_in(std::ptr::null_mut(), 3).is_none());
        assert_eq!(copy_in(std::ptr::null_mut(), 0).unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn destroy_player_forgets_transport_peer() {
        // EV-039: DestroyPlayer removed the session player but left
        // the transport peer mapping, so later packets from that
        // address resolved to the destroyed id (phantom sender)
        // and a re-JOIN resurrected the dead id instead of
        // allocating a fresh one. LEAVE already forgot the peer;
        // DestroyPlayer must too.
        let _g = session_test_guard();
        with_session(|s| s.reset(SessionState::Hosting));
        insert_player_with_id(1, "Host".to_string());
        let id = add_remote_player("Peer".to_string());
        assert!(id > 1);
        let addr: std::net::SocketAddr = "127.0.0.1:50099".parse().unwrap();
        crate::transport::test_insert_peer(id, addr);
        assert!(crate::transport::test_has_peer(id));
        let hr = unsafe { destroy_player(std::ptr::null_mut(), id) };
        assert_eq!(hr, HResult::S_OK.0);
        assert!(!crate::transport::test_has_peer(id));
        with_session(|s| assert!(!s.players.contains_key(&id)));
    }

    #[test]
    fn open_join_failure_rolls_back() {
        // EV-040: Open(JOIN) ignored join_host()'s result — it
        // returned S_OK and stayed Joined (with a phantom host
        // player) even when no host ACKed. Failure must roll back
        // to Idle and return DPERR_CONNECTIONLOST.
        let _g = session_test_guard();
        with_session(|s| s.reset(SessionState::Idle));
        crate::transport::stop();
        let desc = DpSessionDesc2 {
            dw_size: 80,
            dw_flags: 0,
            guid_instance: Guid::ZERO,
            guid_application: Guid::ZERO,
            dw_max_players: 0,
            dw_current_players: 0,
            session_name: std::ptr::null_mut(),
            password: std::ptr::null_mut(),
            dw_reserved1: 0,
            dw_reserved2: 0,
            dw_user1: 0,
            dw_user2: 0,
            dw_user3: 0,
            dw_user4: 0,
        };
        let hr = unsafe {
            open_impl(
                std::ptr::null_mut(),
                &desc as *const DpSessionDesc2 as *mut c_void,
                0x0000_0001, // DPOPEN_JOIN
            )
        };
        assert_eq!(hr, hresults::DPERR_CONNECTIONLOST.0);
        with_session(|s| {
            assert!(s.state == SessionState::Idle);
            assert!(s.players.is_empty());
        });
    }

    #[test]
    fn send_chat_message_validates_dwsize() {
        // EV-044 (LIM-04): DPCHAT.dwSize was never checked; the
        // pointer field at offset 8 was read even when the declared
        // struct size did not include it.
        let _g = session_test_guard();
        with_session(|s| s.reset(SessionState::Hosting));
        insert_player_with_id(1, "Host".to_string());
        let text = b"hi\0";
        let mut buf = vec![0u8; 16];
        let pbytes = (text.as_ptr() as usize).to_le_bytes();
        buf[8..8 + pbytes.len()].copy_from_slice(&pbytes);
        // dwSize=4: pointer field outside declared struct -> reject.
        buf[0..4].copy_from_slice(&4u32.to_le_bytes());
        let hr = unsafe {
            send_chat_message_impl(
                std::ptr::null_mut(),
                1,
                0,
                0,
                buf.as_mut_ptr() as *mut c_void,
            )
        };
        assert_eq!(hr, HResult::E_INVALIDARG.0);
        // dwSize covering the pointer field: accepted and queued.
        let need = (8 + core::mem::size_of::<usize>()) as u32;
        buf[0..4].copy_from_slice(&need.to_le_bytes());
        let hr = unsafe {
            send_chat_message_impl(
                std::ptr::null_mut(),
                1,
                0,
                0,
                buf.as_mut_ptr() as *mut c_void,
            )
        };
        assert_eq!(hr, HResult::S_OK.0);
        with_session(|s| assert_eq!(s.queue.len(), 1));
    }

    #[test]
    fn send_oversize_remote_returns_sendtoobig() {
        // EV-046 (BUG-03/RISK-003): payloads over the DPX1 datagram
        // cap were queued locally, dropped by route_outbound, and
        // still reported S_OK — silent loss. With transport active
        // they must return DPERR_SENDTOOBIG and not queue.
        let _g = session_test_guard();
        with_session(|s| s.reset(SessionState::Hosting));
        insert_player_with_id(1, "Host".to_string());
        let sock = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        crate::transport::test_set_socket(sock);
        let big = vec![b'x'; crate::transport::MAX_REMOTE_DATA + 1];
        let hr = send_impl(1, 0, 0, big.as_ptr() as *mut c_void, big.len() as u32);
        assert_eq!(hr, hresults::DPERR_SENDTOOBIG.0);
        with_session(|s| assert!(s.queue.is_empty()));
        crate::transport::stop();
    }

    #[test]
    fn alloc_id_bounded_exhaustion_returns_zero() {
        // EV-045 (RISK-012): exhaustion is a fallible 0, not a panic.
        let _g = session_test_guard();
        with_session(|s| {
            s.reset(SessionState::Idle);
            s.players.insert(
                1,
                PlayerInfo {
                    name: "One".to_string(),
                    data: Vec::new(),
                    flags: 0,
                    account: Vec::new(),
                },
            );
            assert_eq!(s.alloc_id_bounded(1), 0);
            assert_eq!(s.alloc_id_bounded(2), 2);
            assert_eq!(s.alloc_id(), 2);
        });
    }

    #[test]
    fn can_unload_now_tracks_activity() {
        // EV-047 (BUG-06): hosting or a live transport socket pins
        // the DLL; idle+closed with no socket may unload. (The
        // refcount-floor true path is not asserted here: parallel
        // lib tests transiently hold references.)
        let _g = session_test_guard();
        crate::transport::stop();
        with_session(|s| s.reset(SessionState::Hosting));
        assert!(!crate::can_unload_now());
        with_session(|s| s.reset(SessionState::Idle));
        let sock = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        crate::transport::test_set_socket(sock);
        assert!(!crate::can_unload_now());
        crate::transport::stop();
    }

    #[test]
    fn get_caps_sets_ishost_only_when_hosting() {
        // EV-049 (zip intel, shc-p2p-hd BUG-4): DPCAPS_ISHOST must
        // be set while Hosting (incl. after StartSession) and
        // clear otherwise — fill_caps previously always wrote 0.
        let _g = session_test_guard();
        let mut caps = crate::DpCaps {
            dw_size: 0,
            dw_flags: 0,
            dw_max_buffer_size: 0,
            dw_max_queue_size: 0,
            dw_max_players: 0,
            dw_hundred_baud: 0,
            dw_latency: 0,
            dw_max_local_players: 0,
            dw_header_length: 0,
            dw_timeout: 0,
        };
        with_session(|s| s.reset(SessionState::Hosting));
        let hr = unsafe {
            crate::get_caps_impl(std::ptr::null_mut(), &mut caps as *mut crate::DpCaps, 0)
        };
        assert_eq!(hr, HResult::S_OK.0);
        assert_eq!(
            caps.dw_flags & 0x0000_0002,
            0x0000_0002,
            "DPCAPS_ISHOST while hosting"
        );
        with_session(|s| s.reset(SessionState::Idle));
        let hr = unsafe {
            crate::get_caps_impl(std::ptr::null_mut(), &mut caps as *mut crate::DpCaps, 0)
        };
        assert_eq!(hr, HResult::S_OK.0);
        assert_eq!(
            caps.dw_flags & 0x0000_0002,
            0,
            "ISHOST clear when not hosting"
        );
    }

    #[test]
    fn get_caps_null_caps_reports_buffertoosmall() {
        // EV-050 corrected: oracle GetCaps(NULL, size_ptr) writes
        // 40 through the size pointer + DPERR_BUFFERTOOSMALL
        // (EV-016/winetest slot14, 32-bit). With a null size
        // pointer it must simply return the code without crashing.
        // (An earlier draft of this test wrongly asserted no write
        // at all — the Wine smoke slot14 check caught that.)
        let hr = unsafe { crate::get_caps_impl(std::ptr::null_mut(), std::ptr::null_mut(), 0) };
        assert_eq!(hr, hresults::DPERR_BUFFERTOOSMALL.0);
    }

    #[test]
    fn get_player_address_rejects_unknown_player() {
        // EV-053 (oracle differential TEST-002): Microsoft returns
        // DPERR_INVALIDPLAYER (0x88770096) for nonexistent ids
        // (observed id=0 pre-Open on the self-hosted oracle runner)
        // instead of the catalogue address blob.
        let _g = session_test_guard();
        with_session(|s| s.reset(SessionState::Idle));
        let mut size: u32 = 0;
        let hr = unsafe {
            crate::get_player_address_impl(std::ptr::null_mut(), 0, std::ptr::null_mut(), &mut size)
        };
        assert_eq!(hr, hresults::DPERR_INVALIDPLAYER.0);
        with_session(|s| s.reset(SessionState::Hosting));
        insert_player_with_id(1, "Host".to_string());
        let hr = unsafe {
            crate::get_player_address_impl(std::ptr::null_mut(), 1, std::ptr::null_mut(), &mut size)
        };
        assert_eq!(hr, hresults::DPERR_BUFFERTOOSMALL.0);
        assert_eq!(size, 105);
    }

    #[test]
    fn get_player_caps_rejects_unknown_player() {
        // EV-054 (oracle differential TEST-002, run 48984512217):
        // through the IID4A pointer Microsoft returns
        // DPERR_INVALIDPLAYER for nonexistent ids, pre-Open and
        // with a bad dwSize (existence precedes dwSize validation).
        // Supersedes the EV-053 base-pointer 0x88770005 observation.
        let _g = session_test_guard();
        with_session(|s| s.reset(SessionState::Idle));
        let mut caps = crate::DpCaps {
            dw_size: 39,
            dw_flags: 0,
            dw_max_buffer_size: 0,
            dw_max_queue_size: 0,
            dw_max_players: 0,
            dw_hundred_baud: 0,
            dw_latency: 0,
            dw_max_local_players: 0,
            dw_header_length: 0,
            dw_timeout: 0,
        };
        let hr = unsafe { crate::get_player_caps_impl(std::ptr::null_mut(), 999, &mut caps, 0) };
        assert_eq!(hr, hresults::DPERR_INVALIDPLAYER.0);
        with_session(|s| s.reset(SessionState::Hosting));
        insert_player_with_id(1, "Host".to_string());
        let hr = unsafe { crate::get_player_caps_impl(std::ptr::null_mut(), 1, &mut caps, 0) };
        assert_eq!(hr, HResult::E_INVALIDARG.0, "bad dwSize for real player");
        caps.dw_size = 40;
        let hr = unsafe { crate::get_player_caps_impl(std::ptr::null_mut(), 1, &mut caps, 0) };
        assert_eq!(hr, HResult::S_OK.0);
    }

    #[test]
    fn every_extern_slot_is_catch_ffi_wrapped() {
        // EV-035 (F5): structural guard for the EV-034 wrapper sweep.
        // A slot-level panic test cannot be triggered through the
        // public ABI (no reachable panic input, and panics in the
        // caller's own extern callback frame are nounwind), so this
        // counts the wrappers in source: removing one anywhere drops
        // a file below its floor and fails here. Floors are the
        // EV-034 counts (session 47, lib 11, lobby 4 = 62 slots).
        let root = env!("CARGO_MANIFEST_DIR");
        for (file, floor) in [
            ("src/session.rs", 47usize),
            ("src/lib.rs", 11usize),
            ("src/lobby.rs", 4usize),
        ] {
            let text = std::fs::read_to_string(format!("{root}/{file}"))
                .unwrap_or_else(|e| panic!("read {file}: {e}"));
            // This test's own source contains the needle once per
            // file entry above... no: the needle literal appears in
            // this test's string, counted only in session.rs (this
            // file), inflating its count by exactly 1. Floors account
            // for that: session floor 47 excludes this occurrence by
            // subtracting it below.
            let mut n = text.matches("catch_ffi(|| unsafe {").count();
            if file == "src/session.rs" {
                n -= 1; // the literal in this test
            }
            assert!(
                n >= floor,
                "{file}: {n} catch_ffi wrappers, expected >= {floor}"
            );
        }
    }

    #[test]
    fn vtable_slot_wrapper_invokes_callback() {
        let _session_guard = session_test_guard();
        // EV-034: every vtable slot is now a catch_ffi wrapper around
        // its *_impl body (REQ-ABI-005). A panic in our own frames is
        // contained by catch_ffi (unit-tested in win32-abi); a panic
        // inside the caller's extern callback frame is nounwind by
        // ABI definition and cannot be contained by any wrapper.
        // Here we verify the wrapper is transparent for normal calls:
        // the callback still runs and S_OK is returned.
        use std::sync::Mutex as StdMutex;
        static SEEN: StdMutex<Vec<u32>> = StdMutex::new(Vec::new());
        unsafe extern "system" fn record(
            id: u32,
            _flags: u32,
            _name: *const DpName,
            _data_size: u32,
            _ctx: *mut c_void,
        ) -> i32 {
            SEEN.lock().unwrap().push(id);
            1 // continue enumeration
        }
        with_session(|s| {
            s.reset(SessionState::Hosting);
            s.players.insert(
                55,
                PlayerInfo {
                    name: "Wrap".to_string(),
                    data: Vec::new(),
                    flags: 0,
                    account: Vec::new(),
                },
            );
        });
        let cb = record as *const () as usize as *mut c_void;
        let hr = unsafe {
            enum_players(
                std::ptr::null_mut(),
                std::ptr::null(),
                cb,
                std::ptr::null_mut(),
                0,
            )
        };
        assert_eq!(hr, HResult::S_OK.0);
        assert!(SEEN.lock().unwrap().contains(&55));
        with_session(|s| {
            s.reset(SessionState::Idle);
        });
    }

    #[test]
    fn enum_callback_may_reenter_slots() {
        // EV-037 (REQ-SEC-006): enumeration callbacks run after the
        // session lock is released (snapshot pattern), so a callback
        // may call back into slots on the same object without
        // deadlocking. This pins that contract.
        let _session_guard = session_test_guard();
        use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
        static NESTED_HR: AtomicU32 = AtomicU32::new(u32::MAX);
        static NESTED_RAN: AtomicBool = AtomicBool::new(false);
        unsafe extern "system" fn reenter(
            id: u32,
            _flags: u32,
            _name: *const DpName,
            _data_size: u32,
            _ctx: *mut c_void,
        ) -> i32 {
            let mut buf = [0u8; 64];
            let mut sz: u32 = 64;
            let hr = unsafe {
                get_player_name(
                    std::ptr::null_mut(),
                    id,
                    buf.as_mut_ptr() as *mut c_void,
                    &mut sz,
                )
            };
            NESTED_HR.store(hr, Ordering::SeqCst);
            NESTED_RAN.store(true, Ordering::SeqCst);
            1
        }
        with_session(|s| {
            s.reset(SessionState::Hosting);
            s.players.insert(
                66,
                PlayerInfo {
                    name: "Reent".to_string(),
                    data: Vec::new(),
                    flags: 0,
                    account: Vec::new(),
                },
            );
        });
        let cb = reenter as *const () as usize as *mut c_void;
        let hr = unsafe {
            enum_players(
                std::ptr::null_mut(),
                std::ptr::null(),
                cb,
                std::ptr::null_mut(),
                0,
            )
        };
        assert_eq!(hr, HResult::S_OK.0);
        assert!(NESTED_RAN.load(Ordering::SeqCst));
        assert_eq!(NESTED_HR.load(Ordering::SeqCst), HResult::S_OK.0);
        with_session(|s| {
            s.reset(SessionState::Idle);
        });
    }

    #[test]
    fn inbound_guard_and_receive_filters() {
        let _session_guard = session_test_guard();
        // Idle guard (EV-030): remote enqueue dropped outside a session.
        with_session(|s| {
            s.reset(SessionState::Idle);
        });
        enqueue_inbound(2, 1, 0, vec![1, 2, 3]);
        assert_eq!(with_session(|s| s.queue.len()), 0);
        assert_eq!(add_remote_player("Late".to_string()), 0);
        assert!(with_session(|s| s.players.is_empty()));

        // Reference bug 2.7: DPRECEIVE_FROMPLAYER (0x04) filtering and
        // DPRECEIVE_PEEK (0x08) non-consuming fetch.
        with_session(|s| {
            s.reset(SessionState::Hosting);
        });
        enqueue_inbound(7, 1, 0, vec![1]);
        enqueue_inbound(9, 1, 0, vec![2, 2]);
        let mut buf = [0u8; 4];
        let mut from: u32 = 9;
        let mut to: u32 = 0;
        let mut sz: u32 = 1;
        // Probe for sender 9: reports its size, pops nothing.
        let hr = unsafe {
            receive(
                std::ptr::null_mut(),
                &mut from,
                &mut to,
                0x04,
                buf.as_mut_ptr() as *mut c_void,
                &mut sz,
            )
        };
        assert_eq!(hr, hresults::DPERR_BUFFERTOOSMALL.0);
        assert_eq!((from, sz), (9, 2));
        // Peek fetch for sender 9: copies data, keeps the message.
        sz = 4;
        from = 9;
        let hr = unsafe {
            receive(
                std::ptr::null_mut(),
                &mut from,
                &mut to,
                0x04 | 0x08,
                buf.as_mut_ptr() as *mut c_void,
                &mut sz,
            )
        };
        assert_eq!(hr, 0);
        assert_eq!(&buf[..2], &[2, 2]);
        assert_eq!(with_session(|s| s.queue.len()), 2);
        // Real fetch pops only sender 9's message.
        sz = 4;
        from = 9;
        let hr = unsafe {
            receive(
                std::ptr::null_mut(),
                &mut from,
                &mut to,
                0x04,
                buf.as_mut_ptr() as *mut c_void,
                &mut sz,
            )
        };
        assert_eq!(hr, 0);
        assert_eq!(with_session(|s| s.queue.len()), 1);
        // No more messages from 9.
        sz = 4;
        from = 9;
        let hr = unsafe {
            receive(
                std::ptr::null_mut(),
                &mut from,
                &mut to,
                0x04,
                buf.as_mut_ptr() as *mut c_void,
                &mut sz,
            )
        };
        assert_eq!(hr, hresults::DPERR_NOMESSAGES.0);

        // BUG_REPORT B1: dwMaxPlayers cap (0 = unlimited), B2: destroy
        // scrubs group memberships.
        with_session(|s| {
            s.reset(SessionState::Hosting);
            s.max_players = 2;
            for (id, nm) in [(1u32, "A"), (2, "B")] {
                s.players.insert(
                    id,
                    PlayerInfo {
                        name: nm.to_string(),
                        data: Vec::new(),
                        flags: 0,
                        account: Vec::new(),
                    },
                );
            }
            s.groups.insert(
                9,
                GroupInfo {
                    name: "G".to_string(),
                    data: Vec::new(),
                    parent: 0,
                    members: std::collections::BTreeSet::from([1, 2]),
                    owner: 1,
                    flags: 0,
                    connection: Vec::new(),
                },
            );
        });
        let mut nid: u32 = 0;
        let hr = unsafe {
            create_player(
                std::ptr::null_mut(),
                &mut nid,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
                0,
            )
        };
        assert_eq!(hr, hresults::DPERR_CANTCREATEPLAYER.0);
        assert_eq!(with_session(|s| s.players.len()), 2);
        with_session(|s| s.max_players = 0);
        let hr2 = unsafe {
            create_player(
                std::ptr::null_mut(),
                &mut nid,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
                0,
            )
        };
        assert_eq!(hr2, 0);
        assert!(nid >= 3 && nid != 9);
        let hr3 = unsafe { destroy_player(std::ptr::null_mut(), 2) };
        assert_eq!(hr3, 0);
        assert!(with_session(|s| !s.groups[&9].members.contains(&2)));
        assert!(with_session(|s| s.groups[&9].members.contains(&1)));

        // Hunt 2026-12-12 (EV-033): local Send outside Hosting/Joined
        // queued a message (and returned S_OK) that seeded the next
        // session — the EV-030 inbound guard only covered remote paths.
        with_session(|s| {
            s.reset(SessionState::Idle);
        });
        let mut one = 9u8;
        let hr = unsafe {
            send(
                std::ptr::null_mut(),
                1,
                0,
                0,
                &mut one as *mut u8 as *mut c_void,
                1,
            )
        };
        assert_eq!(hr, hresults::DPERR_UNINITIALIZED.0);
        assert_eq!(with_session(|s| s.queue.len()), 0);

        // EV-036: sibling state guards (same seeding class as the
        // EV-033 Send guard above). CreatePlayer/CreateGroup in Idle
        // created entities that survive into the next Open (Open
        // does not clear players/groups); StartSession in Idle set
        // session_started. All must require Hosting/Joined.
        let mut new_id: u32 = 0;
        let hr = unsafe {
            create_player(
                std::ptr::null_mut(),
                &mut new_id,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
                0,
            )
        };
        assert_eq!(hr, hresults::DPERR_UNINITIALIZED.0);
        assert!(with_session(|s| s.players.is_empty()));
        let hr = unsafe {
            create_group(
                std::ptr::null_mut(),
                &mut new_id,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
                0,
            )
        };
        assert_eq!(hr, hresults::DPERR_UNINITIALIZED.0);
        assert!(with_session(|s| s.groups.is_empty()));
        let hr = unsafe { start_session(std::ptr::null_mut(), 0, 0) };
        assert_eq!(hr, hresults::DPERR_UNINITIALIZED.0);
        assert!(!with_session(|s| s.session_started));

        with_session(|s| {
            s.reset(SessionState::Hosting);
        });
        assert_eq!(with_session(|s| s.queue.len()), 0);
        // EV-036: roster insertion of id 0 (DPID_ALLPLAYERS sentinel)
        // must never create a player entry.
        insert_player_with_id(0, "Zero".to_string());
        assert!(!with_session(|s| s.players.contains_key(&0)));
        // EV-037 (REQ-SEC-003): oversized Send claim is rejected by
        // the copy_in cap before any read (small buffer, huge claim).
        let q_before = with_session(|s| s.queue.len());
        let hr = unsafe {
            send(
                std::ptr::null_mut(),
                1,
                0,
                0,
                &mut one as *mut u8 as *mut c_void,
                16 * 1024 * 1024 + 1,
            )
        };
        assert_eq!(hr, HResult::E_INVALIDARG.0);
        assert_eq!(with_session(|s| s.queue.len()), q_before);

        // Hunt 2026-12-12: a remote name carrying an interior NUL was
        // stored verbatim, so C-string consumers (EnumPlayers CString,
        // GetPlayerName) saw a truncated/different name.
        let rid = add_remote_player("Bad\0Name".to_string());
        assert_ne!(rid, 0);
        assert_eq!(with_session(|s| s.players[&rid].name.clone()), "Bad");
        rename_player(rid, "New\0X".to_string());
        assert_eq!(with_session(|s| s.players[&rid].name.clone()), "New");
        insert_player_with_id(rid, "Ins\0Y".to_string());
        assert_eq!(with_session(|s| s.players[&rid].name.clone()), "Ins");

        // Hunt 2026-12-12: AddGroupToGroup accepted self-parenting and
        // cycles; DestroyGroup left children pointing at the dead group.
        with_session(|s| {
            s.reset(SessionState::Hosting);
            s.players.insert(
                1,
                PlayerInfo {
                    name: "A".to_string(),
                    data: Vec::new(),
                    flags: 0,
                    account: Vec::new(),
                },
            );
            for (gid, parent) in [(10u32, 0u32), (11, 10), (12, 0)] {
                s.groups.insert(
                    gid,
                    GroupInfo {
                        name: format!("G{gid}"),
                        data: Vec::new(),
                        parent,
                        members: std::collections::BTreeSet::new(),
                        owner: 1,
                        flags: 0,
                        connection: Vec::new(),
                    },
                );
            }
        });
        let hr = unsafe { add_group_to_group(std::ptr::null_mut(), 10, 10) };
        assert_eq!(hr, hresults::DPERR_INVALIDGROUP.0);
        assert_eq!(with_session(|s| s.groups[&10].parent), 0);
        // 11 is already a child of 10; making 10 a child of 11 cycles.
        let hr = unsafe { add_group_to_group(std::ptr::null_mut(), 11, 10) };
        assert_eq!(hr, hresults::DPERR_INVALIDGROUP.0);
        assert_eq!(with_session(|s| s.groups[&10].parent), 0);
        // Legitimate reparenting still works.
        let hr = unsafe { add_group_to_group(std::ptr::null_mut(), 10, 12) };
        assert_eq!(hr, 0);
        assert_eq!(with_session(|s| s.groups[&12].parent), 10);
        // Destroying 10 reparents its children to 10's parent (0);
        // no surviving group may point at a destroyed group.
        let hr = unsafe { destroy_group(std::ptr::null_mut(), 10) };
        assert_eq!(hr, 0);
        assert!(!with_session(|s| s.groups.contains_key(&10)));
        assert_eq!(with_session(|s| s.groups[&11].parent), 0);
        assert_eq!(with_session(|s| s.groups[&12].parent), 0);

        // Hunt 2026-12-12 (EV-034): rename_player/remove_player (host
        // NAME_UPDATE / LEAVE paths) had no state guard, unlike the
        // EV-030 enqueue/add_remote guards. A late packet processed
        // after Close + reopen could rename/evict a player belonging
        // to the next session. Drop both outside Hosting/Joined.
        with_session(|s| {
            s.reset(SessionState::Idle);
            s.players.insert(
                77,
                PlayerInfo {
                    name: "Stale".to_string(),
                    data: Vec::new(),
                    flags: 0,
                    account: Vec::new(),
                },
            );
        });
        rename_player(77, "Renamed".to_string());
        assert_eq!(with_session(|s| s.players[&77].name.clone()), "Stale");
        remove_player(77);
        assert!(with_session(|s| s.players.contains_key(&77)));
        with_session(|s| {
            s.state = SessionState::Hosting;
        });
        rename_player(77, "Renamed".to_string());
        assert_eq!(with_session(|s| s.players[&77].name.clone()), "Renamed");
        remove_player(77);
        assert!(!with_session(|s| s.players.contains_key(&77)));

        // EV-035 (F4): Close (reset) clears the inbound queue, so a
        // message queued in session A cannot leak into session B via
        // Open. (The concurrent poll-drain race is the documented
        // residual; the sequential Close/Open path is covered here.)
        with_session(|s| {
            s.reset(SessionState::Hosting);
        });
        enqueue_inbound(2, 1, 0, vec![9, 9]);
        assert_eq!(with_session(|s| s.queue.len()), 1);
        with_session(|s| {
            s.reset(SessionState::Closed);
        });
        assert_eq!(with_session(|s| s.queue.len()), 0);
        with_session(|s| {
            s.state = SessionState::Hosting;
        });
        assert_eq!(with_session(|s| s.queue.len()), 0);

        with_session(|s| {
            s.reset(SessionState::Idle);
        });
    }

    #[test]
    fn inbound_queue_is_capped() {
        // EV-055 (bug hunt): the inbound queue grew without bound —
        // a peer (or local loop) flooding messages the app never
        // Receives could OOM the endpoint. Cap count + total bytes.
        let _g = session_test_guard();
        with_session(|s| s.reset(SessionState::Hosting));
        for _ in 0..(MAX_QUEUE_MSGS + 10) {
            enqueue_inbound(2, 0, 0, vec![1u8]);
        }
        assert_eq!(with_session(|s| s.queue.len()), MAX_QUEUE_MSGS);
        with_session(|s| s.reset(SessionState::Hosting));
        for _ in 0..40 {
            enqueue_inbound(2, 0, 0, vec![0u8; 2 * 1024 * 1024]);
        }
        let (n, nbytes) = with_session(|s| (s.queue.len(), s.queued_bytes));
        assert!(nbytes <= MAX_QUEUE_BYTES, "queued_bytes {nbytes} over cap");
        assert!(n < 40, "byte cap did not engage (n={n})");
        with_session(|s| s.reset(SessionState::Idle));
    }

    #[test]
    fn local_send_reports_queue_full() {
        // EV-055: local Send into a full queue must fail loudly
        // with DPERR_QUEUEFULL instead of growing memory.
        let _g = session_test_guard();
        with_session(|s| s.reset(SessionState::Hosting));
        insert_player_with_id(1, "Host".to_string());
        for _ in 0..MAX_QUEUE_MSGS {
            enqueue_inbound(1, 1, 0, vec![1u8]);
        }
        let mut buf = [7u8; 4];
        let (hr, _id) = send_impl_id(1, 1, 0, buf.as_mut_ptr() as *mut c_void, 4);
        assert_eq!(hr, hresults::DPERR_QUEUEFULL.0);
        with_session(|s| s.reset(SessionState::Idle));
    }
}
