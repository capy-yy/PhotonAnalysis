use photon_schema::FightRecording;

use crate::{ReplayError, ReplayFormat};

pub fn parse_flashback(_bytes: &[u8]) -> Result<FightRecording, ReplayError> {
    Err(ReplayError::ParserNotImplemented {
        format: ReplayFormat::Flashback,
        target_phase: "Phase 2",
    })
}
