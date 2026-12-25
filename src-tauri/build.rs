fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new().commands(&["show_context_menu"]),
        ),
    )
    .expect("error al ejecutar tauri-build");
}
