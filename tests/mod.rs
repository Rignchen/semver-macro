use semver::Version;
use semver_macro::{env_version, version};

#[test]
fn it_parses_from_string_literals() {
    const V: Version = version!("1.2.3");
    assert_eq!(V, "1.2.3".parse().unwrap());
}

#[test]
fn it_parses_from_string_literals_with_pre_release() {
    let v: Version = version!("1.2.3-alpha");
    assert_eq!(v, "1.2.3-alpha".parse().unwrap());
}

#[test]
fn it_parses_from_string_literals_with_build_metadata() {
    let v: Version = version!("1.2.3-alpha+tests");
    assert_eq!(v, "1.2.3-alpha+tests".parse().unwrap());
}

#[test]
fn it_parses_from_env_var() {
    const V: Version = env_version!("CARGO_PKG_VERSION");
    assert_eq!(V, std::env!("CARGO_PKG_VERSION").parse().unwrap());
}
