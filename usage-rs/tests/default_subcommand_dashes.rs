#![cfg(feature = "spec")]
use std::ffi::OsStr;

#[derive(Debug, usage_rs::Cli)]
#[usage(bin = "wrapper", default_subcommand = "run", unknown_flags = "error")]
struct Cli {
    #[usage(subcommand)]
    command: Command,
}

#[derive(Debug, usage_rs::Subcommands)]
enum Command {
    Run(Run),
}

#[derive(Debug, usage_rs::Args)]
struct Run {
    args: Vec<String>,
}

#[test]
fn a_lone_dash_selects_the_default() {
    let Command::Run(run) = Cli::parse_from(&["-"].map(OsStr::new)).unwrap().command;
    assert_eq!(run.args, ["-"]);
}

#[test]
fn a_separator_protects_the_default_commands_arguments() {
    let Command::Run(run) = Cli::parse_from(&["--", "--help"].map(OsStr::new))
        .unwrap()
        .command;
    assert_eq!(run.args, ["--help"]);
}
