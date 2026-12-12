// @generated from evidence/interfaces/vtable-catalogue.json (native dplayx.dll slot map) — regenerate, do not hand-edit.

pub const SLOT_COUNT: usize = 53;
pub const SLOT_0_QUERY_INTERFACE: u32 = 0; // QueryInterface offset 0x00 ret 0x0C
pub const SLOT_1_ADD_REF: u32 = 1; // AddRef offset 0x04 ret 0x04
pub const SLOT_2_RELEASE: u32 = 2; // Release offset 0x08 ret 0x04
pub const SLOT_3_ADD_PLAYER_TO_GROUP: u32 = 3; // AddPlayerToGroup offset 0x0C ret 0x0C
pub const SLOT_4_CLOSE: u32 = 4; // Close offset 0x10 ret 0x04
pub const SLOT_5_CREATE_GROUP: u32 = 5; // CreateGroup offset 0x14 ret 0x18
pub const SLOT_6_CREATE_PLAYER: u32 = 6; // CreatePlayer offset 0x18 ret 0x1C
pub const SLOT_7_DELETE_PLAYER_FROM_GROUP: u32 = 7; // DeletePlayerFromGroup offset 0x1C ret 0x0C
pub const SLOT_8_DESTROY_GROUP: u32 = 8; // DestroyGroup offset 0x20 ret 0x08
pub const SLOT_9_DESTROY_PLAYER: u32 = 9; // DestroyPlayer offset 0x24 ret 0x08
pub const SLOT_10_ENUM_GROUP_PLAYERS: u32 = 10; // EnumGroupPlayers offset 0x28 ret 0x18
pub const SLOT_11_ENUM_GROUPS: u32 = 11; // EnumGroups offset 0x2C ret 0x14
pub const SLOT_12_ENUM_PLAYERS: u32 = 12; // EnumPlayers offset 0x30 ret 0x14
pub const SLOT_13_ENUM_SESSIONS: u32 = 13; // EnumSessions offset 0x34 ret 0x18
pub const SLOT_14_GET_CAPS: u32 = 14; // GetCaps offset 0x38 ret 0x0C
pub const SLOT_15_GET_GROUP_DATA: u32 = 15; // GetGroupData offset 0x3C ret 0x14
pub const SLOT_16_GET_GROUP_NAME: u32 = 16; // GetGroupName offset 0x40 ret 0x10
pub const SLOT_17_GET_MESSAGE_COUNT: u32 = 17; // GetMessageCount offset 0x44 ret 0x0C
pub const SLOT_18_GET_PLAYER_ADDRESS: u32 = 18; // GetPlayerAddress offset 0x48 ret 0x10
pub const SLOT_19_GET_PLAYER_CAPS: u32 = 19; // GetPlayerCaps offset 0x4C ret 0x10
pub const SLOT_20_GET_PLAYER_DATA: u32 = 20; // GetPlayerData offset 0x50 ret 0x14
pub const SLOT_21_GET_PLAYER_NAME: u32 = 21; // GetPlayerName offset 0x54 ret 0x10
pub const SLOT_22_GET_SESSION_DESC: u32 = 22; // GetSessionDesc offset 0x58 ret 0x0C
pub const SLOT_23_INITIALIZE: u32 = 23; // Initialize offset 0x5C ret 0x08
pub const SLOT_24_OPEN: u32 = 24; // Open offset 0x60 ret 0x0C
pub const SLOT_25_RECEIVE: u32 = 25; // Receive offset 0x64 ret 0x18
pub const SLOT_26_SEND: u32 = 26; // Send offset 0x68 ret 0x18
pub const SLOT_27_SET_GROUP_DATA: u32 = 27; // SetGroupData offset 0x6C ret 0x14
pub const SLOT_28_SET_GROUP_NAME: u32 = 28; // SetGroupName offset 0x70 ret 0x10
pub const SLOT_29_SET_PLAYER_DATA: u32 = 29; // SetPlayerData offset 0x74 ret 0x14
pub const SLOT_30_SET_PLAYER_NAME: u32 = 30; // SetPlayerName offset 0x78 ret 0x10
pub const SLOT_31_SET_SESSION_DESC: u32 = 31; // SetSessionDesc offset 0x7C ret 0x0C
pub const SLOT_32_ADD_GROUP_TO_GROUP: u32 = 32; // AddGroupToGroup offset 0x80 ret 0x0C
pub const SLOT_33_CREATE_GROUP_IN_GROUP: u32 = 33; // CreateGroupInGroup offset 0x84 ret 0x1C
pub const SLOT_34_DELETE_GROUP_FROM_GROUP: u32 = 34; // DeleteGroupFromGroup offset 0x88 ret 0x0C
pub const SLOT_35_ENUM_CONNECTIONS: u32 = 35; // EnumConnections offset 0x8C ret 0x14
pub const SLOT_36_ENUM_GROUPS_IN_GROUP: u32 = 36; // EnumGroupsInGroup offset 0x90 ret 0x18
pub const SLOT_37_GET_GROUP_CONNECTION_SETTINGS: u32 = 37; // GetGroupConnectionSettings offset 0x94 ret 0x14
pub const SLOT_38_INITIALIZE_CONNECTION: u32 = 38; // InitializeConnection offset 0x98 ret 0x0C
pub const SLOT_39_SECURE_OPEN: u32 = 39; // SecureOpen offset 0x9C ret 0x14
pub const SLOT_40_SEND_CHAT_MESSAGE: u32 = 40; // SendChatMessage offset 0xA0 ret 0x14
pub const SLOT_41_SET_GROUP_CONNECTION_SETTINGS: u32 = 41; // SetGroupConnectionSettings offset 0xA4 ret 0x10
pub const SLOT_42_START_SESSION: u32 = 42; // StartSession offset 0xA8 ret 0x0C
pub const SLOT_43_GET_GROUP_FLAGS: u32 = 43; // GetGroupFlags offset 0xAC ret 0x0C
pub const SLOT_44_GET_GROUP_PARENT: u32 = 44; // GetGroupParent offset 0xB0 ret 0x0C
pub const SLOT_45_GET_PLAYER_ACCOUNT: u32 = 45; // GetPlayerAccount offset 0xB4 ret 0x14
pub const SLOT_46_GET_PLAYER_FLAGS: u32 = 46; // GetPlayerFlags offset 0xB8 ret 0x0C
pub const SLOT_47_GET_GROUP_OWNER: u32 = 47; // GetGroupOwner offset 0xBC ret 0x0C
pub const SLOT_48_SET_GROUP_OWNER: u32 = 48; // SetGroupOwner offset 0xC0 ret 0x0C
pub const SLOT_49_SEND_EX: u32 = 49; // SendEx offset 0xC4 ret 0x28
pub const SLOT_50_GET_MESSAGE_QUEUE: u32 = 50; // GetMessageQueue offset 0xC8 ret 0x18
pub const SLOT_51_CANCEL_MESSAGE: u32 = 51; // CancelMessage offset 0xCC ret 0x0C
pub const SLOT_52_CANCEL_PRIORITY: u32 = 52; // CancelPriority offset 0xD0 ret 0x10

