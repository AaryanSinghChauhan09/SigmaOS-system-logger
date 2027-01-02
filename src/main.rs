#![forbid(unsafe_code)]

use sigmaos_system_logger::{LogCategory, LogFileConfig, LogLevel, SystemLogger};
use std::path::PathBuf;
use std::process;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  log <level> <category> <source> <message> - Log a message");
        eprintln!("  debug <category> <source> <message> - Log debug message");
        eprintln!("  info <category> <source> <message> - Log info message");
        eprintln!("  warn <category> <source> <message> - Log warning message");
        eprintln!("  error <category> <source> <message> - Log error message");
        eprintln!("  fatal <category> <source> <message> - Log fatal message");
        eprintln!("  list - List all log entries");
        eprintln!("  list-by-level <level> - List entries by level");
        eprintln!("  list-by-category <category> - List entries by category");
        eprintln!("  search <query> - Search log entries");
        eprintln!("  set-min-level <level> - Set minimum log level");
        eprintln!("  add-category <category> - Add log category");
        eprintln!("  remove-category <category> - Remove log category");
        eprintln!("  add-log-file <name> <path> - Add log file configuration");
        eprintln!("  remove-log-file <name> - Remove log file configuration");
        eprintln!("  export <path> - Export logs to file");
        eprintln!("  import <path> - Import logs from file");
        eprintln!("  clear - Clear all log entries");
        process::exit(1);
    }

    let config_path = dirs::state_dir()
        .map(|p| p.join("sigmaos/logs.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/logs.json"));

    let mut logger = match SystemLogger::new(config_path) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to initialize system logger: {}", e);
            process::exit(1);
        }
    };

    let result = match args[1].as_str() {
        "log" => {
            if args.len() < 6 {
                eprintln!(
                    "Usage: {} log <level> <category> <source> <message>",
                    args[0]
                );
                process::exit(1);
            }
            let level = match LogLevel::from_str(&args[2]) {
                Some(l) => l,
                None => {
                    eprintln!("Invalid log level. Use: DEBUG, INFO, WARN, ERROR, FATAL");
                    process::exit(1);
                }
            };
            let category = LogCategory::from_str(&args[3]);
            let source = &args[4];
            let message = &args[5];
            logger.log(level, category, source.clone(), message.clone())?;
            logger.save()?;
            println!("Log entry added successfully");
            Ok(())
        }
        "debug" => {
            if args.len() < 5 {
                eprintln!("Usage: {} debug <category> <source> <message>", args[0]);
                process::exit(1);
            }
            let category = LogCategory::from_str(&args[2]);
            let source = &args[3];
            let message = &args[4];
            logger.debug(category, source.clone(), message.clone())?;
            logger.save()?;
            println!("Debug log added successfully");
            Ok(())
        }
        "info" => {
            if args.len() < 5 {
                eprintln!("Usage: {} info <category> <source> <message>", args[0]);
                process::exit(1);
            }
            let category = LogCategory::from_str(&args[2]);
            let source = &args[3];
            let message = &args[4];
            logger.info(category, source.clone(), message.clone())?;
            logger.save()?;
            println!("Info log added successfully");
            Ok(())
        }
        "warn" => {
            if args.len() < 5 {
                eprintln!("Usage: {} warn <category> <source> <message>", args[0]);
                process::exit(1);
            }
            let category = LogCategory::from_str(&args[2]);
            let source = &args[3];
            let message = &args[4];
            logger.warn(category, source.clone(), message.clone())?;
            logger.save()?;
            println!("Warning log added successfully");
            Ok(())
        }
        "error" => {
            if args.len() < 5 {
                eprintln!("Usage: {} error <category> <source> <message>", args[0]);
                process::exit(1);
            }
            let category = LogCategory::from_str(&args[2]);
            let source = &args[3];
            let message = &args[4];
            logger.error(category, source.clone(), message.clone())?;
            logger.save()?;
            println!("Error log added successfully");
            Ok(())
        }
        "fatal" => {
            if args.len() < 5 {
                eprintln!("Usage: {} fatal <category> <source> <message>", args[0]);
                process::exit(1);
            }
            let category = LogCategory::from_str(&args[2]);
            let source = &args[3];
            let message = &args[4];
            logger.fatal(category, source.clone(), message.clone())?;
            logger.save()?;
            println!("Fatal log added successfully");
            Ok(())
        }
        "list" => {
            let entries = logger.list_entries();
            println!("Log Entries:");
            for entry in entries {
                println!("{}", entry.format());
            }
            Ok(())
        }
        "list-by-level" => {
            if args.len() < 3 {
                eprintln!("Usage: {} list-by-level <level>", args[0]);
                process::exit(1);
            }
            let level = match LogLevel::from_str(&args[2]) {
                Some(l) => l,
                None => {
                    eprintln!("Invalid log level");
                    process::exit(1);
                }
            };
            let entries = logger.list_entries_by_level(&level);
            println!("Log entries with level {}:", level.as_str());
            for entry in entries {
                println!("{}", entry.format());
            }
            Ok(())
        }
        "list-by-category" => {
            if args.len() < 3 {
                eprintln!("Usage: {} list-by-category <category>", args[0]);
                process::exit(1);
            }
            let category = LogCategory::from_str(&args[2]);
            let entries = logger.list_entries_by_category(&category);
            println!("Log entries with category {}:", category.as_str());
            for entry in entries {
                println!("{}", entry.format());
            }
            Ok(())
        }
        "search" => {
            if args.len() < 3 {
                eprintln!("Usage: {} search <query>", args[0]);
                process::exit(1);
            }
            let results = logger.search_entries(&args[2]);
            println!("Search results for '{}':", args[2]);
            for entry in results {
                println!("{}", entry.format());
            }
            Ok(())
        }
        "set-min-level" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-min-level <level>", args[0]);
                process::exit(1);
            }
            let level = match LogLevel::from_str(&args[2]) {
                Some(l) => l,
                None => {
                    eprintln!("Invalid log level");
                    process::exit(1);
                }
            };
            logger.config.set_min_level(level.clone());
            logger.save()?;
            println!("Minimum log level set to {}", level.as_str());
            Ok(())
        }
        "add-category" => {
            if args.len() < 3 {
                eprintln!("Usage: {} add-category <category>", args[0]);
                process::exit(1);
            }
            let category = LogCategory::from_str(&args[2]);
            logger.config.add_category(category);
            logger.save()?;
            println!("Category added successfully");
            Ok(())
        }
        "remove-category" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-category <category>", args[0]);
                process::exit(1);
            }
            let category = LogCategory::from_str(&args[2]);
            logger.config.remove_category(&category);
            logger.save()?;
            println!("Category removed successfully");
            Ok(())
        }
        "add-log-file" => {
            if args.len() < 4 {
                eprintln!("Usage: {} add-log-file <name> <path>", args[0]);
                process::exit(1);
            }
            let config = LogFileConfig::new(args[3].clone());
            logger.config.add_log_file(args[2].clone(), config);
            logger.save()?;
            println!("Log file configuration added successfully");
            Ok(())
        }
        "remove-log-file" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-log-file <name>", args[0]);
                process::exit(1);
            }
            logger.config.remove_log_file(&args[2]);
            logger.save()?;
            println!("Log file configuration removed successfully");
            Ok(())
        }
        "export" => {
            if args.len() < 3 {
                eprintln!("Usage: {} export <path>", args[0]);
                process::exit(1);
            }
            logger.export_logs(&args[2])?;
            println!("Logs exported successfully to {}", args[2]);
            Ok(())
        }
        "import" => {
            if args.len() < 3 {
                eprintln!("Usage: {} import <path>", args[0]);
                process::exit(1);
            }
            let count = logger.import_logs(&args[2])?;
            logger.save()?;
            println!("Imported {} log entries from {}", count, args[2]);
            Ok(())
        }
        "clear" => {
            logger.config.clear_entries();
            logger.save()?;
            println!("All log entries cleared");
            Ok(())
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    };

    result
}
