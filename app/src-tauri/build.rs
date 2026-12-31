//! The list of permissions is the only list of commands: what is not in it does not exist for the interface.
//! A test in `app/service` compares it with the commands that the engine offers.

fn main() {
    let text = std::fs::read_to_string("capabilities/main.json").expect("the permissions exist");
    let main: serde_json::Value = serde_json::from_str(&text).expect("the permissions are JSON");
    let names = main["permissions"].as_array().expect("a list of permissions");
    let names: Vec<&str> = names.iter().map(|n| n.as_str().and_then(|n| n.strip_prefix("allow-")).expect("allow- and a command")).collect();
    let names: Vec<&str> = names.into_iter().map(|n| &*n.replace('-', "_").leak()).collect();
    let commands = tauri_build::AppManifest::new().commands(names.leak());
    // Windows loads the libraries of a program before its first line runs. This flag makes it take them from System32, and not from
    // the folder of the program, which is often "Downloads". The rest is in `only_system_libraries`.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    }
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands)).expect("the build settings are valid");
}
