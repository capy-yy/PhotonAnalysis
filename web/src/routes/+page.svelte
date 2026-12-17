<script lang="ts">
  import { onMount } from 'svelte';
  import { Button, Card, Chip, Icon } from 'm3-svelte';
  import iconBolt from '@ktibow/iconset-material-symbols/bolt';
  import iconDarkMode from '@ktibow/iconset-material-symbols/dark-mode';
  import iconLightMode from '@ktibow/iconset-material-symbols/light-mode';
  import iconReplay from '@ktibow/iconset-material-symbols/replay';
  import iconShield from '@ktibow/iconset-material-symbols/shield';
  import iconUploadFile from '@ktibow/iconset-material-symbols/upload-file';
  import sampleFightRaw from '../../../fixtures/sample-diasmp-001.fight.json';
  import { moveGradeTokens } from '../lib/tokens';
  import {
    formatEpistemic,
    type AnalysisResult,
    type FightRecording,
    type MoveGrade,
    type UserFeedbackLabel
  } from '../lib/types';
  import { analyzeFight, parseAndAnalyzeReplay } from '../lib/wasm';

  const sampleFight = sampleFightRaw as unknown as FightRecording;

  let theme = $state<'dark' | 'light'>('dark');
  let analysis = $state<AnalysisResult | null>(null);
  let activeFight = $state<FightRecording>(sampleFight);
  let statusMessage = $state<string>('Initializing photon-wasm analysis core...');
  let errorMessage = $state<string | null>(null);
  let selectedTimestampMs = $state<number>(15400);
  let selectedMode = $state<'diasmp' | 'generic_combat' | 'spear_mace' | 'nethpot' | 'sword'>('diasmp');
  let cardFeedback = $state<Record<string, UserFeedbackLabel>>({});

  const feedbackOptions: Array<{ label: UserFeedbackLabel; text: string }> = [
    { label: 'ACCURATE', text: 'Accurate' },
    { label: 'INTENTIONAL_BAIT_WON_BACK', text: 'Intentional bait / Won back' },
    { label: 'MISSED_HIT', text: 'Missed hit' },
    { label: 'SPACING_ERROR', text: 'Spacing error' },
    { label: 'ARMOR_XP_TIMING', text: 'Armor/XP timing' },
    { label: 'PEARL_COBWEB_ERROR', text: 'Pearl/cobweb error' },
    { label: 'PING_DESYNC', text: 'Ping / desync' },
    { label: 'FALSE_POSITIVE', text: 'False positive' }
  ];

  const modeMatrix = [
    { id: 'diasmp', label: 'DiaSMP', level: 'FULL' },
    { id: 'generic_combat', label: 'Generic Combat', level: 'CORE_ONLY' },
    { id: 'spear_mace', label: 'SpearMace', level: 'COMING_SOON' },
    { id: 'nethpot', label: 'NethPot', level: 'COMING_SOON' },
    { id: 'sword', label: 'Sword', level: 'COMING_SOON' }
  ] as const;

  const gradeOrder: MoveGrade[] = [
    'BRILLIANT',
    'GREAT',
    'BEST',
    'GOOD',
    'WON_BACK',
    'INACCURACY',
    'MISTAKE',
    'BLUNDER'
  ];

  function toggleTheme() {
    theme = theme === 'dark' ? 'light' : 'dark';
    document.documentElement.setAttribute('data-theme', theme);
  }

  async function runSampleAnalysis() {
    errorMessage = null;
    statusMessage = 'Running deterministic photon-wasm analysis...';
    try {
      activeFight = sampleFight;
      const result = await analyzeFight(sampleFight);
      analysis = result;
      selectedTimestampMs = result.turning_points[0]?.rewind_t_ms ?? 15400;
      statusMessage = `Analyzed ${result.fight_id} locally via ${result.engine_version}`;
    } catch (err) {
      errorMessage = err instanceof Error ? err.message : String(err);
      statusMessage = 'WASM execution failed';
    }
  }

  async function handleFileInput(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    errorMessage = null;
    statusMessage = `Reading ${file.name} locally ($0 backend compute)...`;
    try {
      const buffer = new Uint8Array(await file.arrayBuffer());
      const result = await parseAndAnalyzeReplay(file.name, buffer);
      analysis = result;
      if (file.name.toLowerCase().endsWith('.json')) {
        activeFight = JSON.parse(new TextDecoder().decode(buffer)) as FightRecording;
      }
      statusMessage = `Analyzed ${file.name} in-browser via photon-wasm`;
    } catch (err) {
      errorMessage = err instanceof Error ? err.message : String(err);
      statusMessage = 'Replay preview notice';
    }
  }

  function svgPoints(res: AnalysisResult): string {
    const pts = res.eval_series;
    if (pts.length === 0) return '';
    const maxT = Math.max(1, pts[pts.length - 1].t_ms);
    return pts
      .map((p) => {
        const x = (p.t_ms / maxT) * 600;
        const y = (1 - p.win_probability) * 140 + 10;
        return `${x.toFixed(1)},${y.toFixed(1)}`;
      })
      .join(' ');
  }

  onMount(() => {
    document.documentElement.setAttribute('data-theme', theme);
    void runSampleAnalysis();
  });
