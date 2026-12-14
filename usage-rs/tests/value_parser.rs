#![cfg(feature = "spec")]
use std::ffi::OsStr;

#[derive(Debug, usage_rs::Cli)]
#[usage(bin = "convert")]
struct Cli {
    #[usage(long, value_parser = hexadecimal)]
    number: Option<u32>,
    #[usage(value_parser = nonempty)]
    path: std::path::PathBuf,
}

fn hexadecimal(value: &str) -> Result<u32, std::num::ParseIntError> {
    u32::from_str_radix(value, 16)
}

fn nonempty(value: &OsStr) -> Result<std::path::PathBuf, &'static str> {
    if value.is_empty() {
        return Err("empty path");
    }
    Ok(value.into())
}

#[test]
fn custom_scalar_conversion() {
    let cli = Cli::parse_from(&["--number", "ff", "file"].map(OsStr::new)).unwrap();
    assert_eq!(cli.number, Some(255));
    assert_eq!(cli.path, std::path::Path::new("file"));
    assert!(Cli::parse_from(&["--number", "zz", "file"].map(OsStr::new)).is_err());
    assert!(Cli::parse_from(&[""].map(OsStr::new)).is_err());
}
