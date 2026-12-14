#![cfg(feature = "spec")]
use std::ffi::OsStr;

#[derive(Debug, usage_rs::Cli)]
#[usage(bin = "wrapper")]
struct Cli {
    #[usage(double_dash = "automatic", value_terminator = "--")]
    target: Option<String>,
    #[usage(trailing_var_arg)]
    args: Vec<String>,
}

#[test]
fn a_separator_skips_the_optional_target() {
    let cli = Cli::parse_from(&["--", "-c"].map(OsStr::new)).unwrap();
    assert!(cli.target.is_none());
    assert_eq!(cli.args, ["-c"]);
    for words in [&["target", "--help"][..], &["target", "--", "--help"]] {
        let cli = Cli::parse_from(&words.iter().map(OsStr::new).collect::<Vec<_>>()).unwrap();
        assert_eq!(cli.target.as_deref(), Some("target"));
        assert_eq!(cli.args, ["--help"]);
    }
}
