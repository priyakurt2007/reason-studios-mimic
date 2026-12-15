//! Minimal command-line interface for the Reason Studios Mimic helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Reason Studios Mimic v2.8.4 - Windows helper\n\
     \n\
     USAGE:\n\
         reason-studios-mimic-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Reason Studios Mimic\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Reason Studios Mimic and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
