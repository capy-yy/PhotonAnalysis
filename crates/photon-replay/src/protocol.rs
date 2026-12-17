#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolSupportStatus {
    PrimaryTarget,
    PortTarget,
    PlannedPhase7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtocolSpec {
    pub minecraft_version: &'static str,
    pub protocol_version: Option<u32>,
    pub support: ProtocolSupportStatus,
}

pub const SUPPORTED_PROTOCOLS: &[ProtocolSpec] = &[
    ProtocolSpec {
        minecraft_version: "26.2",
        protocol_version: Some(776),
        support: ProtocolSupportStatus::PrimaryTarget,
    },
    ProtocolSpec {
        minecraft_version: "1.21.1",
        protocol_version: Some(767),
        support: ProtocolSupportStatus::PortTarget,
    },
    ProtocolSpec {
        minecraft_version: "1.21.10",
        protocol_version: Some(773),
        support: ProtocolSupportStatus::PlannedPhase7,
    },
    ProtocolSpec {
        minecraft_version: "1.21.11",
        protocol_version: Some(774),
        support: ProtocolSupportStatus::PlannedPhase7,
    },
    ProtocolSpec {
        minecraft_version: "26.1",
        protocol_version: Some(775),
        support: ProtocolSupportStatus::PlannedPhase7,
    },
    ProtocolSpec {
        minecraft_version: "26.3",
        protocol_version: None,
        support: ProtocolSupportStatus::PlannedPhase7,
    },
];
