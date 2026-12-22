use musutils::{NAME, VERSION};

#[test]
fn package_constants_match_cargo_metadata() {
    assert_eq!(NAME, env!("CARGO_PKG_NAME"));
    assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
}

#[test]
fn available_modules_matches_enabled_features() {
    let names: Vec<_> = musutils::available_modules()
        .into_iter()
        .map(|module| module.name)
        .collect();

    #[cfg(feature = "color")]
    assert!(names.contains(&"color"));
    #[cfg(feature = "fs")]
    assert!(names.contains(&"fs"));
    #[cfg(feature = "http")]
    assert!(names.contains(&"http"));
    #[cfg(feature = "os")]
    assert!(names.contains(&"os"));
    #[cfg(feature = "types")]
    assert!(names.contains(&"types"));
    #[cfg(feature = "vec")]
    assert!(names.contains(&"vec"));

    assert_eq!(
        names.len(),
        cfg!(feature = "color") as usize
            + cfg!(feature = "fs") as usize
            + cfg!(feature = "http") as usize
            + cfg!(feature = "os") as usize
            + cfg!(feature = "types") as usize
            + cfg!(feature = "vec") as usize
    );
}
