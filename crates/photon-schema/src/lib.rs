use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: &str = "1.0.0";

/// Epistemic telemetry wrapper enforcing "Measured, Not Imagined".
/// Missing or client-blind fields MUST NOT be coerced to zero.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Epistemic<T> {
    Measured {
        value: T,
    },
    Estimated {
        value: T,
        confidence: f64,
        basis: String,
    },
    Unavailable {
        reason: String,
    },
}

impl<T> Epistemic<T> {
    pub fn measured(value: T) -> Self {
        Self::Measured { value }
    }

    pub fn estimated(value: T, confidence: f64, basis: impl Into<String>) -> Self {
        Self::Estimated {
            value,
            confidence,
            basis: basis.into(),
        }
    }

    pub fn unavailable(reason: impl Into<String>) -> Self {
        Self::Unavailable {
            reason: reason.into(),
        }
    }

    pub fn is_measured(&self) -> bool {
        matches!(self, Self::Measured { .. })
    }

    pub fn is_estimated(&self) -> bool {
        matches!(self, Self::Estimated { .. })
    }

    pub fn is_unavailable(&self) -> bool {
        matches!(self, Self::Unavailable { .. })
    }

    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Measured { value } | Self::Estimated { value, .. } => Some(value),
            Self::Unavailable { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum ScalarValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum GameMode {
    Diasmp,
    GenericCombat,
    SpearMace,
    Nethpot,
    Sword,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecordingSource {
    ModCapture,
    ReplayModMcpr,
    Flashback,
    SyntheticFixture,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModLoader {
    Fabric,
    Neoforge,
    Vanilla,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
pub enum TierBracket {
    HT1,
    LT1,
    HT2,
    LT2,
    HT3,
    LT3,
    HT4,
    LT4,
    HT5,
    LT5,
    UNRANKED,
    UNAVAILABLE,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ParticipantRole {
    Subject,
    Opponent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OutcomeReason {
    Kill,
    Disconnect,
    PearlEscape,
    Timeout,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Position3D {
    pub dx: f64,
    pub dy: f64,
    pub dz: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AttackSoundCue {
    Crit,
    Strong,
    Weak,
    Knockback,
    NoDamage,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rotation2D {
    pub yaw: f64,
    pub pitch: f64,
    pub head_yaw: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PoseFlags {
    pub sprinting: bool,
    pub crouching: bool,
    pub swimming: bool,
    pub using_item: bool,
    pub swinging_arm: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlaybackCue {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_sound_cue: Option<Epistemic<AttackSoundCue>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crit_particle: Option<Epistemic<bool>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_item_id: Option<Epistemic<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offhand_item_id: Option<Epistemic<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pose_flags: Option<Epistemic<PoseFlags>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<Epistemic<Rotation2D>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParticipantKeyframe {
    pub participant_id: String,
    pub pos: Epistemic<Position3D>,
    pub rotation: Epistemic<Rotation2D>,
    pub held_item_id: Epistemic<String>,
    pub offhand_item_id: Epistemic<String>,
    pub pose_flags: Epistemic<PoseFlags>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlaybackKeyframe {
    pub t_ms: u64,
    pub participants: Vec<ParticipantKeyframe>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FightMetadata {
    pub mode: GameMode,
    pub source: RecordingSource,
    pub minecraft_version: String,
    pub protocol_version: u32,
    pub loader: ModLoader,
    pub duration_ms: u64,
    pub deidentified: bool,
    pub origin_rebased: bool,
    #[serde(default)]
    pub recorded_month_utc: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParticipantState {
    pub hp: Epistemic<f64>,
    pub absorption: Epistemic<f64>,
    pub helmet_durability_pct: Epistemic<f64>,
    pub chestplate_durability_pct: Epistemic<f64>,
    pub leggings_durability_pct: Epistemic<f64>,
    pub boots_durability_pct: Epistemic<f64>,
    pub gapples: Epistemic<i64>,
    pub xp_bottles: Epistemic<i64>,
    pub pearls: Epistemic<i64>,
    pub cobwebs: Epistemic<i64>,
    pub totems: Epistemic<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Participant {
    pub id: String,
    pub role: ParticipantRole,
    pub tier_bracket: TierBracket,
    pub initial_state: ParticipantState,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FightOutcome {
    pub winner_id: Option<String>,
    pub reason: OutcomeReason,
    pub end_t_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EventType {
    Attack,
    HitConfirmed,
    Knockback,
    DamageTaken,
    SprintReset,
    CritHit,
    ShieldRaise,
    ShieldDisable,
    Reposition,
    GappleEatStart,
    GappleEatComplete,
    GappleCancel,
    XpBottleThrow,
    ArmorDurabilitySnapshot,
    ArmorLowWarning,
    ArmorBreak,
    PearlThrow,
    PearlLand,
    PearlCooldown,
    CobwebPlace,
    CobwebTrapped,
    CobwebEscape,
    TotemPop,
    ReTotemDelay,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CombatEvent {
    pub seq: u64,
    pub t_ms: u64,
    pub actor_id: String,
    #[serde(default)]
    pub target_id: Option<String>,
    #[serde(default)]
    pub pos: Option<Epistemic<Position3D>>,
    #[serde(rename = "type")]
    pub event_type: EventType,
    pub details: serde_json::Map<String, serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playback_cue: Option<PlaybackCue>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParticipantSnapshot {
    pub participant_id: String,
    pub hp: Epistemic<f64>,
    pub absorption: Epistemic<f64>,
    pub helmet_durability_pct: Epistemic<f64>,
    pub chestplate_durability_pct: Epistemic<f64>,
    pub leggings_durability_pct: Epistemic<f64>,
    pub boots_durability_pct: Epistemic<f64>,
    pub gapples: Epistemic<i64>,
    pub xp_bottles: Epistemic<i64>,
    pub pearls: Epistemic<i64>,
    pub cobwebs: Epistemic<i64>,
    pub totems: Epistemic<i64>,
    pub in_cobweb: Epistemic<bool>,
    pub distance_to_opponent_blocks: Epistemic<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StateSnapshot {
    pub t_ms: u64,
    pub participants: Vec<ParticipantSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FightRecording {
    pub schema_version: String,
    pub fight_id: String,
    pub metadata: FightMetadata,
    pub participants: Vec<Participant>,
    pub outcome: FightOutcome,
    pub events: Vec<CombatEvent>,
    pub snapshots: Vec<StateSnapshot>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub playback_keyframes: Vec<PlaybackKeyframe>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CapabilityLevel {
    Full,
    CoreOnly,
    ComingSoon,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModeCapabilities {
    pub fight_review: CapabilityLevel,
    pub eval_bar: CapabilityLevel,
    pub diasmp_resources: CapabilityLevel,
    pub coaching_cards: CapabilityLevel,
    pub tier_tagging: CapabilityLevel,
}

pub fn mode_capabilities(mode: GameMode) -> ModeCapabilities {
    match mode {
        GameMode::Diasmp => ModeCapabilities {
            fight_review: CapabilityLevel::Full,
            eval_bar: CapabilityLevel::Full,
            diasmp_resources: CapabilityLevel::Full,
            coaching_cards: CapabilityLevel::Full,
            tier_tagging: CapabilityLevel::Full,
        },
        GameMode::GenericCombat => ModeCapabilities {
            fight_review: CapabilityLevel::CoreOnly,
            eval_bar: CapabilityLevel::CoreOnly,
            diasmp_resources: CapabilityLevel::ComingSoon,
            coaching_cards: CapabilityLevel::CoreOnly,
            tier_tagging: CapabilityLevel::Full,
        },
        GameMode::SpearMace | GameMode::Nethpot | GameMode::Sword => ModeCapabilities {
            fight_review: CapabilityLevel::ComingSoon,
            eval_bar: CapabilityLevel::ComingSoon,
            diasmp_resources: CapabilityLevel::ComingSoon,
            coaching_cards: CapabilityLevel::ComingSoon,
            tier_tagging: CapabilityLevel::Full,
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GradeCounts {
    pub brilliant: u32,
    pub great: u32,
    pub best: u32,
    pub good: u32,
    pub won_back: u32,
    pub inaccuracy: u32,
    pub mistake: u32,
    pub blunder: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DataCompleteness {
    pub measured_fields: u32,
    pub estimated_fields: u32,
    pub unavailable_fields: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnalysisSummary {
    pub subject_id: String,
    pub accuracy_score: Epistemic<f64>,
    pub grade_counts: GradeCounts,
    pub peak_win_prob: f64,
    pub min_win_prob: f64,
    pub final_win_prob: f64,
    pub turning_point_count: u32,
    pub data_completeness: DataCompleteness,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvalComponents {
    pub hp_absorption: f64,
    pub armor_durability: f64,
    pub diasmp_resources: f64,
    pub positioning_momentum: f64,
    pub cobweb_control: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvalPoint {
    pub t_ms: u64,
    pub win_probability: f64,
    pub eval_cp_equiv: f64,
    pub delta_from_prev: f64,
    pub confidence: f64,
    pub components: EvalComponents,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MoveGrade {
    Brilliant,
    Great,
    Best,
    Good,
    WonBack,
    Inaccuracy,
    Mistake,
    Blunder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecoveryClassification {
    RecoveredTrade,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WonBackRecovery {
    pub is_won_back: bool,
    pub immediate_window_ms: u64,
    pub recovery_window_ms: u64,
    pub immediate_delta: f64,
    pub recovery_delta: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovered_at_t_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classification_tag: Option<RecoveryClassification>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GradedExchange {
    pub id: String,
    pub t_ms: u64,
    pub end_t_ms: u64,
    pub actor_id: String,
    pub grade: MoveGrade,
    pub win_prob_before: f64,
    pub win_prob_after: f64,
    pub win_prob_delta: f64,
    pub event_seqs: Vec<u64>,
    pub category: String,
    pub headline: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub won_back: Option<WonBackRecovery>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TurningPoint {
    pub id: String,
    pub peak_impact_t_ms: u64,
    pub rewind_t_ms: u64,
    pub rewind_delta_ms: u64,
    pub win_prob_swing: f64,
    pub cause_category: String,
    pub summary: String,
    pub linked_event_seqs: Vec<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CardSeverity {
    Critical,
    Major,
    Minor,
    Positive,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvidenceItem {
    pub t_ms: u64,
    pub label: String,
    pub value: Epistemic<ScalarValue>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CoachingCard {
    pub id: String,
    pub rule_id: String,
    pub severity: CardSeverity,
    pub category: String,
    pub title: String,
    pub timestamps_ms: Vec<u64>,
    pub evidence: Vec<EvidenceItem>,
    pub pattern: String,
    pub finding: String,
    pub correction: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ResourcePoint {
    pub t_ms: u64,
    pub participant_id: String,
    pub hp: Epistemic<f64>,
    pub absorption: Epistemic<f64>,
    pub min_armor_durability_pct: Epistemic<f64>,
    pub gapples: Epistemic<i64>,
    pub xp_bottles: Epistemic<i64>,
    pub pearls: Epistemic<i64>,
    pub cobwebs: Epistemic<i64>,
    pub totems: Epistemic<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UserFeedbackLabel {
    Accurate,
    IntentionalBaitWonBack,
    MissedHit,
    SpacingError,
    ArmorXpTiming,
    PearlCobwebError,
    PingDesync,
    FalsePositive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FeedbackTargetType {
    CoachingCard,
    GradedExchange,
    TurningPoint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FeedbackSurface {
    Web,
    Mod,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UserFeedbackEntry {
    pub target_type: FeedbackTargetType,
    pub target_id: String,
    pub t_ms: u64,
    pub label: UserFeedbackLabel,
    pub source_surface: FeedbackSurface,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnalysisResult {
    pub schema_version: String,
    pub fight_id: String,
    pub engine_version: String,
    pub mode: GameMode,
    pub mode_capabilities: ModeCapabilities,
    pub summary: AnalysisSummary,
    pub eval_series: Vec<EvalPoint>,
    pub graded_exchanges: Vec<GradedExchange>,
    pub turning_points: Vec<TurningPoint>,
    pub coaching_cards: Vec<CoachingCard>,
    pub resource_timeline: Vec<ResourcePoint>,
    #[serde(default)]
    pub user_feedback: Vec<UserFeedbackEntry>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_DIASMP_FIGHT: &str =
        include_str!("../../../fixtures/sample-diasmp-001.fight.json");

    #[test]
    fn golden_fixture_deserializes_and_preserves_epistemic_honesty() {
        let fight: FightRecording =
            serde_json::from_str(SAMPLE_DIASMP_FIGHT).expect("fixture should parse cleanly");

        assert_eq!(fight.schema_version, SCHEMA_VERSION);
        assert_eq!(fight.fight_id, "sample-diasmp-001");
        assert_eq!(fight.metadata.mode, GameMode::Diasmp);
        assert_eq!(fight.metadata.minecraft_version, "26.2");
        assert!(fight.metadata.deidentified);
        assert!(fight.metadata.origin_rebased);
        assert_eq!(fight.participants.len(), 2);
        assert!(!fight.playback_keyframes.is_empty());

        let cues: Vec<&PlaybackCue> = fight
            .events
            .iter()
            .filter_map(|e| e.playback_cue.as_ref())
            .collect();
        assert!(cues.iter().any(|c| matches!(
            c.attack_sound_cue,
            Some(Epistemic::Measured {
                value: AttackSoundCue::Crit
            })
        )));
        assert!(cues.iter().any(|c| matches!(
            c.attack_sound_cue,
            Some(Epistemic::Measured {
                value: AttackSoundCue::NoDamage
            })
        )));
        assert!(cues
            .iter()
            .any(|c| matches!(c.attack_sound_cue, Some(Epistemic::Unavailable { .. }))));

        let subject = &fight.participants[0];
        let opponent = &fight.participants[1];
        assert!(subject.initial_state.hp.is_measured());
        assert!(opponent.initial_state.helmet_durability_pct.is_estimated());
        assert!(opponent.initial_state.gapples.is_unavailable());

        let event_types: Vec<EventType> = fight.events.iter().map(|e| e.event_type).collect();
        for expected in [
            EventType::ArmorBreak,
            EventType::XpBottleThrow,
            EventType::PearlThrow,
            EventType::CobwebTrapped,
            EventType::GappleCancel,
            EventType::TotemPop,
        ] {
            assert!(
                event_types.contains(&expected),
                "missing expected event {expected:?}"
            );
        }

        // Verify monotonic timestamps
        assert!(fight.events.windows(2).all(|w| w[0].t_ms <= w[1].t_ms));

        // Round-trip serialization parity
        let serialized = serde_json::to_string(&fight).expect("serialize");
        let reparsed: FightRecording = serde_json::from_str(&serialized).expect("reparse");
        assert_eq!(fight, reparsed);
    }

    #[test]
    fn won_back_and_user_feedback_round_trip() {
        let recovery = WonBackRecovery {
            is_won_back: true,
            immediate_window_ms: 1500,
            recovery_window_ms: 5500,
            immediate_delta: -0.29,
            recovery_delta: 0.28,
            recovered_at_t_ms: Some(6200),
            classification_tag: Some(RecoveryClassification::RecoveredTrade),
            summary: Some("Lost -29.0% at 3.6s -> Won back +28.0% by 6.2s".to_string()),
        };
        let feedback = UserFeedbackEntry {
            target_type: FeedbackTargetType::GradedExchange,
            target_id: "ex-10".to_string(),
            t_ms: 3620,
            label: UserFeedbackLabel::IntentionalBaitWonBack,
            source_surface: FeedbackSurface::Web,
        };
        let rec_json = serde_json::to_string(&recovery).expect("serialize recovery");
        let fb_json = serde_json::to_string(&feedback).expect("serialize feedback");
        assert_eq!(
            serde_json::from_str::<WonBackRecovery>(&rec_json).expect("reparse recovery"),
            recovery
        );
        assert_eq!(
            serde_json::from_str::<UserFeedbackEntry>(&fb_json).expect("reparse feedback"),
            feedback
        );
    }

    #[test]
    fn mode_capability_matrix_matches_contract() {
        let diasmp = mode_capabilities(GameMode::Diasmp);
        assert_eq!(diasmp.fight_review, CapabilityLevel::Full);
        assert_eq!(diasmp.diasmp_resources, CapabilityLevel::Full);

        let generic = mode_capabilities(GameMode::GenericCombat);
        assert_eq!(generic.fight_review, CapabilityLevel::CoreOnly);
        assert_eq!(generic.diasmp_resources, CapabilityLevel::ComingSoon);

        let spear = mode_capabilities(GameMode::SpearMace);
        assert_eq!(spear.fight_review, CapabilityLevel::ComingSoon);
        assert_eq!(spear.tier_tagging, CapabilityLevel::Full);
    }
}
