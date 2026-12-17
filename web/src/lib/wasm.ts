import init, {
  analyze_fight_json,
  mode_capabilities_json,
  parse_and_analyze_replay,
  schema_version
} from './wasm-pkg/photon_wasm.js';
import type { AnalysisResult, FightRecording, GameMode, ModeCapabilities } from './types';

let initPromise: Promise<void> | null = null;

export async function ensureWasmReady(): Promise<void> {
  if (!initPromise) {
    initPromise = init().then(() => undefined);
  }
  return initPromise;
}

export async function getSchemaVersion(): Promise<string> {
  await ensureWasmReady();
  return schema_version();
}

export async function getModeCapabilities(mode: GameMode): Promise<ModeCapabilities> {
  await ensureWasmReady();
  return JSON.parse(mode_capabilities_json(mode)) as ModeCapabilities;
}

export async function analyzeFight(fight: FightRecording): Promise<AnalysisResult> {
  await ensureWasmReady();
  return JSON.parse(analyze_fight_json(JSON.stringify(fight))) as AnalysisResult;
}

export async function parseAndAnalyzeReplay(
  filename: string,
  bytes: Uint8Array
): Promise<AnalysisResult> {
  await ensureWasmReady();
  return JSON.parse(parse_and_analyze_replay(filename, bytes)) as AnalysisResult;
}
