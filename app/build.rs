//! Embeds the icon in the Windows executable. Does nothing on other platforms.

fn main() {
    println!("cargo:rerun-if-changed=assets/jovian.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/jovian.ico");
        res.compile()
            .expect("impossible d'intégrer l'icône Windows");
    }
}
