fn main() {
    slint_build::compile("ui/app.slint").unwrap();

    // Windows: nhúng icon vào file .exe
    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/icon.ico");
            res.set("ProductName", "Authenticator");
            res.set("FileDescription", "Authenticator");
            res.compile().unwrap();
        }
    }
}
