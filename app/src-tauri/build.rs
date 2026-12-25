//! The list of permissions is the only list of commands: what is not in it does not exist for the interface.
//! A test in `app/service` compares it with the commands that the engine offers.

fn main() {
    let text = std::fs::read_to_string("capabilities/main.json").expect("the permissions exist");
    let main: serde_json::Value = serde_json::from_str(&text).expect("the permissions are JSON");
    let names = main["permissions"].as_array().expect("a list of permissions");
    let names: Vec<&str> = names.iter().map(|n| n.as_str().and_then(|n| n.strip_prefix("allow-")).expect("allow- and a command")).collect();
    let names: Vec<&str> = names.into_iter().map(|n| &*n.replace('-', "_").leak()).collect();
    let commands = tauri_build::AppManifest::new().commands(names.leak());
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands)).expect("the build settings are valid");
}
