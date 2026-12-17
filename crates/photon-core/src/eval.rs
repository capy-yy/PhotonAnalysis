use photon_schema::{Epistemic, EvalComponents, EvalPoint, FightRecording, ParticipantSnapshot};

fn effective_hp(p: &ParticipantSnapshot) -> (f64, f64) {
    let hp = p.hp.value().copied().unwrap_or(10.0);
    let abs = p.absorption.value().copied().unwrap_or(0.0);
    let conf = match (&p.hp, &p.absorption) {
        (Epistemic::Measured { .. }, Epistemic::Measured { .. }) => 1.0,
        (Epistemic::Unavailable { .. }, _) | (_, Epistemic::Unavailable { .. }) => 0.5,
        _ => 0.8,
    };
    (hp + abs, conf)
}

fn avg_armor(p: &ParticipantSnapshot) -> f64 {
    let vals: Vec<f64> = [
        p.helmet_durability_pct.value().copied(),
        p.chestplate_durability_pct.value().copied(),
        p.leggings_durability_pct.value().copied(),
        p.boots_durability_pct.value().copied(),
    ]
    .into_iter()
    .flatten()
    .collect();

    if vals.is_empty() {
        50.0
    } else {
        let min_piece = vals.iter().copied().fold(100.0_f64, f64::min);
        let mean = vals.iter().sum::<f64>() / vals.len() as f64;
        // Broken armor piece sharply penalizes effective protection.
        if min_piece <= 0.0 {
            mean * 0.45
        } else {
            mean
        }
    }
}

fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

fn round4(v: f64) -> f64 {
    (v * 10000.0).round() / 10000.0
}

pub fn compute_eval_series(fight: &FightRecording, subject_id: &str) -> Vec<EvalPoint> {
    if fight.snapshots.is_empty() {
        return vec![EvalPoint {
            t_ms: 0,
            win_probability: 0.5,
            eval_cp_equiv: 0.0,
            delta_from_prev: 0.0,
            confidence: 0.5,
            components: EvalComponents {
                hp_absorption: 0.0,
                armor_durability: 0.0,
                diasmp_resources: 0.0,
                positioning_momentum: 0.0,
                cobweb_control: 0.0,
            },
        }];
    }

    let mut out = Vec::with_capacity(fight.snapshots.len());
    let mut prev_prob = 0.5_f64;

    for snap in &fight.snapshots {
        let subj = snap
            .participants
            .iter()
            .find(|p| p.participant_id == subject_id)
            .unwrap_or(&snap.participants[0]);
        let opp = snap
            .participants
            .iter()
            .find(|p| p.participant_id != subj.participant_id)
            .unwrap_or(&snap.participants[1]);

        let (subj_ehp, subj_conf) = effective_hp(subj);
        let (opp_ehp, opp_conf) = effective_hp(opp);

        let hp_comp = (subj_ehp - opp_ehp) * 0.14;
        let armor_comp = (avg_armor(subj) - avg_armor(opp)) * 0.018;
        let cobweb_comp = match (subj.in_cobweb.value(), opp.in_cobweb.value()) {
            (Some(true), Some(false)) => -0.55,
            (Some(false), Some(true)) => 0.55,
            _ => 0.0,
        };
        let resource_comp = 0.0;
        let pos_comp = 0.0;

        let logit = hp_comp + armor_comp + cobweb_comp + resource_comp + pos_comp;
        let win_prob = sigmoid(logit).clamp(0.01, 0.99);
        let eval_cp = (logit * 1.4 * 100.0).round() / 100.0;
        let delta = if out.is_empty() {
            0.0
        } else {
            round4(win_prob - prev_prob)
        };
        prev_prob = win_prob;

        out.push(EvalPoint {
            t_ms: snap.t_ms,
            win_probability: round4(win_prob),
            eval_cp_equiv: eval_cp,
            delta_from_prev: delta,
            confidence: round4((subj_conf + opp_conf) * 0.5),
            components: EvalComponents {
                hp_absorption: round4(hp_comp),
                armor_durability: round4(armor_comp),
                diasmp_resources: resource_comp,
                positioning_momentum: pos_comp,
                cobweb_control: round4(cobweb_comp),
            },
        });
    }

    out
}
