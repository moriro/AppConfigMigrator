fn main() {
    tauri_build::build();

    // Link the generated Windows Common Controls v6 manifest into integration test binaries
    // so `tauri` / `tauri-plugin-dialog` DLL imports resolve cleanly during `cargo test`.
    #[cfg(target_os = "windows")]
    if let Ok(out_dir) = std::env::var("OUT_DIR") {
        let gnu_res = std::path::Path::new(&out_dir).join("libresource.a");
        if gnu_res.exists() {
            println!("cargo:rustc-link-arg-tests={}", gnu_res.display());
        }
        let msvc_res = std::path::Path::new(&out_dir).join("resource.lib");
        if msvc_res.exists() {
            println!("cargo:rustc-link-arg-tests={}", msvc_res.display());
        }
    }
}
