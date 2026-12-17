use photon_schema::{AnalysisResult, FightRecording, GameMode};

use crate::{build_baseline_analysis, AnalysisError};

pub trait ModeAnalyzer {
    fn mode(&self) -> GameMode;
    fn analyze(&self, fight: &FightRecording) -> Result<AnalysisResult, AnalysisError>;
}

pub struct DiaSmpAnalyzer;

impl ModeAnalyzer for DiaSmpAnalyzer {
    fn mode(&self) -> GameMode {
        GameMode::Diasmp
    }

    fn analyze(&self, fight: &FightRecording) -> Result<AnalysisResult, AnalysisError> {
        Ok(build_baseline_analysis(fight))
    }
}

pub struct GenericCombatAnalyzer;

impl ModeAnalyzer for GenericCombatAnalyzer {
    fn mode(&self) -> GameMode {
        GameMode::GenericCombat
    }

    fn analyze(&self, fight: &FightRecording) -> Result<AnalysisResult, AnalysisError> {
        Ok(build_baseline_analysis(fight))
    }
}

pub struct ComingSoonAnalyzer {
    mode: GameMode,
}

impl ModeAnalyzer for ComingSoonAnalyzer {
    fn mode(&self) -> GameMode {
        self.mode
    }

    fn analyze(&self, _fight: &FightRecording) -> Result<AnalysisResult, AnalysisError> {
        Err(AnalysisError::ModeComingSoon(self.mode))
    }
}

pub fn select_analyzer(mode: GameMode) -> Box<dyn ModeAnalyzer> {
    match mode {
        GameMode::Diasmp => Box::new(DiaSmpAnalyzer),
        GameMode::GenericCombat => Box::new(GenericCombatAnalyzer),
        other => Box::new(ComingSoonAnalyzer { mode: other }),
    }
}
