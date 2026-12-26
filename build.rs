fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    println!("cargo:rerun-if-changed=assets/wt-admin.ico");

    let mut res = winres::WindowsResource::new();
    res.set_icon("assets/wt-admin.ico");
    res.set("ProductName", "Windows Terminal Admin");
    res.set(
        "FileDescription",
        "Launch Windows Terminal with Highest Privileges (Task Scheduler)",
    );
    if let Err(error) = res.compile() {
        println!("cargo:warning=could not embed the app icon: {error}");
    }
}
