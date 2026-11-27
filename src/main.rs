use clap::{Parser, Subcommand};
use sigmaos_waterfox::{PrivacyMode, WaterfoxProfile, WaterfoxProfileManager};
use std::process;

#[derive(Parser)]
#[command(name = "sigmaos-waterfox", about = "Waterfox profile manager")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print generated user.js for strict privacy mode
    UserJs,
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::UserJs => {
            let mut mgr = WaterfoxProfileManager::new();
            let prof = WaterfoxProfile::new("sigma-strict", "Profiles/sigma", PrivacyMode::Strict)
                .unwrap_or_else(|e| {
                    eprintln!("Error: {}", e);
                    process::exit(1);
                });
            let _ = mgr.add_profile(prof);
            print!("{}", mgr.get_profile("sigma-strict").unwrap().render_user_js());
        }
    }
}
