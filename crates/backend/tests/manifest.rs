use backend::{profile_debug_assertions, read_target_name_opt};

#[test]
fn lib_name_gewinnt() {
    let t = "[package]\nname = \"pkg\"\n\n[lib]\nname = \"mylib\"\n";
    assert_eq!(
        read_target_name_opt(t, true, false).expect("toml"),
        Some(String::from("mylib"))
    );
}

#[test]
fn bin_name_bei_bin_only() {
    let t = "[package]\nname = \"pkg\"\n\n[[bin]]\nname = \"tool\"\npath = \"src/main.rs\"\n";
    assert_eq!(
        read_target_name_opt(t, false, true).expect("toml"),
        Some(String::from("tool"))
    );
    assert_eq!(
        read_target_name_opt(t, true, true).expect("toml"),
        None,
        "lib hat vorrang"
    );
}

#[test]
fn ohne_target_name_kein_override() {
    let t = "[package]\nname = \"pkg\"\n";
    assert_eq!(read_target_name_opt(t, true, false).expect("toml"), None);
    assert_eq!(read_target_name_opt(t, false, true).expect("toml"), None);
}

#[test]
fn profil_debug_assertions() {
    let t = "[package]\nname = \"p\"\n\n[profile.dev]\ndebug-assertions = false\n\n[profile.release]\ndebug-assertions = true\n";
    assert!(!profile_debug_assertions(t, false).expect("toml"));
    assert!(profile_debug_assertions(t, true).expect("toml"));
    let d = "[package]\nname = \"p\"\n";
    assert!(profile_debug_assertions(d, false).expect("toml"));
    assert!(!profile_debug_assertions(d, true).expect("toml"));
}
