use musutils::{NAME, VERSION};

#[test]
fn package_constants_match_cargo_metadata() {
    assert_eq!(NAME, env!("CARGO_PKG_NAME"));
    assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
}
