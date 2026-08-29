fn main() {
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/digifold.ico");
        res.set("ProductName", "Digifold");
        res.set("FileDescription", "Digifold — Dogecoin wallet");
        res.set("LegalCopyright", "MIT Digifold contributors");
        if let Err(e) = res.compile() {
            println!("cargo:warning=winres skipped: {e}");
        }
    }
}
