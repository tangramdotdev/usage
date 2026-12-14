#![cfg(feature = "spec")]
use std::ffi::OsStr;

#[derive(Debug, PartialEq, usage_rs::ArgGroup)]
#[usage(multiple)]
enum Argument {
    #[usage(short = 'a', allow_hyphen_values)]
    String(String),
    #[usage(short = 'A', allow_hyphen_values)]
    Value(String),
}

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
    #[usage(arg_group)]
    arguments: Vec<Argument>,
    #[usage(long)]
    verbose: bool,
    #[usage(index = 2, trailing_var_arg)]
    trailing: Vec<String>,
    #[usage(index = 1, double_dash = "automatic", value_terminator = "--")]
    target: Option<String>,
    #[usage(long, parse_with = hexadecimal)]
    number: Option<u32>,
}

fn hexadecimal(value: &str) -> Result<u32, std::num::ParseIntError> {
    u32::from_str_radix(value, 16)
}

fn parse(words: &[&str]) -> Run {
    let Command::Run(run) = Cli::parse_from(&words.iter().map(OsStr::new).collect::<Vec<_>>())
        .unwrap()
        .command;
    run
}

#[test]
fn ordered_values() {
    let run = parse(&[
        "run", "--number", "ff", "-a", "--help", "--value", "-3", "--string", "x", "-A", "--",
        "target", "-a", "--help",
    ]);
    assert_eq!(run.number, Some(255));
    assert_eq!(
        run.arguments,
        [
            Argument::String("--help".into()),
            Argument::Value("-3".into()),
            Argument::String("x".into()),
            Argument::Value("--".into())
        ]
    );
    assert_eq!(run.trailing, ["-a", "--help"]);
}

#[test]
fn forwarding() {
    assert_eq!(parse(&["-"]).target.as_deref(), Some("-"));
    for prefix in [&["run"][..], &[]] {
        let run = parse(&[prefix, &["--", "-c"]].concat());
        assert!(run.target.is_none());
        assert_eq!(run.trailing, ["-c"]);
        for (args, expected) in [
            (&["--help"][..], &["--help"][..]),
            (&["--", "--help"], &["--help"]),
            (&["first", "--"], &["first", "--"]),
            (&["--", "--"], &["--"]),
        ] {
            let run = parse(&[prefix, &["target"], args].concat());
            assert_eq!(run.target.as_deref(), Some("target"));
            assert_eq!(run.trailing, expected);
        }
    }
}

#[test]
fn switches_reject_attached_values() {
    assert!(Cli::parse_from(&["run", "--verbose=false"].map(OsStr::new)).is_err());
    assert!(parse(&["run", "--verbose"]).verbose);
}
