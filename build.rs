fn main() {
    println!("cargo:rerun-if-env-changed=YOZA_ICON");
    if let Some(res) = std::env::var_os("YOZA_ICON") {
        println!("cargo:rerun-if-changed={}", res.to_string_lossy());
        println!("cargo:rustc-link-arg-bins={}", res.to_string_lossy());
    }
    println!("cargo:rerun-if-changed=app.manifest");
    if std::env::var("TARGET").unwrap().ends_with("windows-msvc") {
        println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}/app.manifest",
            env!("CARGO_MANIFEST_DIR")
        );
    }
}
