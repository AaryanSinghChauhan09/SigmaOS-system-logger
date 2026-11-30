use std::env; use std::fs; use std::path::PathBuf;
fn state_path() -> PathBuf { dirs::state_dir().map(|p| p.join("sigmaos/log.json")).unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/log.json")) }
fn load() -> sigmaos_system_logger::LogConfig {
    let path = state_path();
    if path.exists() { sigmaos_system_logger::LogConfig::from_json(&fs::read_to_string(&path).unwrap()).unwrap_or_else(|_| sigmaos_system_logger::LogConfig::new()) }
    else { sigmaos_system_logger::LogConfig::new() }
}
fn save(cfg: &sigmaos_system_logger::LogConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { eprintln!("usage: sigmaos-system-logger <command>\ncommands: add list clear path"); return Ok(()); }
    match args[0].as_str() {
        "add" => {
            if args.len() < 4 { return Err("usage: sigmaos-system-logger add <level> <message>".into()); }
            let mut cfg = load();
            let ts = chrono::Utc::now().to_rfc3339();
            cfg.add_entry(sigmaos_system_logger::LogEntry { timestamp: ts, level: args[1].clone(), message: args[2..].join(" ") })?;
            save(&cfg)?;
            println!("entry added");
        }
        "list" => { for entry in load().list_entries() { println!("[{}] {}: {}", entry.timestamp, entry.level, entry.message); } }
        "clear" => { let cfg = sigmaos_system_logger::LogConfig::new(); save(&cfg)?; println!("log cleared"); }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
