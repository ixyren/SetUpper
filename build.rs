fn main() {
    println!("cargo:rerun-if-changed=assets/logo.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::path::Path::new("assets/logo.ico").exists()
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/logo.ico")
            .set("ProductName", "SetUpper")
            .set("FileDescription", "SetUpper");
        if let Err(e) = res.compile() {
            panic!("Error incrustando recursos Windows: {e}");
        }
    }
}
