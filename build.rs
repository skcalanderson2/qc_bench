fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/QC-Bench.ico");
    #[cfg(target_os = "windows")]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        if std::path::Path::new("build/QC-Bench.ico").exists() {
            res.set_icon("build/QC-Bench.ico");
        }
        res.set("ProductName", "QC Bench");
        res.set("FileDescription", "QC Bench — Quantum Computing Processor & Circuit Bench");
        res.set("LegalCopyright", "Copyright © Al Anderson");
        if let Err(e) = res.compile() {
            eprintln!("cargo:warning=winresource failed: {e}");
        }
    }
}
