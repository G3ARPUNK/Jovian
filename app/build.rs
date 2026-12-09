//! Intègre l'icône dans l'exécutable Windows. Ne fait rien sur les autres plateformes.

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
