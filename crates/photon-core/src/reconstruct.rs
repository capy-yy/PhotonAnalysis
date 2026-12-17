use photon_schema::{
    DataCompleteness, Epistemic, FightRecording, ParticipantSnapshot, ResourcePoint,
};

fn tally<T>(field: &Epistemic<T>, counts: &mut DataCompleteness) {
    match field {
        Epistemic::Measured { .. } => counts.measured_fields += 1,
        Epistemic::Estimated { .. } => counts.estimated_fields += 1,
        Epistemic::Unavailable { .. } => counts.unavailable_fields += 1,
    }
}

fn min_armor_epistemic(p: &ParticipantSnapshot) -> Epistemic<f64> {
    let pieces = [
        &p.helmet_durability_pct,
        &p.chestplate_durability_pct,
        &p.leggings_durability_pct,
        &p.boots_durability_pct,
    ];

    let mut min_val: Option<f64> = None;
    let mut min_confidence = 1.0_f64;
    let mut has_estimated = false;

    for piece in pieces {
        match piece {
            Epistemic::Measured { value } => {
                min_val = Some(min_val.map_or(*value, |cur| cur.min(*value)));
            }
            Epistemic::Estimated {
                value, confidence, ..
            } => {
                has_estimated = true;
                min_confidence = min_confidence.min(*confidence);
                min_val = Some(min_val.map_or(*value, |cur| cur.min(*value)));
            }
            Epistemic::Unavailable { .. } => {}
        }
    }

    match min_val {
        Some(value) if has_estimated => Epistemic::estimated(
            value,
            min_confidence,
            "Minimum durability across observable/estimated armor pieces",
        ),
        Some(value) => Epistemic::measured(value),
        None => Epistemic::unavailable("All four armor durability slots unavailable"),
    }
}

pub fn reconstruct_resources(fight: &FightRecording) -> (Vec<ResourcePoint>, DataCompleteness) {
    let mut counts = DataCompleteness::default();
    let mut timeline = Vec::new();

    for p in &fight.participants {
        let s = &p.initial_state;
        tally(&s.hp, &mut counts);
        tally(&s.absorption, &mut counts);
        tally(&s.helmet_durability_pct, &mut counts);
        tally(&s.chestplate_durability_pct, &mut counts);
        tally(&s.leggings_durability_pct, &mut counts);
        tally(&s.boots_durability_pct, &mut counts);
        tally(&s.gapples, &mut counts);
        tally(&s.xp_bottles, &mut counts);
        tally(&s.pearls, &mut counts);
        tally(&s.cobwebs, &mut counts);
        tally(&s.totems, &mut counts);
    }

    for snap in &fight.snapshots {
        for p in &snap.participants {
            tally(&p.hp, &mut counts);
            tally(&p.absorption, &mut counts);
            tally(&p.helmet_durability_pct, &mut counts);
            tally(&p.chestplate_durability_pct, &mut counts);
            tally(&p.leggings_durability_pct, &mut counts);
            tally(&p.boots_durability_pct, &mut counts);
            tally(&p.gapples, &mut counts);
            tally(&p.xp_bottles, &mut counts);
            tally(&p.pearls, &mut counts);
            tally(&p.cobwebs, &mut counts);
            tally(&p.totems, &mut counts);
            tally(&p.in_cobweb, &mut counts);
            tally(&p.distance_to_opponent_blocks, &mut counts);

            timeline.push(ResourcePoint {
                t_ms: snap.t_ms,
                participant_id: p.participant_id.clone(),
                hp: p.hp.clone(),
                absorption: p.absorption.clone(),
                min_armor_durability_pct: min_armor_epistemic(p),
                gapples: p.gapples.clone(),
                xp_bottles: p.xp_bottles.clone(),
                pearls: p.pearls.clone(),
                cobwebs: p.cobwebs.clone(),
                totems: p.totems.clone(),
            });
        }
    }

    (timeline, counts)
}
