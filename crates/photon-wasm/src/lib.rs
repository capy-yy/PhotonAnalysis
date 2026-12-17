use photon_schema::{mode_capabilities, FightRecording, GameMode, SCHEMA_VERSION};
use wasm_bindgen::prelude::*;

pub fn mode_capabilities_json_inner(mode: &str) -> Result<String, String> {
    let parsed: GameMode = serde_json::from_str(&format!("\"{mode}\""))
        .map_err(|e| format!("unknown mode `{mode}`: {e}"))?;
    let caps = mode_capabilities(parsed);
    serde_json::to_string(&caps).map_err(|e| e.to_string())
}

pub fn analyze_fight_json_inner(fight_json: &str) -> Result<String, String> {
    let fight: FightRecording =
        serde_json::from_str(fight_json).map_err(|e| format!("invalid fight JSON: {e}"))?;
    let analysis =
        photon_core::analyze_fight(&fight).map_err(|e| format!("analysis failed: {e}"))?;
    serde_json::to_string(&analysis).map_err(|e| e.to_string())
}

pub fn parse_and_analyze_replay_inner(filename: &str, bytes: &[u8]) -> Result<String, String> {
    let format = photon_replay::detect_format(filename)
        .ok_or_else(|| format!("unsupported replay file extension: {filename}"))?;
    let fight = photon_replay::parse_replay(format, bytes).map_err(|e| e.to_string())?;
    let analysis = photon_core::analyze_fight(&fight).map_err(|e| e.to_string())?;
    serde_json::to_string(&analysis).map_err(|e| e.to_string())
}

#[wasm_bindgen]
pub fn schema_version() -> String {
    SCHEMA_VERSION.to_string()
}

#[wasm_bindgen]
pub fn mode_capabilities_json(mode: &str) -> Result<String, JsValue> {
    mode_capabilities_json_inner(mode).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn analyze_fight_json(fight_json: &str) -> Result<String, JsValue> {
    analyze_fight_json_inner(fight_json).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn parse_and_analyze_replay(filename: &str, bytes: &[u8]) -> Result<String, JsValue> {
    parse_and_analyze_replay_inner(filename, bytes).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_DIASMP_FIGHT: &str =
        include_str!("../../../fixtures/sample-diasmp-001.fight.json");

    #[test]
    fn wasm_inner_functions_analyze_golden_fixture() {
        let caps = mode_capabilities_json_inner("diasmp").expect("capabilities");
        assert!(caps.contains("FULL"));

        let out = analyze_fight_json_inner(SAMPLE_DIASMP_FIGHT).expect("analysis JSON");
        assert!(out.contains("sample-diasmp-001"));
        assert!(out.contains("DIASMP_LATE_XP_REPAIR"));
    }
}