</script>

<main class="shell">
  <header class="hero">
    <div class="hero-copy">
      <div class="eyebrow">
        <Icon icon={iconBolt} />
        <span>CHESS.COM-STYLE MINECRAFT PVP GAME REVIEW</span>
      </div>
      <h1>PhotonAnalysis</h1>
      <p class="subtitle">
        Deterministic post-match Eval Bar, exchange grading, Turning-Point Rewind, and
        measured-only DiaSMP coaching—100% local in Rust + WebAssembly.
      </p>
      <div class="mode-strip" aria-label="Mode capability matrix">
        {#each modeMatrix as item}
          <Chip
            variant="general"
            selected={selectedMode === item.id}
            onclick={() => (selectedMode = item.id)}
          >
            {item.label}: {item.level}
          </Chip>
        {/each}
      </div>
    </div>
    <div class="hero-actions">
      <Button variant="tonal" onclick={toggleTheme}>
        <Icon icon={theme === 'dark' ? iconLightMode : iconDarkMode} />
        {theme === 'dark' ? 'Light scheme' : 'Dark scheme'}
      </Button>
      <Button variant="filled" onclick={runSampleAnalysis}>
        <Icon icon={iconReplay} />
        Reload DiaSMP Fixture
      </Button>
    </div>
  </header>

  <section class="status-banner" aria-live="polite">
    <span class="mono">{statusMessage}</span>
    {#if errorMessage}
      <span class="error-pill mono">{errorMessage}</span>
    {/if}
  </section>

  {#if analysis}
    <section class="kpi-grid">
      <Card variant="filled">
        <span class="kpi-label">Subject Accuracy</span>
        <strong class="kpi-value">
          {formatEpistemic(analysis.summary.accuracy_score, (v) => `${v.toFixed(1)}%`)}
        </strong>
        <span class="kpi-meta mono">
          {analysis.summary.subject_id} • {activeFight.participants[0]?.tier_bracket}
        </span>
      </Card>

      <Card variant="filled">
        <span class="kpi-label">Turning-Point Rewind</span>
        <strong class="kpi-value mono">
          {#if analysis.turning_points[0]}
            -{(analysis.turning_points[0].rewind_delta_ms / 1000).toFixed(2)}s
          {:else}
            —
          {/if}
        </strong>
        <span class="kpi-meta mono">
          {#if analysis.turning_points[0]}
            Rewind to {(analysis.turning_points[0].rewind_t_ms / 1000).toFixed(2)}s
          {:else}
            No major swing
          {/if}
        </span>
      </Card>

      <Card variant="filled">
        <span class="kpi-label">Final P(Win)</span>
        <strong class="kpi-value mono">
          {(analysis.summary.final_win_prob * 100).toFixed(1)}%
        </strong>
        <span class="kpi-meta mono">
          Peak {(analysis.summary.peak_win_prob * 100).toFixed(0)}% / Low {(analysis.summary.min_win_prob * 100).toFixed(0)}%
        </span>
      </Card>

      <Card variant="filled">
        <span class="kpi-label">Epistemic Completeness</span>
        <strong class="kpi-value mono">
          {analysis.summary.data_completeness.measured_fields}M / {analysis.summary.data_completeness.estimated_fields}E
        </strong>
        <span class="kpi-meta mono">
          {analysis.summary.data_completeness.unavailable_fields} blind fields shown as —
        </span>
      </Card>
    </section>

    <section class="workspace-grid">
      <Card variant="elevated">
        <div class="panel-header">
          <div>
            <h2>Eval Bar Timeline</h2>
            <p class="muted">
              MC {activeFight.metadata.minecraft_version} ({activeFight.metadata.loader}) •
              {(activeFight.metadata.duration_ms / 1000).toFixed(1)}s DiaSMP Duel
            </p>
          </div>
          <span class="mono badge-time">Focus: {(selectedTimestampMs / 1000).toFixed(2)}s</span>
        </div>

        <svg viewBox="0 0 600 160" class="eval-chart" role="img" aria-label="Win probability eval curve">
          <line x1="0" y1="80" x2="600" y2="80" stroke="var(--pa-eval-even)" stroke-dasharray="4 4" stroke-opacity="0.5" />
          <polyline
            fill="none"
            stroke="var(--pa-eval-subject)"
            stroke-width="3"
            stroke-linecap="round"
            stroke-linejoin="round"
            points={svgPoints(analysis)}
          />
          {#each analysis.turning_points as tp}
            {@const maxT = Math.max(1, activeFight.metadata.duration_ms)}
            {@const tx = (tp.rewind_t_ms / maxT) * 600}
            <line x1={tx} y1="6" x2={tx} y2="154" stroke="var(--pa-eval-turning-point)" stroke-width="2" stroke-dasharray="3 3" />
          {/each}
        </svg>

        <div class="grade-row">
          {#each gradeOrder as grade}
            {@const token = moveGradeTokens[grade]}
            {@const key = grade.toLowerCase() as keyof typeof analysis.summary.grade_counts}
            <span
              class="grade-pill"
              style:background={token.container}
              style:color={token.on_container}
              style:border-color={token.accent}
            >
              <strong class="mono">{token.glyph}</strong>
              <span>{token.label}</span>
              <span class="mono">{analysis.summary.grade_counts[key]}</span>
            </span>
          {/each}
        </div>

        {#each analysis.graded_exchanges.filter((ex) => ex.won_back?.is_won_back) as wb}
          <div class="won-back-note">
            <strong class="mono">{moveGradeTokens.WON_BACK.glyph} Won Back</strong>
            <span>{wb.headline}</span>
          </div>
        {/each}
      </Card>

      <Card variant="outlined">
        <div class="panel-header">
          <div>
            <h2>Local Replay Hub (Phase 3/5)</h2>
            <p class="muted">Drop `.fight.json` now or `.mcpr` / Flashback once Phase 2 unlocks.</p>
          </div>
          <Icon icon={iconUploadFile} />
        </div>

        <label class="dropzone">
          <input type="file" accept=".json,.fight.json,.mcpr,.flashback,.fb" onchange={handleFileInput} />
          <span>Select a local `.fight.json`, `.mcpr`, or Flashback file</span>
          <span class="mono muted">Zero upload by default • De-identification preview in Phase 5</span>
        </label>

        <div class="fairplay-note">
          <Icon icon={iconShield} />
          <span>
            Privacy-first: Tier API lookup precedes stripping names, UUIDs, server IPs, and world
            origins `(dx, dy, dz)`.
          </span>
        </div>
      </Card>
    </section>

    <section class="cards-section">
      <h2>Evidence → Pattern → Finding → Correction</h2>
      <div class="coaching-grid">
        {#each analysis.coaching_cards as card}
          <Card variant="filled">
            <div class="card-head">
              <span class="severity-tag mono">{card.severity.toUpperCase()}</span>
              <span class="mono muted">{card.rule_id}</span>
            </div>
            <h3>{card.title}</h3>
            <dl class="epfc">
              <div>
                <dt>Evidence</dt>
                <dd>
                  <ul>
                    {#each card.evidence as ev}
                      <li class="mono">
                        [{(ev.t_ms / 1000).toFixed(2)}s] {ev.label}: {formatEpistemic(ev.value)}
                      </li>
                    {/each}
                  </ul>
                </dd>
              </div>
              <div>
                <dt>Pattern</dt>
                <dd>{card.pattern}</dd>
              </div>
              <div>
                <dt>Finding</dt>
                <dd>{card.finding}</dd>
              </div>
              <div>
                <dt>Correction</dt>
                <dd>{card.correction}</dd>
              </div>
            </dl>
            <div class="feedback-bar" aria-label="Label this finding">
              <span class="feedback-caption mono">Label This (local only • enum-only, zero PII):</span>
              <div class="feedback-chips">
                {#each feedbackOptions as opt}
                  <Chip
                    variant="general"
                    selected={cardFeedback[card.id] === opt.label}
                    onclick={() => {
                      cardFeedback = { ...cardFeedback, [card.id]: opt.label };
                    }}
                  >
                    {opt.text}
                  </Chip>
                {/each}
              </div>
            </div>
          </Card>
        {/each}
      </div>
    </section>
  {/if}
</main>

<style>
  .shell {
    max-width: 1200px;
    margin: 0 auto;
    padding: 2rem 1.25rem 4rem;
    display: grid;
    gap: 1.5rem;
  }

  .hero {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: flex-start;
    gap: 1.5rem;
    padding: 1.5rem;
    border-radius: var(--m3-shape-extra-large);
    background: var(--m3c-surface-container-low);
    border: 1px solid var(--m3c-outline-variant);
  }

  .hero-copy {
    flex: 1 1 560px;
    display: grid;
    gap: 0.75rem;
  }

  .eyebrow {
    display: inline-flex;
    align-items: center;
    gap: 0.5rem;
    color: var(--m3c-secondary);
    font-size: 0.8rem;
    font-weight: 600;
    letter-spacing: 0.08em;
  }

  h1 {
    margin: 0;
    font-size: clamp(2rem, 3.6vw, 3rem);
    line-height: 1.08;
    letter-spacing: -0.025em;
  }

  h2 {
    margin: 0;
    font-size: 1.2rem;
  }

  h3 {
    margin: 0.35rem 0 0.75rem;
    font-size: 1.05rem;
  }

  .subtitle {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    max-width: 62ch;
  }

  .mode-strip {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    padding-top: 0.25rem;
  }

  .hero-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
  }

  .status-banner {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    padding: 0.75rem 1rem;
    border-radius: var(--m3-shape-medium);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface-variant);
    font-size: 0.85rem;
  }

  .error-pill {
    color: var(--m3c-on-error-container);
    background: var(--m3c-error-container);
    padding: 0.25rem 0.65rem;
    border-radius: var(--m3-shape-full);
  }

  .kpi-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 1rem;
  }

  .kpi-label {
    font-size: 0.78rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--m3c-on-surface-variant);
  }

  .kpi-value {
    display: block;
    margin: 0.35rem 0 0.2rem;
    font-size: 2rem;
    line-height: 1.1;
    color: var(--m3c-primary);
  }

  .kpi-meta {
    font-size: 0.8rem;
    color: var(--m3c-on-surface-variant);
  }

  .workspace-grid {
    display: grid;
    grid-template-columns: minmax(0, 1.6fr) minmax(0, 1fr);
    gap: 1rem;
  }

  @media (max-width: 900px) {
    .workspace-grid {
      grid-template-columns: 1fr;
    }
  }

  .panel-header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 1rem;
    margin-bottom: 1rem;
  }

  .muted {
    margin: 0.2rem 0 0;
    color: var(--m3c-on-surface-variant);
    font-size: 0.85rem;
  }

  .badge-time {
    padding: 0.3rem 0.75rem;
    border-radius: var(--m3-shape-full);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
    font-size: 0.8rem;
  }

  .eval-chart {
    width: 100%;
    height: auto;
    border-radius: var(--m3-shape-medium);
    background: var(--m3c-surface-container-lowest);
    border: 1px solid var(--m3c-outline-variant);
    margin-bottom: 1rem;
  }

  .grade-row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  .grade-pill {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.3rem 0.65rem;
    border-radius: var(--m3-shape-full);
    border: 1px solid;
    font-size: 0.78rem;
  }

  .dropzone {
    display: grid;
    place-items: center;
    text-align: center;
    gap: 0.4rem;
    padding: 1.5rem 1rem;
    border-radius: var(--m3-shape-large);
    border: 1.5px dashed var(--m3c-outline);
    background: var(--m3c-surface-container-low);
    cursor: pointer;
    transition: border-color var(--m3-easing-fast);
  }

  .dropzone:hover {
    border-color: var(--m3c-primary);
  }

  .dropzone input {
    display: none;
  }

  .fairplay-note {
    margin-top: 1rem;
    display: flex;
    align-items: flex-start;
    gap: 0.6rem;
    font-size: 0.84rem;
    color: var(--m3c-on-surface-variant);
  }

  .cards-section {
    display: grid;
    gap: 0.85rem;
  }

  .coaching-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    gap: 1rem;
  }

  .card-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 0.5rem;
  }

  .severity-tag {
    font-size: 0.75rem;
    padding: 0.2rem 0.55rem;
    border-radius: var(--m3-shape-full);
    background: var(--m3c-error-container);
    color: var(--m3c-on-error-container);
  }

  .epfc {
    margin: 0;
    display: grid;
    gap: 0.6rem;
  }

  .epfc dt {
    font-size: 0.75rem;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--m3c-secondary);
  }

  .epfc dd {
    margin: 0.15rem 0 0;
    font-size: 0.9rem;
    color: var(--m3c-on-surface);
  }

  .epfc ul {
    margin: 0;
    padding-left: 1.1rem;
    font-size: 0.8rem;
    color: var(--m3c-on-surface-variant);
  }

  .won-back-note {
    margin-top: 0.85rem;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    padding: 0.6rem 0.85rem;
    border-radius: var(--m3-shape-medium);
    background: #27204a;
    color: #ede9fe;
    border: 1px solid var(--pa-grade-won-back);
    font-size: 0.84rem;
  }

  .feedback-bar {
    margin-top: 1rem;
    padding-top: 0.85rem;
    border-top: 1px solid var(--m3c-outline-variant);
    display: grid;
    gap: 0.45rem;
  }

  .feedback-caption {
    font-size: 0.72rem;
    color: var(--m3c-on-surface-variant);
  }

  .feedback-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
  }
</style>
