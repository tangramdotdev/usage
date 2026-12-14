#![cfg(feature = "spec")]
use std::ffi::OsStr;

#[derive(Debug, usage_rs::Cli)]
#[usage(bin = "wrapper", unknown_flags = "error")]
struct Cli {
    #[usage(long)]
    verbose: bool,
}

#[test]
fn switches_reject_attached_values() {
    assert!(Cli::parse_from(&["--verbose=false"].map(OsStr::new)).is_err());
    assert!(Cli::parse_from(&["--verbose="].map(OsStr::new)).is_err());
    assert!(
        Cli::parse_from(&["--verbose"].map(OsStr::new))
            .unwrap()
            .verbose
    );
}
