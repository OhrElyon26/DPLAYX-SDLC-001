//! DirectPlay ABI-visible types for DPlayX Rust (Blueprint Phase 4 seed).
//!
//! Field layouts are transcribed from the reference headers (dplay.h /
//! dplobby.h, see evidence/interfaces/structure-catalogue.json) and are
//! verified by compile-time size assertions on the 32-bit Windows target
//! (REQ-ABI-004). Constant tables in `guids`, `hresults`, and `vtable` are
//! generated from the Phase 4 evidence catalogues — regenerate them with
//! the catalogue scripts; do not hand-edit.

#![allow(non_upper_case_globals)] // generated constants mirror C header names (traceability)

pub mod guids;
pub mod hresults;
pub mod vtable;

/// 16-byte GUID (Windows `GUID`): u32 + u16 + u16 + 8 bytes, no padding.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Guid {
    pub d1: u32,
    pub d2: u16,
    pub d3: u16,
    pub d4: [u8; 8],
}

impl Guid {
    pub const fn new(d1: u32, d2: u16, d3: u16, d4: [u8; 8]) -> Self {
        Self { d1, d2, d3, d4 }
    }
    pub const ZERO: Self = Self::new(0, 0, 0, [0; 8]);
}

/// HRESULT as a raw 32-bit code (Severity/Facility/Code packed per Windows).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HResult(pub u32);

impl HResult {
    pub const S_OK: Self = Self(0x0000_0000);
    pub const E_NOINTERFACE: Self = Self(0x8000_4002);
    pub const E_INVALIDARG: Self = Self(0x8007_0057);
    pub const CLASS_E_CLASSNOTAVAILABLE: Self = Self(0x8004_0111);
}

/// DirectPlay player ID (`DPID` is a DWORD in the headers).
pub type Dpid = u32;

/// `DPCAPS` — 10 DWORDs, 40 bytes (header: tagDPCAPS; size observed in
/// oracle GetPlayerCaps callee 0x5e08d4ec, EV-016).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DpCaps {
    pub dw_size: u32,
    pub dw_flags: u32,
    pub dw_max_buffer_size: u32,
    pub dw_max_queue_size: u32,
    pub dw_max_players: u32,
    pub dw_hundred_baud: u32,
    pub dw_latency: u32,
    pub dw_max_local_players: u32,
    pub dw_header_length: u32,
    pub dw_timeout: u32,
}

/// `DPNAME` — pointers are opaque ABI slots (`LPSTR`/`LPWSTR` union members).
#[repr(C)]
pub struct DpName {
    pub dw_size: u32,
    pub dw_flags: u32,
    pub short_name: *mut u8,
    pub long_name: *mut u8,
}

/// `DPSESSIONDESC2` — 80 bytes on 32-bit Windows (header: tagDPSESSIONDESC2).
#[repr(C)]
pub struct DpSessionDesc2 {
    pub dw_size: u32,
    pub dw_flags: u32,
    pub guid_instance: Guid,
    pub guid_application: Guid,
    pub dw_max_players: u32,
    pub dw_current_players: u32,
    pub session_name: *mut u8,
    pub password: *mut u8,
    pub dw_reserved1: u32,
    pub dw_reserved2: u32,
    pub dw_user1: u32,
    pub dw_user2: u32,
    pub dw_user3: u32,
    pub dw_user4: u32,
}

/// `DPSESSIONDESC` (v1) — inline char arrays, no pointers (header: tagDPSESSIONDESC).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DpSessionDesc {
    pub dw_size: u32,
    pub guid_session: Guid,
    pub dw_session: u32,
    pub dw_max_players: u32,
    pub dw_current_players: u32,
    pub dw_flags: u32,
    pub sz_session_name: [u8; 32],
    pub sz_user_field: [u8; 16],
    pub dw_reserved1: u32,
    pub sz_password: [u8; 16],
    pub dw_reserved2: u32,
    pub dw_user1: u32,
    pub dw_user2: u32,
    pub dw_user3: u32,
    pub dw_user4: u32,
}

/// `DPADDRESS` chunk header — 20 bytes, followed by `data_size` bytes
/// (header: tagDPADDRESS in dplobby.h; layout per EV-003).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DpAddress {
    pub guid_data_type: Guid,
    pub dw_data_size: u32,
}

// Layout assertions. Pointer-bearing structs are 32-bit-only by definition.
const _: () = assert!(core::mem::size_of::<Guid>() == 16);
const _: () = assert!(core::mem::size_of::<DpCaps>() == 40);
const _: () = assert!(core::mem::size_of::<DpAddress>() == 20);
const _: () = assert!(core::mem::size_of::<DpSessionDesc>() == 124);
#[cfg(target_pointer_width = "32")]
const _: () = assert!(core::mem::size_of::<DpName>() == 16);
#[cfg(target_pointer_width = "32")]
const _: () = assert!(core::mem::size_of::<DpSessionDesc2>() == 80);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guid_constants_match_header_bytes() {
        // IID_IDirectPlay4 (AB1C530) vs IID_IDirectPlay4A (AB1C531): one nibble apart.
        assert_eq!(guids::IID_IDirectPlay4.d1, 0x0ab1_c530);
        assert_eq!(guids::IID_IDirectPlay4A.d1, 0x0ab1_c531);
        assert_eq!(guids::CLSID_DirectPlay.d1, 0xd1eb_6d20);
        assert_eq!(guids::CLSID_DirectPlayLobby.d1, 0x2fe8_f810);
        assert_eq!(guids::DPSPGUID_MODEM.d1, 0x44ea_a760);
    }

    #[test]
    fn hresult_catalogue_values() {
        assert_eq!(hresults::DPERR_BUFFERTOOSMALL.0, 0x8877_001e);
        assert_eq!(hresults::DPERR_INVALIDOBJECT.0, 0x8877_0082);
        // COM-alias forms completed the catalogue (66/66 defines in dplay.h).
        assert_eq!(hresults::DPERR_INVALIDPARAM.0, 0x8007_0057);
        assert_eq!(hresults::DPERR_GENERIC.0, 0x8000_4005);
    }

    #[test]
    fn core_sizes_on_this_target() {
        assert_eq!(core::mem::size_of::<Guid>(), 16);
        assert_eq!(core::mem::size_of::<DpCaps>(), 40);
        assert_eq!(core::mem::size_of::<DpAddress>(), 20);
        assert_eq!(vtable::SLOT_COUNT, 53);
        assert_eq!(vtable::METHOD_NAMES[18], "GetPlayerAddress");
        assert_eq!(vtable::METHOD_NAMES[19], "GetPlayerCaps");
    }
}
