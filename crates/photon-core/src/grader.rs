use photon_schema::{EvalPoint, EventType, FightRecording, GradeCounts, GradedExchange, MoveGrade};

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
        MoveGrade::Inaccuracy => counts.inaccuracy += 1,
        MoveGrade::Mistake => counts.mistake += 1,
        MoveGrade::Blunder => counts.blunder += 1,
    }
}

pub fn grade_exchanges(
    fight: &FightRecording,
    eval_series: &[EvalPoint],
    subject_id: &str,
) -> (Vec<GradedExchange>, GradeCounts) {
    let mut exchanges = Vec::new();
    let mut counts = GradeCounts::default();

    for ev in &fight.events {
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
            });
        }
    }

    (exchanges, counts)
}
