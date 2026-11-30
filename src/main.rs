//! sigma-atomic — SigmaOS atomic A/B root slot manager CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_atomic_root::SlotManager`. State persists as JSON
//! under `$XDG_STATE_HOME/sigmaos/atomic-root.json`.

use sigmaos_atomic_root::{RootSpec, SlotLabel, SlotManager};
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
    base.join("sigmaos/atomic-root.json")
}

fn load() -> SlotManager {
    if let Ok(text) = fs::read_to_string(state_path()) {
        if let Ok(m) = serde_json::from_str::<SlotManager>(&text) {
            return m;
        }
    }
    SlotManager::new()
}

fn save(mgr: &SlotManager) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(mgr).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn parse_slot(s: &str) -> Result<SlotLabel, String> {
    match s.to_uppercase().as_str() {
        "A" => Ok(SlotLabel::A),
        "B" => Ok(SlotLabel::B),
        other => Err(format!("invalid slot '{other}' (expected A or B)")),
    }
}

fn usage() -> ! {
    eprintln!("usage: sigma-atomic <command> [args]");
    eprintln!("commands:");
    eprintln!("  status                          show active slot and specs");
    eprintln!("  register <A|B> <path> <hash>    populate a slot");
    eprintln!("  update <A|B> <path> <hash>      replace a slot's spec");
    eprintln!("  switch                          atomically switch active root");
    eprintln!("  verify <A|B> <actual-hash>       verify a slot's recorded hash");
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
            "status" => {
                println!("active slot: {}", mgr.active_slot().as_str());
                for label in [SlotLabel::A, SlotLabel::B] {
                    match mgr.spec_for(label) {
                        Ok(spec) => println!(
                            "slot {}: path={} hash={}",
                            label.as_str(),
                            spec.path.display(),
                            spec.hash
                        ),
                        Err(_) => println!("slot {}: (empty)", label.as_str()),
                    }
                }
                println!("state: {}", state_path().display());
            }
            "register" => {
                if args.len() != 4 {
                    return Err("usage: sigma-atomic register <A|B> <path> <hash>".into());
                }
                let spec = RootSpec {
                    slot: parse_slot(&args[1])?,
                    path: PathBuf::from(&args[2]),
                    hash: args[3].clone(),
                };
                mgr.register_slot(spec).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("registered slot {}", args[1].to_uppercase());
            }
            "update" => {
                if args.len() != 4 {
                    return Err("usage: sigma-atomic update <A|B> <path> <hash>".into());
                }
                let spec = RootSpec {
                    slot: parse_slot(&args[1])?,
                    path: PathBuf::from(&args[2]),
                    hash: args[3].clone(),
                };
                mgr.update_slot(spec);
                save(&mgr)?;
                println!("updated slot {}", args[1].to_uppercase());
            }
            "switch" => {
                let now = mgr.atomic_switch_root().map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("active slot is now {}", now.as_str());
            }
            "verify" => {
                if args.len() != 3 {
                    return Err("usage: sigma-atomic verify <A|B> <actual-hash>".into());
                }
                let slot = parse_slot(&args[1])?;
                mgr.verify_slot_hash(slot, &args[2])
                    .map_err(|e| e.to_string())?;
                println!("slot {} hash OK", args[1].to_uppercase());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigma-atomic: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
