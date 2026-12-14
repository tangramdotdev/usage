#![cfg(feature = "spec")]
use std::ffi::OsStr;

#[derive(Debug, usage_rs::Cli)]
#[usage(bin = "copy")]
struct Cli {
    #[usage(index = 2)]
    destination: String,
    #[usage(long)]
    overwrite: bool,
    #[usage(index = 1)]
    source: String,
}

#[test]
fn positionals_follow_their_indices() {
    let cli = Cli::parse_from(&["from", "--overwrite", "to"].map(OsStr::new)).unwrap();
    assert_eq!(cli.source, "from");
    assert_eq!(cli.destination, "to");
    assert!(cli.overwrite);
}
