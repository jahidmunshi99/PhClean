fn main() {
    // Only listed commands exist, and capabilities/main.json grants them to one window.
    let commands = tauri_build::AppManifest::new().commands(&["report"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands)).expect("the build settings are valid");
}
