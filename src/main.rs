use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    match (args.next(), args.next(), args.next()) {
        (Some(command), Some(path), None) if command == "validate" => {
            match rustext::Config::load(path) {
                Ok(config) => {
                    println!(
                        "Configuration is valid ({} menu items).",
                        config.menus.len()
                    );
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("Configuration error: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("Usage: rustext validate <config.toml>");
            ExitCode::from(2)
        }
    }
}
