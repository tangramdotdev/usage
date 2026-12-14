#![cfg(feature = "spec")]
use std::ffi::OsStr;

#[derive(Debug, PartialEq, usage_rs::ArgGroup)]
#[usage(multiple)]
enum Argument {
    #[usage(short = 'a', allow_hyphen_values)]
    String(String),
    #[usage(short = 'A', allow_hyphen_values)]
    Value(i64),
}

#[derive(Debug, usage_rs::Cli)]
#[usage(bin = "wrapper")]
struct Cli {
    #[usage(arg_group)]
    arguments: Vec<Argument>,
}

#[test]
fn ordered_hyphen_values() {
    let cli = Cli::parse_from(
        &[
            "-a", "--help", "--value", "-3", "--string", "--", "-A", "-1",
        ]
        .map(OsStr::new),
    )
    .unwrap();
    assert_eq!(
        cli.arguments,
        [
            Argument::String("--help".into()),
            Argument::Value(-3),
            Argument::String("--".into()),
            Argument::Value(-1)
        ]
    );
}
