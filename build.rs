fn main() {
    println!("cargo:rerun-if-changed=assets/veltora.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/veltora.ico");
    res.set("FileDescription", "Veltora");
    res.set("ProductName", "Veltora");
    res.set("CompanyName", "burkimen");
    res.set("InternalName", "Veltora");
    res.set("OriginalFilename", "Veltora.exe");
    res.set("FileVersion", env!("CARGO_PKG_VERSION"));
    res.set("ProductVersion", env!("CARGO_PKG_VERSION"));
    res.set("LegalCopyright", "Copyright (c) 2026 Burak Saglik (burkimen) - MIT License");
    res.set("LegalTrademarks", "Veltora");
    res.set("Comments", "Keeps audio devices awake by sending inaudible ultrasonic pulses during silence");
    res.compile().expect("resource compile failed");
}
