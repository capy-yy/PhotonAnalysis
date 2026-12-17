use photon_schema::{
    EvalPoint, EventType, FightRecording, GradeCounts, GradedExchange, MoveGrade,
    RecoveryClassification, WonBackRecovery,
};

fn eval_at(eval_series: &[EvalPoint], t_ms: u64) -> f64 {
    eval_series
        .iter()
        .rev()
        .find(|p| p.t_ms <= t_ms)
        .or_else(|| eval_series.first())
        .map(|p| p.win_probability)
        .unwrap_or(0.5)
}

fn eval_after(eval_series: &[EvalPoint], t_ms: u64) -> f64 {
    eval_series
        .iter()
        .find(|p| p.t_ms >= t_ms)
        .or_else(|| eval_series.last())
        .map(|p| p.win_probability)
        .unwrap_or(0.5)
}

fn increment_grade(counts: &mut GradeCounts, grade: MoveGrade) {
    match grade {
        MoveGrade::Brilliant => counts.brilliant += 1,
        MoveGrade::Great => counts.great += 1,
        MoveGrade::Best => counts.best += 1,
        MoveGrade::Good => counts.good += 1,
        MoveGrade::WonBack => counts.won_back += 1,
        MoveGrade::Inaccuracy => counts.inaccuracy += 1,
        MoveGrade::Mistake => counts.mistake += 1,
        MoveGrade::Blunder => counts.blunder += 1,
    }
}

/// Phase 0 baseline two-window check; full configurable bait/armor-drain recovery filtering
/// arrives in Phase 1.
fn detect_won_back_stub(
    eval_series: &[EvalPoint],
    t_ms: u64,
    pre_prob: f64,
    immediate_prob: f64,
) -> Option<WonBackRecovery> {
    const IMMEDIATE_WINDOW_MS: u64 = 1500;
    const RECOVERY_HORIZON_MS: u64 = 5500;
    let immediate_delta = ((immediate_prob - pre_prob) * 10000.0).round() / 10000.0;
    if immediate_delta > -0.10 {
        return None;
    }

    let recovered = eval_series.iter().find(|p| {
        p.t_ms > t_ms
            && p.t_ms <= t_ms.saturating_add(RECOVERY_HORIZON_MS)
            && p.win_probability >= pre_prob
    })?;
    let recovery_delta = ((recovered.win_probability - immediate_prob) * 10000.0).round() / 10000.0;

    Some(WonBackRecovery {
        is_won_back: true,
        immediate_window_ms: IMMEDIATE_WINDOW_MS,
        recovery_window_ms: RECOVERY_HORIZON_MS,
        immediate_delta,
        recovery_delta,
        recovered_at_t_ms: Some(recovered.t_ms),
        classification_tag: Some(RecoveryClassification::RecoveredTrade),
        summary: Some(format!(
            "Lost {:.0}% at {:.1}s -> Won back +{:.0}% by {:.1}s (recovered_trade).",
            immediate_delta * 100.0,
            t_ms as f64 / 1000.0,
            recovery_delta * 100.0,
            recovered.t_ms as f64 / 1000.0
        )),
    })
}

pub fn grade_exchanges(
    fight: &FightRecording,
    eval_series: &[EvalPoint],
    subject_id: &str,
) -> (Vec<GradedExchange>, GradeCounts) {
    let mut exchanges = Vec::new();
    let mut counts = GradeCounts::default();

    for ev in &fight.events {
        let is_bait_entry = ev.event_type == EventType::DamageTaken
            && ev.target_id.as_deref() == Some(subject_id)
            && ev
                .details
                .get("bait_setup")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

        if is_bait_entry {
            let before = eval_at(eval_series, ev.t_ms.saturating_sub(700));
            let after = eval_after(eval_series, ev.t_ms);
            if let Some(won_back) = detect_won_back_stub(eval_series, ev.t_ms, before, after) {
                let delta = ((after - before) * 10000.0).round() / 10000.0;
                increment_grade(&mut counts, MoveGrade::WonBack);
                exchanges.push(GradedExchange {
                    id: format!("ex-{}", ev.seq),
                    t_ms: ev.t_ms,
                    end_t_ms: won_back.recovered_at_t_ms.unwrap_or(ev.t_ms),
                    actor_id: subject_id.to_string(),
                    grade: MoveGrade::WonBack,
                    win_prob_before: before,
                    win_prob_after: after,
                    win_prob_delta: delta,
                    event_seqs: vec![ev.seq],
                    category: "recovered_trade".to_string(),
                    headline: won_back
                        .summary
                        .clone()
                        .unwrap_or_else(|| "Bait trade recovered within horizon".to_string()),
                    won_back: Some(won_back),
                });
                continue;
            }
        }

        let maybe_grade = match ev.event_type {
            EventType::CritHit if ev.actor_id == subject_id => Some((
                MoveGrade::Best,
                "melee_spacing",
                "Crit timing landed cleanly",
            )),
            EventType::CobwebTrapped if ev.actor_id == subject_id => Some((
                MoveGrade::Mistake,
                "cobweb_control",
                "Trapped in opponent cobweb",
            )),
            EventType::ArmorBreak if ev.actor_id == subject_id => Some((
                MoveGrade::Blunder,
                "armor_durability",
                "Armor piece broke before XP repair",
            )),
            EventType::GappleCancel if ev.actor_id == subject_id => Some((
                MoveGrade::Inaccuracy,
                "healing_window",
                "Unsafe gapple attempt cancelled under pressure",
            )),
            EventType::PearlThrow if ev.actor_id == subject_id => Some((
                MoveGrade::Mistake,
                "pearl_positioning",
                "Panic ender pearl under low HP",
            )),
            EventType::TotemPop if ev.actor_id == subject_id => Some((
                MoveGrade::Blunder,
                "survivability",
                "Forced totem pop after positional collapse",
            )),
            _ => None,
        };

        if let Some((grade, category, headline)) = maybe_grade {
            let before = eval_at(eval_series, ev.t_ms.saturating_sub(500));
            let after = eval_after(eval_series, ev.t_ms);
            let delta = ((after - before) * 10000.0).round() / 10000.0;
            increment_grade(&mut counts, grade);

            exchanges.push(GradedExchange {
                id: format!("ex-{}", ev.seq),
                t_ms: ev.t_ms,
                end_t_ms: ev.t_ms,
                actor_id: ev.actor_id.clone(),
                grade,
                win_prob_before: before,
                win_prob_after: after,
                win_prob_delta: delta,
                event_seqs: vec![ev.seq],
                category: category.to_string(),
                headline: headline.to_string(),
                won_back: None,
            });
        }
    }

    (exchanges, counts)
}
