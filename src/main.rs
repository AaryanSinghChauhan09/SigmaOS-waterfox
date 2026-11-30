//! sigmaos-waterfox — SigmaOS Waterfox hardened profile manager CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_waterfox::WaterfoxProfileManager`.
//! State persists as JSON under `$XDG_STATE_HOME/sigmaos/waterfox.json`.

use sigmaos_waterfox::{PrefValue, PrivacyMode, WaterfoxProfile, WaterfoxProfileManager};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/waterfox.json")
}

fn load() -> WaterfoxProfileManager {
    if let Ok(text) = fs::read_to_string(state_path()) {
        if let Ok(m) = serde_json::from_str::<WaterfoxProfileManager>(&text) {
            return m;
        }
    }
    WaterfoxProfileManager::new()
}

fn save(mgr: &WaterfoxProfileManager) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(mgr).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn parse_privacy(s: &str) -> Result<PrivacyMode, String> {
    match s.to_lowercase().as_str() {
        "standard" => Ok(PrivacyMode::Standard),
        "enhanced" => Ok(PrivacyMode::Enhanced),
        "strict" => Ok(PrivacyMode::Strict),
        other => Err(format!(
            "invalid privacy mode '{other}' (standard|enhanced|strict)"
        )),
    }
}

fn parse_pref(s: &str) -> PrefValue {
    if s == "true" {
        PrefValue::Bool(true)
    } else if s == "false" {
        PrefValue::Bool(false)
    } else if let Ok(i) = s.parse::<i64>() {
        PrefValue::Int(i)
    } else {
        PrefValue::Str(s.to_string())
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-waterfox <command> [args]");
    eprintln!("commands:");
    eprintln!("  list                                     list profiles");
    eprintln!("  add <name> <path> <privacy>             add profile (standard|enhanced|strict)");
    eprintln!("  pref <profile> <key> <value>            set a preference");
    eprintln!("  prefs <profile>                         render user.js");
    eprintln!("  ini                                      render profiles.ini");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut mgr = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "list" => {
                for p in mgr.profiles() {
                    println!(
                        "{} [{}] {}",
                        if p.is_default { "*" } else { " " },
                        format!("{:?}", p.privacy_mode),
                        p.name
                    );
                }
            }
            "add" => {
                if args.len() != 4 {
                    return Err("usage: sigmaos-waterfox add <name> <path> <privacy>".into());
                }
                let privacy = parse_privacy(&args[3])?;
                let p =
                    WaterfoxProfile::new(&args[1], &args[2], privacy).map_err(|e| e.to_string())?;
                mgr.add_profile(p).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("added profile '{}'", args[1]);
            }
            "pref" => {
                if args.len() != 4 {
                    return Err("usage: sigmaos-waterfox pref <profile> <key> <value>".into());
                }
                let value = parse_pref(&args[3]);
                mgr.get_profile_mut(&args[1])
                    .map_err(|e| e.to_string())?
                    .set_pref(&args[2], value)
                    .map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("set {} = {}", args[2], args[3]);
            }
            "prefs" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-waterfox prefs <profile>".into());
                }
                print!(
                    "{}",
                    mgr.get_profile(&args[1])
                        .map_err(|e| e.to_string())?
                        .render_user_js()
                );
            }
            "ini" => print!("{}", mgr.render_profiles_ini()),
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-waterfox: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
