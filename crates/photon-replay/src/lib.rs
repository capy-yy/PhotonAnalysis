pub mod flashback;
pub mod mcpr;
pub mod protocol;

use photon_schema::FightRecording;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayFormat {
    Mcpr,
    Flashback,
    NativeFightJson,
}

#[derive(Debug, Error)]
pub enum ReplayError {
    #[error("replay parser for `{format:?}` is scheduled for {target_phase}")]
    ParserNotImplemented {
        format: ReplayFormat,
        target_phase: &'static str,
    },
    #[error("failed to parse canonical fight JSON: {0}")]
    InvalidFightJson(#[from] serde_json::Error),
}

pub fn detect_format(filename: &str) -> Option<ReplayFormat> {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".mcpr") {
        Some(ReplayFormat::Mcpr)
    } else if lower.ends_with(".flashback") || lower.ends_with(".fb") {
        Some(ReplayFormat::Flashback)
    } else if lower.ends_with(".fight.json") || lower.ends_with(".json") {
        Some(ReplayFormat::NativeFightJson)
    } else {
        None
    }
}

pub fn parse_replay(format: ReplayFormat, bytes: &[u8]) -> Result<FightRecording, ReplayError> {
    match format {
        ReplayFormat::NativeFightJson => Ok(serde_json::from_slice(bytes)?),
        ReplayFormat::Mcpr => mcpr::parse_mcpr(bytes),
        ReplayFormat::Flashback => flashback::parse_flashback(bytes),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_DIASMP_FIGHT: &[u8] =
        include_bytes!("../../../fixtures/sample-diasmp-001.fight.json");

    #[test]
    fn format_detection_covers_supported_extensions() {
        assert_eq!(detect_format("duel.mcpr"), Some(ReplayFormat::Mcpr));
        assert_eq!(
            detect_format("capture.flashback"),
            Some(ReplayFormat::Flashback)
        );
        assert_eq!(
            detect_format("sample-diasmp-001.fight.json"),
            Some(ReplayFormat::NativeFightJson)
        );
        assert_eq!(detect_format("unknown.bin"), None);
    }

    #[test]
    fn parses_native_fight_json_and_gates_binary_parsers() {
        let fight = parse_replay(ReplayFormat::NativeFightJson, SAMPLE_DIASMP_FIGHT)
            .expect("native fight JSON should parse");
        assert_eq!(fight.fight_id, "sample-diasmp-001");

        let mcpr_err = parse_replay(ReplayFormat::Mcpr, b"").expect_err("mcpr is Phase 2");
        assert!(matches!(
            mcpr_err,
            ReplayError::ParserNotImplemented {
                format: ReplayFormat::Mcpr,
                ..
            }
        ));
    }
}
