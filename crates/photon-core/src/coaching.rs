use photon_schema::{
    CardSeverity, CoachingCard, Epistemic, EventType, EvidenceItem, FightRecording, ScalarValue,
};

pub fn generate_coaching_cards(fight: &FightRecording, subject_id: &str) -> Vec<CoachingCard> {
    let mut cards = Vec::new();

    let low_warn = fight
        .events
        .iter()
        .find(|e| e.actor_id == subject_id && e.event_type == EventType::ArmorLowWarning);
    let armor_break = fight
        .events
        .iter()
        .find(|e| e.actor_id == subject_id && e.event_type == EventType::ArmorBreak);
    let xp_throw = fight
        .events
        .iter()
        .find(|e| e.actor_id == subject_id && e.event_type == EventType::XpBottleThrow);

    if let Some(brk) = armor_break {
        let mut timestamps = Vec::new();
        let mut evidence = Vec::new();

        if let Some(warn) = low_warn {
            timestamps.push(warn.t_ms);
            let pct = warn
                .details
                .get("durability_pct")
                .and_then(|v| v.as_f64())
                .map(ScalarValue::Float)
                .map(Epistemic::measured)
                .unwrap_or_else(|| Epistemic::unavailable("Durability value omitted"));
            evidence.push(EvidenceItem {
                t_ms: warn.t_ms,
                label: "Armor low warning threshold crossed".to_string(),
                value: pct,
            });
        }

        timestamps.push(brk.t_ms);
        evidence.push(EvidenceItem {
            t_ms: brk.t_ms,
            label: "Armor piece broke".to_string(),
            value: Epistemic::measured(ScalarValue::Text(
                brk.details
                    .get("slot")
                    .and_then(|v| v.as_str())
                    .unwrap_or("armor")
                    .to_string(),
            )),
        });

        if let Some(xp) = xp_throw {
            timestamps.push(xp.t_ms);
            evidence.push(EvidenceItem {
                t_ms: xp.t_ms,
                label: "XP bottles thrown".to_string(),
                value: Epistemic::measured(ScalarValue::Int(
                    xp.details
                        .get("count_burst")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(1),
                )),
            });
        }

        cards.push(CoachingCard {
            id: "card-diasmp-armor-xp".to_string(),
            rule_id: "DIASMP_LATE_XP_REPAIR".to_string(),
            severity: CardSeverity::Critical,
            category: "diasmp_economy".to_string(),
            title: "Delayed XP Repair Caused Armor Break".to_string(),
            timestamps_ms: timestamps,
            evidence,
            pattern: "Trading in melee range after armor drops below 15% without disengaging to mend.".to_string(),
            finding: match (low_warn, xp_throw) {
                (Some(w), Some(x)) => format!(
                    "Armor crossed low threshold at {} ms, broke at {} ms, and XP bottles were thrown at {} ms ({} ms after break).",
                    w.t_ms,
                    brk.t_ms,
                    x.t_ms,
                    x.t_ms.saturating_sub(brk.t_ms)
                ),
                _ => format!("Armor piece broke at {} ms prior to effective XP mending.", brk.t_ms),
            },
            correction: "Disengage with cobweb or pearl spacing below 20% durability and throw XP bottles before a piece shatters.".to_string(),
        });
    }

    if let Some(cancel) = fight
        .events
        .iter()
        .find(|e| e.actor_id == subject_id && e.event_type == EventType::GappleCancel)
    {
        let start = fight.events.iter().rev().find(|e| {
            e.actor_id == subject_id
                && e.event_type == EventType::GappleEatStart
                && e.t_ms <= cancel.t_ms
        });

        let mut timestamps = Vec::new();
        let mut evidence = Vec::new();
        if let Some(s) = start {
            timestamps.push(s.t_ms);
            let dist = s
                .details
                .get("distance_to_opponent_blocks")
                .and_then(|v| v.as_f64())
                .map(|d| Epistemic::measured(ScalarValue::Float(d)))
                .unwrap_or_else(|| Epistemic::unavailable("Distance omitted"));
            evidence.push(EvidenceItem {
                t_ms: s.t_ms,
                label: "Opponent distance at gapple start (blocks)".to_string(),
                value: dist,
            });
        }
        timestamps.push(cancel.t_ms);
        evidence.push(EvidenceItem {
            t_ms: cancel.t_ms,
            label: "Gapple cancelled".to_string(),
            value: Epistemic::measured(ScalarValue::Bool(true)),
        });

        cards.push(CoachingCard {
            id: "card-diasmp-unsafe-gapple".to_string(),
            rule_id: "DIASMP_UNSAFE_GAPPLE_WINDOW".to_string(),
            severity: CardSeverity::Major,
            category: "healing_window".to_string(),
            title: "Unsafe Close-Range Gapple Interrupted".to_string(),
            timestamps_ms: timestamps,
            evidence,
            pattern: "Starting a 1.6s golden apple eat inside melee punish range without cobweb or pearl separation.".to_string(),
            finding: format!(
                "Golden apple eat was cancelled at {} ms while taking pressure instead of establishing separation first.",
                cancel.t_ms
            ),
            correction: "Create >= 5 blocks of separation or drop a separating cobweb before beginning a golden apple eat.".to_string(),
        });
    }

    if cards.is_empty() {
        cards.push(CoachingCard {
            id: "card-baseline-summary".to_string(),
            rule_id: "CORE_BASELINE_REVIEW".to_string(),
            severity: CardSeverity::Minor,
            category: "general".to_string(),
            title: "Baseline Combat Timeline Recorded".to_string(),
            timestamps_ms: vec![0],
            evidence: vec![EvidenceItem {
                t_ms: 0,
                label: "Recorded event count".to_string(),
                value: Epistemic::measured(ScalarValue::Int(fight.events.len() as i64)),
            }],
            pattern: "No critical DiaSMP economy rule triggers detected in baseline scan."
                .to_string(),
            finding: format!(
                "Captured {} chronological events across {} ms.",
                fight.events.len(),
                fight.metadata.duration_ms
            ),
            correction: "Review individual exchange swings along the Eval Bar timeline."
                .to_string(),
        });
    }

    cards
}