pub const METHOD_NAMES: [&str; 53] = [
    "QueryInterface",
    "AddRef",
    "Release",
    "AddPlayerToGroup",
    "Close",
    "CreateGroup",
    "CreatePlayer",
    "DeletePlayerFromGroup",
    "DestroyGroup",
    "DestroyPlayer",
    "EnumGroupPlayers",
    "EnumGroups",
    "EnumPlayers",
    "EnumSessions",
    "GetCaps",
    "GetGroupData",
    "GetGroupName",
    "GetMessageCount",
    "GetPlayerAddress",
    "GetPlayerCaps",
    "GetPlayerData",
    "GetPlayerName",
    "GetSessionDesc",
    "Initialize",
    "Open",
    "Receive",
    "Send",
    "SetGroupData",
    "SetGroupName",
    "SetPlayerData",
    "SetPlayerName",
    "SetSessionDesc",
    "AddGroupToGroup",
    "CreateGroupInGroup",
    "DeleteGroupFromGroup",
    "EnumConnections",
    "EnumGroupsInGroup",
    "GetGroupConnectionSettings",
    "InitializeConnection",
    "SecureOpen",
    "SendChatMessage",
    "SetGroupConnectionSettings",
    "StartSession",
    "GetGroupFlags",
    "GetGroupParent",
    "GetPlayerAccount",
    "GetPlayerFlags",
    "GetGroupOwner",
    "SetGroupOwner",
    "SendEx",
    "GetMessageQueue",
    "CancelMessage",
    "CancelPriority",
];
