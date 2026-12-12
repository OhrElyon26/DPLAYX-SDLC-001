// @generated from evidence/interfaces/method-signatures.json + vtable-catalogue.json — regenerate, do not hand-edit.
// Slot types encode DOC-006 signatures so stdcall stack cleanup (ret N) is compiler-enforced.
use dplay_types::{DpCaps, DpName, Guid};
use std::ffi::c_void;

pub type Slot0QueryInterfaceFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: *const Guid, _a1: *mut *mut c_void) -> u32; // QueryInterface(THIS_ REFIID riid, void** ppvObject)
pub type Slot1AddRefFn = unsafe extern "system" fn(this: *mut c_void) -> u32; // AddRef(THIS)
pub type Slot2ReleaseFn = unsafe extern "system" fn(this: *mut c_void) -> u32; // Release(THIS)
pub type Slot3AddPlayerToGroupFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: u32) -> u32; // AddPlayerToGroup(THIS_ DPID idGroup, DPID idPlayer)
pub type Slot4CloseFn = unsafe extern "system" fn(this: *mut c_void) -> u32; // Close(THIS)
pub type Slot5CreateGroupFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: *mut u32,
    _a1: *mut DpName,
    _a2: *mut c_void,
    _a3: u32,
    _a4: u32,
) -> u32; // CreateGroup(THIS_ LPDPID lpidGroup, LPDPNAME lpGroupName, LPVOID lpData, DWORD dwDataSize, DWORD dwFlags)
pub type Slot6CreatePlayerFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: *mut u32,
    _a1: *mut DpName,
    _a2: *mut c_void,
    _a3: *mut c_void,
    _a4: u32,
    _a5: u32,
) -> u32; // CreatePlayer(THIS_ LPDPID lpidPlayer, LPDPNAME lpPlayerName, HANDLE hEvent, LPVOID lpData, DWORD dwDataSize, DWORD dwFlags)
pub type Slot7DeletePlayerFromGroupFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: u32) -> u32; // DeletePlayerFromGroup(THIS_ DPID idGroup, DPID idPlayer)
pub type Slot8DestroyGroupFn = unsafe extern "system" fn(this: *mut c_void, _a0: u32) -> u32; // DestroyGroup(THIS_ DPID idGroup)
pub type Slot9DestroyPlayerFn = unsafe extern "system" fn(this: *mut c_void, _a0: u32) -> u32; // DestroyPlayer(THIS_ DPID idPlayer)
pub type Slot10EnumGroupPlayersFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: u32,
    _a1: *const Guid,
    _a2: *mut c_void,
    _a3: *mut c_void,
    _a4: u32,
) -> u32; // EnumGroupPlayers(THIS_ DPID idGroup, LPGUID lpguidInstance, LPDPENUMPLAYERSCALLBACK2 lpEnumPlayersCallback2, LPVOID lpContext, DWORD dwFlags)
pub type Slot11EnumGroupsFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: *const Guid,
    _a1: *mut c_void,
    _a2: *mut c_void,
    _a3: u32,
) -> u32; // EnumGroups(THIS_ LPGUID lpguidInstance, LPDPENUMPLAYERSCALLBACK2 lpEnumPlayersCallback2, LPVOID lpContext, DWORD dwFlags)
pub type Slot12EnumPlayersFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: *const Guid,
    _a1: *mut c_void,
    _a2: *mut c_void,
    _a3: u32,
) -> u32; // EnumPlayers(THIS_ LPGUID lpguidInstance, LPDPENUMPLAYERSCALLBACK2 lpEnumPlayersCallback2, LPVOID lpContext, DWORD dwFlags)
pub type Slot13EnumSessionsFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: *mut c_void,
    _a1: u32,
    _a2: *mut c_void,
    _a3: *mut c_void,
    _a4: u32,
) -> u32; // EnumSessions(THIS_ LPDPSESSIONDESC2 lpsd, DWORD dwTimeout, LPDPENUMSESSIONSCALLBACK2 lpEnumSessionsCallback2, LPVOID lpContext, DWORD dwFlags)
pub type Slot14GetCapsFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: *mut DpCaps, _a1: u32) -> u32; // GetCaps(THIS_ LPDPCAPS lpDPCaps, DWORD dwFlags)
pub type Slot15GetGroupDataFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: u32,
    _a1: *mut c_void,
    _a2: *mut u32,
    _a3: u32,
) -> u32; // GetGroupData(THIS_ DPID idGroup, LPVOID lpData, LPDWORD lpdwDataSize, DWORD dwFlags)
pub type Slot16GetGroupNameFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: *mut c_void, _a2: *mut u32) -> u32; // GetGroupName(THIS_ DPID idGroup, LPVOID lpData, LPDWORD lpdwDataSize)
pub type Slot17GetMessageCountFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: *mut u32) -> u32; // GetMessageCount(THIS_ DPID idPlayer, LPDWORD lpdwCount)
pub type Slot18GetPlayerAddressFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: *mut c_void, _a2: *mut u32) -> u32; // GetPlayerAddress(THIS_ DPID idPlayer, LPVOID lpData, LPDWORD lpdwDataSize)
pub type Slot19GetPlayerCapsFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: *mut DpCaps, _a2: u32) -> u32; // GetPlayerCaps(THIS_ DPID idPlayer, LPDPCAPS lpPlayerCaps, DWORD dwFlags)
pub type Slot20GetPlayerDataFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: u32,
    _a1: *mut c_void,
    _a2: *mut u32,
    _a3: u32,
) -> u32; // GetPlayerData(THIS_ DPID idPlayer, LPVOID lpData, LPDWORD lpdwDataSize, DWORD dwFlags)
pub type Slot21GetPlayerNameFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: *mut c_void, _a2: *mut u32) -> u32; // GetPlayerName(THIS_ DPID idPlayer, LPVOID lpData, LPDWORD lpdwDataSize)
pub type Slot22GetSessionDescFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: *mut c_void, _a1: *mut u32) -> u32; // GetSessionDesc(THIS_ LPVOID lpData, LPDWORD lpdwDataSize)
pub type Slot23InitializeFn = unsafe extern "system" fn(this: *mut c_void, _a0: *const Guid) -> u32; // Initialize(THIS_ LPGUID lpGUID)
pub type Slot24OpenFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: *mut c_void, _a1: u32) -> u32; // Open(THIS_ LPDPSESSIONDESC2 lpsd, DWORD dwFlags)
pub type Slot25ReceiveFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: *mut u32,
    _a1: *mut u32,
    _a2: u32,
    _a3: *mut c_void,
    _a4: *mut u32,
) -> u32; // Receive(THIS_ LPDPID lpidFrom, LPDPID lpidTo, DWORD dwFlags, LPVOID lpData, LPDWORD lpdwDataSize)
pub type Slot26SendFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: u32,
    _a3: *mut c_void,
    _a4: u32,
) -> u32; // Send(THIS_ DPID idFrom, DPID idTo, DWORD dwFlags, LPVOID lpData, DWORD dwDataSize)
pub type Slot27SetGroupDataFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: u32,
    _a1: *mut c_void,
    _a2: u32,
    _a3: u32,
) -> u32; // SetGroupData(THIS_ DPID idGroup, LPVOID lpData, DWORD dwDataSize, DWORD dwFlags)
pub type Slot28SetGroupNameFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: *mut DpName, _a2: u32) -> u32; // SetGroupName(THIS_ DPID idGroup, LPDPNAME lpGroupName, DWORD dwFlags)
pub type Slot29SetPlayerDataFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: u32,
    _a1: *mut c_void,
    _a2: u32,
    _a3: u32,
) -> u32; // SetPlayerData(THIS_ DPID idPlayer, LPVOID lpData, DWORD dwDataSize, DWORD dwFlags)
pub type Slot30SetPlayerNameFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: *mut DpName, _a2: u32) -> u32; // SetPlayerName(THIS_ DPID idPlayer, LPDPNAME lpPlayerName, DWORD dwFlags)
pub type Slot31SetSessionDescFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: *mut c_void, _a1: u32) -> u32; // SetSessionDesc(THIS_ LPDPSESSIONDESC2 lpSessDesc, DWORD dwFlags)
pub type Slot32AddGroupToGroupFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: u32) -> u32; // AddGroupToGroup(THIS_ DPID idParentGroup, DPID idGroup)
pub type Slot33CreateGroupInGroupFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: u32,
    _a1: *mut u32,
    _a2: *mut DpName,
    _a3: *mut c_void,
    _a4: u32,
    _a5: u32,
) -> u32; // CreateGroupInGroup(THIS_ DPID idParentGroup, LPDPID lpidGroup, LPDPNAME lpGroupName, LPVOID lpData, DWORD dwDataSize, DWORD dwFlags)
pub type Slot34DeleteGroupFromGroupFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: u32) -> u32; // DeleteGroupFromGroup(THIS_ DPID idParentGroup, DPID idGroup)
pub type Slot35EnumConnectionsFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: *const Guid,
    _a1: *mut c_void,
    _a2: *mut c_void,
    _a3: u32,
) -> u32; // EnumConnections(THIS_ LPCGUID lpguidApplication, LPDPENUMCONNECTIONSCALLBACK lpEnumCallback, LPVOID lpContext, DWORD dwFlags)
pub type Slot36EnumGroupsInGroupFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: u32,
    _a1: *const Guid,
    _a2: *mut c_void,
    _a3: *mut c_void,
    _a4: u32,
) -> u32; // EnumGroupsInGroup(THIS_ DPID idGroup, LPGUID lpguidInstance, LPDPENUMPLAYERSCALLBACK2 lpEnumCallback, LPVOID lpContext, DWORD dwFlags)
pub type Slot37GetGroupConnectionSettingsFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut c_void,
    _a3: *mut u32,
) -> u32; // GetGroupConnectionSettings(THIS_ DWORD dwFlags, DPID idGroup, LPVOID lpData, LPDWORD lpdwDataSize)
pub type Slot38InitializeConnectionFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: *mut c_void, _a1: u32) -> u32; // InitializeConnection(THIS_ LPVOID lpConnection, DWORD dwFlags)
pub type Slot39SecureOpenFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: *mut c_void,
    _a1: u32,
    _a2: *mut c_void,
    _a3: *mut c_void,
) -> u32; // SecureOpen(THIS_ LPCDPSESSIONDESC2 lpsd, DWORD dwFlags, LPCDPSECURITYDESC lpSecurity, LPCDPCREDENTIALS lpCredentials)
pub type Slot40SendChatMessageFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: u32,
    _a3: *mut c_void,
) -> u32; // SendChatMessage(THIS_ DPID idFrom, DPID idTo, DWORD dwFlags, LPDPCHAT lpChatMessage)
pub type Slot41SetGroupConnectionSettingsFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: u32, _a2: *mut c_void) -> u32; // SetGroupConnectionSettings(THIS_ DWORD dwFlags, DPID idGroup, LPDPLCONNECTION lpConnection)
pub type Slot42StartSessionFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: u32) -> u32; // StartSession(THIS_ DWORD dwFlags, DPID idGroup)
pub type Slot43GetGroupFlagsFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: *mut u32) -> u32; // GetGroupFlags(THIS_ DPID idGroup, LPDWORD lpdwFlags)
pub type Slot44GetGroupParentFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: *mut u32) -> u32; // GetGroupParent(THIS_ DPID idGroup, LPDPID lpidParent)
pub type Slot45GetPlayerAccountFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut c_void,
    _a3: *mut u32,
) -> u32; // GetPlayerAccount(THIS_ DPID idPlayer, DWORD dwFlags, LPVOID lpData, LPDWORD lpdwDataSize)
pub type Slot46GetPlayerFlagsFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: *mut u32) -> u32; // GetPlayerFlags(THIS_ DPID idPlayer, LPDWORD lpdwFlags)
pub type Slot47GetGroupOwnerFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: *mut u32) -> u32; // GetGroupOwner(THIS_ DPID , LPDPID)
pub type Slot48SetGroupOwnerFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: u32) -> u32; // SetGroupOwner(THIS_ DPID , DPID)
pub type Slot49SendExFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: u32,
    _a3: *mut c_void,
    _a4: u32,
    _a5: u32,
    _a6: u32,
    _a7: *mut c_void,
    _a8: *mut u32,
) -> u32; // SendEx(THIS_ DPID , DPID , DWORD , LPVOID , DWORD , DWORD , DWORD , LPVOID , LPDWORD)
pub type Slot50GetMessageQueueFn = unsafe extern "system" fn(
    this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: u32,
    _a3: *mut u32,
    _a4: *mut u32,
) -> u32; // GetMessageQueue(THIS_ DPID , DPID , DWORD , LPDWORD , LPDWORD)
pub type Slot51CancelMessageFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: u32) -> u32; // CancelMessage(THIS_ DWORD , DWORD)
pub type Slot52CancelPriorityFn =
    unsafe extern "system" fn(this: *mut c_void, _a0: u32, _a1: u32, _a2: u32) -> u32; // CancelPriority(THIS_ DWORD , DWORD , DWORD)

