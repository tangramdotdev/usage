#![cfg(feature = "spec")]
use std::ffi::OsStr;

#[derive(Debug, usage_rs::Cli)]
#[usage(bin = "wrapper")]
struct Cli {
    #[usage(double_dash = "automatic")]
    target: String,
    #[usage(trailing_var_arg)]
    args: Vec<String>,
}

#[test]
fn a_separator_inside_forwarded_arguments_is_data() {
    let cli = Cli::parse_from(&["target", "first", "--", "--help"].map(OsStr::new)).unwrap();
    assert_eq!(cli.target, "target");
    assert_eq!(cli.args, ["first", "--", "--help"]);
    let cli = Cli::parse_from(&["target", "--", "--help"].map(OsStr::new)).unwrap();
    assert_eq!(cli.args, ["--help"]);
}
