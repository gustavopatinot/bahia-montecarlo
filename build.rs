use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/macos_window.m");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    if target_os == "macos" {
        let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR no definido"));
        let obj = out_dir.join("macos_window.o");
        let lib = out_dir.join("libmacos_window.a");

        let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
        let arch_flag = match target_arch.as_str() {
            "aarch64" => "arm64",
            "x86_64" => "x86_64",
            other => other,
        };

        let cc = env::var("CC").unwrap_or_else(|_| "clang".to_string());
        let status = Command::new(&cc)
            .args([
                "-c",
                "src/macos_window.m",
                "-o",
                obj.to_str().expect("ruta obj inválida"),
                "-O2",
                "-arch",
                arch_flag,
                "-fno-objc-arc",
                "-Wno-deprecated-declarations",
            ])
            .status()
            .expect("No se pudo invocar clang para compilar el backend Cocoa de macOS");

        assert!(
            status.success(),
            "Falló la compilación del backend nativo Cocoa (src/macos_window.m)"
        );

        let ar_status = Command::new("ar")
            .args([
                "rcs",
                lib.to_str().expect("ruta lib inválida"),
                obj.to_str().expect("ruta obj inválida"),
            ])
            .status()
            .expect("No se pudo ejecutar 'ar' para empaquetar libmacos_window.a");

        assert!(
            ar_status.success(),
            "Falló el empaquetado estático de libmacos_window.a"
        );

        println!("cargo:rustc-link-search=native={}", out_dir.display());
    }
}
