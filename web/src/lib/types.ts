export type Epistemic<T> =
  | { status: 'measured'; value: T }
  | { status: 'estimated'; value: T; confidence: number; basis: string }
  | { status: 'unavailable'; reason: string };

export function formatEpistemic<T>(
  metric: Epistemic<T>,
  formatter: (value: T) => string = (v) => String(v)
): string {
  if (metric.status === 'measured') {
    return formatter(metric.value);
  }
  if (metric.status === 'estimated') {
    return `~${formatter(metric.value)}`;
  }
  return '—';
}

export type GameMode = 'diasmp' | 'generic_combat' | 'spear_mace' | 'nethpot' | 'sword';
export type CapabilityLevel = 'FULL' | 'CORE_ONLY' | 'COMING_SOON';
export type MoveGrade =
  | 'BRILLIANT'
  | 'GREAT'
  | 'BEST'
  | 'GOOD'
  | 'WON_BACK'
  | 'INACCURACY'
  | 'MISTAKE'
  | 'BLUNDER';

export type AttackSoundCue = 'crit' | 'strong' | 'weak' | 'knockback' | 'no_damage';

export interface Rotation2D {
  yaw: number;
  pitch: number;
  head_yaw: number;
}

export interface PoseFlags {
  sprinting: boolean;
  crouching: boolean;
  swimming: boolean;
  using_item: boolean;
  swinging_arm: boolean;
}

export interface PlaybackCue {
  attack_sound_cue?: Epistemic<AttackSoundCue> | null;
  crit_particle?: Epistemic<boolean> | null;
  held_item_id?: Epistemic<string> | null;
  offhand_item_id?: Epistemic<string> | null;
  pose_flags?: Epistemic<PoseFlags> | null;
  rotation?: Epistemic<Rotation2D> | null;
}

export interface PlaybackKeyframe {
  t_ms: number;
  participants: Array<{
    participant_id: string;
    pos: Epistemic<{ dx: number; dy: number; dz: number }>;
    rotation: Epistemic<Rotation2D>;
    held_item_id: Epistemic<string>;
    offhand_item_id: Epistemic<string>;
    pose_flags: Epistemic<PoseFlags>;
  }>;
}

export interface ModeCapabilities {
  fight_review: CapabilityLevel;
  eval_bar: CapabilityLevel;
  diasmp_resources: CapabilityLevel;
  coaching_cards: CapabilityLevel;
  tier_tagging: CapabilityLevel;
}

export interface FightRecording {
  schema_version: string;
  fight_id: string;
  metadata: {
    mode: GameMode;
    source: string;
    minecraft_version: string;
    protocol_version: number;
    loader: string;
    duration_ms: number;
    deidentified: boolean;
    origin_rebased: boolean;
    recorded_month_utc?: string | null;
  };
  participants: Array<{
    id: string;
    role: 'subject' | 'opponent';
    tier_bracket: string;
    initial_state: Record<string, Epistemic<number>>;
  }>;
  outcome: {
    winner_id: string | null;
    reason: string;
    end_t_ms: number;
  };
  events: Array<{
    seq: number;
    t_ms: number;
    actor_id: string;
    target_id?: string | null;
    type: string;
    details: Record<string, unknown>;
    playback_cue?: PlaybackCue | null;
  }>;
  snapshots: Array<{
    t_ms: number;
    participants: Array<Record<string, unknown>>;
  }>;
  playback_keyframes?: PlaybackKeyframe[];
}

export interface EvalPoint {
  t_ms: number;
  win_probability: number;
  eval_cp_equiv: number;
  delta_from_prev: number;
  confidence: number;
  components: {
    hp_absorption: number;
    armor_durability: number;
    diasmp_resources: number;
    positioning_momentum: number;
    cobweb_control: number;
  };
}

export interface WonBackRecovery {
  is_won_back: boolean;
  immediate_window_ms: number;
  recovery_window_ms: number;
  immediate_delta: number;
  recovery_delta: number;
  recovered_at_t_ms?: number | null;
  classification_tag?: 'recovered_trade' | null;
  summary?: string | null;
}

export interface GradedExchange {
  id: string;
  t_ms: number;
  end_t_ms: number;
  actor_id: string;
  grade: MoveGrade;
  win_prob_before: number;
  win_prob_after: number;
  win_prob_delta: number;
  event_seqs: number[];
  category: string;
  headline: string;
  won_back?: WonBackRecovery | null;
}

export interface TurningPoint {
  id: string;
  peak_impact_t_ms: number;
  rewind_t_ms: number;
  rewind_delta_ms: number;
  win_prob_swing: number;
  cause_category: string;
  summary: string;
  linked_event_seqs: number[];
}

export interface CoachingCard {
  id: string;
  rule_id: string;
  severity: 'critical' | 'major' | 'minor' | 'positive';
  category: string;
  title: string;
  timestamps_ms: number[];
  evidence: Array<{
    t_ms: number;
    label: string;
    value: Epistemic<number | string | boolean>;
  }>;
  pattern: string;
  finding: string;
  correction: string;
}

export interface ResourcePoint {
  t_ms: number;
  participant_id: string;
  hp: Epistemic<number>;
  absorption: Epistemic<number>;
  min_armor_durability_pct: Epistemic<number>;
  gapples: Epistemic<number>;
  xp_bottles: Epistemic<number>;
  pearls: Epistemic<number>;
  cobwebs: Epistemic<number>;
  totems: Epistemic<number>;
}

export type UserFeedbackLabel =
  | 'ACCURATE'
  | 'INTENTIONAL_BAIT_WON_BACK'
  | 'MISSED_HIT'
  | 'SPACING_ERROR'
  | 'ARMOR_XP_TIMING'
  | 'PEARL_COBWEB_ERROR'
  | 'PING_DESYNC'
  | 'FALSE_POSITIVE';

export interface UserFeedbackEntry {
  target_type: 'coaching_card' | 'graded_exchange' | 'turning_point';
  target_id: string;
  t_ms: number;
  label: UserFeedbackLabel;
  source_surface: 'web' | 'mod';
}

export interface AnalysisResult {
  schema_version: string;
  fight_id: string;
  engine_version: string;
  mode: GameMode;
  mode_capabilities: ModeCapabilities;
  summary: {
    subject_id: string;
    accuracy_score: Epistemic<number>;
    grade_counts: {
      brilliant: number;
      great: number;
      best: number;
      good: number;
      won_back: number;
      inaccuracy: number;
      mistake: number;
      blunder: number;
    };
    peak_win_prob: number;
    min_win_prob: number;
    final_win_prob: number;
    turning_point_count: number;
    data_completeness: {
      measured_fields: number;
      estimated_fields: number;
      unavailable_fields: number;
    };
  };
  eval_series: EvalPoint[];
  graded_exchanges: GradedExchange[];
  turning_points: TurningPoint[];
  coaching_cards: CoachingCard[];
  resource_timeline: ResourcePoint[];
  user_feedback: UserFeedbackEntry[];
}
