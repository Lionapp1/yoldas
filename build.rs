fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winres::WindowsResource::new();
        resource
            .set_icon("assets/yoldas.ico")
            .set("ProductName", "Yoldaş")
            .set("FileDescription", "Yoldaş yapay zekâ sohbet uygulaması")
            .compile()
            .expect("Windows uygulama ikonu gömülemedi");
    }
}
