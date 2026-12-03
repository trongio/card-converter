fn main() {
    let config = slint_build::CompilerConfiguration::new().with_style("fluent".into());
    slint_build::compile_with_config("ui/app.slint", config).expect("compile ui/app.slint");

    // Windows: embed the icon and version info in the .exe (uses mingw's
    // windres when cross-compiling).
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/icon/icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon/icon.ico")
            .set("ProductName", "Card Converter")
            .set("FileDescription", "Card Converter");
        res.compile().expect("embed Windows resources");
    }
}