#[repr(C)]
pub struct DpVtbl4A {
    pub slot_0_query_interface: Slot0QueryInterfaceFn,
    pub slot_1_add_ref: Slot1AddRefFn,
    pub slot_2_release: Slot2ReleaseFn,
    pub slot_3_add_player_to_group: Slot3AddPlayerToGroupFn,
    pub slot_4_close: Slot4CloseFn,
    pub slot_5_create_group: Slot5CreateGroupFn,
    pub slot_6_create_player: Slot6CreatePlayerFn,
    pub slot_7_delete_player_from_group: Slot7DeletePlayerFromGroupFn,
    pub slot_8_destroy_group: Slot8DestroyGroupFn,
    pub slot_9_destroy_player: Slot9DestroyPlayerFn,
    pub slot_10_enum_group_players: Slot10EnumGroupPlayersFn,
    pub slot_11_enum_groups: Slot11EnumGroupsFn,
    pub slot_12_enum_players: Slot12EnumPlayersFn,
    pub slot_13_enum_sessions: Slot13EnumSessionsFn,
    pub slot_14_get_caps: Slot14GetCapsFn,
    pub slot_15_get_group_data: Slot15GetGroupDataFn,
    pub slot_16_get_group_name: Slot16GetGroupNameFn,
    pub slot_17_get_message_count: Slot17GetMessageCountFn,
    pub slot_18_get_player_address: Slot18GetPlayerAddressFn,
    pub slot_19_get_player_caps: Slot19GetPlayerCapsFn,
    pub slot_20_get_player_data: Slot20GetPlayerDataFn,
    pub slot_21_get_player_name: Slot21GetPlayerNameFn,
    pub slot_22_get_session_desc: Slot22GetSessionDescFn,
    pub slot_23_initialize: Slot23InitializeFn,
    pub slot_24_open: Slot24OpenFn,
    pub slot_25_receive: Slot25ReceiveFn,
    pub slot_26_send: Slot26SendFn,
    pub slot_27_set_group_data: Slot27SetGroupDataFn,
    pub slot_28_set_group_name: Slot28SetGroupNameFn,
    pub slot_29_set_player_data: Slot29SetPlayerDataFn,
    pub slot_30_set_player_name: Slot30SetPlayerNameFn,
    pub slot_31_set_session_desc: Slot31SetSessionDescFn,
    pub slot_32_add_group_to_group: Slot32AddGroupToGroupFn,
    pub slot_33_create_group_in_group: Slot33CreateGroupInGroupFn,
    pub slot_34_delete_group_from_group: Slot34DeleteGroupFromGroupFn,
    pub slot_35_enum_connections: Slot35EnumConnectionsFn,
    pub slot_36_enum_groups_in_group: Slot36EnumGroupsInGroupFn,
    pub slot_37_get_group_connection_settings: Slot37GetGroupConnectionSettingsFn,
    pub slot_38_initialize_connection: Slot38InitializeConnectionFn,
    pub slot_39_secure_open: Slot39SecureOpenFn,
    pub slot_40_send_chat_message: Slot40SendChatMessageFn,
    pub slot_41_set_group_connection_settings: Slot41SetGroupConnectionSettingsFn,
    pub slot_42_start_session: Slot42StartSessionFn,
    pub slot_43_get_group_flags: Slot43GetGroupFlagsFn,
    pub slot_44_get_group_parent: Slot44GetGroupParentFn,
    pub slot_45_get_player_account: Slot45GetPlayerAccountFn,
    pub slot_46_get_player_flags: Slot46GetPlayerFlagsFn,
    pub slot_47_get_group_owner: Slot47GetGroupOwnerFn,
    pub slot_48_set_group_owner: Slot48SetGroupOwnerFn,
    pub slot_49_send_ex: Slot49SendExFn,
    pub slot_50_get_message_queue: Slot50GetMessageQueueFn,
    pub slot_51_cancel_message: Slot51CancelMessageFn,
    pub slot_52_cancel_priority: Slot52CancelPriorityFn,
}

