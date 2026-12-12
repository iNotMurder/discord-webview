fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=assets/app.ico");
    winresource::WindowsResource::new()
        .set_icon("assets/app.ico")
        .set("FileDescription", "Discord WebView")
        .compile()
}
