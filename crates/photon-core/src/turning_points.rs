use photon_schema::{EvalPoint, FightRecording, GradedExchange, TurningPoint};

pub fn detect_turning_points(
    fight: &FightRecording,
    eval_series: &[EvalPoint],
    exchanges: &[GradedExchange],
) -> Vec<TurningPoint> {
    if eval_series.len() < 2 {
        return Vec::new();
    }

    let mut worst_idx = 1_usize;
    let mut worst_abs_delta = 0.0_f64;

    for (idx, pt) in eval_series.iter().enumerate().skip(1) {
        let abs_d = pt.delta_from_prev.abs();
        if abs_d > worst_abs_delta {
            worst_abs_delta = abs_d;
            worst_idx = idx;
        }
    }

    let peak_pt = &eval_series[worst_idx];
    let prev_pt = &eval_series[worst_idx - 1];

    let initiating = fight
        .events
        .iter()
        .find(|ev| ev.t_ms >= prev_pt.t_ms && ev.t_ms <= peak_pt.t_ms);

    let (rewind_t_ms, linked_seqs) = match initiating {
        Some(ev) => (ev.t_ms, vec![ev.seq]),
        None => {
            let seqs = exchanges
                .iter()
                .filter(|ex| ex.t_ms >= prev_pt.t_ms && ex.t_ms <= peak_pt.t_ms)
                .flat_map(|ex| ex.event_seqs.iter().copied())
                .collect();
            (prev_pt.t_ms, seqs)
        }
    };

    let rewind_delta_ms = peak_pt.t_ms.saturating_sub(rewind_t_ms);

    vec![TurningPoint {
        id: "tp-1".to_string(),
        peak_impact_t_ms: peak_pt.t_ms,
        rewind_t_ms,
        rewind_delta_ms,
        win_prob_swing: peak_pt.delta_from_prev,
        cause_category: "dia_resource_and_position".to_string(),
        summary: format!(
            "Win probability shifted by {:.1}% leading into {} ms (initiating inflection {} ms earlier).",
            peak_pt.delta_from_prev * 100.0,
            peak_pt.t_ms,
            rewind_delta_ms
        ),
        linked_event_seqs: linked_seqs,
    }]
}