pub mod stubs {
    use super::*;
    use dplay_types::hresults::DPERR_UNSUPPORTED;

    pub unsafe extern "system" fn stub_0_query_interface(
        _this: *mut c_void,
        _a0: *const Guid,
        _a1: *mut *mut c_void,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 0 QueryInterface
    pub unsafe extern "system" fn stub_1_add_ref(_this: *mut c_void) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 1 AddRef
    pub unsafe extern "system" fn stub_2_release(_this: *mut c_void) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 2 Release
    pub unsafe extern "system" fn stub_3_add_player_to_group(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 3 AddPlayerToGroup
    pub unsafe extern "system" fn stub_4_close(_this: *mut c_void) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 4 Close
    pub unsafe extern "system" fn stub_5_create_group(
        _this: *mut c_void,
        _a0: *mut u32,
        _a1: *mut DpName,
        _a2: *mut c_void,
        _a3: u32,
        _a4: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 5 CreateGroup
    pub unsafe extern "system" fn stub_6_create_player(
        _this: *mut c_void,
        _a0: *mut u32,
        _a1: *mut DpName,
        _a2: *mut c_void,
        _a3: *mut c_void,
        _a4: u32,
        _a5: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 6 CreatePlayer
    pub unsafe extern "system" fn stub_7_delete_player_from_group(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 7 DeletePlayerFromGroup
    pub unsafe extern "system" fn stub_8_destroy_group(_this: *mut c_void, _a0: u32) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 8 DestroyGroup
    pub unsafe extern "system" fn stub_9_destroy_player(_this: *mut c_void, _a0: u32) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 9 DestroyPlayer
    pub unsafe extern "system" fn stub_10_enum_group_players(
        _this: *mut c_void,
        _a0: u32,
        _a1: *const Guid,
        _a2: *mut c_void,
        _a3: *mut c_void,
        _a4: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 10 EnumGroupPlayers
    pub unsafe extern "system" fn stub_11_enum_groups(
        _this: *mut c_void,
        _a0: *const Guid,
        _a1: *mut c_void,
        _a2: *mut c_void,
        _a3: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 11 EnumGroups
    pub unsafe extern "system" fn stub_12_enum_players(
        _this: *mut c_void,
        _a0: *const Guid,
        _a1: *mut c_void,
        _a2: *mut c_void,
        _a3: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 12 EnumPlayers
    pub unsafe extern "system" fn stub_13_enum_sessions(
        _this: *mut c_void,
        _a0: *mut c_void,
        _a1: u32,
        _a2: *mut c_void,
        _a3: *mut c_void,
        _a4: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 13 EnumSessions
    pub unsafe extern "system" fn stub_14_get_caps(
        _this: *mut c_void,
        _a0: *mut DpCaps,
        _a1: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 14 GetCaps
    pub unsafe extern "system" fn stub_15_get_group_data(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut c_void,
        _a2: *mut u32,
        _a3: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 15 GetGroupData
    pub unsafe extern "system" fn stub_16_get_group_name(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut c_void,
        _a2: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 16 GetGroupName
    pub unsafe extern "system" fn stub_17_get_message_count(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 17 GetMessageCount
    pub unsafe extern "system" fn stub_18_get_player_address(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut c_void,
        _a2: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 18 GetPlayerAddress
    pub unsafe extern "system" fn stub_19_get_player_caps(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut DpCaps,
        _a2: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 19 GetPlayerCaps
    pub unsafe extern "system" fn stub_20_get_player_data(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut c_void,
        _a2: *mut u32,
        _a3: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 20 GetPlayerData
    pub unsafe extern "system" fn stub_21_get_player_name(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut c_void,
        _a2: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 21 GetPlayerName
    pub unsafe extern "system" fn stub_22_get_session_desc(
        _this: *mut c_void,
        _a0: *mut c_void,
        _a1: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 22 GetSessionDesc
    pub unsafe extern "system" fn stub_23_initialize(_this: *mut c_void, _a0: *const Guid) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 23 Initialize
    pub unsafe extern "system" fn stub_24_open(
        _this: *mut c_void,
        _a0: *mut c_void,
        _a1: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 24 Open
    pub unsafe extern "system" fn stub_25_receive(
        _this: *mut c_void,
        _a0: *mut u32,
        _a1: *mut u32,
        _a2: u32,
        _a3: *mut c_void,
        _a4: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 25 Receive
    pub unsafe extern "system" fn stub_26_send(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
        _a2: u32,
        _a3: *mut c_void,
        _a4: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 26 Send
    pub unsafe extern "system" fn stub_27_set_group_data(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut c_void,
        _a2: u32,
        _a3: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 27 SetGroupData
    pub unsafe extern "system" fn stub_28_set_group_name(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut DpName,
        _a2: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 28 SetGroupName
    pub unsafe extern "system" fn stub_29_set_player_data(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut c_void,
        _a2: u32,
        _a3: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 29 SetPlayerData
    pub unsafe extern "system" fn stub_30_set_player_name(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut DpName,
        _a2: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 30 SetPlayerName
    pub unsafe extern "system" fn stub_31_set_session_desc(
        _this: *mut c_void,
        _a0: *mut c_void,
        _a1: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 31 SetSessionDesc
    pub unsafe extern "system" fn stub_32_add_group_to_group(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 32 AddGroupToGroup
    pub unsafe extern "system" fn stub_33_create_group_in_group(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut u32,
        _a2: *mut DpName,
        _a3: *mut c_void,
        _a4: u32,
        _a5: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 33 CreateGroupInGroup
    pub unsafe extern "system" fn stub_34_delete_group_from_group(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 34 DeleteGroupFromGroup
    pub unsafe extern "system" fn stub_35_enum_connections(
        _this: *mut c_void,
        _a0: *const Guid,
        _a1: *mut c_void,
        _a2: *mut c_void,
        _a3: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 35 EnumConnections
    pub unsafe extern "system" fn stub_36_enum_groups_in_group(
        _this: *mut c_void,
        _a0: u32,
        _a1: *const Guid,
        _a2: *mut c_void,
        _a3: *mut c_void,
        _a4: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 36 EnumGroupsInGroup
    pub unsafe extern "system" fn stub_37_get_group_connection_settings(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
        _a2: *mut c_void,
        _a3: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 37 GetGroupConnectionSettings
    pub unsafe extern "system" fn stub_38_initialize_connection(
        _this: *mut c_void,
        _a0: *mut c_void,
        _a1: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 38 InitializeConnection
    pub unsafe extern "system" fn stub_39_secure_open(
        _this: *mut c_void,
        _a0: *mut c_void,
        _a1: u32,
        _a2: *mut c_void,
        _a3: *mut c_void,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 39 SecureOpen
    pub unsafe extern "system" fn stub_40_send_chat_message(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
        _a2: u32,
        _a3: *mut c_void,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 40 SendChatMessage
    pub unsafe extern "system" fn stub_41_set_group_connection_settings(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
        _a2: *mut c_void,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 41 SetGroupConnectionSettings
    pub unsafe extern "system" fn stub_42_start_session(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 42 StartSession
    pub unsafe extern "system" fn stub_43_get_group_flags(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 43 GetGroupFlags
    pub unsafe extern "system" fn stub_44_get_group_parent(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 44 GetGroupParent
    pub unsafe extern "system" fn stub_45_get_player_account(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
        _a2: *mut c_void,
        _a3: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 45 GetPlayerAccount
    pub unsafe extern "system" fn stub_46_get_player_flags(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 46 GetPlayerFlags
    pub unsafe extern "system" fn stub_47_get_group_owner(
        _this: *mut c_void,
        _a0: u32,
        _a1: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 47 GetGroupOwner
    pub unsafe extern "system" fn stub_48_set_group_owner(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 48 SetGroupOwner
    pub unsafe extern "system" fn stub_49_send_ex(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
        _a2: u32,
        _a3: *mut c_void,
        _a4: u32,
        _a5: u32,
        _a6: u32,
        _a7: *mut c_void,
        _a8: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 49 SendEx
    pub unsafe extern "system" fn stub_50_get_message_queue(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
        _a2: u32,
        _a3: *mut u32,
        _a4: *mut u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 50 GetMessageQueue
    pub unsafe extern "system" fn stub_51_cancel_message(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 51 CancelMessage
    pub unsafe extern "system" fn stub_52_cancel_priority(
        _this: *mut c_void,
        _a0: u32,
        _a1: u32,
        _a2: u32,
    ) -> u32 {
        DPERR_UNSUPPORTED.0
    } // slot 52 CancelPriority
}
