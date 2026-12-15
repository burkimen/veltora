fn main() {
    println!("cargo:rerun-if-changed=assets/veltora.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/veltora.ico");
    res.set("FileDescription", "Veltora");
    res.set("ProductName", "Veltora");
    res.set("FileVersion", env!("CARGO_PKG_VERSION"));
    res.set("ProductVersion", env!("CARGO_PKG_VERSION"));
    res.set("OriginalFilename", "veltora.exe");
    res.set("LegalCopyright", "MIT License - Burak Saglik (burkimen)");
    res.compile().expect("resource compile failed");
}
