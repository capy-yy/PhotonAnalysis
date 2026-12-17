use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use photon_schema::{AnalysisResult, FightRecording, SCHEMA_VERSION};

#[derive(Debug, Parser)]
#[command(
    name = "photon-cli",
    about = "PhotonAnalysis CLI for fight validation, analysis, and schema inspection"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Validate a canonical .fight.json file against photon-schema invariants
    Validate { path: PathBuf },
    /// Analyze a canonical .fight.json file and print AnalysisResult JSON
    Analyze {
        path: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
    /// Emit schemars-derived reference JSON schemas into a directory
    EmitSchemas { dir: PathBuf },
}

fn validate_fight_path(path: &Path) -> Result<FightRecording, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("failed to read `{}`: {e}", path.display()))?;
    let fight: FightRecording = serde_json::from_str(&raw)
        .map_err(|e| format!("invalid fight JSON in `{}`: {e}", path.display()))?;

    if fight.schema_version != SCHEMA_VERSION {
        return Err(format!(
            "unsupported schema_version `{}`; expected `{SCHEMA_VERSION}`",
            fight.schema_version
        ));
    }
    if fight.participants.len() < 2 {
        return Err("fight must contain at least 2 participants".to_string());
    }
    for pair in fight.events.windows(2) {
        if pair[0].t_ms > pair[1].t_ms {
            return Err(format!(
                "non-monotonic event timestamps between seq {} ({} ms) and seq {} ({} ms)",
                pair[0].seq, pair[0].t_ms, pair[1].seq, pair[1].t_ms
            ));
        }
    }
    Ok(fight)
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Commands::Validate { path } => {
            let fight = validate_fight_path(&path)?;
            println!(
                "OK: `{}` (fight_id={}, mode={:?}, events={}, snapshots={})",
                path.display(),
                fight.fight_id,
                fight.metadata.mode,
                fight.events.len(),
                fight.snapshots.len()
            );
            Ok(())
        }
        Commands::Analyze { path, pretty } => {
            let fight = validate_fight_path(&path)?;
            let analysis = photon_core::analyze_fight(&fight).map_err(|e| e.to_string())?;
            let json = if pretty {
                serde_json::to_string_pretty(&analysis)
            } else {
                serde_json::to_string(&analysis)
            }
            .map_err(|e| e.to_string())?;
            println!("{json}");
            Ok(())
        }
        Commands::EmitSchemas { dir } => {
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let fight_schema = schemars::schema_for!(FightRecording);
            let analysis_schema = schemars::schema_for!(AnalysisResult);

            fs::write(
                dir.join("fight.generated.schema.json"),
                serde_json::to_string_pretty(&fight_schema).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
            fs::write(
                dir.join("analysis.generated.schema.json"),
                serde_json::to_string_pretty(&analysis_schema).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;

            println!(
                "Emitted generated reference schemas into `{}`",
                dir.display()
            );
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_validates_and_analyzes_golden_fixture() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/sample-diasmp-001.fight.json");
        let fight = validate_fight_path(&fixture).expect("fixture should validate");
        let analysis = photon_core::analyze_fight(&fight).expect("analysis should succeed");
        assert_eq!(analysis.fight_id, "sample-diasmp-001");
    }
}
