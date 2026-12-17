use photon_schema::FightRecording;

use crate::{ReplayError, ReplayFormat};

pub fn parse_mcpr(_bytes: &[u8]) -> Result<FightRecording, ReplayError> {
    Err(ReplayError::ParserNotImplemented {
        format: ReplayFormat::Mcpr,
        target_phase: "Phase 2",
    })
}
